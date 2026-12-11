#!/usr/bin/env python3
"""Regression rows for the pty driver's typed-back backups (nightly red 2026-12-11).

Run: python3 -B scripts/test_offline_sitting_journey.py
"""

import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "journey", Path(__file__).with_name("offline-sitting-journey.py")
)
journey = importlib.util.module_from_spec(spec)
spec.loader.exec_module(journey)

PREV = "Alice's kit, key D · part 1 of 2"
LABEL = "Alice's kit, key D · part 2 of 2"
VALUE = "mk1qpkkk6pp58fjelawj52lhtwzgauuxnqrfal8vu33"
PROMPT = [
    "Make and check every backup",
    "✓  RECORD PART MATCHED",
    f"{PREV} is checked: it matches",
    "press Enter to go on",
    f'make backup "{LABEL}" for Alice\'s kit now: {VALUE}. Press Enter when the backup is done',
    f'type or scan the strings of "{LABEL}" from this copy (written), then press Enter:',
]


class SlowPane:
    """A terminal that echoes a pasted line, and answers it only after `delay` more looks."""

    def __init__(self, delay):
        self.delay = delay
        self.pastes = []
        self.submitted = None
        self.looks = 0

    def paste(self, text):
        self.pastes.append(text)

    def keys(self, k):
        if k == "Enter" and self.pastes:
            self.submitted = self.looks

    def lines(self):
        self.looks += 1
        if self.submitted is None:
            return list(PROMPT) + ([self.pastes[-1]] if self.pastes else [])
        if self.looks - self.submitted < self.delay:
            return list(PROMPT) + [self.pastes[-1]]  # typed text echoed, prompt not yet answered
        return ["✓  RECORD PART MATCHED", f"{LABEL} is checked: it matches", "press Enter to go on"]


class ScannedTests(unittest.TestCase):
    def handler(self, pane, shown):
        walk = journey.Walk(pane, tempfile.mkdtemp())
        walk.items = {PREV: "mk1previous", LABEL: VALUE}
        walk.shown = shown
        for rx, fn in walk.triggers():
            if "type or scan" in rx:
                return fn
        raise AssertionError("no type-or-scan trigger")

    def test_rw_nightly_scanned_waits_for_the_check(self):
        """One prompt, one answer: the handler returns only once the typed line was checked."""
        pane = SlowPane(delay=5)
        self.handler(pane, LABEL)("\n".join(PROMPT))
        self.assertEqual(pane.pastes, [VALUE])
        self.assertIn(f"{LABEL} is checked", "\n".join(pane.lines()))

    def test_rw_nightly_scanned_types_the_prompted_label(self):
        """The value comes from the label the prompt names, not from the last Enter-screen."""
        pane = SlowPane(delay=1)
        self.handler(pane, PREV)("\n".join(PROMPT))
        self.assertEqual(pane.pastes, [VALUE])


if __name__ == "__main__":
    unittest.main()
