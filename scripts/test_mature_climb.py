#!/usr/bin/env python3
"""The mature drill's regtest climb to the owner-heir preset's lock (architect-moh-mature-drill-1215).

Core refuses a block more than two hours past its clock (time-too-new), and a fast climb runs one
second ahead per six blocks: the climb holds the node's clock, never before the wall clock, and a
restart of the climbed chain starts on the clock the climb ended on.

Run: CORE_BIN=<Bitcoin Core 31.1 bin directory> python3 -B scripts/test_mature_climb.py
"""

import os
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import visible_wallet_journey as journey  # noqa: E402

# Past block 43,219, where an unmocked climb is refused.
BLOCKS = 50_000


class MatureClimbTests(unittest.TestCase):
    def setUp(self):
        if not os.environ.get("CORE_BIN"):
            self.fail("set CORE_BIN to the Bitcoin Core 31.1 bin directory")

    def test_climb_passes_two_hours_of_block_time(self):
        with tempfile.TemporaryDirectory(prefix="rw-climb-", dir="/dev/shm") as tmp:
            started = int(time.time())
            with journey.node(Path(tmp) / "chain", mature=True) as core:
                core.mine(BLOCKS, "raw(6a)")
                self.assertEqual(core.rpc("getblockcount"), BLOCKS + 1)
                # The clock never went back: the chain is dated from today, not from genesis.
                self.assertGreaterEqual(core.rpc("getblockchaininfo")["time"], started)

    def test_climbed_chain_restarts(self):
        with tempfile.TemporaryDirectory(prefix="rw-climb-", dir="/dev/shm") as tmp:
            chain = Path(tmp) / "chain"
            with journey.node(chain, mature=True) as core:
                core.mine(BLOCKS, "raw(6a)")
            with journey.node(chain, resume=True, mature=True) as core:
                self.assertEqual(core.rpc("getblockcount"), BLOCKS + 1)


if __name__ == "__main__":
    unittest.main()
