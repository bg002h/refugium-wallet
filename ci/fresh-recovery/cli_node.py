#!/usr/bin/env python3
"""Private regtest phase driver. The holder sees no issuer expectations or oracle."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys

TOOLS = {
    "MD": "md",
    "MK": "mk",
    "MS": "ms",
    "MNEMONIC": "mnemonic",
    "BITCOIN_CLI": "bitcoin-cli",
    "BITCOIND": "bitcoind",
}


def require(ok, msg):
    if not ok:
        raise RuntimeError(msg)


def cli(*args):
    return subprocess.check_output(
        ["/tools/bitcoin-cli", "-datadir=/node", "-regtest", *map(str, args)],
        text=True,
        stderr=subprocess.DEVNULL,
    ).strip()


def tool_failure(stderr):
    """Program, exit code and text of the tool error that ended the recovery program, or None.

    recover_cli.command() has already withheld the text of every call that carries a secret."""
    last = stderr.rpartition("Traceback (most recent call last):\n")[2]
    found = re.search(r"^(?:\w+\.)?ToolError: (.*)", last, re.DOTALL | re.MULTILINE)
    return found[1].strip() if found else None


def inner(phase):
    os.umask(0o077)
    node = subprocess.Popen(
        [
            "/tools/bitcoind",
            "-regtest",
            "-datadir=/node",
            "-networkactive=0",
            "-listen=0",
            "-discover=0",
            "-dnsseed=0",
            "-connect=0",
            "-txindex=1",
            "-logips=0",
            "-printtoconsole=0",
        ],
        stdout=subprocess.DEVNULL,
    )
    try:
        cli("-rpcwait", "-rpcwaittimeout=45", "getblockchaininfo")
        if phase == "issue":
            cli("createwallet", "miner")
        else:
            require(
                json.loads(cli("listwalletdir")) == {"wallets": []},
                "Recovery datadir contains wallets",
            )
            require(
                not Path("/oracle").exists() and not Path("/scratch").exists(),
                "Creator files visible to holder",
            )
        env = {
            **os.environ,
            **{k: "/tools/" + v for k, v in TOOLS.items()},
            "KIT_DIR": "/kit",
            "RECOVERY_OUT": "/out",
            "RECOVERY_DATADIR": "/node",
            "CREATOR_DATADIR": "/node",
            "ORACLE_DIR": "/oracle",
            "SINGLE_HOLDER": "1" if phase == "single" else "0",
        }
        child = subprocess.run(
            [os.environ["DRILL_PYTHON"], "/work.py"],
            env=env,
            capture_output=True,
            text=True,
            timeout=180,
        )
        if phase == "issue":
            if child.returncode:
                frames = re.findall(
                    r'File "/(?:work|oracle_lib).py", line (\d+), in (\w+)',
                    child.stderr,
                )
                raise RuntimeError(
                    f"Issuer failed with status {child.returncode}, frames {frames}"
                )
            return
        # Recovery program may leave a public, value-free result explaining a contract failure.
        if child.returncode:
            reason = child.stderr.strip().splitlines()
            # Do not forward free-form diagnostics or holder material.
            frames = re.findall(r'File "/work.py", line (\d+), in (\w+)', child.stderr)
            print("holder failure frames:", frames, file=sys.stderr)
            if failure := tool_failure(child.stderr):
                print("holder tool failure:", failure, file=sys.stderr)
            if (Path("/out/default-result.json")).is_file():
                status = json.loads(Path("/out/default-result.json").read_text())
                print("default result fields:", list(status), file=sys.stderr)
            reason_code = (
                "card seating refused"
                if "seat" in " ".join(reason).lower()
                else "recovery command failed"
            )
            raise RuntimeError(reason_code)
        if phase == "single":
            evidence = json.loads(Path("/out/single.json").read_text())
            require(
                evidence["complete"] is False
                and evidence["allowed"] is False
                and evidence["signature_count_per_input"] == [1, 1],
                "single-holder evidence missing",
            )
            require(
                not json.loads(cli("getrawmempool")),
                "single-holder transaction entered mempool",
            )
            return
        receipt = json.loads(Path("/out/spend.json").read_text())
        txid = receipt["txid"]
        require(txid in json.loads(cli("getrawmempool")), "spend absent from node")
        # OP_TRUE block reward stays outside every wallet in this run.
        block = json.loads(cli("generateblock", "raw(51)", json.dumps([txid])))["hash"]
        block_data = json.loads(cli("getblock", block, "2"))
        (tx,) = [t for t in block_data["tx"] if t["txid"] == txid]
        require(
            len(tx["vin"]) == 2 and len(tx["vout"]) == 1, "unexpected spend topology"
        )
        require(
            all(cli("gettxout", i["txid"], i["vout"]) == "" for i in tx["vin"]),
            "funded output remains",
        )
        Path("/out/confirmed.json").write_text(
            json.dumps(
                {
                    "txid": txid,
                    "block": block,
                    "inputs": [[i["txid"], i["vout"]] for i in tx["vin"]],
                    "outputs": [
                        [o["scriptPubKey"].get("address"), o["value"]]
                        for o in tx["vout"]
                    ],
                }
            )
        )
    finally:
        if node.poll() is None:
            try:
                cli("stop")
            except subprocess.SubprocessError:
                node.terminate()
            node.wait(timeout=30)


if __name__ == "__main__":
    try:
        inner(sys.argv[1])
    except (
        RuntimeError,
        OSError,
        subprocess.SubprocessError,
        ValueError,
        KeyError,
    ) as err:
        sys.exit(str(err))
