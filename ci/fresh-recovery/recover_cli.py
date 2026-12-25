#!/usr/bin/env python3
"""Blind regtest quorum recovery. All private card and key inputs flow through stdin."""

import argparse
import hashlib
import json
import os
import re
import subprocess
from decimal import Decimal
from pathlib import Path
from uuid import uuid4


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


class ToolError(RuntimeError):
    def __init__(self, program, code, detail):
        super().__init__(f"{program} exited {code}: {detail}")
        self.code = code
        self.detail = detail


def command(args, stdin="", public_error=False, env=None):
    result = subprocess.run(args, input=stdin, text=True, capture_output=True, env=env)
    if result.returncode:
        message = (
            result.stderr.strip() if public_error else "details withheld from logs"
        )
        raise ToolError(Path(args[0]).name, result.returncode, message)
    return result.stdout.strip()


def rpc(method, *args, wallet=None):
    cli = [
        os.environ["BITCOIN_CLI"],
        "-regtest",
        "-datadir=" + os.environ["RECOVERY_DATADIR"],
    ]
    if port := os.environ.get("RECOVERY_RPC_PORT"):
        cli.append("-rpcport=" + port)
    if wallet:
        cli.append("-rpcwallet=" + wallet)
    params = [
        a if isinstance(a, str) else json.dumps(a, separators=(",", ":")) for a in args
    ]
    require(all("\n" not in p for p in params), "RPC argument contains a newline")
    value = command(
        cli + ["-stdin", method],
        "".join(p + "\n" for p in params),
        public_error=method != "signrawtransactionwithkey",
    )
    try:
        return json.loads(value)
    except json.JSONDecodeError:
        return value


def archive_round_trip(broadcast_hex, mt="/tools/mt"):
    # The offline archive is a bearer artifact. Keep every stage on stdin.
    # mt reads only this regtest transaction, never a key, so its refusal may be logged.
    plates = command(
        [mt, "encode", "--offline", "--quiet"], broadcast_hex + "\n", public_error=True
    )
    records = plates.splitlines()
    require(
        len(records) > 1
        and all(
            re.fullmatch(r"mt1[qpzry9x8gf2tvdw0s3jn54khce6mua7l]+", r) for r in records
        ),
        "mt did not produce the expected multi-plate transaction archive",
    )
    incomplete = subprocess.run(
        [mt, "decode", "--offline", "--quiet"],
        input="\n".join(records[1:]) + "\n",
        text=True,
        capture_output=True,
    )
    require(
        incomplete.returncode != 0 and not incomplete.stdout.strip(),
        "mt emitted a transaction from an incomplete archive",
    )
    restored = command(
        [mt, "decode", "--offline", "--quiet"], plates + "\n", public_error=True
    )
    require(
        bytes.fromhex(restored) == bytes.fromhex(broadcast_hex),
        "mt archive changed transaction bytes",
    )
    return restored


