#!/usr/bin/env python3
"""Regression rows for the pty driver's typed-back backups (nightly red 2026-12-11).

Run: python3 -B scripts/test_offline_sitting_journey.py
"""

import importlib.util
import os
import stat
import tempfile
import unittest
from unittest.mock import patch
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
VALUE = "mk1ppwh20pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4f6af738rhal2ncejetd2"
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

    def test_check_timeout_never_retries_a_paste(self):
        for seed in (False, True):
            pane = SlowPane(delay=10**6)
            walk = journey.Walk(pane, tempfile.mkdtemp())
            walk.items = {LABEL: VALUE}
            walk.plates = {"seed C": WORDS}
            walk.shown = LABEL
            with patch.object(journey.time, "monotonic", side_effect=[0, 21]):
                with self.assertRaisesRegex(RuntimeError, "not checked within 20"):
                    walk.answer(SEED_FORM if seed else PROMPT)
            self.assertEqual(len(pane.pastes), 1)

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

    def test_steel_readback(self):
        lines = [line.replace("paper or steel", "steel") for line in SEED_FORM]
        self.assertEqual(self.answer(lines, {"seed C": WORDS}).pastes, [WORDS + "\n"])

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
    def test_creator_sheet_is_not_a_kit_viewer(self):
        pane = KeyPane(["Creator recovery sheet", *VIEWER])
        walk = journey.Walk(pane, tempfile.mkdtemp())
        walk.answer(pane.lines())
        self.assertEqual(pane.sent, [])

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
    def test_viewer_wrap_and_later_photo_prompt(self):
        viewer = "Open /example.html in a local offline viewer and print one page."
        go = "press Enter to go on"
        with tempfile.TemporaryDirectory() as work:
            walk = journey.Walk(KeyPane([]), work)
            wrapped = "\n".join([viewer, "press Enter to remove the RAM copy.", go])
            self.assertEqual(walk.latest_prompt(wrapped)[1], walk.sheet_open)
            photo = "\n".join([viewer, "Enter the JPEG or PNG path", go])
            self.assertNotEqual(walk.latest_prompt(photo)[1], walk.sheet_open)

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


class AbRuntimeTests(unittest.TestCase):
    def test_issue_rejects_shared_runtime_before_writing(self):
        with tempfile.TemporaryDirectory() as base:
            runtime = Path(base)
            runtime.chmod(0o750)
            with patch.dict(os.environ, XDG_RUNTIME_DIR=base), self.assertRaisesRegex(RuntimeError, "issue needs"):
                journey.run_issue(None, "root", None, None)
            self.assertFalse(any(runtime.iterdir()))

    def test_status_error_keeps_private_contents_out(self):
        with tempfile.TemporaryDirectory() as base:
            (Path(base) / "terminal-status").write_text("private-canary")
            with self.assertRaisesRegex(AssertionError, "^unexpected terminal status$"):
                journey.wait_status(Path(base), None, {"0"})

    def test_status_error_names_a_plain_exit_number(self):
        with tempfile.TemporaryDirectory() as base:
            (Path(base) / "terminal-status").write_text("64")
            with self.assertRaisesRegex(AssertionError, "^unexpected terminal status 64$"):
                journey.wait_status(Path(base), None, {"0"})

    def test_only_private_empty_directory(self):
        with tempfile.TemporaryDirectory() as base:
            runtime = Path(base) / "runtime"
            runtime.mkdir(mode=0o700)
            alias = Path(base) / "alias"
            alias.symlink_to(runtime)
            for value in ("", "relative", str(alias), str(runtime / "absent")):
                with patch.dict(os.environ, XDG_RUNTIME_DIR=value), self.assertRaises(RuntimeError):
                    journey.ab_runtime()
            with patch.dict(os.environ, XDG_RUNTIME_DIR=str(runtime)):
                self.assertEqual(journey.ab_runtime(), runtime)
                runtime.chmod(0o750)
                with self.assertRaises(RuntimeError):
                    journey.ab_runtime()
                runtime.chmod(0o700)
                (runtime / "existing").touch()
                with self.assertRaises(RuntimeError):
                    journey.ab_runtime()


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

    def test_picker_disappears_between_search_and_geometry(self):
        desk = self.desktop(
            'case "$1" in search) echo 77; echo 78;; '
            'getwindowgeometry) if [ "$2" = 77 ]; then exit 1; '
            'else echo "Geometry: 800x600"; fi;; esac\n'
        )
        self.assertEqual(desk.portal_picker(), ["78"])

    def test_picker_search_diagnoses_dead_display(self):
        desk = self.desktop("echo 'Failed creating new xdo instance' >&2; exit 1\n")
        with self.assertRaisesRegex(RuntimeError, "Failed creating new xdo instance"):
            desk.portal_picker()

    def test_nt_portal_chooser_stops_the_journey(self):
        """The `zenity` stand-in is asked only where no portal answers: a portal's window says so."""
        desk = self.desktop(
            'case "$1" in search) echo 78;; '
            'getwindowgeometry) echo "  Geometry: 900x600";; esac\n'
        )
        with self.assertRaisesRegex(RuntimeError, "where none is installed"):
            desk.block_height()

    def test_rw_portal_picker_1214_large_portal_window_is_found(self):
        desk = self.desktop(
            'case "$1" in search) echo 77; echo 78;; '
            'getwindowgeometry) if [ "$2" = 77 ]; then echo "  Geometry: 900x600"; '
            'else echo "  Geometry: 10x10"; fi;; esac\n'
        )
        self.assertEqual(desk.portal_picker(), ["77"])


