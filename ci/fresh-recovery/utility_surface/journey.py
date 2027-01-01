"""Exercise real GUI controls with only the declared kit available to each recovery process."""

import hashlib
import hmac
import json
import os
from pathlib import Path
import re
import secrets
import subprocess
import sys


def check(ok, step):
    if not ok:
        raise RuntimeError(step)


def child(argv, data="", label="child", *, isolate=False, gui_request=None):
    if isolate:
        # In particular, the issuer's Core wallet, oracle and other kit are
        # inaccessible to this process. Its only private input arrives on stdin.
        argv = [
            "bwrap",
            "--unshare-all",
            "--die-with-parent",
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
            "--ro-bind",
            "/tools",
            "/tools",
            "--tmpfs",
            "/tmp",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--setenv",
            "HOME",
            "/tmp",
            "--setenv",
            "PATH",
            "/tools:/usr/bin",
            "--setenv",
            "LANG",
            "C.UTF-8",
            *argv,
        ]
    result = subprocess.run(
        argv, input=data, text=True, capture_output=True, timeout=120
    )
    if result.returncode:
        # kittest diagnostics can include a complete accessibility tree. Never
        # echo this output on CI; report only an allowlisted source line.
        frame = re.search(r"at tests/all/fresh_operator.rs:(\d+)", result.stderr)
        where = f" at test line {frame[1]}" if frame else ""
        raise RuntimeError(f"{label} failed with status {result.returncode}{where}")
    if gui_request is not None:
        return operator_reply(result.stdout, result.stderr, gui_request)
    return result.stdout


def operator_reply(stdout, stderr, request):
    public = []
    replies = []
    for line in stdout.splitlines():
        if line.startswith("DRILL_REPLY "):
            replies.append(line.removeprefix("DRILL_REPLY "))
        else:
            public.append(line)
    check(
        len(replies) == 1 and any("1 passed" in line for line in public),
        "GUI driver did not return exactly one result",
    )
    reply = json.loads(replies[0])
    if request["phase"] == "issue":
        check(
            isinstance(reply, list) and len(reply) == len(request["entropies"]),
            "GUI issuer returned the wrong number of kits",
        )
        check(
            all(
                isinstance(kit, dict)
                and isinstance(kit.get("ms1"), list)
                and len(kit["ms1"]) == 1
                and isinstance(kit["ms1"][0], str)
                and kit["ms1"][0].startswith("ms1")
                for kit in reply
            ),
            "GUI issuer returned an invalid private card",
        )
        canaries = [*request["entropies"], *(kit["ms1"][0] for kit in reply)]
    else:
        canaries = request["kit"]["ms1"]
    # The toolkit supports grouped plate text. Normalise whitespace and case before matching.
    public_text = "".join(("\n".join(public) + "\n" + stderr).lower().split())
    check(
        all("".join(value.lower().split()) not in public_text for value in canaries),
        "operator emitted a secret canary outside its private result",
    )
    return reply


def gui(request):
    return child(
        ["/tools/gui", "--exact", "journey::fresh_operator::operate_gui", "--nocapture"],
        json.dumps(request),
        f"GUI {request['phase']}",
        isolate=True,
        gui_request=request,
    )


def toolkit(args, private_input):
    return json.loads(
        child(
            ["/tools/mnemonic", *args, "--json"], private_input, "toolkit", isolate=True
        )
    )


def kit_from_cli(entropy):
    result = toolkit(
        [
            "bundle",
            "--network",
            "regtest",
            "--scheme",
            "bip84",
            "--slot",
            "@0.entropy=-",
        ],
        entropy,
    )
    return {field: result[field] for field in ("md1", "ms1")}


def restore_cli(kit):
    md1 = [arg for chunk in kit["md1"] for arg in ("--md1", chunk)]
    return toolkit(
        ["restore", "--network", "regtest", "--from", "ms1=-", *md1], kit["ms1"][0]
    )


