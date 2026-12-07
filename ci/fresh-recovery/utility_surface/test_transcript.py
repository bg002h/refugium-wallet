"""Regression controls for the operator's one private response channel."""

import unittest

from journey import operator_reply


class OperatorTranscriptTests(unittest.TestCase):
    reply = 'DRILL_REPLY [{"ms1":["ms1example"]}]\n1 passed\n'
    request = {"phase": "issue", "entropies": ["ef" * 16]}

    def test_private_reply_only(self):
        self.assertEqual(
            operator_reply(self.reply, "", self.request), [{"ms1": ["ms1example"]}]
        )

    def test_private_card_outside_reply_or_duplicate_reply_fails(self):
        for extra, stderr in [
            ("MS1 EXAMPLE", ""),
            ("", "ms1example"),
            (self.reply, ""),
        ]:
            with self.subTest(), self.assertRaises(RuntimeError):
                operator_reply(self.reply + extra, stderr, self.request)


if __name__ == "__main__":
    unittest.main()
