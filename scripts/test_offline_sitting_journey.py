#!/usr/bin/env python3
"""Regression rows for the pty driver's typed-back backups (nightly red 2026-12-11).

Run: python3 -B scripts/test_offline_sitting_journey.py
"""

import importlib.util
import os
import stat
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "journey", Path(__file__).with_name("offline-sitting-journey.py")
)
journey = importlib.util.module_from_spec(spec)
spec.loader.exec_module(journey)

gui_spec = importlib.util.spec_from_file_location(
    "gui", Path(__file__).with_name("offline_sitting_gui.py")
)
gui = importlib.util.module_from_spec(gui_spec)
gui_spec.loader.exec_module(gui)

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


# The r2 seed read-back screen of mr-sitting at mr master 29175c64 (walk-qr3 W6, mr#306).
SEED_FORM = [
    "Check seed C from its backup",
    "Use SEED C. Scan its ms1 or CompactSeedQR (hex scanner, or type raw12/raw24",
    "for binary). Or type its 24 words from the paper or steel, not from memory.",
    "Seed words or ms1",
    "Finish with an empty line. If the scanner sends Enter, press Enter once",
    "more.",
    "Then mr-sitting asks the passphrase of seed C",
]
WORDS = "abandon " * 23 + "art"


class EchoPane:
    """A terminal that shows the seed form until a line is typed, then the match."""

    def __init__(self):
        self.pastes = []

    def paste(self, text):
        self.pastes.append(text)

    def keys(self, k):
        pass

    def lines(self):
        if self.pastes:
            return ["seed C's backup MATCHED"]
        return list(SEED_FORM)


class SeedFormTests(unittest.TestCase):
    def answer(self, lines, plates, last="seed C"):
        pane = EchoPane()
        walk = journey.Walk(pane, tempfile.mkdtemp())
        walk.plates = plates
        walk.last_plate = last
        self.assertTrue(walk.answer(lines), "the seed read-back screen has no known prompt")
        return pane

    def test_rw_nightly_1213_seed_form_is_a_known_prompt(self):
        """Nightly 2026-12-13: mr-sitting's r2 seed form (W6) was 'no known prompt for 30 seconds'."""
        pane = self.answer(SEED_FORM, {"seed C": WORDS})
        self.assertEqual(pane.pastes, [WORDS + "\n"])

    def test_rw_nightly_1213_seed_form_names_the_plate_it_checks(self):
        """The title names the plate: type that one, not the last one shown."""
        pane = self.answer(SEED_FORM, {"seed C": WORDS, "seed D": "zoo " * 24}, last="seed D")
        self.assertEqual(pane.pastes, [WORDS + "\n"])

    def test_rw_nightly_1213_seed_form_known_when_the_sentence_wraps_at_another_word(self):
        """A narrower terminal wraps 'not from memory' elsewhere (the local walk of 1213, root 1)."""
        wrapped = [
            "Check root 1 from its backup",
            "Use KEEP; DO NOT LOAD. Scan its ms1 or CompactSeedQR (hex scanner, or type",
            "raw12/raw24 for binary). Or type its 24 words from the paper or steel, not",
            "from memory.",
            "Seed words or ms1",
        ]
        pane = self.answer(wrapped, {"root 1": WORDS}, last="root 1")
        self.assertEqual(pane.pastes, [WORDS + "\n"])


VIEWER = ["", "  ██████████████  ", "  █▀▀▀▀▀█ ▄▀ █▀▀▀▀▀█  ", "  █ ███ █ ▀▄ █ ███ █  ", ""]


class KeyPane:
    """A terminal that records the keys sent to it and shows a fixed screen."""

    def __init__(self, screen):
        self.screen = screen
        self.sent = []
        self.pastes = []

    def keys(self, k):
        self.sent.append(k)

    def paste(self, text):
        self.pastes.append(text)

    def lines(self):
        return list(self.screen)


class PaymentLockTests(unittest.TestCase):
    def test_mature_drill_does_not_acknowledge_a_lock_warning(self):
        pane = KeyPane(["To keep the approved locks and go on, type KEEP APPROVED LOCKS:"])
        with tempfile.TemporaryDirectory() as work:
            walk = journey.Walk(pane, work, reject_lock_warning=True)
            with self.assertRaisesRegex(RuntimeError, "unexpected lock warning"):
                walk.answer(pane.lines())
        self.assertEqual(pane.pastes, [])
        self.assertEqual(pane.sent, [])