def wallet_spend(descs, holders, output, flow):
    require(rpc("getblockchaininfo")["chain"] == "regtest", "Only regtest is supported")
    single_only = os.environ.get("SINGLE_HOLDER") == "1"
    require(
        len(holders) == (1 if single_only else 2),
        "Unexpected number of restored signers",
    )
    require(len(descs) == 2, "Need receive and change descriptors")
    for desc in descs:
        require(
            re.match(r"^wsh\((?:sorted)?multi\(2,", desc), "Unexpected spend policy"
        )
        require(
            desc.count("tpub") == 3 and desc.count("/*") == 3,
            "Expected three ranged test keys",
        )

    # The scan starts from the restored public policy and no known addresses.
    scans, coins = [], []
    for desc in descs:
        start = 0
        while True:
            item = {"desc": desc, "range": [start, start + 19]}
            scan = rpc("scantxoutset", "start", [item])
            require(scan["success"], "Descriptor scan did not complete")
            scans.append(item)
            if not scan["unspents"]:
                break
            coins.extend(scan["unspents"])
            start += 20
    require(len(coins) == 2, f"Found {len(coins)} funded outputs, expected two")
    inputs = [{k: coin[k] for k in ("txid", "vout")} for coin in coins]
    destination_wallet = "recovered-" + uuid4().hex
    rpc("createwallet", destination_wallet)
    destination = rpc("getnewaddress", wallet=destination_wallet)
    require(
        destination.startswith("bcrt1"), "Expected fresh native regtest destination"
    )
    total = sum(Decimal(str(coin["amount"])) for coin in coins)
    amount = total - Decimal("0.00002000")
    require(amount > 0, "Funding too small to deduct the 2000 sat fee")
    outputs = [{destination: format(amount, ".8f")}]
    unsigned = rpc("createrawtransaction", inputs, outputs)
    psbt = rpc("utxoupdatepsbt", rpc("converttopsbt", unsigned), scans)
    details = rpc("decodepsbt", psbt)["inputs"]

    previous = []
    paths = {fingerprint: [] for fingerprint in holders}
    found = []
    for coin, detail in zip(coins, details, strict=True):
        previous.append(
            {
                "txid": coin["txid"],
                "vout": coin["vout"],
                "amount": coin["amount"],
                "scriptPubKey": coin["scriptPubKey"],
                "witnessScript": detail["witness_script"]["hex"],
            }
        )
        derivations = detail["bip32_derivs"]
        for fp in holders:
            matching = [d["path"] for d in derivations if d["master_fingerprint"] == fp]
            require(
                len(matching) == 1,
                "Signer origin missing or ambiguous in restored policy",
            )
            paths[fp].append(matching[0])
        funded_address = detail["witness_utxo"]["scriptPubKey"]["address"]
        branch, index = (int(v) for v in paths[next(iter(holders))][-1].split("/")[-2:])
        found.append(
            {
                "txid": coin["txid"],
                "vout": coin["vout"],
                "address": funded_address,
                "branch": branch,
                "index": index,
                "amount_sat": int(Decimal(str(coin["amount"])) * 100_000_000),
            }
        )

    def sign(hex_tx, fingerprint):
        keys = [
            holders[fingerprint](path) for path in dict.fromkeys(paths[fingerprint])
        ]
        return rpc("signrawtransactionwithkey", hex_tx, keys, previous)

    def signatures(tx, expected_count):
        decoded = rpc("decoderawtransaction", tx)
        require(len(decoded["vin"]) == len(previous), "Unexpected input count")
        rows = []
        for vin, prev in zip(decoded["vin"], previous, strict=True):
            require(
                (vin["txid"], vin["vout"]) == (prev["txid"], prev["vout"]),
                "Input changed",
            )
            stack = vin["txinwitness"]
            require(
                stack[0] == "" and stack[-1] == prev["witnessScript"],
                "Unexpected P2WSH witness",
            )
            sigs = [bytes.fromhex(item) for item in stack[1:-1] if item]
            require(len(sigs) == expected_count, "Unexpected witness signature count")
            for sig in sigs:
                # Strict DER SEQUENCE containing two positive integers, followed by SIGHASH_ALL.
                require(
                    9 <= len(sig) <= 73
                    and sig[0] == 0x30
                    and sig[1] == len(sig) - 3
                    and sig[-1] == 1
                    and sig[2] == 2,
                    "Unexpected signature encoding",
                )
                rlen = sig[3]
                require(
                    0 < rlen < len(sig) - 6
                    and sig[4 + rlen] == 2
                    and sig[5 + rlen] == len(sig) - 7 - rlen,
                    "Malformed ECDSA integers",
                )
            rows.append(sigs)
        return rows

    negatives = []
    partial_signatures = []
    partials = [sign(unsigned, fp) for fp in holders]
    for fp, result in zip(holders, partials, strict=True):
        require(
            result["complete"] is False,
            "A single signer unexpectedly completed the spend",
        )
        sigs = signatures(result["hex"], 1)
        partial_signatures.append([row[0] for row in sigs])
        check = rpc("testmempoolaccept", [result["hex"]])[0]
        require(check["allowed"] is False, "Node accepted a single-holder spend")
        negatives.append(
            {
                "fingerprint": fp,
                "complete": result["complete"],
                "allowed": check["allowed"],
                "reject_reason": check.get("reject-reason"),
                "signature_count_per_input": [len(row) for row in sigs],
            }
        )
    if single_only:
        (output / "single.json").write_text(json.dumps(negatives[0]))
        return None
    signed = sign(partials[0]["hex"], list(holders)[1])
    require(signed["complete"], "Quorum did not complete the spend")
    complete_sigs = signatures(signed["hex"], 2)
    for row, sig0, sig1 in zip(complete_sigs, *partial_signatures, strict=True):
        require(
            sig0 != sig1 and set(row) == {sig0, sig1},
            "Final input must carry the two distinct individual holder signatures",
        )
    check = rpc("testmempoolaccept", [signed["hex"]])[0]
    require(check["allowed"], f"Signed spend rejected: {check.get('reject-reason')}")
    broadcast_hex = signed["hex"]
    if Path("/tools/mt").is_file():
        broadcast_hex = archive_round_trip(broadcast_hex)
    txid = rpc("sendrawtransaction", broadcast_hex)
    require(txid == check["txid"], "Broadcast txid changed")
    require(txid in rpc("getrawmempool"), "Broadcast absent from regtest mempool")
    result = {
        "txid": txid,
        "inputs": inputs,
        "destination": destination,
        "flow": flow,
        "funded": found,
        "fee_sat": 2000,
        "single_holder_tests": negatives,
        "single_holder_complete": [test["complete"] for test in negatives],
        "single_holder_mempool_allowed": [test["allowed"] for test in negatives],
        "quorum_complete": signed["complete"],
        "quorum_mempool_allowed": check["allowed"],
        "quorum_signature_count_per_input": [len(row) for row in complete_sigs],
        "matched_partial_signatures_per_input": [
            len(set(row) & {a, b})
            for row, a, b in zip(complete_sigs, *partial_signatures, strict=True)
        ],
    }
    (output / "spend.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def card_lines(path, prefix):
    lines = [
        "".join(line.split())
        for line in path.read_text().splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]
    require(
        lines and all(line.startswith(prefix) for line in lines),
        f"Bad card rows in {path.name}",
    )
    return lines


def key_material(xpub):
    """Return the complete BIP32 chain code and compressed curve point."""
    alphabet = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    value = 0
    for char in xpub:
        value = value * 58 + alphabet.index(char)
    data = value.to_bytes((value.bit_length() + 7) // 8, "big")
    require(len(data) == 82, "Unexpected extended key size")
    require(
        hashlib.sha256(hashlib.sha256(data[:-4]).digest()).digest()[:4] == data[-4:],
        "Extended key checksum mismatch",
    )
    return data[13:78]


def read_public_cards(kit):
    cards = {}
    for slot in range(3):
        chunks = card_lines(kit / f"slot-{slot}.mk1", "mk1")
        card = json.loads(
            command([os.environ["MK"], "decode", "--json", *chunks], public_error=True)
        )
        require(
            card["origin_path"].replace("h", "'") == "48'/1'/0'/2'",
            "Unexpected MK1 origin",
        )
        cards[slot] = card
    return cards


def convert_phrase(phrase, target, path):
    args = [
        os.environ["MNEMONIC"],
        "convert",
        "--from",
        "phrase=-",
        "--network",
        "regtest",
        "--to",
        target,
        "--path",
        path,
        "--json",
    ]
    response = json.loads(command(args, phrase + "\n"))
    (result,) = response["to"]
    require(result["node"] == target, "Unexpected conversion output")
    return result["value"]


def restore_holders(kit, cards):
    holders = {}
    for path in sorted(kit.glob("holder-*.ms1")):
        (plate,) = card_lines(path, "ms1")
        identity = json.loads(
            command([os.environ["MS"], "derive", "--json", "-"], plate + "\n")
        )
        fp = identity["master_fingerprint"]
        require(fp not in holders, "Duplicate holder fingerprint")

        matches = [c for c in cards.values() if c["origin_fingerprint"].lower() == fp]
        require(len(matches) == 1, "Missing or ambiguous public key card for signer")
        (match,) = matches
        decoded = json.loads(
            command(
                [os.environ["MS"], "decode", "--language", "english", "--json", "-"],
                plate + "\n",
            )
        )
        phrase = decoded["phrase"]
        require(
            len(phrase.split()) in (12, 15, 18, 21, 24),
            "Invalid recovered phrase length",
        )
        xpub = convert_phrase(phrase, "xpub", "m/" + match["origin_path"])
        require(
            key_material(xpub) == key_material(match["xpub"]),
            "Restored account key disagrees with MK1",
        )

        def key_for_path(key_path, words=phrase):
            return convert_phrase(words, "wif", key_path)

        holders[fp] = key_for_path
    return holders


def seat_cards(kit):
    policy = card_lines(kit / "policy.md1", "md1")
    public = [
        chunk
        for path in sorted(kit.glob("slot-*.mk1"))
        for chunk in card_lines(path, "mk1")
    ]
    return [
        command(
            [
                os.environ["MD"],
                "descriptor",
                "--network",
                "regtest",
                "--chain",
                str(branch),
                *policy,
                "--from-mk1",
                *public,
            ],
            public_error=True,
        )
        for branch in (0, 1)
    ]


def assemble_labeled_cards(kit, cards):
    # md descriptor --help documents the template mode and origin-notated --key entries.
    template = command(
        [os.environ["MD"], "decode", "--in", str(kit / "policy.md1")], public_error=True
    )
    args = [
        os.environ["MD"],
        "descriptor",
        "--template",
        template,
        "--network",
        "regtest",
    ]
    for slot, card in cards.items():
        origin = card["origin_fingerprint"] + "/" + card["origin_path"]
        args += ["--key", f"@{slot}=[{origin}]{card['xpub']}"]
    return [
        command([*args, "--chain", str(branch)], public_error=True) for branch in (0, 1)
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    os.umask(0o077)
    kit = Path(os.environ["KIT_DIR"])
    output = Path(os.environ["RECOVERY_OUT"])
    require(not (output / "spend.json").exists(), "A spend receipt already exists")
    try:
        descriptors = seat_cards(kit)
        flow = "md-descriptor-card-seating"
        default = {"command": "md descriptor --from-mk1", "exit_code": 0}
    except ToolError as error:
        default = {
            "command": "md descriptor --from-mk1",
            "exit_code": error.code,
            "diagnostic_class": "card-seating refusal",
        }
        (output / "default-result.json").write_text(
            json.dumps(default, indent=2) + "\n"
        )
        descriptors = None

    cards = read_public_cards(kit)
    if descriptors is None:
        descriptors = assemble_labeled_cards(kit, cards)
        flow = "md-decode-mk-decode-explicit-slot-template"
    holders = restore_holders(kit, cards)
    result = wallet_spend(descriptors, holders, output, flow)
    if result is None:
        return
    result["default"] = default
    result["holder_account_key_matches"] = sorted(holders)
    (output / "spend.json").write_text(json.dumps(result, indent=2) + "\n")
    print("Broadcast", result["txid"])


if __name__ == "__main__":
    main()