def words():
    entries = re.findall(r'"([a-z]+)"', Path("/work/words").read_text())
    canonical = ("\n".join(entries) + "\n").encode()
    check(
        hashlib.sha256(canonical).hexdigest()
        == "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda",
        "BIP39 wordlist",
    )
    return entries


def master_from_entropy(entropy, wordlist):
    # BIP39 English, empty passphrase; BIP32 serialization on the test network.
    n = len(entropy) * 8
    checksum_bits = n // 32
    value = (int.from_bytes(entropy, "big") << checksum_bits) | (
        hashlib.sha256(entropy).digest()[0] >> (8 - checksum_bits)
    )
    indices = [(value >> i) & 2047 for i in range(n + checksum_bits - 11, -1, -11)]
    phrase = " ".join(wordlist[i] for i in indices)
    seed = hashlib.pbkdf2_hmac("sha512", phrase.encode(), b"mnemonic", 2048)
    derived = hmac.digest(b"Bitcoin seed", seed, "sha512")
    body = bytes.fromhex("04358394") + bytes(9) + derived[32:] + b"\0" + derived[:32]
    number = int.from_bytes(
        body + hashlib.sha256(hashlib.sha256(body).digest()).digest()[:4], "big"
    )
    alphabet = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    encoded = ""
    while number:
        number, digit = divmod(number, 58)
        encoded = alphabet[digit] + encoded
    return encoded


def rpc(method, *args, wallet=None):
    cmd = [
        "/tools/bitcoin-cli",
        "-regtest",
        "-datadir=/tmp/node",
        "-rpcwait",
        "-rpcwaittimeout=30",
    ]
    if wallet:
        cmd.append("-rpcwallet=" + wallet)
    fields = [
        v if isinstance(v, str) else json.dumps(v, separators=(",", ":")) for v in args
    ]
    raw = child(
        [*cmd, "-stdin", method],
        "\n".join(fields) + ("\n" if fields else ""),
        "Core " + method,
    ).strip()
    if raw.startswith(("{", "[")):
        return json.loads(raw)
    return raw


def raw_descriptor(key, branch):
    return f"wpkh({key}/84h/1h/0h/{branch}/*)"


def with_checksum(desc):
    return desc + "#" + rpc("getdescriptorinfo", desc)["checksum"]


def addresses(descs):
    # Nonzero receive and change, intentionally at different indices.
    return [
        rpc("deriveaddresses", with_checksum(d), [i, i])[0]
        for d, i in zip(descs, (2, 3), strict=True)
    ]


def restored_addresses(result):
    check(
        result["network"] == "regtest" and len(result["wallets"]) == 1,
        "restored wallet type",
    )
    desc = result["wallets"][0]["descriptor"].split("#")[0]
    check(
        desc.count("<0;1>") == 1,
        "restored descriptor lacks distinct receive and change branches",
    )
    return addresses([desc.replace("<0;1>", str(branch)) for branch in (0, 1)])


def signer_from_kit(name, kit, wordlist):
    recovered = json.loads(
        child(
            ["/tools/ms", "decode", "-", "--json"],
            kit["ms1"][0],
            "backup decode",
            isolate=True,
        )
    )
    key = master_from_entropy(bytes.fromhex(recovered["entropy_hex"]), wordlist)
    rpc("createwallet", name, False, True)
    imports = [
        {"desc": with_checksum(raw_descriptor(key, i)), "timestamp": 0, "range": [0, 5]}
        for i in (0, 1)
    ]
    results = rpc("importdescriptors", imports, wallet=name)
    check(len(results) == 2 and all(r["success"] for r in results), "signer import")


def spend(authorized, wrong, inputs, destination):
    raw = rpc("createrawtransaction", inputs, [{destination: 0.01998}])
    incomplete = rpc("signrawtransactionwithwallet", raw, wallet=wrong)
    check(
        not incomplete["complete"] and len(incomplete.get("errors", [])) == 2,
        "wrong signer covered an input",
    )
    check(
        not rpc("testmempoolaccept", [incomplete["hex"]])[0]["allowed"],
        "wrong signer admitted",
    )
    signed = rpc("signrawtransactionwithwallet", raw, wallet=authorized)
    check(signed["complete"], "recovered signer could not sign both inputs")
    txid = rpc("sendrawtransaction", signed["hex"])
    block = rpc("generatetoaddress", 1, destination)[0]
    check(txid in rpc("getblock", block)["tx"], "recovered spend was not mined")


