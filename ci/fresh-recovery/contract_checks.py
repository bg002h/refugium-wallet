#!/usr/bin/env python3
"""Check address-constraint admission and backup publication using public fixtures.

Linux/bubblewrap. Uses MD, MK and MNEMONIC from run_cli.DEFAULT or the
corresponding environment overrides. Prints only fixed case names and results.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from run_cli import DEFAULT


# Toolkit fixture cli_network_fail_open.rs, BIP84 account of BIP39 zero entropy.
TPUB = (
    "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2"
    "XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M"
)
ADDRESS = "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl"
ORIGIN = "m/84'/1'/0'"


def run(directory, args, stdin=""):
    return subprocess.run(
        args,
        input=stdin,
        capture_output=True,
        text=True,
        cwd=directory,
        env={"HOME": str(directory), "PATH": "/usr/bin", "LANG": "C.UTF-8"},
        timeout=45,
        check=False,
    )


def checked(directory, args, stdin=""):
    p = run(directory, args, stdin)
    if p.returncode:
        raise ValueError("fixture setup failed")
    return p.stdout


def toolkit_checks(directory, tools, case):
    toolkit = tools["MNEMONIC"]
    slots = [
        "--scheme",
        "bip84",
        "--network",
        "testnet",
        "--slot",
        f"@0.xpub={TPUB}",
        "--slot",
        "@0.fingerprint=73c5da0a",
    ]
    bundle = json.loads(checked(directory, [toolkit, "bundle", *slots, "--json"]))
    if bundle["mode"] != "watch-only" or any(bundle["ms1"]):
        raise ValueError("expected a public watch-only bundle")
    bundle_file = directory / "public-bundle.json"
    bundle_file.write_text(json.dumps(bundle))
    restore = [
        toolkit,
        "restore",
        "--from",
        "entropy=-",
        "--scheme",
        "bip84",
        "--network",
        "testnet",
        "--json",
    ]
    verify = [toolkit, "verify-bundle", *slots, "--bundle-json", bundle_file, "--json"]
    entropy = "00" * 16 + "\n"
    original = run(directory, restore, entropy)
    verification = run(directory, verify)
    case(
        "restore derives the published BIP84 receive address",
        original.returncode == 0
        and json.loads(original.stdout)["wallets"][0]["first_addresses"] == [ADDRESS],
    )
    case(
        "verify-bundle accepts the corresponding public bundle",
        verification.returncode == 0
        and json.loads(verification.stdout)["result"] == "ok",
    )

    # Derive an unrelated wallet's valid address on the same network.
    other = json.loads(checked(directory, restore, "ff" * 16 + "\n"))["wallets"][0][
        "first_addresses"
    ][0]
    if other == ADDRESS:
        raise ValueError("independent fixture address unexpectedly matched")
    for route, args, stdin, baseline in (
        ("restore", restore, entropy, original),
        ("verify-bundle", verify, "", verification),
    ):
        positive = run(directory, [*args, "--search-address", ADDRESS], stdin)
        negative = run(directory, [*args, "--search-address", other], stdin)
        diagnostic = "--search-address requires a keyless multisig template md1"
        refused = all(
            result.returncode == 64
            and diagnostic in result.stderr
            and not result.stdout.strip()
            for result in (positive, negative)
        )
        case(
            f"{route} explicitly refuses unsupported address searches",
            refused,
            f"matching_exit={positive.returncode}, unrelated_exit={negative.returncode}, "
            f"unrelated_streams_equal_baseline={(negative.stdout, negative.stderr) == (baseline.stdout, baseline.stderr)}",
        )


def md_checks(directory, tools, case):
    md, mk = tools["MD"], tools["MK"]
    refs = directory / "cards"
    refs.mkdir()
    for name, script, keyed in [
        ("policy", "wpkh", False),
        ("same", "wpkh", True),
        ("other", "pkh", True),
    ]:
        args = [
            md,
            "encode",
            script + "(@0/<0;1>/*)",
            "--network",
            "testnet",
            "--path",
            ORIGIN,
            "--fingerprint",
            "@0=73c5da0a",
            "--out",
            refs / name,
        ]
        if keyed:
            args.extend(["--key", f"@0={TPUB}"])
        checked(directory, args)
    checked(
        directory,
        [
            mk,
            "encode",
            "--from-md1-set",
            refs / "policy",
            "--origin-path",
            ORIGIN,
            "--origin-fingerprint",
            "73c5da0a",
            "--xpub",
            TPUB,
            "--out",
            refs / "key",
        ],
    )
    policy = (refs / "policy").read_text().splitlines()
    backup = directory / "backup"
    backup.mkdir()
    previous = (refs / "other").read_bytes()
    (backup / "saved.md1").write_bytes(previous)

    # Both mounts are read-only. Even a publisher that disregards the comparison
    # cannot replace the old card. A matching comparison probes the write barrier.
    sandbox = [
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
        "--ro-bind-try", "/nix/store", "/nix/store",
        "--dev",
        "/dev",
        "--proc",
        "/proc",
        "--tmpfs",
        "/tmp",
        "--setenv",
        "HOME",
        "/tmp",
        "--ro-bind",
        md,
        "/md",
        "--ro-bind",
        refs,
        "/cards",
        "--ro-bind",
        backup,
        "/backup",
        "/md",
        "descriptor",
        "--network",
        "testnet",
        *policy,
        "--from-mk1-file",
        "/cards/key",
    ]
    equal = run(
        directory, [*sandbox, "--verify-against", "/cards/same", "--emit", "md1"]
    )
    case(
        "matching comparison emits the expected public backup to stdout",
        equal.returncode == 0
        and equal.stdout.strip() == (refs / "same").read_text().strip(),
    )
    unequal = run(directory, [*sandbox, "--verify-against", "/cards/other"])
    mismatch = "NOT spend-equal"
    case(
        "different public policy yields the wallet-mismatch verdict",
        unequal.returncode == 1 and mismatch in unequal.stderr,
    )
    publication = ["--emit", "md1", "--out", "/backup/saved.md1"]
    barrier = run(
        directory, [*sandbox, "--verify-against", "/cards/same", *publication]
    )
    blocked = (
        barrier.returncode != 0 and "read-only file system" in barrier.stderr.lower()
    )
    case("read-only mount intercepts a permitted publication", blocked)
    guarded = run(
        directory, [*sandbox, "--verify-against", "/cards/other", *publication]
    )
    case(
        "mismatch returns its verdict before trying to replace the separate backup",
        blocked
        and guarded.returncode == unequal.returncode == 1
        and mismatch in guarded.stderr
        and "read-only file system" not in guarded.stderr.lower()
        and (backup / "saved.md1").read_bytes() == previous,
        f"exit={guarded.returncode}, reference_mismatch_exit={unequal.returncode}, "
        f"readonly_intercept={'read-only file system' in guarded.stderr.lower()}",
    )


def main():
    os.umask(0o077)
    results = []

    def case(name, ok, evidence=""):
        results.append(bool(ok))
        suffix = f" ({evidence})" if evidence else ""
        print(f"{'PASS' if ok else 'FAIL'}  {name}{suffix}")

    for group, names in [(toolkit_checks, ("MNEMONIC",)), (md_checks, ("MD", "MK"))]:
        try:
            tools = {
                n: Path(os.environ.get(n, DEFAULT[n])).resolve(strict=True)
                for n in names
            }
            with tempfile.TemporaryDirectory(prefix="public-contract-") as tmp:
                group(Path(tmp), tools, case)
        except (
            OSError,
            ValueError,
            KeyError,
            IndexError,
            TypeError,
            subprocess.SubprocessError,
        ):
            case(f"{group.__name__} fixture or execution error", False)
    print(f"{sum(results)} passed, {results.count(False)} failed")
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