# The owner-heir route (SPEC 3.2, B1 to B14): screens as mr-sitting's moh route draws them.
WORDS24 = ["abandon", "ability", "able", "about", "above", "absent", "absorb", "abstract", "absurd", "abuse",
           "access", "accident", "account", "accuse", "achieve", "acid", "acoustic", "acquire", "across", "act",
           "action", "actor", "actress", "actual"]
MS1 = "ms10entrsq9k4xwzy7vh3jd5c2l8rg6tfa0n"


def b8_page(title, fingerprint=None, words=True, ms1=True, instruction="Photograph this page, then press Enter to check the photo."):
    rows = [title, "\u2588\u2580\u2580\u2580\u2580\u2580\u2588 ms1 QR"]
    if words:
        for r in range(6):
            rows.append("   ".join(f"{6 * c + r + 1:>2} {WORDS24[6 * c + r]:<10}" for c in range(4)).rstrip())
    if ms1:
        groups = [MS1[i:i + 4] for i in range(0, len(MS1), 4)]
        rows.extend(" ".join(groups[i:i + 8]) for i in range(0, len(groups), 8))
    if fingerprint:
        rows.append(f"Root 1 fingerprint: {fingerprint}.")
    rows += ["Every photo of this page is a seed backup.", instruction]
    return rows


class MohPane:
    """A terminal showing one screen and recording what is pasted and pressed."""

    def __init__(self, screen):
        self.screen = list(screen)
        self.pastes = []
        self.sent = []

    def paste(self, text):
        self.pastes.append(text)

    def keys(self, k):
        self.sent.append(k)

    def lines(self):
        return list(self.screen)


