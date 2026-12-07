#!/usr/bin/env python3
"""Blind, separately sandboxed root holder and independent holder on a fresh issued regtest kit."""

import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import sys
import tempfile

from run_cli import BASE, CORE, DEFAULT, require

HERE = Path(__file__).resolve().parent
ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def run(args, data="", allowed=(0,)):
    r = subprocess.run(args, input=data, text=True, capture_output=True, timeout=90)
    if r.returncode not in allowed:
        # No raw diagnostics from a private-key operation.
        raise RuntimeError(
            f"{Path(args[0]).name} {next((a for a in args[1:] if not a.startswith('-')), '')[:24]} exited {r.returncode}"
        )
    return r


def rpc(method, *params, wallet=False):
    args = ["/tools/bitcoin-cli", "-regtest", "-datadir=/node"]
    if wallet:
        args += ["-rpcwallet=miner"]
    lines = [x if isinstance(x, str) else json.dumps(x) for x in params]
    require(all("\n" not in line for line in lines), "invalid RPC parameter")
    s = run(
        [*args, "-stdin", method], "".join(line + "\n" for line in lines)
    ).stdout.strip()
    try:
        return json.loads(s)
    except ValueError:
        return s


def fixture_keys(actor):
    kit = Path("/kit")
    rows = (kit / "public-kit.txt").read_text().splitlines()
    card = [r for r in rows if r.startswith("mr1")]
    public = {}
    for row in rows:
        if re.fullmatch(r"@\d+=mk1\w+", row):
            seat, chunk = row.split("=")
            public.setdefault(seat, []).append(chunk)
    records = [seat + "=" + " ".join(chunks) for seat, chunks in public.items()]
    checks = [r.split()[1] for r in rows if r.startswith("--seat-check ")]
    if actor == "alice":
        root = (kit / "root.txt").read_text().strip() + "\n\n\n\n"
        args = ["/tools/mr", "child", "--network", "regtest", "--letters", "B,D", *card]
        check = run([*args, "--check"], root)
        for i, letter in [(0, "B"), (2, "D")]:
            require(
                re.search(
                    rf"seat @{i} letter {letter}: child of this root at index \d+: matches",
                    check.stdout,
                ),
                "root child failed seat check",
            )
        require(
            "seat @1 letter C: not a child of this root" in check.stdout,
            "independent seat was not identified",
        )
        wrong_draws = "".join(secrets.choice("HT") for _ in range(237))
        other = run(
            [
                "/tools/mr",
                "root",
                "--from",
                "coins",
                "--letters",
                "B,D",
                "--network",
                "regtest",
            ],
            # draws end, empty line, passphrase, passphrase again (mr#287: the root's prompts refuse end of input)
            wrong_draws + "\n\n\n\n",
        )
        (other_root,) = [
            row
            for row in other.stderr.splitlines()
            if re.fullmatch(r"(?:[a-z]+ ){23}[a-z]+", row)
        ]
        wrong_root = run([*args, "--check"], other_root + "\n\n\n\n", allowed=(1,))
        require(
            "this root made no seat of this card"
            in wrong_root.stderr + wrong_root.stdout,
            "valid substituted root did not produce the expected nonmembership verdict",
        )
        phrases = {}
        for seat, letter in [(0, "B"), (2, "D")]:
            single = run(
                [
                    "/tools/mr",
                    "child",
                    "--network",
                    "regtest",
                    "--letters",
                    letter,
                    *card,
                ],
                root,
            )
            (words,) = [
                x
                for x in single.stderr.splitlines()
                if re.fullmatch(r"(?:[a-z]+ ){23}[a-z]+", x)
            ]
            phrases[seat] = words
        require(not (kit / "C.txt").exists(), "Alice has Bob's plate")
    else:
        phrases = {1: (kit / "C.txt").read_text().strip()}
        require(not (kit / "root.txt").exists(), "Bob has the root")
    # The holder can complete the public policy with their first seed plus the other seats' plates.
    seed = next(iter(phrases.values())) + "\n\n"
    keys = ["--keys", *records]
    proofs = [item for chk in checks for item in ("--seat-check", chk)]
    common = ["--network", "regtest", *card, "--seeds", "-", *keys]
    run(["/tools/mr", "verify", *common, *proofs], seed)
    if actor == "alice":
        require(len(checks) == 2, "need two independent seat checks")
        first, second = checks
        wrong = first.split("=sc:")[0] + "=sc:" + second.split("=sc:")[1]
        negative = run(
            ["/tools/mr", "verify", *common, "--seat-check", wrong],
            seed,
            allowed=range(256),
        )
        require(
            negative.returncode in (1, 2, 8)
            and "seat" in (negative.stdout + negative.stderr).lower(),
            "wrong-seat control did not refuse",
        )
        # Both records are genuine kit plates. Moving them to each other's seats
        # must fail even though the correct holder seed and seat checks are present.
        swapped = [
            a.split("=")[0] + "=" + b.split("=", 1)[1]
            for a, b in zip(records, reversed(records))
        ]
        misbound = run(
            [
                "/tools/mr",
                "verify",
                "--network",
                "regtest",
                *card,
                "--seeds",
                "-",
                "--keys",
                *swapped,
                *proofs,
            ],
            seed,
            allowed=range(256),
        )
        require(
            misbound.returncode in (1, 2, 8)
            and "seat" in (misbound.stdout + misbound.stderr).lower(),
            "misbound genuine key record accepted",
        )
    member = [
        "/tools/mr",
        "member",
        "--epoch",
        "0",
        "--slot",
        "0",
        "--height",
        "100",
        "--time",
        "1796500000",
        *common,
        *proofs,
    ]
    result = run([*member, "--for-spend"], seed)
    descs = [item["desc"] for item in json.loads(result.stdout)]
    if actor == "alice":
        # Use a fully keyed comparison card. A keyless-to-keyless comparison
        # cannot exercise the caution about an unverified external account key.
        entries = []

        def seat(match):
            fp, origin, xpub = match.groups()
            origin = origin.replace("h", "'")
            number = int(origin.split("/")[-1].rstrip("h'"))
            entries.extend(
                ["--key", f"@{number}={xpub}", "--fingerprint", f"@{number}={fp}"]
            )
            return f"@{number}/{origin}/<0;1>/*"

        template = re.sub(
            r"\[([0-9a-f]{8})/([^\]]+)\](tpub[1-9A-HJ-NP-Za-km-z]+)/0/\*",
            seat,
            descs[0].split("#")[0],
        )
        require(len(entries) == 12, "public receive descriptor needs three seats")
        full = run(["/tools/md", "encode", template, "--network", "regtest", *entries])
        chunks = full.stdout.split()
        require(
            chunks and all(c.startswith("md1") for c in chunks),
            "missing public keyed MD1",
        )
        external = run(
            [
                "/tools/mr",
                "verify",
                "--network",
                "regtest",
                *card,
                "--against",
                " ".join(chunks),
            ]
        )
        message = (external.stdout + external.stderr).lower()
        require(
            "fingerprint only" in message and "not checked" in message,
            "fingerprint-only comparison lacked an explicit account-key qualification",
        )
    require(len(descs) == 2, "expected both descriptor branches")
    return descs, phrases