def journey(size):
    check(
        size in (16, 20, 24, 28, 32),
        "entropy length must be a supported BIP39 byte length",
    )
    wordlist = words()
    known, a, b = bytes(16), secrets.token_bytes(size), secrets.token_bytes(size)
    check(len({known, a, b}) == 3, "entropy fixture collision")
    # Issue A and B in the same real GUI, then close the issuer. The public
    # vector enters the same input field and follows the same confirmation path.
    zero, kit_a, gui_b = gui(
        {"phase": "issue", "entropies": [v.hex() for v in (known, a, b)]}
    )
    check(
        zero["ms1"] == ["ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f"],
        "known-answer GUI issue",
    )
    cli_b = kit_from_cli(b.hex())
    check(
        cli_b == gui_b and kit_a != gui_b,
        "independently issued kit or replacement disagrees",
    )
    result_a = restore_cli(kit_a)
    result_b = gui({"phase": "restore", "kit": cli_b})
    # A fresh GUI receives the earlier GUI kit after B has been issued.
    result_a_again = gui({"phase": "restore", "kit": kit_a})
    actual = [restored_addresses(r) for r in (result_a, result_b)]
    check(
        restored_addresses(result_a_again) == actual[0], "clean GUI did not restore A"
    )
    expected = [
        addresses(
            [raw_descriptor(master_from_entropy(entropy, wordlist), i) for i in (0, 1)]
        )
        for entropy in (a, b)
    ]
    check(
        actual == expected and len(set(actual[0] + actual[1])) == 4,
        "BIP84 oracle mismatch",
    )
    rpc("createwallet", "miner")
    destination = rpc("getnewaddress", wallet="miner")
    rpc("generatetoaddress", 101, destination)
    outputs = {addr: 0.01 for branches in expected for addr in branches}
    funding = rpc("sendmany", "", outputs, wallet="miner")
    rpc("generatetoaddress", 1, destination)
    tx = rpc("getrawtransaction", funding, True)
    observed = {
        o["scriptPubKey"]["address"]: o["n"] for o in tx["vout"] if o["value"] == 0.01
    }
    check(
        set(observed) == set(outputs),
        "funding did not create the four expected outputs",
    )
    signer_from_kit("a", kit_a, wordlist)
    signer_from_kit("b", cli_b, wordlist)
    for label, other, pair in [("a", "b", actual[0]), ("b", "a", actual[1])]:
        spend(
            label,
            other,
            [{"txid": funding, "vout": observed[addr]} for addr in pair],
            destination,
        )
    print(
        f"PASS mnemonic-gui known vector and fresh {size * 8}-bit A/B/A, GUI ↔ CLI, four funded outputs, two mined spends, two wrong-signer refusals, private-surface checks"
    )


def main():
    os.umask(0o077)
    Path("/tmp/node").mkdir()
    with subprocess.Popen(
        [
            "/tools/bitcoind",
            "-regtest",
            "-datadir=/tmp/node",
            "-txindex=1",
            "-fallbackfee=0.0001",
            "-networkactive=0",
            "-listen=0",
            "-discover=0",
            "-dnsseed=0",
            "-connect=0",
            "-printtoconsole=0",
        ],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    ) as node:
        try:
            check(rpc("getblockchaininfo")["chain"] == "regtest", "Core network")
            journey(int(sys.argv[1]))
        finally:
            if node.poll() is None:
                node.terminate()
                node.wait(timeout=30)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, IndexError, TypeError):
        sys.exit("FAIL utility wallet response shape")
    except RuntimeError as exc:
        sys.exit(f"FAIL {exc}")
    except subprocess.TimeoutExpired:
        sys.exit("FAIL utility wallet timeout")