class OwnerHeirWalkTests(unittest.TestCase):
    def walk(self, screen, **kwargs):
        pane = MohPane(screen)
        walk = journey.Walk(pane, tempfile.mkdtemp(), **kwargs)
        return walk, pane

    def test_T1_b3_is_answered_with_enter_and_no_tip_is_typed(self):
        """D11: B3 confirms the approval's height and date with Enter; the typed-tip prompts are gone."""
        screen = ["Block 301,234 \u00b7 2026-12-14. From the desktop's node when you approved.",
                  "Is this today's block height and date? Press Enter if yes, or e to change them."]
        walk, pane = self.walk(screen)
        self.assertTrue(walk.answer(screen))
        self.assertEqual((pane.pastes, pane.sent), ([], ["Enter"]))
        rxs = [rx for rx, _ in walk.triggers()]
        for gone in ("Type today's block height", "Type today's date, UTC", "this sitting never changes a lock"):
            self.assertFalse(any(gone in rx for rx in rxs), gone)

    def test_T1_b2_list_names_each_holder_and_enter_starts(self):
        screen = ["This sitting makes 2 seed backups:", "root 1's, for Brian;", "seed C's, for Liz.",
                  "Have paper or plates for 2 backups ready, then press Enter to start."]
        walk, pane = self.walk(screen)
        self.assertTrue(walk.answer(screen))
        self.assertEqual(pane.sent, ["Enter"])
        self.assertEqual(walk.owners, {"root 1": "Brian", "seed C": "Liz"})

    def test_T1_b2_with_the_test_network_question_is_answered_once_by_skip(self):
        screen = ["This sitting makes 2 seed backups:", "root 1's, for Brian;", "seed C's, for Liz.",
                  "Have paper or plates for 2 backups ready, then press Enter to start.",
                  "This is a signet test sitting. Type skip to skip them, or press Enter to make and check every backup."]
        walk, pane = self.walk(screen)
        self.assertTrue(walk.answer(screen))
        self.assertEqual(pane.sent, ["Enter"])
        self.assertTrue(walk.saw_skip)
        self.assertEqual(walk.owners["seed C"], "Liz")

    def test_T1_b5_types_exactly_the_rolls_that_reach_the_bits(self):
        """B5 goes on at the last roll, so a spare roll would land on the next screen."""
        screen = ["Hand-checkable dice: roll one die and type each result, 1 to 6, as it lands.",
                  "Use a fair die. A biased die produces biased bits.", "256 bits are needed, about 154 rolls.",
                  "Roll to bits    1: 00    2: 01    3: 10    4: 11    5: 0    6: 1"]
        for _ in range(20):
            walk, pane = self.walk(screen)
            self.assertTrue(walk.answer(screen))
            (rolls,) = pane.pastes
            bits = [1 if c in "56" else 2 for c in rolls]
            self.assertGreaterEqual(sum(bits), 256)
            self.assertLess(sum(bits[:-1]), 256, "a roll after the last needed one")
            self.assertEqual(pane.sent, [])

    def test_T1_b4_and_b6_take_enter(self):
        for screen in (["How do you want to draw root 1's random bits? Press Enter for dice, hand-checkable."],
                       ["Wallet 1a2b is made and checked.", "Press Enter to make the seed backups."]):
            walk, pane = self.walk(screen)
            self.assertTrue(walk.answer(screen))
            self.assertEqual(pane.sent, ["Enter"])

    def test_T1_b7_is_enter_and_b7h_is_answered_only_for_hand(self):
        b7 = ["Make every seed backup as a page on screen? Press Enter for yes, or type hand, steel or both."]
        walk, pane = self.walk(b7)
        self.assertTrue(walk.answer(b7))
        self.assertEqual((pane.pastes, pane.sent), ([], ["Enter"]))
        walk, pane = self.walk(b7, form="hand")
        walk.answer(b7)
        self.assertEqual((pane.pastes, pane.sent), (["hand"], ["Enter"]))
        b7h = ["Copy each backup's 24 words or its ms1 string? Press Enter for words, or type ms1."]
        walk, pane = self.walk(b7h, form="hand")
        walk.answer(b7h)
        self.assertEqual((pane.pastes, pane.sent), ([], ["Enter"]))
        walk, pane = self.walk(b7h, form="hand", hand_ms1=True)
        walk.answer(b7h)
        self.assertEqual((pane.pastes, pane.sent), (["ms1"], ["Enter"]))

    def test_T1_b8_page_is_read_by_its_numbers_and_then_enter(self):
        page = b8_page("ROOT 1: OFFLINE COMPUTER ONLY", fingerprint="1a2b3c4d")
        walk, pane = self.walk(page)
        self.assertTrue(walk.answer(page))
        self.assertEqual(pane.sent, ["Enter"])
        self.assertEqual(walk.plates["root 1"], " ".join(WORDS24))
        self.assertEqual(walk.ms1["root 1"], MS1)
        seed = b8_page("SEED C: SIGNING DEVICE ONLY")
        walk.pane.screen = seed
        walk.answer(seed)
        self.assertEqual(walk.ms1["seed C"], MS1)

    def test_T1_b8_by_hand_reads_only_the_form_shown(self):
        page = b8_page("ROOT 1: OFFLINE COMPUTER ONLY", words=False, instruction="Write root 1's ms1 string on paper, then press Enter.")
        walk, pane = self.walk(page)
        self.assertTrue(walk.answer(page))
        self.assertEqual(walk.ms1["root 1"], MS1)
        self.assertNotIn("root 1", walk.plates)

    def test_T1_b9_types_the_scanned_ms1_string(self):
        screen = ["Check root 1 from its backup",
                  "Scan the ms1 QR on root 1's page, or type its 24 words from the page, not memory."]
        pane = MohPane(screen)
        walk = journey.Walk(pane, tempfile.mkdtemp())
        walk.plates["root 1"], walk.ms1["root 1"] = " ".join(WORDS24), MS1

        class Done(MohPane):
            def lines(self):
                return ["Checked: root 1's backup page matches. It restores seed B and seed C."] if self.pastes else self.screen

        walk.pane = pane = Done(screen)
        self.assertTrue(walk.answer(screen))
        self.assertEqual((pane.pastes, pane.sent), ([MS1 + "\n"], ["Enter"]))

    def test_T1_b9_hand_copy_types_the_form_that_was_copied(self):
        for instruction, want in (("Type seed C's 24 words from your paper, not memory.", " ".join(WORDS24)),
                                  ("Type seed C's ms1 string from your paper, not memory.", MS1)):
            screen = ["Check seed C from its backup", instruction]

            class Done(MohPane):
                def lines(self):
                    return ["Checked: seed C's paper copy matches. It restores seed C, Liz's key."] if self.pastes else self.screen

            pane = Done(screen)
            walk = journey.Walk(pane, tempfile.mkdtemp())
            walk.plates["seed C"], walk.ms1["seed C"] = " ".join(WORDS24), MS1
            walk.answer(screen)
            self.assertEqual(pane.pastes, [want + "\n"])

    def test_T1_b9c_b10_b11_b12_b13_take_enter(self):
        for screen in (["Checked: seed C's backup page matches.", "Press Enter to go on."],
                       ["Seed B fingerprint: 7c1e2a90.",
                        "Scan this QR with Brian's signing device. Check it shows fingerprint 7c1e2a90, then press Enter."],
                       ["Seed C fingerprint: 99aa00bb.",
                        "If Liz's signing device is here, scan this QR with it, then press Enter. Otherwise press l."],
                       ["Also show one recovery sheet with every seed, to photograph or print? Press Enter for no, or type sheet."],
                       ["Every seed backup is made and checked. Press Enter to deliver the wallet to the desktop."]):
            walk, pane = self.walk(screen)
            self.assertTrue(walk.answer(screen), screen)
            self.assertEqual((pane.pastes, pane.sent), ([], ["Enter"]), screen)

    def test_T1_qr_screens_b10_b11_never_get_the_viewer_escape(self):
        for screen in (["Seed B fingerprint: 7c1e2a90.", "\u2588\u2580\u2580\u2580\u2580\u2580\u2588",
                        "Scan this QR with Brian's signing device. Check it shows fingerprint 7c1e2a90, then press Enter."],):
            walk, pane = self.walk(screen)
            self.assertTrue(walk.answer(screen))
            self.assertEqual(pane.sent, ["Enter"])

    def test_T1_b3w_keeps_the_approved_locks(self):
        for screen in (["Approval is 900 blocks old. To count locks from today, type stop and approve again. Else type KEEP APPROVED LOCKS."],
                       ["Lock at block 301300 is open or opens within 144 blocks. Too soon? Type stop, else KEEP APPROVED LOCKS."]):
            walk, pane = self.walk(screen)
            self.assertTrue(walk.answer(screen))
            self.assertEqual(pane.pastes, ["KEEP APPROVED LOCKS"])

    def test_T1_kit_files_come_from_b2_not_an_inventory(self):
        walk, _ = self.walk([])
        walk.owners = {"root 1": "Brian", "seed C": "Liz"}
        walk.plates = {"root 1": "r words", "seed C": "c words"}
        out = Path(tempfile.mkdtemp())
        walk.kit_files(out)
        self.assertEqual((out / "Brian-kit.txt").read_text(), "kit Brian's kit\nroot 1\tr words\n")
        self.assertEqual((out / "Liz-kit.txt").read_text(), "kit Liz's kit\nseed C\tc words\n")