def payload(key):
    number = 0
    for c in key:
        number = number * 58 + ALPHABET.index(c)
    raw = number.to_bytes(82, "big")
    require(
        hashlib.sha256(hashlib.sha256(raw[:78]).digest()).digest()[:4] == raw[-4:],
        "xpub checksum",
    )
    return raw[:78]


def actor_sign(actor):
    descs, phrases = fixture_keys(actor)
    coins = rpc("scantxoutset", "start", [{"desc": s, "range": [0, 1]} for s in descs])[
        "unspents"
    ]
    require(len(coins) == 2, "expected exactly two funded outputs")
    require(all(c["amount"] == 0.01 for c in coins), "unexpected funding amount")
    if actor == "alice":
        vin = [
            {"txid": c["txid"], "vout": c["vout"], "sequence": 4294967295}
            for c in coins
        ]
        # The destination is a public regtest burn-free fixture address supplied by the payer.
        addr = Path("/packet/destination").read_text().strip()
        tx = rpc("createpsbt", vin, [{addr: 0.01998}])
        packet = rpc(
            "descriptorprocesspsbt",
            tx,
            [{"desc": s, "range": [0, 1]} for s in descs],
            "DEFAULT",
            True,
            False,
        )["psbt"]
    else:
        packet = Path("/packet/partial").read_text()
    before = rpc("decodepsbt", packet)
    require(
        {(v["txid"], v["vout"]) for v in before["tx"]["vin"]}
        == {(c["txid"], c["vout"]) for c in coins},
        "sign request disagrees with independently recovered funds",
    )
    require(
        len(before["tx"]["vout"]) == 1
        and before["tx"]["vout"][0]["value"] == 0.01998
        and before["tx"]["vout"][0]["scriptPubKey"]["address"]
        == Path("/packet/destination").read_text().strip(),
        "wrong PSBT payment",
    )
    signed_descs = [s.split("#")[0] for s in descs]
    for seat, words in phrases.items():

        def derive(kind):
            r = run(
                [
                    "/tools/mnemonic",
                    "convert",
                    "--from",
                    "phrase=-",
                    "--network",
                    "regtest",
                    "--to",
                    kind,
                    "--path",
                    f"m/270028'/1'/{seat}'",
                    "--json",
                ],
                words + "\n",
            )
            return json.loads(r.stdout)["to"][0]["value"]

        pub, prv = derive("xpub"), derive("xprv")
        for i, desc in enumerate(signed_descs):
            candidates = set(re.findall(r"tpub[1-9A-HJ-NP-Za-km-z]+", desc))
            (matched,) = [k for k in candidates if payload(k)[13:] == payload(pub)[13:]]
            signed_descs[i] = desc.replace(matched, prv)
    records = []
    for s in signed_descs:
        checksum = rpc("getdescriptorinfo", s)["checksum"]
        records.append({"desc": s + "#" + checksum, "range": [0, 1]})
    signed = rpc("descriptorprocesspsbt", packet, records, "DEFAULT", True, False)[
        "psbt"
    ]
    decoded = rpc("decodepsbt", signed)
    seat_set = set(phrases)
    for row, old in zip(decoded["inputs"], before["inputs"], strict=True):
        deriv = {x["pubkey"]: x["path"].replace("h", "'") for x in row["bip32_derivs"]}
        added = set(row.get("partial_signatures", {})) - set(
            old.get("partial_signatures", {})
        )
        require(
            {deriv[p].split("/")[3] for p in added} == {f"{s}'" for s in seat_set}
            and len(added) == len(seat_set),
            "partial signatures do not correspond to expected full seat keys",
        )
    final = rpc("finalizepsbt", signed)
    out = Path("/out")
    if actor == "alice":
        require(
            not final["complete"], "root alone satisfied immediate three-seat branch"
        )
        (out / "partial").write_text(signed)
    else:
        require(
            final["complete"], "independent seat did not complete spending condition"
        )
        (accepted,) = rpc("testmempoolaccept", [final["hex"]])
        require(accepted["allowed"], "completed transaction refused")
        txid = rpc("sendrawtransaction", final["hex"])
        block = rpc("generateblock", "raw(51)", [txid])["hash"]
        (confirmed,) = [t for t in rpc("getblock", block, 2)["tx"] if t["txid"] == txid]
        (out / "confirmed.json").write_text(
            json.dumps(
                {
                    "txid": txid,
                    "inputs": [[v["txid"], v["vout"]] for v in confirmed["vin"]],
                    "payment": confirmed["vout"][0]["scriptPubKey"]["address"],
                }
            )
        )


