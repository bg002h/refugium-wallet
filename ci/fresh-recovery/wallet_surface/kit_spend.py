"""Fund the GUI wallet, then spend its receive and change outputs from personal photos."""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from contextlib import contextmanager
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run_mr import payload, require, rpc, run

HEIGHT = 1_260_000
PEOPLE = ("Brian", "Liz")
# Public, deterministic regtest payee, independent of either kit.
PAYEE = "wpkh(0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798)"


@contextmanager
def node():
    proc = subprocess.Popen(
        [
            "/tools/bitcoind",
            "-regtest",
            "-datadir=/node",
            "-networkactive=0",
            "-listen=0",
            "-prune=550",
            # Regtest audits its entire block index on every block by default.
            # Keep normal transaction and block validation throughout the long climb.
            "-checkblockindex=0",
            "-dbcache=512",
            "-debuglogfile=/dev/null",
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
        require(rpc("listwalletdir") == {"wallets": []}, "unexpected saved wallet")
        yield
    finally:
        proc.terminate()
        proc.wait(timeout=90)


def payee():
    desc = rpc("getdescriptorinfo", PAYEE)["descriptor"]
    return rpc("deriveaddresses", desc)[0]


# Each public payment contains just its witness UTXO. The photo must
# supply the private key, wallet policy and witness script.
def payment_request(vin, locktime):
    unsigned = rpc("createpsbt", vin, [{payee(): 49.9999}], locktime)
    return rpc("utxoupdatepsbt", unsigned)


def fund():
    # The issuer funds the advertised preset directly from the two public
    # account keys bound into the GUI-accepted handback. It never reads a photo.
    accounts = json.loads(Path("/issued").read_text())
    addresses = []
    for branch in (0, 1):
        owner, heir = [f"{key}/{branch}/1" for key in accounts]
        desc = f"wsh(or_d(pk({owner}),and_v(v:pkh({heir}),after({HEIGHT}))))"
        (address,) = rpc(
            "deriveaddresses", rpc("getdescriptorinfo", desc)["descriptor"]
        )
        addresses.append(address)
    require(len(set(addresses)) == 2, "duplicate issued addresses")
    require(rpc("getblockcount") == 0, "funding node must be fresh")
    for name, addr in zip(PEOPLE, addresses, strict=True):
        block = rpc("generateblock", f"addr({addr})", [])["hash"]
        coin = rpc("getblock", block, 2)["tx"][0]
        out = coin["vout"][0]
        require(
            out["value"] == 50 and out["scriptPubKey"]["address"] == addr,
            "wrong funding coin",
        )
        vin = [{"txid": coin["txid"], "vout": 0, "sequence": 0xFFFFFFFE}]
        lock = HEIGHT if name == "Liz" else 0

        packet = {"payment": payment_request(vin, lock)}
        if name == "Liz":
            packet["early"] = payment_request(vin, 0)
        Path("/out", name).write_text(json.dumps(packet))
    rpc("generatetodescriptor", 100, "raw(6a)")


def read_photo(name):
    xml = run(["/tools/zbarimg", "--quiet", "--xml", "/photo"]).stdout
    codes = [
        elem.text for elem in ET.fromstring(xml).iter() if elem.tag.endswith("}data")
    ]
    parts = {}
    for code in codes:
        if code.startswith("refugium-sheet-v1 "):
            header, body = code.split("\n", 1)
            _, digest, count = header.split()
            idx, total = map(int, count.split("/"))
            require(idx not in parts, "duplicate manifest fragment")
            parts[idx] = (digest, total, body)
    require(
        set(parts) == set(range(1, len(parts) + 1)) and parts, "incomplete kit manifest"
    )
    raw = "".join(parts[i][2] for i in sorted(parts))
    digest = hashlib.sha256(raw.encode()).hexdigest()
    require(
        all(p[:2] == (digest, len(parts)) for p in parts.values()),
        "kit manifest checksum",
    )
    manifest = json.loads(raw)
    require(
        manifest["scope"] == "holder"
        and manifest["holder"]
        == (
            {"person": "creator", "role": "creator"}
            if name == "Brian"
            else {"person": "heir1", "role": "heir"}
        )
        and manifest["network"] == "signet",
        "wrong holder photograph",
    )
    seeds = {
        hashlib.sha256(s.encode()).hexdigest(): s for s in codes if s.startswith("ms1")
    }
    slots = {r["slot"]: seeds[r["ms1_sha256"]] for r in manifest["seeds"]}
    key_slot = "key B" if name == "Brian" else "key C"
    expected = {"root 1", key_slot} if name == "Brian" else {key_slot}
    require(
        set(slots) == expected and len(seeds) == len(slots),
        "wrong private custody inventory",
    )
    phrase = json.loads(
        run(["/tools/ms", "decode", "--json", "-"], slots[key_slot] + "\n").stdout
    )["phrase"]
    return manifest["public_records"], phrase


def descriptors(name):
    rows, phrase = read_photo(name)
    cards = [r for r in rows if r.startswith("mr1")]
    require(cards, "personal kit lacks wallet card")
    keys = {}
    for row in rows:
        if re.fullmatch(r"@\d+=mk1\w+", row):
            seat, chunk = row.split("=")
            keys.setdefault(seat, []).append(chunk)
    bound = [seat + "=" + " ".join(parts) for seat, parts in keys.items()]
    checks = [
        arg for row in rows if row.startswith("--seat-check ") for arg in row.split()
    ]
    args = [
        "/tools/mr",
        "member",
        "--network",
        "signet",
        "--epoch",
        "0",
        "--slot",
        "0",
        "--height",
        "200000",
        "--time",
        "1700000000",
        "--for-spend",
        *cards,
        "--seeds",
        "-",
    ]
    if bound:
        args.extend(["--keys", *bound])
    records = json.loads(run([*args, *checks], phrase + "\n\n").stdout)
    require(len(records) == 2, "personal kit must reconstruct receive and change")
    seat = PEOPLE.index(name)

    def derive(kind):
        return json.loads(
            run(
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
                phrase + "\n",
            ).stdout
        )["to"][0]["value"]

    pub, prv = derive("xpub"), derive("xprv")
    private = []
    for rec in records:
        desc = rec["desc"].split("#")[0]
        require(f"after({HEIGHT})" in desc, "unexpected heir lock in recovered wallet")
        matches = [
            k
            for k in re.findall(r"tpub[1-9A-HJ-NP-Za-km-z]+", desc)
            if payload(k)[13:] == payload(pub)[13:]
        ]
        require(len(matches) == 1, "photo key does not match its wallet seat")
        signed = desc.replace(matches[0], prv)
        private.append(
            {
                "desc": signed + "#" + rpc("getdescriptorinfo", signed)["checksum"],
                "range": [0, 1],
            }
        )
    return private


def sign(name):
    records = descriptors(name)
    requests = json.loads(Path("/request").read_text())
    packet = requests["payment"]
    before = rpc("decodepsbt", packet)
    (row,) = before["inputs"]
    require(
        set(row) == {"witness_utxo"}, "payment supplied wallet recovery information"
    )
    require(row["witness_utxo"]["amount"] == 50, "unexpected input amount")
    (out,) = before["tx"]["vout"]
    require(
        out["value"] == 49.9999 and out["scriptPubKey"]["address"] == payee(),
        "wrong payment",
    )
    branch = PEOPLE.index(name)
    funded_addr = row["witness_utxo"]["scriptPubKey"]["address"]
    require(
        rpc("deriveaddresses", records[branch]["desc"], [1, 1]) == [funded_addr],
        "photo does not recover the funded address",
    )
    result = rpc("descriptorprocesspsbt", packet, records, "DEFAULT", True, False)

    final = rpc("finalizepsbt", result["psbt"])
    require(final["complete"], "personal kit could not authorize its spend")
    if name == "Liz":
        # A recovery regression that lets Liz sign the immediate path must fail
        # even if a deliberately future-dated transaction waits as requested.
        early = requests["early"]
        immediate = rpc("decodepsbt", early)
        require(
            immediate["tx"]["vin"] == before["tx"]["vin"]
            and immediate["tx"]["vout"] == before["tx"]["vout"]
            and immediate["inputs"] == before["inputs"]
            and immediate["tx"]["locktime"] == 0,
            "immediate-path control changed the payment",
        )
        check = rpc("descriptorprocesspsbt", early, records, "DEFAULT", True, False)
        require(
            not rpc("finalizepsbt", check["psbt"])["complete"],
            "heir signed the immediate path",
        )
    Path("/out", name).write_text(final["hex"])


def settle():
    def confirm(name, height):
        raw = Path("/signed", name).read_text()
        request = rpc(
            "decodepsbt", json.loads(Path("/requests", name).read_text())["payment"]
        )["tx"]
        tx = rpc("decoderawtransaction", raw)
        require(tx["txid"] == request["txid"], "signer changed the original payment")
        (accepted,) = rpc("testmempoolaccept", [raw])
        require(accepted["allowed"], "authorized transaction rejected")
        txid = rpc("sendrawtransaction", raw)
        block = rpc("generateblock", "raw(6a)", [txid])["hash"]
        mined = rpc("getblock", block)
        require(
            mined["height"] == height and mined["tx"][1:] == [txid],
            "wrong spend confirmation",
        )
        print(f"PASS {name} spent the issued outpoint in block {height}", flush=True)

    confirm("Brian", 103)
    while (height := rpc("getblockcount")) < HEIGHT - 1:
        rpc("setmocktime", 1_800_000_000 + height)
        rpc("generatetodescriptor", min(8192, HEIGHT - 1 - height), "raw(6a)")
    raw = Path("/signed/Liz").read_text()
    (refused,) = rpc("testmempoolaccept", [raw])
    require(
        not refused["allowed"] and refused["reject-reason"] == "non-final",
        "missing last-block refusal",
    )
    candidate = run(
        ["/tools/bitcoin-cli", "-regtest", "-datadir=/node", "-stdin", "generateblock"],
        "raw(6a)\n" + json.dumps([raw]) + "\n",
        allowed=range(256),
    )
    require(
        candidate.returncode != 0
        and "bad-txns-nonfinal" in candidate.stderr
        and rpc("getblockcount") == HEIGHT - 1,
        "last ineligible block was not refused",
    )
    print(f"PASS Liz refused as non-final for candidate block {HEIGHT}", flush=True)
    rpc("generatetodescriptor", 1, "raw(6a)")
    confirm("Liz", HEIGHT + 1)


def orchestrate(work):
    tools = {n: Path(os.environ["CORE_BIN"]) / n for n in ("bitcoind", "bitcoin-cli")}
    tools.update({n.lower(): Path(os.environ[n]) for n in ("MS", "MR", "MNEMONIC")})
    tools["zbarimg"] = Path(shutil.which("zbarimg"))
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        base = Path(tmp)
        for d in ("chain", "requests", "signed"):
            (base / d).mkdir()

        def phase(name, mounts, swap=False):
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
                "/tools:/usr/bin",
                "--chdir",
                "/tmp",
                "--dir",
                "/tools",
            ]
            for n, p in {
                **tools,
                "runner.py": Path(__file__),
                "run_mr.py": HERE.parent / "run_mr.py",
                "run_cli.py": HERE.parent / "run_cli.py",
            }.items():
                cmd.extend(["--ro-bind", str(p.resolve(strict=True)), "/tools/" + n])
            for mode, src, dest in mounts:
                cmd.extend([mode, str(src), dest])
            return subprocess.run(
                [*cmd, "/usr/bin/python3", "/tools/runner.py", "--inside", name],
                check=not swap,
                stderr=subprocess.PIPE if swap else None,
                text=True,
            )

        (result,) = work.glob("refugium-result-*.json")
        bindings = re.findall(
            r"^record @([01])=\[[^\]]+\](tpub[1-9A-HJ-NP-Za-km-z]+)$",
            json.loads(result.read_text())["handback"],
            re.MULTILINE,
        )
        require(
            sorted(seat for seat, _ in bindings) == ["0", "1"],
            "missing issued accounts",
        )
        issued = base / "issued"
        issued.write_text(json.dumps([key for _, key in sorted(bindings)]))
        chain = ("--bind", base / "chain", "/node")
        phase(
            "fund",
            [
                chain,
                ("--ro-bind", issued, "/issued"),
                ("--bind", base / "requests", "/out"),
            ],
        )
        for name in PEOPLE:
            # No shared output directory, issuer chain, wallet, creator sheet or other kit.
            output = base / name
            output.mkdir()
            node_dir = base / (name + "-node")
            node_dir.mkdir()
            phase(
                name,
                [
                    ("--bind", node_dir, "/node"),
                    ("--ro-bind", work / (name + "-kit.png"), "/photo"),
                    ("--ro-bind", base / "requests" / name, "/request"),
                    ("--bind", output, "/out"),
                ],
            )
            (output / name).rename(base / "signed" / name)
        for name, other in zip(PEOPLE, PEOPLE[::-1], strict=True):
            output = base / (name + "-swapped")
            output.mkdir()
            node_dir = base / (name + "-swapped-node")
            node_dir.mkdir()
            refused = phase(
                name,
                [
                    ("--bind", node_dir, "/node"),
                    ("--ro-bind", work / (other + "-kit.png"), "/photo"),
                    ("--ro-bind", base / "requests" / name, "/request"),
                    ("--bind", output, "/out"),
                ],
                swap=True,
            )
            require(
                refused.returncode != 0
                and "wrong holder photograph" in refused.stderr
                and not list(output.iterdir()),
                f"{name} signed with {other}'s photograph",
            )
            print(
                f"PASS {name} refused {other}'s photograph before signing", flush=True
            )
        phase(
            "settle",
            [
                chain,
                ("--ro-bind", base / "requests", "/requests"),
                ("--ro-bind", base / "signed", "/signed"),
            ],
        )


if __name__ == "__main__":
    if sys.argv[1] == "--inside":
        name = sys.argv[2]
        with node():
            if name == "fund":
                fund()
            elif name == "settle":
                settle()
            else:
                sign(name)
    else:
        orchestrate(Path(sys.argv[1]))