PAGE_HTML = (
    "<!DOCTYPE html>\n<html><body><h1>WALLET RESTORE PAGE</h1>\n"
    "<div><h2>Code 1 of 3: Wallet birth</h2>\n<svg></svg>\n<pre>wallet birth: signet 301234 2026-12-14 Brian &amp; Liz</pre>\n</div>\n"
    "<div><h2>Code 2 of 3: Wallet card, part 1 of 1</h2>\n<svg></svg>\n<pre>mr1qqqq</pre>\n</div>\n"
    "<div><h2>Code 3 of 3: Seat check B</h2>\n<svg></svg>\n<pre>sc:abc-def</pre>\n</div>\n</body></html>\n"
)


class KitPageTests(unittest.TestCase):
    def test_T17_kit_page_strings_are_read_in_code_order_and_unescaped(self):
        self.assertEqual(
            gui.page_strings(PAGE_HTML),
            ["wallet birth: signet 301234 2026-12-14 Brian & Liz", "mr1qqqq", "sc:abc-def"],
        )

    def test_T17_a_page_with_a_missing_code_is_refused(self):
        broken = PAGE_HTML.replace("<h2>Code 2 of 3: Wallet card, part 1 of 1</h2>", "<h2>Code 3 of 3: Wallet card</h2>")
        with self.assertRaises(AssertionError):
            gui.page_strings(broken)