def inner(role):
    require(not Path("/scratch").exists(), "host namespace visible")
    proc = subprocess.Popen(
        [
            "/tools/bitcoind",
            "-regtest",
            "-datadir=/node",
            "-networkactive=0",
            "-listen=0",
            "-discover=0",
            "-connect=0",
            "-fallbackfee=0.0001",
            "-printtoconsole=0",
        ],
        stdout=subprocess.DEVNULL,
    )
    try:
        run(
            [
                "/tools/bitcoin-cli",
                "-regtest",
                "-datadir=/node",
                "-rpcwait",
                "-rpcwaittimeout=45",
                "getblockcount",
            ]
        )
        require(rpc("listwalletdir") == {"wallets": []}, "unexpected wallet in phase")
        if role == "fund":
            addresses = json.loads(Path("/kit/issued.json").read_text())
            dests = [addresses[0][1], addresses[1][1]]
            require(len(set(dests)) == 2, "duplicate funding addresses")
            rpc("createwallet", "miner")
            miner = rpc("getnewaddress", wallet=True)
            rpc("generatetoaddress", 101, miner)
            txid = rpc("sendmany", "", {dest: 0.01 for dest in dests}, wallet=True)
            rpc("generatetoaddress", 1, miner)
            tx = rpc("gettransaction", txid, wallet=True)
            outputs = rpc("decoderawtransaction", tx["hex"])["vout"]
            refs = [
                [txid, o["n"]]
                for o in outputs
                if o["scriptPubKey"].get("address") in dests and o["value"] == 0.01
            ]
            require(len(refs) == 2 and tx["confirmations"] >= 1, "funding failed")
            Path("/out/funding").write_text(json.dumps(refs))
            Path("/out/destination").write_text(miner)
        else:
            actor_sign(role)
    finally:
        if proc.poll() is None:
            try:
                rpc("stop")
            except RuntimeError:
                proc.terminate()
            proc.wait(timeout=30)


