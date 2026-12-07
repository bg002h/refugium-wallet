#!/usr/bin/env python3
"""Run issuance and recovery on separate private regtest nodes and verify the chain."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
BASE = Path(os.environ["FRESH_BUILD_ROOT"]) if os.environ.get("FRESH_BUILD_ROOT") else HERE.parent / ".build"
DEFAULT = {
    "MD": BASE / "constellation1205-target-md/debug/md",
    "MK": BASE / "mk-1205/debug/mk",
    "MS": BASE / "ms-audit-1205-target/debug/ms",
    "MNEMONIC": BASE / "toolkit-audit-1205/debug/mnemonic",
}
CORE = next(
    iter(sorted(BASE.glob("constellation-audit.*/bitcoin-31.1/bin"))),
    Path("/nonexistent"),
)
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


def sandbox(phase, node, kit, extra, tools, scenario=None):
    flags = [
        "bwrap",
        "--unshare-all",
        "--die-with-parent",
        "--new-session",
        "--clearenv",
        "--ro-bind",
        "/usr",
        "/usr",
        "--symlink",
        "usr/lib",
        "/lib",
        "--ro-bind",
        "/lib64",
        "/lib64",
        "--ro-bind-try",
        "/nix/store",
        "/nix/store",
        "--symlink",
        "usr/bin",
        "/bin",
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
        "--setenv",
        "LANG",
        "C.UTF-8",
        "--bind",
        str(node),
        "/node",
        "--dir",
        "/tools",
        "--ro-bind",
        str(HERE / "cli_node.py"),
        "/runner.py",
    ]
    # Nix Python discovers the bundled modules from the original executable
    # prefix. Its entire immutable closure is already visible in this namespace.
    selected = Path(shutil.which("python3") or "/usr/bin/python3")
    python = (
        str(selected) if selected.is_relative_to("/nix/store") else "/usr/bin/python3"
    )
    flags.extend(["--setenv", "DRILL_PYTHON", python])
    for k, name in TOOLS.items():
        flags.extend(["--ro-bind", str(tools[k]), "/tools/" + name])
    if scenario is not None:
        flags.extend(["--ro-bind", str(tools["MT"]), "/tools/mt"])
        if phase == "issue":
            flags.extend(
                [
                    "--ro-bind",
                    str(HERE / "fresh/oracle.py"),
                    "/oracle_lib.py",
                    "--ro-bind",
                    str(HERE / "fresh/english.txt"),
                    "/english.txt",
                    "--setenv",
                    "ISSUE_SCENARIO",
                    json.dumps(scenario),
                ]
            )
    name = "issue_cli.py" if phase == "issue" else "recover_cli.py"
    flags.extend(
        [
            "--ro-bind",
            str(HERE / name),
            "/work.py",
            "--bind" if phase == "issue" else "--ro-bind",
            str(kit),
            "/kit",
            "--bind",
            str(extra),
            "/oracle" if phase == "issue" else "/out",
            python,
            "/runner.py",
            phase,
        ]
    )
    return subprocess.run(flags, check=False, timeout=250).returncode


def run(kit_transform=None, scenario=None):
    os.umask(0o077)
    core = Path(os.environ.get("CORE_BIN", CORE))
    binaries = {
        k: Path(os.environ.get(k, DEFAULT.get(k, core / n))).resolve(strict=True)
        for k, n in TOOLS.items()
    }
    if scenario is not None:
        binaries["MT"] = Path(os.environ["MT"]).resolve(strict=True)
    indices = scenario["indices"] if scenario else [2, 3]
    positions = list(enumerate(indices))
    require(
        "v31.1.0"
        in subprocess.check_output(
            [binaries["BITCOIND"], "-version"], text=True
        ).splitlines()[0],
        "Use upstream Bitcoin Core 31.1",
    )
    with tempfile.TemporaryDirectory(prefix="five-cli-") as scratch:
        d = Path(scratch)
        for name in [
            "creation",
            "restored",
            "oracle",
            "kit",
            "out",
            "single-node",
            "single-kit",
            "single-out",
        ]:
            (d / name).mkdir(mode=0o700)
        require(
            sandbox(
                "issue", d / "creation", d / "kit", d / "oracle", binaries, scenario
            )
            == 0,
            "issuance failed",
        )
        names = {
            "README.txt",
            "policy.md1",
            "holder-0.ms1",
            "holder-1.ms1",
            *(f"slot-{i}.mk1" for i in range(3)),
        }
        require(
            {p.name for p in (d / "kit").iterdir()} == names, "unexpected kit inventory"
        )
        require(
            all(p.is_file() and not p.is_symlink() for p in (d / "kit").iterdir()),
            "kit file rejected",
        )
        if kit_transform is not None:
            kit_transform(d / "kit")
        # Transfer only the public chain. No wallets, cookies, config, debug log, mempool or creator script.
        for name in names - {"holder-1.ms1"}:
            shutil.copyfile(d / "kit" / name, d / "single-kit" / name)
        for node in ["single-node", "restored"]:
            dest = d / node / "regtest"
            dest.mkdir()
            for name in ["blocks", "chainstate"]:
                shutil.copytree(d / "creation/regtest" / name, dest / name)
        require(
            sandbox(
                "single",
                d / "single-node",
                d / "single-kit",
                d / "single-out",
                binaries,
                scenario,
            )
            == 0,
            "physically withheld signer control failed",
        )
        require(
            sandbox("recover", d / "restored", d / "kit", d / "out", binaries, scenario)
            == 0,
            "holder recovery failed",
        )
        funded = json.loads((d / "oracle/funding.json").read_text())
        evidence = json.loads((d / "out/confirmed.json").read_text())
        result = json.loads((d / "out/spend.json").read_text())
        require(
            sorted(evidence["inputs"])
            == sorted([f["txid"], f["vout"]] for f in funded),
            "confirmed spend did not consume both issuer payments",
        )
        observed = {
            (f["txid"], f["vout"]): (f["address"], f["branch"], f["index"])
            for f in result["funded"]
        }
        for expected, (branch, index) in zip(funded, positions, strict=True):
            require(
                observed[(expected["txid"], expected["vout"])]
                == (expected["address"], branch, index),
                "restored outpoint, address and derivation labels disagree with issuer",
            )
        require(
            evidence["outputs"] == [[result["destination"], 0.01998]],
            "unexpected output or fee",
        )
        require(
            sorted((f["branch"], f["index"], f["amount_sat"]) for f in result["funded"])
            == [(branch, index, 1_000_000) for branch, index in positions],
            "unexpected funded indices or amounts",
        )
        require(
            result["single_holder_complete"] == [False, False]
            and result["single_holder_mempool_allowed"] == [False, False],
            "missing quorum evidence",
        )
        print(
            json.dumps(
                {
                    "default_exit": result["default"]["exit_code"],
                    "txid": evidence["txid"],
                    "block": evidence["block"],
                    "indices": [[f["branch"], f["index"]] for f in result["funded"]],
                    "single_holder_tests": result["single_holder_tests"],
                    "matched_partial_signatures_per_input": result[
                        "matched_partial_signatures_per_input"
                    ],
                }
            )
        )
        print(
            f"Confirmed both funded outpoints via {result['flow']}; both one-holder attempts refused."
        )
        # A fallback spend proves salvageability. Keep the primary workflow visibly red.
        return 0 if result["flow"] == "md-descriptor-card-seating" else 1


if __name__ == "__main__":
    try:
        sys.exit(run())
    except (
        RuntimeError,
        OSError,
        subprocess.SubprocessError,
        ValueError,
        KeyError,
    ) as err:
        sys.exit(str(err))
