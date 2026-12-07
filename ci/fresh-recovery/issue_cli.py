#!/usr/bin/env python3
"""Issue paper cards and fund a disposable native SegWit multisig wallet on regtest.

Supply MD, MK, MS, MNEMONIC, BITCOIN_CLI, CREATOR_DATADIR (with loaded wallet
"miner"), KIT_DIR (empty), and ORACLE_DIR (private and outside the kit).
A new run creates fresh keys. Use fresh output directories for each run.
"""

import json
import os
from pathlib import Path
import secrets
import subprocess
import sys

PATH = "m/48'/1'/0'/2'"
TEMPLATE = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))"


def run(args, *, stdin=None, operation):
    result = subprocess.run(args, input=stdin or "", capture_output=True, text=True)
    if result.returncode:
        # Child output can contain seed material, including on error.
        raise RuntimeError(f"{operation} exited {result.returncode}")
    return result.stdout.strip()


def write_new(path, text):
    with path.open("x", encoding="utf-8") as f:
        f.write(text.rstrip() + "\n")


def issue():
    os.umask(0o077)
    md, mk, ms, mnemonic, cli = (
        os.environ[name] for name in ("MD", "MK", "MS", "MNEMONIC", "BITCOIN_CLI")
    )
    kit, oracle, datadir = (
        Path(os.environ[name]).resolve(strict=True)
        for name in ("KIT_DIR", "ORACLE_DIR", "CREATOR_DATADIR")
    )
    if any(kit.is_relative_to(p) or p.is_relative_to(kit) for p in (oracle, datadir)):
        raise ValueError("The kit, creator datadir and oracle need separate locations")
    if any(kit.iterdir()) or any(
        (oracle / n).exists()
        for n in ("funding.json", "funding-scripts.json", "explicit.md1")
    ):
        raise ValueError("Use an empty kit and unused oracle output names")
    if oracle.stat().st_mode & 0o077:
        raise ValueError("ORACLE_DIR must be owner-only")

    def rpc(method, *params, wallet=False, named=False):
        args = [cli, "-regtest", f"-datadir={datadir}"]
        if wallet:
            args.append("-rpcwallet=miner")
        if named:
            args.append("-named")
        return run([*args, method, *map(str, params)], operation=f"Core {method}")

    if json.loads(rpc("getblockchaininfo"))["chain"] != "regtest":
        raise ValueError("The issuer requires a regtest node")
    if json.loads(rpc("getwalletinfo", wallet=True))["walletname"] != "miner":
        raise ValueError("Load the disposable miner wallet before issuance")
    birthday = int(rpc("getblockcount"))
    scenario = json.loads(os.environ.get("ISSUE_SCENARIO", "{}"))
    size = scenario.get("entropy_bytes", 16)
    kind = scenario.get("policy", "sortedmulti")
    template = TEMPLATE.replace("sortedmulti", kind)
    keys = []
    canaries = []
    for slot in range(3):
        entropy = secrets.token_hex(size)
        common = [
            mnemonic,
            "convert",
            "--from",
            "entropy=-",
            "--network",
            "regtest",
            "--language",
            "english",
            "--json",
        ]
        phrase = json.loads(
            run(
                [*common, "--to", "phrase"],
                stdin=entropy,
                operation="toolkit BIP39 encoding",
            )
        )["to"][0]["value"]
        card = run(
            [
                ms,
                "encode",
                "--phrase",
                "-",
                "--language",
                "english",
                "--no-engraving-card",
            ],
            stdin=phrase,
            operation="ms encode",
        )
        # Independently derive funding keys directly from the initial entropy.
        derived = json.loads(
            run(
                [*common, "--to", "xpub,fingerprint", "--path", PATH],
                stdin=entropy,
                operation="toolkit account derivation",
            )
        )
        public = {item["node"]: item["value"] for item in derived["to"]}
        if scenario:
            canaries.extend([entropy, phrase, "".join(card.split())])
            from oracle_lib import account

            expected = account(bytes.fromhex(entropy))
            if (phrase, public["fingerprint"], public["xpub"]) != expected:
                raise ValueError(
                    "operator entropy disagrees with independent account oracle"
                )
        check = json.loads(
            run(
                [
                    ms,
                    "derive",
                    "-",
                    "--language",
                    "english",
                    "--network",
                    "testnet",
                    "--origin-path",
                    "bip48-p2wsh",
                    "--json",
                ],
                stdin=card,
                operation="ms card account derivation",
            )
        )
        if (
            check["account_path"],
            check["master_fingerprint"],
            check["account_xpub"],
        ) != (PATH, public["fingerprint"], public["xpub"]):
            raise ValueError(
                "Seed card and original entropy yielded different accounts"
            )
        if any(public["fingerprint"] == k["fingerprint"] for k in keys):
            raise ValueError("Cosigner fingerprints collide in this run")
        keys.append(public)
        if slot < 2:
            write_new(kit / f"holder-{slot}.ms1", card)
        del entropy, phrase, card

    if scenario:
        keys = [keys[index] for index in scenario["seat_order"]]
    encode = [md, "encode", template, "--network", "regtest"]
    for slot, key in enumerate(keys):
        encode += ["--fingerprint", f"@{slot}={key['fingerprint']}"]
    policy = kit / "policy.md1"
    run([*encode, "--out", policy], operation="md default policy")
    run(
        [*encode, "--path", PATH, "--out", oracle / "explicit.md1"],
        operation="md explicit-origin control",
    )
    for slot, key in enumerate(keys):
        run(
            [
                mk,
                "encode",
                "--from-md1-set",
                policy,
                "--origin-path",
                PATH,
                "--origin-fingerprint",
                key["fingerprint"],
                "--xpub",
                key["xpub"],
                "--out",
                kit / f"slot-{slot}.mk1",
            ],
            operation=f"mk slot {slot}",
        )

    slots = "\n".join(
        f"  @{i}  {k['fingerprint']}  slot-{i}.mk1" for i, k in enumerate(keys)
    )
    write_new(
        kit / "README.txt",
        f"""REGTEST WALLET RECOVERY

This wallet uses two of three cosigners with native SegWit P2WSH {kind}.
Use policy.md1 and all three public MK1 cards to restore the watch-only wallet.
The slot numbers and master fingerprints from the issuance record are

{slots}

Each signer uses the BIP48 account {PATH} on regtest (test-network xpub
serialization). Branch 0 receives payments and branch 1 receives change.
Both use sequential unhardened address indices starting at 0. The wallet
birthday is block height {birthday}. Scan both branches with a gap limit of 20.

The two authorized holders supplied holder-0.ms1 and holder-1.ms1. Each
backs up its own {size * 3 // 4}-word English BIP39 seed with an empty BIP39 passphrase.
Use the slot fingerprints to check the holders' accounts before signing.
Keep these holder cards private during and after recovery.
""",
    )

    miner_address = rpc("getnewaddress", wallet=True)
    if float(rpc("getbalance", wallet=True)) < 0.03:
        rpc("generatetoaddress", 101, miner_address)
    addresses = []
    for branch, index in enumerate(scenario.get("indices", [2, 3])):
        children = ",".join(
            f"[{key['fingerprint']}/{PATH[2:]}]{key['xpub']}/{branch}/*" for key in keys
        )
        info = json.loads(rpc("getdescriptorinfo", f"wsh({kind}(2,{children}))"))
        (address,) = json.loads(
            rpc("deriveaddresses", info["descriptor"], f"[{index},{index}]")
        )
        addresses.append(address)
    if len(set(addresses)) != 2:
        raise ValueError("Core derived identical receive and change addresses")
    amounts = json.dumps(dict.fromkeys(addresses, 0.01))
    txid = rpc(
        "sendmany",
        "dummy=",
        f"amounts={amounts}",
        "fee_rate=2",
        wallet=True,
        named=True,
    )
    rpc("generatetoaddress", 1, miner_address)
    funded, scripts = [], []
    tx = json.loads(rpc("gettransaction", txid, wallet=True))
    if tx["confirmations"] < 1:
        raise ValueError("The funding transaction did not confirm")
    outputs = json.loads(rpc("decoderawtransaction", tx["hex"]))["vout"]
    for address in addresses:
        (output,) = [o for o in outputs if o["scriptPubKey"].get("address") == address]
        vout = output["n"]
        unspent = json.loads(rpc("gettxout", txid, vout))
        script = output["scriptPubKey"]["hex"]
        if (
            unspent["value"] != 0.01
            or unspent["confirmations"] < 1
            or unspent["scriptPubKey"]["hex"] != script
        ):
            raise ValueError("Confirmed funding output differs from the issued payment")
        funded.append({"txid": txid, "vout": vout, "address": address})
        scripts.append({"txid": txid, "vout": vout, "scriptPubKey": script})
    write_new(oracle / "funding-scripts.json", json.dumps(scripts, indent=2))
    write_new(oracle / "funding.json", json.dumps(funded, indent=2))
    if scenario:
        needles = ["".join(secret.lower().split()) for secret in canaries]
        for artifact in [
            *kit.glob("*.mk1"),
            policy,
            kit / "README.txt",
            *oracle.iterdir(),
        ]:
            compact = "".join(artifact.read_text().lower().split())
            if any(secret in compact for secret in needles):
                raise RuntimeError("private input appeared in a public issuer artifact")


if __name__ == "__main__":
    try:
        issue()
    except (OSError, KeyError, ValueError, RuntimeError) as e:
        sys.exit(str(e))
    print(
        "Issued two holder cards, three key cards and one policy. Both payments confirmed."
    )
