"""The personal-kit drill runs only a scan command of a form it knows.

No node and no tools needed. usage: python3 -B ci/fresh-recovery/tests/test_scan_line.py
"""

import json
import shlex
import sys
import unittest
from pathlib import Path
from unittest import mock

HARNESS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HARNESS / "wallet_surface"))
sys.path.insert(0, str(HARNESS))
import kit_spend  # noqa: E402

OLD = "| bitcoin-cli -regtest -stdin scantxoutset start"
NEW = "| bitcoin-cli -regtest -rpcclienttimeout=0 -stdin scantxoutset start"
REFUSED = [
    "| bitcoin-cli -regtest -rpcclienttimeout=900 -stdin scantxoutset start",
    "| bitcoin-cli -signet -rpcclienttimeout=0 -stdin scantxoutset start",
    "| bitcoin-cli -regtest -stdin -rpcclienttimeout=0 scantxoutset start",
    "| bitcoin-cli -regtest -rpcclienttimeout=0 -stdin scantxoutset abort",
    "| bitcoin-cli -regtest -rpcclienttimeout=0 -stdin importdescriptors start",
    "| bitcoin-cli -regtest -rpcclienttimeout=0 scantxoutset start",
    "| bitcoin-cli -regtest scantxoutset start",
    "| bitcoin-cli -regtest -rpcclienttimeout=0 -stdin scantxoutset start extra",
    "| bitcoin-cli -regtest -rpcclienttimeout=0 -rpcwait -stdin scantxoutset start",
]


def printed(tail, window):
    """A main and a probe line as mr prints them, with `tail` after the objects."""
    ranges = [[window, window + 999], [window + 900, window + 999]]
    return "".join(
        "printf '%s\\n' "
        + shlex.quote(json.dumps([{"desc": "d", "range": r}]))
        + f" {tail}\n"
        for r in ranges
    )


class ScanLineTests(unittest.TestCase):
    def scan(self, tail):
        answer = {"success": True, "unspents": []}
        with mock.patch.object(kit_spend, "rpc", return_value=answer) as rpc:
            kit_spend.scan_window(printed(tail, 0), 0)
        return rpc.call_count

    def test_both_printed_forms_run(self):
        for tail in (OLD, NEW):
            with self.subTest(tail=tail):
                self.assertEqual(self.scan(tail), 2)

    def test_any_other_form_fails_and_shows_the_line(self):
        for tail in REFUSED:
            with self.subTest(tail=tail):
                with self.assertRaises(RuntimeError) as caught:
                    self.scan(tail)
                line = printed(tail, 0).splitlines()[0]
                self.assertEqual(
                    str(caught.exception),
                    "unexpected export scan command: " + line,
                )


if __name__ == "__main__":
    unittest.main()
