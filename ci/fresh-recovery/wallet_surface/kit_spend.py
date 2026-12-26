"""Fund the GUI wallet, then spend its receive and change outputs from personal kits."""

import hashlib
import json
import os
import re
import secrets
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run_mr import payload, require, rpc, run

HEIGHT = 1_260_000
# The visible drill funds at height 2 and matures the coinbase, then mines to this height
# before Send. The owner-heir preset fixes the heir's lock (A3 passes step 3 by), so the
# mature GUI drill climbs to the preset's own lock, as the personal-kit drill does.
GUI_HEIGHT = HEIGHT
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


# Each public payment contains just its witness UTXO. The kit must
# supply the private key, wallet policy and witness script.
def payment_request(vin, locktime):
    unsigned = rpc("createpsbt", vin, [{payee(): 49.9999}], locktime)
    return rpc("utxoupdatepsbt", unsigned)


def issued_address(accounts, branch, index):
    owner, heir = [f"{key}/{branch}/{index}" for key in accounts]
    desc = f"wsh(or_d(pk({owner}),and_v(v:pkh({heir}),after({HEIGHT}))))"
    (addr,) = rpc("deriveaddresses", rpc("getdescriptorinfo", desc)["descriptor"])
    return addr


def fund_blind():
    require(rpc("getblockcount") == 0, "blind issuer needs a fresh chain")
    accounts = json.loads(Path("/issued").read_text())
    index = 1000 + secrets.randbelow(1000)
    address = issued_address(accounts, 1, index)
    block = rpc("generateblock", f"addr({address})", [])["hash"]
    coin = rpc("getblock", block, 2)["tx"][0]
    (out,) = [v for v in coin["vout"] if v["scriptPubKey"].get("address") == address]
    Path("/out/oracle").write_text(
        json.dumps([coin["txid"], out["n"], address, index, out["value"]])
    )


def fund():
    # The issuer funds the advertised preset directly from the two public
    # account keys bound into the GUI-accepted handback. It never reads a kit.
    accounts = json.loads(Path("/issued").read_text())
    addresses = [issued_address(accounts, branch, 1) for branch in (0, 1)]
    require(len(set(addresses)) == 2, "duplicate issued addresses")
    require(rpc("getblockcount") == 1, "expected only the blind funding block")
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
    rpc("generatetodescriptor", 99, "raw(6a)")


def sheet_manifest(codes):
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
    return json.loads(raw)


def read_kit(name, *, network="signet"):
    """Route 2 has no holder photograph. The PTY driver wrote <Name>-kit.txt (the strings the
    holder typed back; mounted at /kit) and the wallet wrote <Name>-public-kit.txt (/public-kit)."""
    lines = Path("/kit").read_text().splitlines()
    require(lines and lines[0].startswith("kit "), "wrong holder kit")
    require(lines[0][4:].split("'")[0] == name, "wrong holder kit")
    items = []
    for line in lines[1:]:
        label, tab, value = line.partition("\t")
        require(tab == "\t" and value, "wrong private custody inventory")
        items.append((label, value))
    rows = [
        row
        for row in Path("/public-kit").read_text().splitlines()
        if row and not row.startswith("#")
    ]
    known = {
        t.split("=", 1)[-1]
        for row in rows
        for t in row.split()
        if re.match(r"(@\d+=)?m[rk]1", t)
    }
    for _label, value in items:
        for token in value.split():
            if re.match(r"m[rk]1", token):
                require(token in known, "wrong private custody inventory")
    # Brian's seed item is Root 1's plate; Liz's is Seed C's plate.
    want = "root 1" if name == "Brian" else "seed c"
    seeds = [v for k, v in items if re.match(r"(root \d+|seed [a-z])\b", k.lower())]
    mine = [v for k, v in items if k.lower().startswith(want)]
    require(len(seeds) == 1 and len(mine) == 1, "wrong private custody inventory")
    cards = [r for r in rows if r.startswith("mr1")]
    require(cards, "personal kit lacks wallet card")
    if name == "Brian":
        # key B is the child of Root 1 (mr child, root words on stdin, then the passphrase prompts)
        out = run(
            ["/tools/mr", "child", "--network", network, "--letters", "B", *cards],
            mine[0] + "\n\n\n\n",
        )
        (phrase,) = [
            x
            for x in out.stderr.splitlines()
            if re.fullmatch(r"(?:[a-z]+ ){11}[a-z]+|(?:[a-z]+ ){23}[a-z]+", x)
        ]
    elif mine[0].startswith("ms1"):
        phrase = json.loads(
            run(["/tools/ms", "decode", "--json", "-"], mine[0] + "\n").stdout
        )["phrase"]
    else:
        phrase = mine[0]
    return rows, phrase


