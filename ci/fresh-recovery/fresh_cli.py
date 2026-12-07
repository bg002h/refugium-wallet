#!/usr/bin/env python3
"""Replayable public scenarios, independent fresh wallet material on every run."""

import argparse
import json
import os
import random
import secrets
import subprocess
import sys

import run_cli
from fresh.oracle import account


def scenario_for(seed, number):
    rng = random.Random(f"fresh-v1:{seed}:{number}")
    seats = list(range(3))
    rng.shuffle(seats)
    return {
        "entropy_bytes": (16, 20, 24, 28, 32)[number % 5],
        "threshold": 2 + number % 8,
        "policy": ("multi", "sortedmulti")[number % 2],
        "seat_order": seats,
        "indices": [rng.randint(1, 19), rng.randint(1, 19)],
    }


def share_case(scenario, seed, number, *, known=False):
    entropy = bytes(16) if known else secrets.token_bytes(scenario["entropy_bytes"])
    k = 2 if known else scenario["threshold"]
    n = k + 2
    ms = os.environ["MS"]

    def call(args, data):
        return subprocess.run(
            [ms, *args], input=data, capture_output=True, text=True, timeout=60
        )

    issued = call(
        [
            "split",
            "--json",
            "--group-size",
            "0",
            "-k",
            str(k),
            "-n",
            str(n),
            "--hex",
            "-",
        ],
        entropy.hex(),
    )
    run_cli.require(issued.returncode == 0, "share issuance failed")
    shares = json.loads(issued.stdout)["shares"]
    run_cli.require(len(shares) == n and len(set(shares)) == n, "incorrect share count")
    random.Random(f"subset:{seed}:{number}").shuffle(shares)
    args = ["combine", "-", "--to", "entropy"]
    partial = call(args, "\n".join(shares[: k - 1]) + "\n")
    run_cli.require(
        partial.returncode == 2 and not partial.stdout.strip(),
        "below-threshold recovery contract failed",
    )
    recovered = call(args, "\n".join(shares[:k]) + "\n")
    run_cli.require(
        recovered.returncode == 0 and recovered.stdout.strip() == entropy.hex(),
        "threshold recovery changed entropy",
    )

    toolkit = os.environ["MNEMONIC"]
    # This CLI admits one stdin share and one private environment input per
    # additional share. Only this child receives those temporary variables.
    combine = [toolkit, "ms-shares", "combine", "--to", "entropy", "--share", "-"]
    private_env = os.environ.copy()
    for slot, share in enumerate(shares[1:k], start=1):
        name = f"DRILL_SHARE_{slot}"
        private_env[name] = share
        combine.extend(["--share", "@env:" + name])
    cross = subprocess.run(
        combine,
        input=shares[0],
        text=True,
        capture_output=True,
        env=private_env,
        timeout=60,
    )
    run_cli.require(
        cross.returncode == 0 and cross.stdout.strip() == entropy.hex(),
        "toolkit did not recover the standalone share set",
    )
    other = subprocess.run(
        [
            toolkit,
            "ms-shares",
            "split",
            "--from",
            "entropy=-",
            "--threshold",
            str(k),
            "--shares",
            str(n),
            "--group-size",
            "0",
            "--json",
        ],
        input=entropy.hex(),
        text=True,
        capture_output=True,
        timeout=60,
    )
    run_cli.require(other.returncode == 0, "toolkit share issuance failed")
    toolkit_shares = json.loads(other.stdout)["shares"]
    run_cli.require(
        len(set(toolkit_shares)) == n == len(toolkit_shares),
        "incorrect toolkit share count",
    )
    recovered = call(args, "\n".join(toolkit_shares[-k:]) + "\n")
    run_cli.require(
        recovered.returncode == 0 and recovered.stdout.strip() == entropy.hex(),
        "standalone did not recover the toolkit share set",
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nightly", action="store_true")
    args = parser.parse_args()
    seed = int(os.environ.get("SCENARIO_SEED", str(secrets.randbits(64))))
    cell = int(os.environ.get("SCENARIO_CELL", str(seed % 40)))
    if not 0 <= seed < 2**64 or not 0 <= cell < 40:
        parser.error("SCENARIO_SEED must be uint64 and SCENARIO_CELL must be 0..39")
    print(f"scenario=fresh-v1 seed={seed} cell={cell}", flush=True)
    phrase, fingerprint, _ = account(bytes(16))
    run_cli.require(
        phrase == "abandon " * 11 + "about" and fingerprint == "73c5da0a",
        "oracle failed the public English zero-entropy vector",
    )
    share_case({}, seed, 0, known=True)
    for index in range(40) if args.nightly else [cell]:
        share_case(scenario_for(seed, index), seed, index)
    # Both supported policy orderings run nightly. Replay each public cell independently.
    for index in [cell, (cell + 1) % 40] if args.nightly else [cell]:
        scenario = scenario_for(seed, index)
        print("funded cell", index, json.dumps(scenario), flush=True)
        run_cli.require(
            run_cli.run(scenario=scenario) == 0, "default recovery did not complete"
        )
    print("PASS independent account oracle, threshold admission, and mined mt readback")


if __name__ == "__main__":
    try:
        main()
    except (
        RuntimeError,
        OSError,
        ValueError,
        KeyError,
        subprocess.SubprocessError,
    ) as err:
        # No child output or exceptions carrying decoded artifacts enter CI logs.
        print(
            "Fresh CLI failed:",
            err if isinstance(err, RuntimeError) else type(err).__name__,
            file=sys.stderr,
        )
        sys.exit(1)