class ResultCheckTests(unittest.TestCase):
    """rw#330 (W-A8-1): the desktop shows the sitting's result check on every import, also one delivered
    on this computer, and the Kits page (A10) opens only after the holder presses it (journeys red on
    rw main b71558a2, runs 49630217400 and 49630222300)."""

    CHECK = "0123 4567 89ab cdef"

    class Node:
        def __init__(self, name, action=None):
            self.name = name
            self.action = action

        def get_name(self):
            return self.name

        def do_action(self, _n):
            self.action()
            return True

    def desktop(self, shown_check, scrolls_before_shown=0):
        """A Desktop whose A8 page shows `shown_check` after `scrolls_before_shown` scrolls."""
        desk = gui.Desktop.__new__(gui.Desktop)
        desk.pressed = []
        desk.scrolls = 0
        desk.page = "a8"

        def press_matches():
            desk.pressed.append("The result check matches")
            desk.page = "a10"

        def find(text, roles=None):
            t = text.lower()
            if desk.page == "a10":
                names = [self.Node("Show wallet restore page")]
            elif desk.scrolls >= scrolls_before_shown:
                names = [self.Node(f"Result check: {shown_check}"), self.Node("The result check matches", press_matches)]
            else:
                names = []
            return [n for n in names if t in n.name.lower()]

        def scroll(button="5", clicks=12):
            if (button, clicks) == ("5", 4):
                desk.scrolls += 1

        desk.find = find
        desk.scroll = scroll
        desk.press = lambda text: [n for n in find(text) if n.do_action(0)]
        return desk

    def test_accept_checks_the_entire_value_before_kits(self):
        for index in (0, -1):
            changed = list(self.CHECK)
            changed[index] = "0" if changed[index] != "0" else "1"
            desk = self.desktop("".join(changed))
            with patch.object(desk, "wait", side_effect=AssertionError("premature Kits")):
                with self.assertRaisesRegex(AssertionError, "differs from"):
                    desk.accept(self.CHECK)
            self.assertEqual(desk.pressed, [])
        desk = self.desktop(self.CHECK)
        desk.accept(self.CHECK)
        self.assertEqual(desk.pressed, ["The result check matches"])
        self.assertEqual(desk.page, "a10")

    def test_rw_journey_1215_a8_matching_result_check_is_pressed_then_kits_opens(self):
        desk = self.desktop(self.CHECK)
        desk.confirm_result_check(self.CHECK)
        self.assertEqual(desk.pressed, ["The result check matches"])
        desk.wait(lambda: desk.find("Show wallet restore page", ("button",)), "the Kits page (A10)", 2)

    def test_rw_journey_1215_a8_differing_result_check_is_never_pressed(self):
        desk = self.desktop("ffff ffff ffff ffff")
        with self.assertRaises(AssertionError):
            desk.confirm_result_check(self.CHECK)
        self.assertEqual(desk.pressed, [])

    def test_rw_journey_1215_a8_result_check_below_the_fold_is_scrolled_to(self):
        desk = self.desktop(self.CHECK, scrolls_before_shown=3)
        with patch.object(gui.time, "sleep"):
            desk.confirm_result_check(self.CHECK, timeout=1)
        self.assertEqual(desk.pressed, ["The result check matches"])
        self.assertGreaterEqual(desk.scrolls, 3)


    def test_result_button_waits_for_a_nonempty_label(self):
        for early in ([], [self.Node("Result check: ")]):
            desk = self.desktop(self.CHECK)
            find = desk.find
            pending = [early]

            def delayed(text, roles=None):
                if text == "Result check: " and pending:
                    return pending.pop()
                return find(text, roles)

            desk.find = delayed
            with patch.object(gui.time, "sleep"):
                desk.confirm_result_check(self.CHECK, timeout=1)
            self.assertEqual(desk.pressed, ["The result check matches"])

    def test_result_check_conflict_is_never_accepted(self):
        desk = self.desktop(self.CHECK)
        find = desk.find
        desk.find = lambda text, roles=None: find(text, roles) + (
            [self.Node("Result check: ffff ffff ffff ffff")] if text == "Result check: " else []
        )
        with self.assertRaisesRegex(AssertionError, "differs from"):
            desk.confirm_result_check(self.CHECK)
        self.assertEqual(desk.pressed, [])