class KitBackupViewerTests(unittest.TestCase):
    def test_rw_fresh_1214_kit_backup_viewer_gets_one_esc(self):
        """Fresh-recovery 49226687688: mr#314's KIT BACKUP viewer was 'no known prompt for 30 seconds'."""
        pane = KeyPane(VIEWER)
        walk = journey.Walk(pane, tempfile.mkdtemp())
        self.assertTrue(walk.answer(VIEWER))
        self.assertEqual(pane.sent, ["Escape"])
        # The viewer still showing on the next look: no second Esc.
        walk.answer(VIEWER)
        self.assertEqual(pane.sent, ["Escape"])

    def test_rw_fresh_1214_viewer_esc_rearms_after_a_normal_screen(self):
        pane = KeyPane(VIEWER)
        walk = journey.Walk(pane, tempfile.mkdtemp())
        walk.answer(VIEWER)
        walk.answer(["Nothing known here"])
        walk.answer(VIEWER)
        self.assertEqual(pane.sent, ["Escape", "Escape"])

    def test_rw_fresh_1214_viewer_footer_gets_one_esc_then_capture_continues(self):
        """The record viewer's footer line (text screen): one Esc, then the normal prompt is answered."""
        pane = KeyPane(["Q QR   C cell   T record   Esc back", "[ previous record   ] next   Up/Down scroll"])
        walk = journey.Walk(pane, tempfile.mkdtemp())
        self.assertTrue(walk.answer(pane.screen))
        self.assertEqual(pane.sent, ["Escape"])
        self.assertTrue(walk.answer([PROMPT[-2]]))
        self.assertEqual(pane.sent, ["Escape", "Enter"])
        self.assertEqual(walk.items, {LABEL: VALUE})


class SheetViewerWrapTests(unittest.TestCase):
    def test_rw_sheet_photo_1214_wrapped_viewer_line_still_rasterizes_the_sheet(self):
        """mr#317's viewer line wraps on the screen; the page must still be copied and rasterized before Enter."""
        work = Path(tempfile.mkdtemp())
        page = work / "creator-recovery.html"
        page.write_text("<svg></svg>")
        orig = work / "orig" / "creator-recovery.html"
        orig.parent.mkdir()
        orig.write_text("<svg></svg>")
        screen = [
            "Private recovery sheet",
            f"Open {orig} in a local offline viewer and print one page. Close the viewer and press Enter to remove the RAM copy. The print system (CUPS) keeps each printed page as a file on this computer's disk for a day, and clearing the queue does not",
            "remove it; this program cannot check that file. After printing, run lpstat -W all -o, then cancel -x <job> for each of your jobs it lists.",
            "press Enter to go on",
            "Enter  Continue    Esc  All steps    Ctrl-G  Glossary    Ctrl-Q  Quit",
        ]
        pane = KeyPane(screen)
        walk = journey.Walk(pane, str(work))
        rasterized = []
        walk.rasterize = lambda html, out, density=450: rasterized.append(out)
        walk.answer(screen)
        self.assertEqual(rasterized, [work / "creator.png"])
        self.assertEqual(pane.sent, ["Enter"])


class PortalPickerTests(unittest.TestCase):
    def desktop(self, script):
        """A Desktop without its GUI session, whose xdotool is the given shell script."""
        work = Path(tempfile.mkdtemp())
        fake = work / "xdotool"
        fake.write_text("#!/bin/sh\n" + script)
        fake.chmod(fake.stat().st_mode | stat.S_IXUSR)
        desk = gui.Desktop.__new__(gui.Desktop)
        desk.xd = str(fake)
        desk.env = dict(os.environ)
        return desk

    def test_rw_portal_picker_1214_absent_window_is_empty_not_an_error(self):
        """The portal window is not up on the first poll: xdotool search exits 1; wait() must keep polling."""
        desk = self.desktop("exit 1\n")
        self.assertEqual(desk.portal_picker(), [])

    def test_rw_portal_picker_1214_large_portal_window_is_found(self):
        desk = self.desktop(
            'case "$1" in search) echo 77; echo 78;; '
            'getwindowgeometry) if [ "$2" = 77 ]; then echo "  Geometry: 900x600"; '
            'else echo "  Geometry: 10x10"; fi;; esac\n'
        )
        self.assertEqual(desk.portal_picker(), ["77"])


if __name__ == "__main__":
    unittest.main()
