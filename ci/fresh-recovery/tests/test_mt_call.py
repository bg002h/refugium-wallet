"""The holder's call of the real mt, and what a failing tool leaves in the log.

Regtest only. usage: MT=/path/to/mt python3 ci/fresh-recovery/tests/test_mt_call.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HARNESS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HARNESS))
import cli_node  # noqa: E402
import recover_cli  # noqa: E402

# A 2-of-3 P2WSH spend of two made-up outpoints, signed by Bitcoin Core with throwaway regtest keys.
SIGNED = (
    "02000000000102a3adaefb59204f63fce92f7c0061fa540242344d160fc7988b4d8675a7addd990000000000"
    "fdffffff1ad8610596338a40ba2a86928a7994b67afd54eb44a53f97e754c5c0c7e67ac80100000000fdffff"
    "ff01b07c1e0000000000160014db3dbdaf1286a1e4098da3a7139b1728527ae2cb040047304402207db34bdb"
    "7e20d8275b70af3611bf27e5785ff94d03745a58f58240e84edee01302203f81c82dfa9394654ae2c516a312"
    "d63747e8dd29d53c2e625a5b2cb951921f49014730440220301b03758be4937f16287e301ddd72ad641a523d"
    "9a6cebe00cbbd3fda6f2aae0022067dcdfec9c23bb07848750a5c8154d590e8e2863eadce909ce1eda96da4e"
    "4ce301695221034015d1b23b097193da6eff3a389d5b9f375e00a88b167a0f669c2d3154f7c1972102c3d397"
    "1bf1e890e7a0425381cee021784048b308317ed962ccada9316a8de18a2103b288ceb8d41c9e1e9215cd28b9"
    "e9b3f4a2395a220cd4caf2f611fb9ea821c3ff53ae0400463043021f1b90d07d8002ca33e4a5badbe157326b"
    "2c63a8be0c79893ecfde15a5801fcc02201b12e3a3afea31386f9c0d18438e9e0e26047bad129b550bbc34ab"
    "f502ed03a90147304402204a5fe368af7cec1847ee2209a56889bae15ba7fb7bceaae07a4effa33116074002"
    "203406c91260cbe6f4df50d12eeab5d00bc0061ad58e26527ec63e3258899916ab016952210397c3aa6c626b"
    "f849730804aa6b6c35bea30f595fa7e393a4f4ec96b822a383b121027a0d41ac8b14cb6263db9aa514665da2"
    "256534cf5714387b387fac313fff05352103daa5e9bbbae9a97c1abc2655e4ec177c76900b49cedcfe74f800"
    "0bca1b44d58653ae00000000"
)
CANARY = "canary private words"


class MtCallTests(unittest.TestCase):
    def failure(self, body):
        """The log line for a recovery program that ends with this uncaught error."""
        child = subprocess.run(
            [sys.executable, "-c", f"import recover_cli as r\n{body}"],
            cwd=HARNESS,
            capture_output=True,
            text=True,
        )
        self.assertNotEqual(child.returncode, 0)
        return cli_node.tool_failure(child.stderr)

    def test_mt_archives_and_returns_the_signed_spend(self):
        mt = str(Path(os.environ["MT"]).resolve(strict=True))
        self.assertEqual(recover_cli.archive_round_trip(SIGNED, mt), SIGNED)

    def test_mt_refusal_reaches_the_log_with_its_exit_code(self):
        with tempfile.TemporaryDirectory() as scratch:
            mt = Path(scratch) / "mt"
            mt.write_text("#!/bin/sh\necho 'mt encode: REFUSED' >&2\necho why >&2\nexit 64\n")
            mt.chmod(0o700)
            line = self.failure(f"r.archive_round_trip('00', {str(mt)!r})")
        self.assertEqual(line, "mt exited 64: mt encode: REFUSED\nwhy")

    def test_private_tool_error_text_stays_out_of_the_log(self):
        line = self.failure(
            f"r.command(['/bin/sh', '-c', 'echo {CANARY} >&2; exit 3'])"
        )
        self.assertEqual(line, "sh exited 3: details withheld from logs")

    def test_other_errors_stay_out_of_the_log(self):
        self.assertIsNone(self.failure(f"raise ValueError('{CANARY}')"))
        handled = "try:\n    r.command(['/bin/false'], public_error=True)\nexcept r.ToolError:\n"
        self.assertIsNone(self.failure(f"{handled}    raise ValueError('{CANARY}')"))


if __name__ == "__main__":
    unittest.main()