class WalletPageLineTests(unittest.TestCase):
    def test_rw_journey_1215_wallet_page_waits_for_the_receive_line_rw330_shows(self):
        """rw#330 (W-RCV-1): on the wallet page of a wallet this window made, E18 shows "Receive turns on
        ..." (E18_RECEIVE_LINE), no longer E18_LINE (that one stays on A9). Run 49639312314, skip-check."""
        import re

        root = Path(__file__).resolve().parent.parent
        k2 = (root / "crates/refugium-view/src/create/k2.rs").read_text()
        self.assertIn(
            "pub const E18_RECEIVE_LINE: &str = refugium_words::create::RECEIVE_AFTER_KIT_CHECK;", k2
        )
        words = (root / "crates/refugium-words/src/create.rs").read_text()
        rust = re.search(r'pub const RECEIVE_AFTER_KIT_CHECK: &str =\s*"([^"]+)";', words).group(1)
        src = (Path(__file__).with_name("visible_wallet_journey.py")).read_text()
        self.assertIn(f'E18_RECEIVE_LINE = "{rust}"', src)
        self.assertIn('d.wait(lambda: d.find(E18_RECEIVE_LINE), "E18\'s line on the wallet page")', src)


class RepaintPane(journey.Pane):
    """mr-sitting's terminal while it repaints: every frame clears the screen, draws the body and
    ends with the key line on the bottom row. After the first Enter the helper repaints the same
    screen `repaints` times (its step list changes), then shows the last screen."""

    FOOTER = "Enter  Continue    Esc  All steps"
    PROMPT = ["Seed passphrase choice recorded", "no passphrase: seed C has none", "press Enter to go on"]
    LAST = ["Keep this screen open until the desktop shows the wallet"]

    def __init__(self, repaints):
        self.repaints = repaints
        self.enters = 0
        self.captures = []

    def shot(self, body, footer):
        return "\n".join(body + [""] * (6 - len(body)) + [footer]) + "\n"

    def run(self, *args, **kwargs):
        if args[0] == "list-panes":
            return b"0\n"
        if self.captures:
            screen = self.captures.pop(0)
        else:
            screen = self.shot(self.LAST if self.enters else self.PROMPT, self.FOOTER)
        alternate = "1\n" if args[0] == "display-message" else ""
        return (alternate + screen).encode()

    def keys(self, k):
        self.enters += 1
        if self.enters == 1:
            whole = self.shot(self.PROMPT, self.FOOTER)
            frame = [self.shot([], ""), self.shot(self.PROMPT[:1], ""), whole, whole]
            self.captures = frame * self.repaints


class RepaintTests(unittest.TestCase):
    def test_paste_echo_is_not_a_second_prompt(self):
        for prompt in ("Type sealed when the bag is sealed", "To go on, type KEEP APPROVED LOCKS"):
            pane = KeyPane([prompt])
            pane.exited = lambda: False
            pane.lines = lambda: [prompt, *pane.pastes]
            walk = journey.Walk(pane, tempfile.mkdtemp())
            with patch.object(journey.time, "monotonic", side_effect=iter(range(500))), patch.object(journey.time, "sleep"):
                with self.assertRaisesRegex(RuntimeError, "did not advance"):
                    walk.go(limit=100)
            self.assertEqual(pane.sent, ["Enter"])
            self.assertEqual(len(pane.pastes), 1)

    def test_no_second_enter_when_the_first_is_lost(self):
        pane = RepaintPane(repaints=0)
        pane.lines = lambda: list(pane.PROMPT)
        pane.exited = lambda: False
        walk = journey.Walk(pane, tempfile.mkdtemp())
        with patch.object(journey.time, "monotonic", side_effect=iter(range(500))), patch.object(journey.time, "sleep"):
            with self.assertRaisesRegex(RuntimeError, "did not advance"):
                walk.go(limit=100)
        self.assertEqual(pane.enters, 1)

    def test_rw_nightly_1222_a_repaint_is_not_a_new_screen(self):
        """One prompt, one answer: a half-drawn frame of the answered screen is not a new screen."""
        pane = RepaintPane(repaints=8)
        walk = journey.Walk(pane, tempfile.mkdtemp())
        self.assertEqual(walk.go(limit=30), "done")
        self.assertEqual(pane.enters, 2, "one Enter for the prompt, one for the last screen")


if __name__ == "__main__":
    unittest.main()