def main():
    os.umask(0o077)
    wallet = Path(
        os.environ.get("WALLET_DRILL_SRC", BASE / "five-tool-src/refugium-wallet")
    ).resolve()
    core = Path(os.environ.get("CORE_BIN", CORE)).resolve()
    mr = Path(os.environ.get("MR", BASE / "mr-review-master-target/debug/mr")).resolve()
    helper = Path(os.environ.get("MR_SITTING", mr.parent / "mr-sitting")).resolve()
    tools = {
        "mr": mr,
        "md": Path(os.environ.get("MD", DEFAULT["MD"])),
        "mnemonic": Path(os.environ.get("MNEMONIC", DEFAULT["MNEMONIC"])),
        "bitcoind": core / "bitcoind",
        "bitcoin-cli": core / "bitcoin-cli",
    }
    with tempfile.TemporaryDirectory(prefix="five-mr-") as tmp:
        d = Path(tmp)
        for s in (
            "kits",
            "fund",
            "alice",
            "bob",
            "packet",
            "oracle",
            "signed",
            "receipt",
            "issuer-record",
            "tmp",
            "config",
            "state",
        ):
            (d / s).mkdir(mode=0o700)
        env = {
            **os.environ,
            "TMPDIR": str(d / "tmp"),
            "RW_DRILL_DIR": str(d / "kits"),
            "XDG_CONFIG_HOME": str(d / "config"),
            "XDG_STATE_HOME": str(d / "state"),
            "TERM": "xterm-256color",
            "MR_SITTING_BIN": str(helper),
            "CARGO_NET_OFFLINE": "true",
            "RUSTC_WRAPPER": "",
            "CARGO_TARGET_DIR": os.environ.get(
                "WALLET_TARGET", str(BASE / "recovery-drill-view")
            ),
        }
        external_kit = os.environ.get("FRESH_MR_KIT")
        if external_kit:
            kit = Path(external_kit).resolve(strict=True)
            require(
                kit.is_dir() and kit.stat().st_mode & 0o077 == 0,
                "supplied drill kit must have owner-only access",
            )
        else:
            issue = subprocess.run(
                [
                    "cargo",
                    "nextest",
                    "run",
                    "--locked",
                    "-p",
                    "refugium-view",
                    "--features",
                    "test-regtest",
                    "--test",
                    "regtest_recovery",
                    "--run-ignored",
                    "only",
                    "--no-tests=fail",
                    "-E",
                    "test(=issue_root_kit)",
                ],
                cwd=wallet,
                env=env,
                capture_output=True,
                timeout=900,
            )
            require(
                issue.returncode == 0,
                "current MR kit issuance failed (wallet drill checkout and mr-sitting required)",
            )
            kit = d / "kits/root"
        shutil.copyfile(kit / "issued.json", d / "issuer-record/issued.json")
        for name, src, packet, out in [
            ("fund", d / "issuer-record", d / "packet", d / "oracle"),
            ("alice", kit / "alice", d / "packet", d / "signed"),
            ("bob", kit / "bob", d / "packet", d / "receipt"),
        ]:
            if name != "fund":
                shutil.copyfile(d / "oracle/destination", d / "packet/destination")
                if name == "bob":
                    shutil.copyfile(d / "signed/partial", d / "packet/partial")
                chain = d / name / "regtest"
                chain.mkdir()
                for f in ("blocks", "chainstate"):
                    shutil.copytree(d / "fund/regtest" / f, chain / f)
            cmd = [
                "bwrap",
                "--unshare-all",
                "--die-with-parent",
                "--new-session",
                "--clearenv",
                "--ro-bind",
                "/usr",
                "/usr",
                "--symlink",
                "usr/bin",
                "/bin",
                "--symlink",
                "usr/lib",
                "/lib",
                "--ro-bind",
                "/lib64",
                "/lib64",
                "--ro-bind-try",
                "/nix/store",
                "/nix/store",
                "--dev",
                "/dev",
                "--proc",
                "/proc",
                "--tmpfs",
                "/tmp",
                "--setenv",
                "HOME",
                "/tmp",
                "--setenv",
                "PATH",
                "/usr/bin",
                "--setenv",
                "LANG",
                "C.UTF-8",
                "--dir",
                "/tools",
                "--ro-bind",
                str(src),
                "/kit",
                "--ro-bind",
                str(packet),
                "/packet",
                "--bind",
                str(out),
                "/out",
                "--bind",
                str(d / name),
                "/node",
                "--ro-bind",
                str(HERE / "run_mr.py"),
                "/run_mr.py",
                "--ro-bind",
                str(HERE / "run_cli.py"),
                "/run_cli.py",
            ]
            for n, p in tools.items():
                cmd.extend(["--ro-bind", str(p.resolve(strict=True)), "/tools/" + n])
            subprocess.run(
                [*cmd, "/usr/bin/python3", "/run_mr.py", "--inside", name],
                check=True,
                timeout=180,
            )
        result = json.loads((d / "receipt/confirmed.json").read_text())
        require(
            sorted(result["inputs"])
            == sorted(json.loads((d / "oracle/funding").read_text())),
            "wrong outpoints spent",
        )
        require(
            result["payment"] == (d / "oracle/destination").read_text(),
            "wrong final payment",
        )
        print(
            "PASS mr: root kit; substituted root, swapped records and wrong seat check refused; fingerprint-only comparison qualified; root signed seats 0 and 2 on both inputs; "
            "independent seat 1 required; authorized spend confirmed:",
            result["txid"],
        )


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--inside":
        inner(sys.argv[2])
    else:
        main()