def kit_inputs(name, *, network="signet"):
    rows, phrase = read_kit(name, network=network)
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
    common = [*cards, "--seeds", "-"]
    if bound:
        common.extend(["--keys", *bound])
    return [*common, *checks], phrase


def descriptors(name, *, gui=False):
    network = "regtest" if gui else "signet"
    common, phrase = kit_inputs(name, network=network)
    args = [
        "/tools/mr",
        "member",
        "--network",
        network,
        "--epoch",
        "0",
        "--slot",
        "0",
        "--height",
        "1" if gui else "200000",
        "--time",
        "1700000000",
        "--for-spend",
        *common,
    ]
    records = json.loads(run(args, phrase + "\n\n").stdout)
    require(len(records) == 2, "personal kit must reconstruct receive and change")
    return signing_records(
        name, phrase, [rec["desc"] for rec in records], [0, 1],
        expected_height=GUI_HEIGHT if gui else HEIGHT,
    )


def signing_records(name, phrase, descriptors, span, *, expected_height=HEIGHT):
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
    for descriptor in descriptors:
        desc = descriptor.split("#")[0]
        require(f"after({expected_height})" in desc, "unexpected heir lock in recovered wallet")
        matches = [
            k
            for k in re.findall(r"tpub[1-9A-HJ-NP-Za-km-z]+", desc)
            if payload(k)[13:] == payload(pub)[13:]
        ]
        require(len(matches) == 1, "kit key does not match its wallet seat")
        signed = desc.replace(matches[0], prv)
        private.append(
            {
                "desc": signed + "#" + rpc("getdescriptorinfo", signed)["checksum"],
                "range": span,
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
        "kit does not recover the funded address",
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


def scan_window(text, window):
    """Run only the scantxoutset calls printed by mr, including every probe."""
    hits = {}
    candidates = set()
    kinds = set()
    lo = window * 1000
    for line in text.splitlines():
        if not line.startswith("printf "):
            continue
        words = shlex.split(line)
        # The first form is printed by mr up to the pinned 4123588e; the one with
        # -rpcclienttimeout=0 by mr from mnemonic-refugium ffb0c39 (master ba9e527f).
        require(
            words[:2] == ["printf", "%s\\n"]
            and words[3:5] == ["|", "bitcoin-cli"]
            and words[5:]
            in (
                ["-regtest", "-stdin", "scantxoutset", "start"],
                [
                    "-regtest",
                    "-rpcclienttimeout=0",
                    "-stdin",
                    "scantxoutset",
                    "start",
                ],
            ),
            f"unexpected export scan command: {line}",
        )
        objects = json.loads(words[2])
        require(
            objects
            and all(
                o["range"] in ([lo, lo + 999], [lo + 900, lo + 999]) for o in objects
            ),
            "export printed an unexpected scan range",
        )
        kinds.update(tuple(o["range"]) for o in objects)
        result = rpc("scantxoutset", "start", objects)
        require(result["success"], "Core did not finish the scan")
        for coin in result["unspents"]:
            hits[(coin["txid"], coin["vout"])] = coin
            candidates.update(o["desc"] for o in objects)
    require(
        kinds == {(lo, lo + 999), (lo + 900, lo + 999)}, "missing main or probe scan"
    )
    return list(hits.values()), candidates


def discover():
    common, phrase = kit_inputs("Liz")
    tip = rpc("getblockchaininfo")
    # The task concerns the issued Refugium wallet, not auxiliary BIP85 child wallets.
    args = [
        "/tools/mr",
        "export",
        "--network",
        "regtest",
        "--no-child-discovery",
        "--height",
        str(tip["blocks"]),
        "--time",
        str(tip["mediantime"]),
        *common,
    ]

    def export(extra):
        return run([*args, *extra], phrase + "\n\n").stdout

    first = export([])
    hits, _ = scan_window(first, 0)
    require(
        not hits and "a scan that finds nothing is not proof of absence" in first,
        "initial scan must finish empty and explain its limit",
    )
    instruction = re.search(
        r"To search the next index window: mr export SAME_ARGUMENTS (--next 1)$",
        first,
        re.MULTILINE,
    )
    require(instruction, "no actionable continuation after an empty window")
    hits, candidates = scan_window(export(instruction[1].split()), 1)
    require(len(hits) == 1, "wider scan did not find exactly one outpoint")
    coin = hits[0]
    # Core specializes the matching descriptor to the actual origin and index.
    # Match its script to an exported ranged descriptor before deriving a signer.
    origins = set(re.findall(r"/([01])/(\d+)\]", coin["desc"]))
    require(len(origins) == 1, "ambiguous or missing derivation in Core scan hit")
    branch, index = map(int, origins.pop())
    addr = rpc("decodescript", coin["scriptPubKey"])["address"]
    matching = [
        d for d in candidates if rpc("deriveaddresses", d, [index, index]) == [addr]
    ]
    require(len(matching) == 1, "scan did not identify a unique wallet descriptor")
    locks = re.findall(r"after\((\d+)\)", matching[0])
    require(len(locks) == 1, "missing or ambiguous heir timelock")
    records = signing_records("Liz", phrase, matching, [index, index])
    unsigned = rpc(
        "createpsbt",
        [{"txid": coin["txid"], "vout": coin["vout"], "sequence": 0xFFFFFFFE}],
        [{payee(): round(coin["amount"] - 0.0001, 8)}],
        int(locks[0]),
    )
    packet = rpc("utxoupdatepsbt", unsigned)
    signed = rpc("descriptorprocesspsbt", packet, records, "DEFAULT", True, False)
    final = rpc("finalizepsbt", signed["psbt"])
    require(
        final["complete"], "discovered payment could not be signed from the heir kit"
    )
    Path("/out/discovered").write_text(
        json.dumps(
            {
                "raw": final["hex"],
                "branch": branch,
                "found": [coin["txid"], coin["vout"], addr, index, coin["amount"]],
            }
        )
    )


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
        # Never before the wall clock nor the tip (a fixed date goes stale: 1.8e9 is 2027-01-15).
        rpc("setmocktime", max(int(time.time()), rpc("getblockchaininfo")["time"]))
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
    recovered = json.loads(Path("/signed/discovered").read_text())
    expected = json.loads(Path("/requests/oracle").read_text())
    require(
        recovered["found"] == expected and recovered["branch"] == 1,
        "blind discovery receipt differs from the issuer's outpoint",
    )
    tx = rpc("decoderawtransaction", recovered["raw"])
    (vin,) = tx["vin"]
    (out,) = tx["vout"]
    require(
        (vin["txid"], vin["vout"]) == tuple(expected[:2])
        and tx["locktime"] == HEIGHT
        and out["scriptPubKey"]["address"] == payee()
        and out["value"] == expected[4] - 0.0001,
        "blind spend does not pay from the independently issued coin",
    )
    txid = rpc("sendrawtransaction", recovered["raw"])
    block = rpc("generateblock", "raw(6a)", [txid])["hash"]
    require(rpc("getblock", block)["tx"][1:] == [txid], "blind spend did not confirm")
    print(
        f"PASS blind CLI: empty first window; Liz discovered change index {expected[3]} and spent the issued outpoint",
        flush=True,
    )


def orchestrate(work, gui_request=None, holder=None, *, mature=False):
    tools = {n: Path(os.environ["CORE_BIN"]) / n for n in ("bitcoind", "bitcoin-cli")}
    tools.update({n.lower(): Path(os.environ[n]) for n in ("MS", "MR", "MNEMONIC")})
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

        if gui_request is not None:
            require(holder in PEOPLE, "unknown GUI signer")
            phase(
                ("gui-mature-" if mature else "gui-") + holder,
                [
                    ("--bind", base / "chain", "/node"),
                    ("--ro-bind", work / (holder + "-kit.txt"), "/kit"),
                    ("--ro-bind", work / (holder + "-public-kit.txt"), "/public-kit"),
                    ("--ro-bind", gui_request, "/request"),
                    ("--bind", base / "signed", "/out"),
                ],
            )
            return (base / "signed" / holder).read_text()

        (result,) = work.glob("refugium-result-*.json")
        bindings = re.findall(
            r"^record @([01])=\[[^\]]+\](tpub[1-9A-HJ-NP-Za-km-z]+)$",
            json.loads(result.read_text())["core"]["handback"],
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
            "fund-blind",
            [
                chain,
                ("--ro-bind", issued, "/issued"),
                ("--bind", base / "requests", "/out"),
            ],
        )
        # Copy only public chain data after Core has flushed the funding block.
        # The heir never sees issuer files, a prepared PSBT, or a funded index.
        clean = base / "discovery-node" / "regtest"
        clean.mkdir(parents=True)
        for part in ("blocks", "chainstate"):
            shutil.copytree(base / "chain" / "regtest" / part, clean / part)
        output = base / "discovered"
        output.mkdir()
        phase(
            "discover",
            [
                ("--bind", clean.parent, "/node"),
                ("--ro-bind", work / "Liz-kit.txt", "/kit"),
                ("--ro-bind", work / "Liz-public-kit.txt", "/public-kit"),
                ("--bind", output, "/out"),
            ],
        )
        (output / "discovered").rename(base / "signed" / "discovered")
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
                    ("--ro-bind", work / (name + "-kit.txt"), "/kit"),
                    ("--ro-bind", work / (name + "-public-kit.txt"), "/public-kit"),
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
                    ("--ro-bind", work / (other + "-kit.txt"), "/kit"),
                    ("--ro-bind", work / (name + "-public-kit.txt"), "/public-kit"),
                    ("--ro-bind", base / "requests" / name, "/request"),
                    ("--bind", output, "/out"),
                ],
                swap=True,
            )
            require(
                refused.returncode != 0
                and "wrong holder kit" in refused.stderr
                and not list(output.iterdir()),
                f"{name} signed with {other}'s kit",
            )
            print(
                f"PASS {name} refused {other}'s kit before signing", flush=True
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
            if name == "fund-blind":
                fund_blind()
            elif name == "discover":
                discover()
            elif name == "fund":
                fund()
            elif name in ("gui-Brian", "gui-Liz", "gui-mature-Brian", "gui-mature-Liz"):
                mature = name.startswith("gui-mature-")
                holder = name.removeprefix("gui-mature-" if mature else "gui-")
                packet = Path("/request").read_text()
                # The unsigned transaction comes unchanged from the GUI. The only
                # signing input mounted here is one personal kit.
                decoded = rpc("decodepsbt", packet)
                require(
                    all(
                        not set(i).intersection(
                            {
                                "partial_signatures",
                                "final_scriptwitness",
                                "final_scriptsig",
                            }
                        )
                        for i in decoded["inputs"]
                    ),
                    "GUI payment was already signed",
                )
                result = rpc(
                    "descriptorprocesspsbt",
                    packet,
                    descriptors(holder, gui=mature),
                    "DEFAULT",
                    True,
                    False,
                )
                final = rpc("finalizepsbt", result["psbt"])
                require(final["complete"], "kit cannot finalize the GUI payment")
                Path("/out", holder).write_text(final["hex"])
            elif name == "settle":
                settle()
            else:
                sign(name)
    else:
        orchestrate(Path(sys.argv[1]))
