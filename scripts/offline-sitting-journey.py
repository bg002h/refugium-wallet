#!/usr/bin/env python3
"""Drive a fresh signet sitting on a real pty (approval route -2, SI-1 to SI-10) and a desktop import.

Usage: offline-sitting-journey.py /path/to/paired/linux/bin [brian-liz|ab] [--gui] [--spend-kits]
       [--visible-wallet | --visible-wallet-mature] [--drill-dir DIR]
       offline-sitting-journey.py /path/to/bin issue --layout root|independent|example [--drill-dir DIR]
(`issue` and `ab` need an existing, empty private $XDG_RUNTIME_DIR; --drill-dir is required for root and independent.
It starts the W3 issue case or the example case, walks one sitting, and writes <Owner>-kit.txt and
the holder seed files after the desktop shows the wallet.)
Requires cargo-nextest, tmux, Xvfb, xauth, xdotool, ImageMagick and pexpect.
Only disposable test secrets are used. Every backup is made and read back (no skip): the
driver types back, from the screen, what a holder would copy from paper.
`brian-liz --gui` drives the real wallet window; `ab` walks the interrupt sitting and the
two fresh sittings of the Rust case fresh_root_wallets_same_window (PD-3) through the pty
terminal of ci/fresh-recovery/wallet_surface/terminal.py (REFUGIUM_TERMINAL=pty).
"""

import argparse
import json
import os
import re
import secrets
import shutil
import subprocess as sp
import tempfile
import time
from contextlib import ExitStack
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
RAIL = re.compile(r"^.{0,22}│ ?")
FOOTER = "Enter  Continue"
# B8's page (SPEC 3.2): the title, the numbered words in four columns, the ms1 string in groups of four.
PAGE_TITLE = re.compile(r"^(?:ROOT (\d+)|SEED ([A-Z])): ")
MS1_GROUPS = re.compile(r"^(?:[0-9a-z]{4} )*[0-9a-z]{1,4}$")
# B2's list: one backup per entry, "root 1's, for Brian;".
B2_ENTRY = re.compile(r"(root \d+|seed [A-Z])'s,\s+for\s+([^;.]+?)[;.]")
WORDS_LINE = re.compile(r"^(?:\s*\d{1,2} [a-z]+)+\s*$")
KIT_ITEM = re.compile(r"^(?P<kit>[^·]+?) · (?P<label>.+)$")


def executable(name, store_glob):
    found = shutil.which(name) or next(Path("/nix/store").glob(store_glob), None)
    if not found:
        raise RuntimeError(f"{name} is required")
    return str(found)


def plate_matches(key, label):
    """Whether the inventory label names the plate recorded under `key`: "root 1" and "seed C"
    are prefixes of their labels; the phone wallet's plate is titled "Phone wallet seed (Alice),
    from seed B" on screen and "Phone wallet seed plate (HOT SEED L)" in the inventory."""
    key, label = key.lower(), label.lower()
    return label.startswith(key) or (
        key.startswith("phone wallet") and label.startswith("phone wallet")
    )


class Interrupted(Exception):
    pass


class Done(Exception):
    pass


class Pane:
    """The tmux session `walk` holding mr-sitting's terminal."""

    def __init__(self, socket):
        self.tm = ["tmux", "-S", str(socket)]

    def run(self, *args, **kwargs):
        return sp.check_output(self.tm + list(args), **kwargs)

    def keys(self, k):
        self.run("send-keys", "-t", "walk", k)
        time.sleep(0.18)

    def paste(self, text):
        self.run("load-buffer", "-", input=text.encode())
        self.run("paste-buffer", "-d", "-t", "walk")
        time.sleep(0.12)

    def raw(self):
        """The screen between two frames. mr-sitting starts each frame by clearing the screen and
        draws the key line, on the bottom row, last: on its (alternate) screen a blank bottom row,
        or a screen still changing, is a half-drawn frame. Read as a new screen it gets the same
        prompt answered again (rw nightly 12-22). After 2 s the screen is taken as it is."""
        end = time.monotonic() + 2
        before = None
        while True:
            alternate, _, screen = self.run(
                "display-message", "-p", "-t", "walk", "#{alternate_on}", ";",
                "capture-pane", "-p", "-J", "-t", "walk",
            ).decode().partition("\n")
            bottom = screen.removesuffix("\n").rpartition("\n")[2]
            if alternate != "1" or (bottom.strip() and screen == before) or time.monotonic() >= end:
                return screen
            before = screen
            time.sleep(0.02)

    def lines(self):
        """The visible screen without the step rail, borders and blank lines."""
        out = []
        for line in self.raw().splitlines():
            if line[:1] in ("│", "┌", "└"):  # the input box: what is being typed, not a prompt
                continue
            line = RAIL.sub("", line).strip()
            if line and not re.fullmatch(r"[│─┌└┐┘ ]*", line):
                out.append(line)
        return out

    def exited(self):
        try:
            state = self.run(
                "list-panes", "-t", "walk", "-F", "#{pane_dead}", stderr=sp.DEVNULL
            ).decode()
        except sp.CalledProcessError:
            return True
        return state.strip() == "1"


class Walk:
    """One sitting: answers each prompt the way a holder would, and records what it typed."""

    def __init__(self, pane, work, interrupt_at=None, desktop_ready=None, *, reject_lock_warning=False,
                 form="page", hand_ms1=False):
        self.pane = pane
        self.work = Path(work)
        self.interrupt_at = interrupt_at
        self.desktop_ready = desktop_ready
        self.reject_lock_warning = reject_lock_warning
        self.rolls = secrets.choice
        self.items = {}  # label -> typed string, in inventory order
        self.kits = {}  # kit name -> [labels]
        self.plates = {}  # "root 1" / "seed C" -> typed phrase
        self.ms1 = {}  # "root 1" / "seed C" -> ms1 string read from B8's page
        self.owners = {}  # "root 1" / "seed C" -> the person B2 names
        self.form = form  # B7: "page" (Enter) or "hand"
        self.hand_ms1 = hand_ms1  # B7h: copy the ms1 string, not the words
        self.viewer_esc_sent = False
        self.last_plate = None
        self.shown = None  # the label of the public item on screen
        self.identity = None
        self.saw_skip = False
        self.log = []

    def fail(self, why):
        shown = "\n".join(self.pane.lines()[-14:])
        raise RuntimeError(f"{why}\n--- screen ---\n{shown}")

    def note_b2(self, text):
        """B2 names every secret backup and its holder: keep them for the kit files."""
        for what, who in B2_ENTRY.findall(" ".join(text.split())):
            self.owners.setdefault(what, who.strip())

    def record_page(self, lines):
        """B8's page (SPEC 3.2): title, numbered words (when shown) and ms1 groups (when shown)."""
        if any("Make this window larger" in l for l in lines):
            self.fail("the window is too small for the whole backup page")
        title = next((m for l in lines if (m := PAGE_TITLE.match(l))), None)
        if title is None:
            self.fail("no backup page title on screen")
        key = f"root {title[1]}" if title[1] else f"seed {title[2]}"
        numbered = {}
        for l in lines:
            if WORDS_LINE.match(l):
                numbered.update({int(n): w for n, w in re.findall(r"(\d{1,2}) ([a-z]+)", l)})
        if numbered:
            if sorted(numbered) not in (list(range(1, 13)), list(range(1, 25))):
                self.fail(f"cannot read the seed words ({len(numbered)})")
            self.plates[key] = " ".join(numbered[n] for n in sorted(numbered))
        first = next((i for i, l in enumerate(lines) if l.startswith("ms1") and MS1_GROUPS.match(l)), None)
        if first is not None:
            groups = []
            for l in lines[first:]:
                if not MS1_GROUPS.match(l):
                    break
                groups.append(l.replace(" ", ""))
            self.ms1[key] = "".join(groups)
        if key not in self.plates and key not in self.ms1:
            self.fail("the backup page shows neither the words nor the ms1 string")
        self.last_plate = key

    def read_inventory(self, lines):
        start = next(i for i, l in enumerate(lines) if l.startswith("This wallet needs"))
        want = int(re.match(r"This wallet needs (\d+) backups", lines[start])[1])
        kits = {}
        for l in lines[start + 1 :]:
            m = KIT_ITEM.match(l)
            if not m or l.startswith(("Make ", "Also ")):
                break
            kits.setdefault(m["kit"], []).append(m["label"])
        # A screen caught while it is still being drawn lists fewer backups than it announces:
        # read it again on the next poll.
        if sum(len(v) for v in kits.values()) == want:
            self.kits = kits

    def record_plate(self, lines):
        title = next(
            l for i, l in enumerate(lines) if i and lines[i - 1] == "Record the seed backup"
        )
        grid = [l for l in lines if WORDS_LINE.match(l)]
        words = [w for l in grid for _, w in re.findall(r"(\d{1,2}) ([a-z]+)", l)]
        if len(words) not in (12, 24):
            self.fail(f"cannot read the seed words ({len(words)})")
        key = "root " + re.search(r"Root (\d+)", title)[1] if title.startswith("Root") else (
            "seed " + re.search(r"Seed ([A-Z])", title)[1]
            if title.startswith("Seed")
            else title
        )
        self.plates[key] = " ".join(words)
        self.last_plate = key

    def triggers(self):
        """(regex, handler) pairs. The newest prompt on screen (the last match) is answered."""
        p = self.pane

        def enter(_t):
            p.keys("Enter")

        def skip(t):
            self.saw_skip = True
            self.note_b2(t)
            p.keys("Enter")

        def start(t):
            # B2 on a network with no SI-SKIP question: the list, then Enter.
            self.note_b2(t)
            if "Type skip to skip them" not in t:
                p.keys("Enter")

        def keep(_t):
            if self.reject_lock_warning:
                raise RuntimeError("unexpected lock warning in the mature-payment drill")
            p.paste("KEEP APPROVED LOCKS")
            p.keys("Enter")

        def dice(t):
            if "Hand-checkable dice" in t:
                # B5: the next screen follows the last roll at once, so type exactly the rolls
                # that reach the bits the screen asks for, and no more (a spare roll would be a
                # key press on the next screen).
                need = int(re.search(r"(\d+) bits are needed", t)[1])
                rolls, bits = "", 0
                while bits < need:
                    roll = self.rolls("123456")
                    rolls += roll
                    bits += 1 if roll in "56" else 2
                p.paste(rolls)
                time.sleep(0.5)
            elif "Dice entry complete" not in t:
                p.paste("".join(self.rolls("123456") for _ in range(230)))
                time.sleep(0.5)

        def b7(_t):
            if self.form == "hand":
                p.paste("hand")
            p.keys("Enter")

        def b7h(_t):
            if self.hand_ms1:
                p.paste("ms1")
            p.keys("Enter")

        def page(t):
            self.record_page(t.splitlines())
            if self.interrupt_at == "secret":
                (self.work / "interrupt").write_text("1")
                raise Interrupted
            p.keys("Enter")

        def checked_form(t):
            # B9: the instruction names the backup; a page is read by its ms1 string (the scanner
            # sends it), a hand copy by the form that was copied (B7h).
            named = re.findall(r"(root \d+|seed [A-Z])'s (?:page|24 words|12 words|ms1 string)", t)
            key = named[-1] if named else None
            if key not in self.plates:
                self.fail(f"asked to check {key}'s backup, which was never shown on screen")
            words_wanted = bool(re.search(r"Type (?:root \d+|seed [A-Z])'s (?:24|12) words from your paper", t))
            p.paste((self.plates[key] if words_wanted else self.ms1[key]) + "\n")
            p.keys("Enter")
            end = time.monotonic() + 20
            while time.monotonic() < end and not re.search(
                r"Checked: |DID NOT|COULD NOT", "\n".join(p.lines())
            ):
                time.sleep(0.1)

        def no(_t):
            p.keys("n")

        def inventory(t):
            if not self.kits:
                self.read_inventory(t.splitlines())

        def shown(t):
            if "the ms1 string on paper under the title" in "\n".join(t.splitlines()[-3:]):
                self.record_plate(t.splitlines())
                if self.interrupt_at == "secret":
                    (self.work / "interrupt").write_text("1")
                    raise Interrupted
                p.keys("Enter")
                return
            m = re.search(r'make backup "(.+?)" for .+? now: (.+?)\. Press Enter when', t, re.S)
            if not m:
                self.fail("public backup line not readable")
            self.shown = m[1]
            self.items[m[1]] = " ".join(m[2].split())
            p.keys("Enter")

        def yes(t):
            # The question names the plate it asks about. If the record screen for that plate was
            # not seen (a stray Enter can step past it), answer n: mr-sitting shows it again.
            named = re.findall(r"is (seed [A-Z]|root \d+)'s plate", t)
            p.paste("y" if not named or named[-1] in self.plates else "n")
            p.keys("Enter")

        def typed(t):
            key = re.findall(r"(?i:check) (seed [A-Z]|root \d+)(?:'s plate| from its backup)", t)
            named = key[-1] if key else self.last_plate
            if named not in self.plates:
                self.fail(f"asked to type {named}'s plate, which was never shown on screen")
            p.paste(self.plates[named] + "\n")
            p.keys("Enter")
            # One prompt, one answer: the typed words keep the prompt on screen until the check
            # answers, and a second paste would land in the passphrase prompt.
            end = time.monotonic() + 20
            while time.monotonic() < end:
                if re.search(
                    r"MATCHED|its passphrase, as|DID NOT|COULD NOT", "\n".join(p.lines())
                ):
                    return
                time.sleep(0.1)
            self.fail(f"{named} was not checked within 20 s")

        def scanned(t):
            # The prompt names the item: type that one, not the last one an Enter screen showed.
            named = re.findall(r'type or scan the strings of "(.+?)" from this copy', t)
            label = named[-1] if named and named[-1] in self.items else self.shown
            p.paste(self.items[label])
            p.keys("Enter")
            # One prompt, one answer: the typed line keeps the prompt on screen until the check
            # answers, and a second answer would skip the next backup's screen (rw nightly 12-11).
            end = time.monotonic() + 20
            while time.monotonic() < end:
                if re.search(
                    re.escape(f"{label} is checked: it matches") + r"|DID NOT|COULD NOT",
                    "\n".join(p.lines()),
                ):
                    return
                time.sleep(0.1)
            self.fail(f"{label} was not checked within 20 s")

        def sealed(_t):
            p.paste("sealed")
            p.keys("Enter")

        def done(t):
            self.identity = re.search(
                r"Result check for the desktop: ([0-9a-f]{4} [0-9a-f]{4} [0-9a-f]{4} [0-9a-f]{4})", t
            )
            raise Done

        def F(rx):
            return rx.replace(" ", r"\s+")

        return [
            (r"Type skip to skip them, or press Enter to make and check every backup", skip),
            # D11 (T1): B3 shows the approval's height and date, and Enter confirms them.
            (F(r"Is this today's block height and date\? Press Enter if yes"), enter),
            (F(r"(?:type|else) KEEP APPROVED LOCKS"), keep),
            (F(r"Have paper or plates for \d+ backups ready"), start),
            (r"Press Enter for 1, or type 2, 3 or 4", enter),
            (F(r"Press Enter for dice, hand-checkable"), enter),
            (r"Roll to bits", dice),
            (F(r"Press Enter to make the seed backups\."), enter),
            (F(r"Make every seed backup (?:as a page on screen|on paper, by hand)\?"), b7),
            (F(r"Copy each backup's 24 words or its ms1 string\?"), b7h),
            (F(r"Photograph this page, (?:or press p to print it\. Then press Enter to check it|then press Enter to check the photo)\."), page),
            (F(r"(?:Write|Copy) .{0,12}(?:24 words|12 words|ms1 string) on paper, then press Enter\."), page),
            (F(r"Scan the ms1 QR(?:, not the words QR,)? on (?:root \d+|seed [A-Z])'s page"), checked_form),
            (F(r"Type (?:root \d+|seed [A-Z])'s (?:24 words|12 words|ms1 string) from your paper, not memory"), checked_form),
            (F(r"Check it shows fingerprint [0-9a-f]+, then press Enter"), enter),
            (F(r"type seed [A-Z]'s passphrase on it, then press Enter\. Otherwise press l"), enter),
            (F(r"scan this QR with it, then press Enter\. Otherwise press l"), enter),
            (F(r"Also show one recovery sheet with every seed"), enter),
            (r"Dice entry complete\. Press Enter to continue", enter),
            (r"Use a BIP39 passphrase with this seed\?", no),
            (r"This wallet needs \d+ backups", inventory),
            (r"\(y/n, Enter = n\)", enter),
            (r"Paper or steel\? Press Enter for paper", enter),
            (r"Press Enter when the backup is done", shown),
            (r"written correctly\? y = yes", yes),
            (r"type (?:it|its \d+ words)\s+from\s+the\s+(?:paper(?:\s+or\s+steel)?|steel),\s+not\s+from\s+memory", typed),
            (r"its passphrase, as .{0,40} types it to sign", enter),
            (r"Type seed [A-Z]'s passphrase again", enter),
            (r"type or scan the strings of", scanned),
            (r"Type sealed when the bag is sealed", sealed),
            (r"Type sheet to make it, or press Enter for no", self.sheet_ask),
            (r"Open \S+\.html in a local offline viewer[^\n]*(?:(?:\n(?!press Enter to go on|Enter the JPEG or PNG path)[^\n]+)*\npress Enter to go on)?", self.sheet_open),
            (r"Enter the JPEG or PNG path", self.sheet_photo),
            (r"Type the passphrase for (?:root \d+|key [A-Z]) \(empty for none; hidden\)", enter),
            (r"The sheet did not read back", self.sheet_failed),
            (r"Still needed: [^\n]*\. Matched \d+ seed", self.sheet_add_missing),
            (r"Still needed: recovery metadata part", self.sheet_rescan),
            (F(r"Press Enter to deliver the wallet(?: to the desktop)?\."), enter),
            (r"Keep this screen open until the desktop shows the wallet", done),
            (r"[Pp]ress Enter to go on|Press Enter to (check the wallet|continue)", enter),
        ]

    def latest_prompt(self, text):
        best = None
        for rx, fn in self.triggers():
            ends = [(m.end(), m.group()) for m in re.finditer(rx, text)]
            if ends and (best is None or ends[-1][0] > best[0]):
                best = (ends[-1][0], fn, ends[-1][1])
        return best

    def answer(self, lines):
        """Answer the newest prompt on screen; False when none is shown."""
        text = "\n".join(lines)
        # mr#314's KIT BACKUP viewer of a public hand copy opens before the paper prompt: Esc closes
        # it once (nothing is typed in it), then the normal capture and read-back follow. It is the
        # footer line of the record viewer or, when only the QR shows, its finder pattern.
        # B8's backup page and B10's and B11's QR screens draw QR codes on purpose: never that viewer.
        on_page = any(PAGE_TITLE.match(l) for l in lines) or bool(re.search(r"^Seed [A-Z] fingerprint: ", text, re.M))
        if not on_page and "creator recovery sheet" not in text.lower() and (
            re.search(r"^\[ previous record\s+\] next\s+Up/Down scroll", text, re.M) or "█▀▀▀▀▀█" in text
        ):
            if not self.viewer_esc_sent:
                self.viewer_esc_sent = True
                self.pane.keys("Escape")
                return True
            return False
        self.viewer_esc_sent = False
        # The inventory stays on screen under the prompts that follow it, so it is never the
        # newest prompt: read it whenever it is shown.
        if not self.kits and any(l.startswith("This wallet needs") for l in lines):
            self.read_inventory(lines)
        best = self.latest_prompt(text)
        if best is None:
            return False
        if os.environ.get("REFUGIUM_JOURNEY_TRACE"):
            with open(os.environ["REFUGIUM_JOURNEY_TRACE"], "a") as trace:
                trace.write(f"==== answered by {getattr(best[1], '__name__', best[1])}\n")
        try:
            best[1](text)
        except Interrupted:
            return "interrupted"
        except Done:
            return "done"
        return True

    def sheet_ask(self, _text):
        # SI-PHOTO: the recovery sheet is an extra copy; type sheet.
        self.pane.paste("sheet")
        self.pane.keys("Enter")

    def sheet_photo(self, _text):
        self.pane.paste(str(self.work / "creator.png"))
        if os.environ.get("REFUGIUM_JOURNEY_TRACE"):
            with open(os.environ["REFUGIUM_JOURNEY_TRACE"], "a") as trace:
                trace.write("==== typed photo path " + repr(os.stat(self.work / "creator.png")) + " " + repr(os.listdir(self.work)) + "\n")
        self.pane.keys("Enter")
        # The decode takes a while; the typed path stays on screen until it is taken.
        deadline = time.monotonic() + 180
        while time.monotonic() < deadline:
            screen = "\n".join(self.pane.lines())
            if "Enter the JPEG or PNG path" not in screen or re.search(
                r"Type the passphrase for|CREATOR SHEET|Still needed", screen
            ):
                break
            time.sleep(0.2)

    def sheet_rescan(self, text):
        # The photo decoder reads a scale-dependent subset of the dense QR codes, and the page
        # prints recovery metadata only as QR codes. Photograph the page again at another scale;
        # when a part still does not read, photograph that one code alone, as a holder would
        # photograph a code the whole-page photo missed.
        self.rescans = getattr(self, "rescans", 0) + 1
        if self.rescans > 8:
            self.fail("the recovery metadata did not read back at any scale")
        out = self.work / f"creator-{self.rescans}.png"
        want = re.findall(r"recovery metadata part(?:\(s\)|s)? ([\d, and]+) of (\d+)", text)
        if self.rescans > 2 and want:
            numbers, total = want[-1]
            densities = (600, 900, 450, 1200, 300, 750)
            density = densities[(self.rescans - 3) % len(densities)]
            page = self.work / "creator-part.html"
            page.write_text(self.part_page(int(re.findall(r"\d+", numbers)[0]), int(total)))
            self.rasterize(page, out, density)
        else:
            density = (800, 600)[(self.rescans - 1) % 2]
            self.rasterize(self.sheet_path, out, density)
        before = "\n".join(self.pane.lines())
        self.pane.keys("C-o")  # "Ctrl-O adds a photo"
        time.sleep(0.5)
        self.pane.paste(str(out))
        self.pane.keys("Enter")
        # The decode takes a while: wait for the collected list to change.
        deadline = time.monotonic() + 180
        while time.monotonic() < deadline:
            now = "\n".join(self.pane.lines())
            if now != before and not re.search(r"JPEG or PNG path|Add a photo|photo path", now):
                break
            time.sleep(0.3)
        time.sleep(2)
        self.pane.keys("Enter")

    def part_page(self, n, total):
        svg = re.search(r"<svg.*?</svg>", self.sheet_path.read_text(), re.S)[0]
        for m in re.finditer(r"<g transform=.translate\(([\d.]+),([\d.]+)\).>(.*?)</g>", svg, re.S):
            if f">Recovery data {n}/{total}<" in m[3]:
                x, y = float(m[1]), float(m[2])
                w = int(re.search(r"<rect width=.(\d+).", m[3])[1])
                box = f"{x - 3} {y - 3} {w + 6} {w + 11}"
                return (f"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{box}\">"
                        f"<rect x=\"{x - 3}\" y=\"{y - 3}\" width=\"{w + 6}\" height=\"{w + 11}\" fill=\"white\"/>"
                        f"<g fill=\"black\" font-family=\"monospace\">{m[0]}</g></svg>")
        self.fail(f"the printed page holds no Recovery data {n}/{total}")

    def sheet_add_missing(self, text):
        # The photo decoder (rqrr) reads a scale-dependent subset of a dense sheet. The screen
        # says what is still needed and asks for more scans: type that record from the printed
        # page, as a holder with a damaged QR would, then a blank line checks every record.
        needed = re.findall(r"Still needed: ([^\n]*?)\. Matched", text)[-1]
        if "recovery metadata" in needed:
            return self.sheet_rescan(text)
        page = re.sub(r"<[^>]*>", "\n", self.sheet_path.read_text())
        for name in re.split(r", | and ", needed):
            m = re.search(re.escape(name) + r" · [^\n]*\n\s*(ms1[0-9a-z]+)", page)
            if not m:
                self.fail(f"the printed page holds no record for {name}")
            self.pane.paste(m[1] + "\n")
        self.pane.keys("Enter")

    def sheet_failed(self, _text):
        self.fail("the recovery sheet did not read back")

    def sheet_open(self, text):
        # "Open <path> in a local offline viewer ...": rasterize the page as a photo would show it.
        m = re.findall(r"Open (\S+\.html) in a local offline viewer", text)
        # The helper deletes its page once the sheet is read: keep a copy for later scans.
        self.sheet_path = self.work / "creator-recovery.html"
        shutil.copy(Path(m[-1]), self.sheet_path)
        self.rasterize(self.sheet_path, self.work / "creator.png")
        if os.environ.get("REFUGIUM_JOURNEY_TRACE"):
            shutil.copy(self.sheet_path, os.environ["REFUGIUM_JOURNEY_TRACE"] + ".html")
        self.pane.keys("Enter")

    @staticmethod
    def rasterize(html, out, density=450):
        text = html.read_text()
        svg = re.search(r"<svg.*?</svg>", text, re.S)
        if not svg:
            raise RuntimeError("the sheet page holds no SVG")
        svg_file = out.with_suffix(".svg")
        svg_file.write_text(svg[0])
        sp.run(
            ["magick", "-background", "white", "-density", str(density), str(svg_file),
             "-bordercolor", "white", "-border", "40", str(out)],
            check=True,
        )

    def go(self, limit=900):
        deadline = time.monotonic() + limit
        previous = None
        traced = None
        answered = {}
        idle = time.monotonic()
        while time.monotonic() < deadline:
            lines = self.pane.lines()
            if self.pane.exited():
                break
            if any(bad in " ".join(lines) for bad in ("DID NOT MATCH", "COULD NOT READ", "could not be prepared")):
                self.fail("a backup did not read back")
            key = "\n".join(lines)
            if os.environ.get("REFUGIUM_JOURNEY_TRACE") and key != traced:
                traced = key
                with open(os.environ["REFUGIUM_JOURNEY_TRACE"], "a") as trace:
                    trace.write("==== screen\n" + key + "\n")
            if key == previous:
                time.sleep(0.15)
                continue
            result = self.answer(lines)
            if result:
                answered[key] = answered.get(key, 0) + 1
                if answered[key] > 5:
                    self.fail("the same screen was answered five times without moving on")
            if result == "interrupted":
                return "interrupted"
            if result == "done":
                if self.desktop_ready is not None:
                    self.desktop_ready()
                self.pane.keys("Enter")
                return "done"
            if result:
                idle = time.monotonic()
                # Wait for the screen to move on before the next decision (one prompt, one answer).
                previous = key
                prompt = self.latest_prompt(key)
                # A pasted answer echoed under a live prompt is not a transition.
                pasted = prompt and prompt[1].__name__ in ("keep", "sealed", "sheet_add_missing")
                gone = time.monotonic() + (20 if pasted else 6)
                while time.monotonic() < gone:
                    current = "\n".join(self.pane.lines())
                    if current != key:
                        if not pasted:
                            break
                        following = self.latest_prompt(current)
                        if following and following[2] != prompt[2]:
                            break
                        if any(bad in current for bad in ("DID NOT MATCH", "COULD NOT READ", "could not be prepared")):
                            self.fail("a backup did not read back")
                    time.sleep(0.12)
                else:
                    self.fail("the screen did not advance after one answer")
                previous = None
            else:
                if time.monotonic() - idle > 30:
                    self.fail("no known prompt on screen for 30 seconds")
                time.sleep(0.15)
        self.fail("the sitting did not reach its end")

    def kit_files(self, directory, person_dirs=True):
        """Write <Name>-kit.txt per kit (kit name, then label TAB typed string per item)."""
        if not self.kits and self.owners:
            # The owner-heir route has no inventory: B2's list says whose backup each is.
            for what, who in self.owners.items():
                self.kits.setdefault(f"{who}'s kit", []).append(what)
        for kit, labels in self.kits.items():
            name = kit.split("'")[0]
            rows = [f"kit {kit}"]
            for label in labels:
                if label in self.items:
                    rows.append(f"{label}\t{self.items[label]}")
                else:
                    key = next(
                        (k for k in self.plates if plate_matches(k, label)), None
                    )
                    if key:
                        rows.append(f"{label}\t{self.plates[key]}")
            path = Path(directory) / f"{name}-kit.txt"
            path.write_text("\n".join(rows) + "\n")
            path.chmod(0o600)


def start_x(work, env, cleanup):
    xvfb = executable("Xvfb", "*-xorg-server-*/bin/Xvfb")
    xdotool = executable("xdotool", "*-xdotool-*/bin/xdotool")
    n = next(
        i
        for i in range(520, 900)
        if not Path(f"/tmp/.X{i}-lock").exists() and not Path(f"/tmp/.X11-unix/X{i}").exists()
    )
    display = f":{n}"
    auth = work / "auth"
    auth.touch(mode=0o600)
    sp.check_output(["xauth", "-f", auth, "add", display, ".", secrets.token_hex(16)])
    proc = sp.Popen(
        [xvfb, display, "-auth", auth, "-screen", "0", "2800x1700x24", "-nolisten", "tcp"],
        env=env, stdout=sp.DEVNULL, stderr=sp.DEVNULL,
    )

    def stop():
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except sp.TimeoutExpired:
            proc.kill()
            proc.wait()

    cleanup.callback(stop)
    xenv = dict(env, DISPLAY=display, XAUTHORITY=str(auth), WINIT_UNIX_BACKEND="x11",
                LIBGL_ALWAYS_SOFTWARE="1")
    xenv.pop("WAYLAND_DISPLAY", None)
    return xvfb, xdotool, xenv


def note_best_effort():
    """Q-MEM: the PTY drivers run mr-sitting with --best-effort-memory; say so before any PASS."""
    import resource

    hard = resource.getrlimit(resource.RLIMIT_MEMLOCK)[1]
    shown = "unlimited" if hard == resource.RLIM_INFINITY else f"{hard // 1024} KiB"
    print(f"NOTE PTY sitting ran --best-effort-memory (RLIMIT_MEMLOCK {shown})", flush=True)


def run_brian_liz(work, binaries, cleanup, spend_kits, visible_wallet, mature=False, skip_check=False):
    env = dict(os.environ, REFUGIUM_OFFLINE_JOURNEY=str(work), REFUGIUM_JOURNEY_LAYOUT="brian-liz")
    driver = ["cargo", "nextest", "run", "--locked", "-p", "refugium-view", "--test", "w2_sitting",
              "--run-ignored", "only", "-E", "test(offline_sitting_journey)"]
    if executable_driver := env.get("REFUGIUM_JOURNEY_TEST_BINARY"):
        driver = [executable_driver, "--ignored", "--exact", "offline_sitting_journey"]
    xvfb, xdotool, xenv = start_x(work, env, cleanup)
    from offline_sitting_gui import Desktop

    # The mature drill runs on a private regtest chain. The owner-heir preset fixes the heir's
    # lock at block 1,260,000 (A3 passes step 3 by): the drill takes it as Brian does and its
    # spending restore climbs to it (visible_wallet_journey.Core.mine).
    network = "regtest" if mature else "signet"
    window = Desktop(work, binaries, xenv, xdotool, cleanup, network=network)
    window.begin()
    (approval,) = work.glob("refugium-approval-*.json")
    doc = json.loads(approval.read_text())
    assert doc["network"] == network and doc["format"] == "refugium-offline-sitting-3"
    assert not list(work.glob("*closing*")) and not list(work.glob("*result*"))
    gui_args = json.loads((work / "helper-args.json").read_text())
    assert Path(gui_args[gui_args.index("--plan") + 1]).samefile(approval)
    socket = work / "tmux"
    cleanup.callback(
        lambda: sp.run(["tmux", "-S", str(socket), "kill-server"], check=False,
                       stdout=sp.DEVNULL, stderr=sp.DEVNULL)
    )
    for _ in range(100):
        if socket.exists():
            break
        time.sleep(0.1)
    pane = Pane(socket)
    pane.run("set", "status", "off")
    pane.run("set", "remain-on-exit", "on")

    def desktop_shows_wallet():
        window.accept(walk.identity.group(1))
        if not (visible_wallet or mature):
            # The visible-wallet creation walk does A10's K1 to K3 itself, then Continue.
            window.kits_continue()

    walk = Walk(pane, work, desktop_ready=desktop_shows_wallet, reject_lock_warning=mature)
    note_best_effort()
    assert walk.go() == "done"
    assert walk.saw_skip, "the SI-SKIP line was not shown"
    assert walk.identity, "SI-10 did not print the result check"
    (work / "offline-comparison.txt").write_text(walk.identity[1])
    walk.kit_files(work)
    assert list(work.glob("refugium-result-*.json"))
    if skip_check:
        from visible_wallet_journey import skip_check_journey

        # The second creation run (T3): "Skip the check" leaves Receive off with E18's line.
        skip_check_journey(window, work)
        return
    if visible_wallet or mature:
        from visible_wallet_journey import journeys

        journeys(window, work, binaries, xvfb, xdotool, mature=mature)
        return
    sp.run(driver, cwd=REPO, env=env, check=True)
    if spend_kits:
        sp.run([os.sys.executable, str(REPO / "ci/fresh-recovery/wallet_surface/kit_spend.py"),
                str(work)], env=env, check=True)
    assert (work / "reopen-wallet").is_file(), "the desktop test did not reopen the saved GUI wallet"
    print("brian-liz: every backup read back; the saved GUI wallet reloaded and matched the minted card and digest.")


def next_sitting(runtime, pane, proc):
    """Wait until the case has started a sitting whose pane can be read."""
    for _ in range(1200):
        if (runtime / "tmux").exists() and not pane.exited():
            try:
                pane.raw()
                return
            except sp.CalledProcessError:
                pass
        if proc.poll() is not None:
            raise RuntimeError("the Rust case ended before its next sitting")
        time.sleep(0.25)
    raise RuntimeError(f"no sitting appeared; runtime {sorted(x.name for x in runtime.iterdir())}")


def wait_status(runtime, pane, want):
    # The Rust case of `ab` removes terminal-status as soon as it sees it (before the next sitting),
    # so the pane being dead is the end this driver trusts; the status file is read when it is there.
    for _ in range(600):
        status = runtime / "terminal-status"
        if status.exists():
            got = status.read_text()
            assert got in want, f"terminal status {got!r}"
            return got
        dead = sp.run(["tmux", "-S", str(runtime / "tmux"), "list-panes", "-t", "walk", "-F",
                       "#{pane_dead}"], capture_output=True, text=True).stdout.split()
        if dead == ["1"]:
            return "dead"
        # A helper that did not exit 0 waits for Enter before its window closes.
        try:
            if any("Press Enter to close this window" in l for l in pane.lines()):
                pane.keys("Enter")
        except sp.CalledProcessError:
            pass
        time.sleep(0.25)
    try:
        shown = "\n".join(pane.lines())
    except Exception as e:
        shown = f"(no pane: {e})"
    raise RuntimeError(f"the helper did not end; runtime {sorted(x.name for x in runtime.iterdir())}\n{shown}")


def write_holder_files(walk, out):
    """Write each holder's seed files under `out` (alice, bob, carol) from the plates typed back.

    Fails unless exactly the recovery drill's set was written (holders.rs `check_files`, without
    public-kit.txt, which the Rust case writes): alice root.txt or B.txt, and phone.txt; bob C.txt;
    carol D.txt."""
    out = Path(out)
    written = {}
    for kit_name, labels in walk.kits.items():
        who = kit_name.split("'")[0].lower()
        person = out / who
        person.mkdir(parents=True, exist_ok=True)
        for label in labels:
            for key, phrase in walk.plates.items():
                if not plate_matches(key, label):
                    continue
                if key.startswith("root"):
                    stem = "root"
                elif key.lower().startswith("phone wallet"):
                    stem = "phone"
                else:
                    stem = key.split()[1]
                (person / f"{stem}.txt").write_text(phrase + "\n")
                written.setdefault(who, set()).add(f"{stem}.txt")
    ok = (
        set(written) == {"alice", "bob", "carol"}
        and written["bob"] == {"C.txt"}
        and written["carol"] == {"D.txt"}
        and written["alice"] in ({"root.txt", "phone.txt"}, {"B.txt", "phone.txt"})
    )
    if not ok:
        raise RuntimeError(f"the holder files written are not the drill's set: {written}")


def ab_runtime():
    """Require a dedicated empty runtime before writing the launcher marker."""
    runtime = Path(os.environ.get("XDG_RUNTIME_DIR", ""))
    if runtime.is_absolute() and not runtime.is_symlink() and runtime.is_dir():
        info = runtime.stat()
        if info.st_uid == os.geteuid() and info.st_mode & 0o777 == 0o700 and not any(runtime.iterdir()):
            return runtime
    raise RuntimeError("ab needs an empty, private XDG_RUNTIME_DIR owned by this user (mode 0700)")


def run_ab(drill, cleanup):
    """The A/B same-window case (PD-3): the Rust test owns the window; this drives its terminals."""
    runtime = ab_runtime()
    env = dict(os.environ, REFUGIUM_TERMINAL="pty", RW_DRILL_DIR=str(drill))
    case = ["cargo", "nextest", "run", "--locked", "--offline", "-p", "mr-gui", "--test", "gui_tests",
            "--run-ignored", "only", "--no-tests=fail", "-E",
            "test(=w2_sitting_wiring::fresh::fresh_root_wallets_same_window)"]
    (runtime / "terminal-pty").write_text("pty\n")  # the launcher drops REFUGIUM_TERMINAL
    proc = sp.Popen(case, cwd=REPO, env=env)
    cleanup.callback(lambda: proc.poll() is None and proc.kill())
    socket = runtime / "tmux"
    cleanup.callback(
        lambda: sp.run(["tmux", "-S", str(socket), "kill-server"], check=False,
                       stdout=sp.DEVNULL, stderr=sp.DEVNULL)
    )
    pane = Pane(socket)

    note_best_effort()
    # First sitting: interrupted at the first secret show; it leaves no hand-back.
    next_sitting(runtime, pane, proc)
    walk = Walk(pane, runtime, interrupt_at="secret")
    assert walk.go() == "interrupted"
    wait_status(runtime, pane, {"-15", "143", "130", "1"} | {str(n) for n in range(256)})
    (runtime / "interrupt").unlink(missing_ok=True)
    for kit in ("a", "b"):
        next_sitting(runtime, pane, proc)
        ready = runtime / "desktop-shows-wallet"

        def desktop_ready(ready=ready):
            for _ in range(2400):
                if ready.exists():
                    return
                time.sleep(0.25)
            raise RuntimeError("the desktop never showed the wallet")

        walk = Walk(pane, runtime, desktop_ready=desktop_ready)
        assert walk.go() == "done"
        wait_status(runtime, pane, {"0"})
        write_holder_files(walk, Path(drill) / kit)
        ready.unlink(missing_ok=True)
    # Only after both sittings: the Rust case is still waiting for sitting b after a.
    assert proc.wait(timeout=600) == 0, "the same-window case failed"
    print("ab: interrupted helper left no hand-back; A and B walked SI-1 to SI-10 on the pty.")


def run_issue(binaries, layout, drill, cleanup):
    """One approved sitting for the recovery drill (W3) or the example shape: the Rust case approves
    on the model and starts terminal.py itself; this walks the pane, then writes the kit files."""
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    if not runtime.is_dir() or any(runtime.iterdir()):
        raise RuntimeError("issue needs XDG_RUNTIME_DIR to be an existing, empty directory")
    (runtime / "terminal-pty").write_text("pty\n")
    socket = runtime / "tmux"
    cleanup.callback(
        lambda: sp.run(["tmux", "-S", str(socket), "kill-server"], check=False,
                       stdout=sp.DEVNULL, stderr=sp.DEVNULL)
    )
    env = dict(os.environ, MR_SITTING_BIN=str(Path(binaries) / "mr-sitting"))
    if layout == "example":
        case = ["cargo", "nextest", "run", "--locked", "-p", "mr-gui", "--test", "gui_tests",
                "--run-ignored", "only", "--no-tests=fail", "-E",
                "test(=w2_cross_repo_sitting::w2_cross_repo_mr_sitting)"]
    else:
        env["RW_DRILL_DIR"] = str(drill)
        case = ["cargo", "nextest", "run", "--locked", "-p", "refugium-view", "--features",
                "test-regtest", "--test", "regtest_recovery", "--run-ignored", "only",
                "--no-tests=fail", "-E", f"test(=issue_{layout}_kit)"]
    proc = sp.Popen(case, cwd=REPO, env=env)
    cleanup.callback(lambda: proc.poll() is None and proc.kill())
    pane = Pane(socket)
    note_best_effort()
    next_sitting(runtime, pane, proc)

    def desktop_ready():
        ready = runtime / "desktop-shows-wallet"
        for _ in range(2400):
            if ready.exists():
                break
            time.sleep(0.25)
        else:
            raise RuntimeError("the desktop never showed the wallet")
        kits = runtime / "kits"
        kits.mkdir(mode=0o700, exist_ok=True)
        walk.kit_files(kits)
        if layout != "example":
            write_holder_files(walk, Path(drill) / layout)
        (runtime / "kits-written").write_text("1")

    walk = Walk(pane, runtime, desktop_ready=desktop_ready)
    assert walk.go() == "done"
    assert walk.saw_skip, "the SI-SKIP line was not shown"
    assert walk.identity, "SI-10 did not print the result check"
    wait_status(runtime, pane, {"0"})
    assert proc.wait(timeout=600) == 0, f"the issue case for {layout} failed"
    print(f"issue {layout}: every backup read back on the pty; the model imported the result.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", type=Path)
    parser.add_argument("layout", nargs="?", choices=["brian-liz", "ab", "issue"], default="brian-liz")
    parser.add_argument("--gui", action="store_true",
                        help="Run the Brian/Liz journey through the production GUI on a private X11 display.")
    parser.add_argument("--spend-kits", action="store_true",
                        help="Spend regtest funds from each captured personal kit in isolation.")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--visible-wallet", action="store_true",
                       help="Follow creation and two optical restores into Receive and test the heir on the GUI payment.")
    modes.add_argument("--visible-wallet-mature", action="store_true",
                       help="Run the visible-wallet journey on a private regtest chain to the heir's lock and test both holders' signed GUI payment.")
    modes.add_argument("--skip-check", action="store_true",
                       help="The second creation run of --visible-wallet (started by it, in a fresh process): press Skip the check and test that Receive stays off.")
    parser.add_argument("--drill-dir", type=Path,
                        help="ab, issue root|independent: where the Rust case writes its kits.")
    parser.add_argument("--layout", dest="issue_layout", choices=["root", "independent", "example"],
                        help="issue: which case to start.")
    args = parser.parse_args()
    if args.visible_wallet or args.visible_wallet_mature:
        args.spend_kits = True
    if args.layout == "ab":
        if not args.drill_dir:
            parser.error("ab needs --drill-dir")
        with ExitStack() as cleanup:
            run_ab(args.drill_dir, cleanup)
    elif args.layout == "issue":
        if not args.issue_layout:
            parser.error("issue needs --layout root|independent|example")
        if args.issue_layout != "example" and not args.drill_dir:
            parser.error("issue --layout root|independent needs --drill-dir")
        with ExitStack() as cleanup:
            run_issue(args.binaries.resolve(), args.issue_layout, args.drill_dir, cleanup)
    else:
        if not args.gui:
            parser.error("brian-liz needs the real --gui journey")
        with (
            tempfile.TemporaryDirectory(prefix="refugium-offline-", dir="/dev/shm") as tmp,
            ExitStack() as cleanup,
        ):
            run_brian_liz(Path(tmp), args.binaries.resolve(), cleanup, args.spend_kits,
                          args.visible_wallet or args.skip_check, args.visible_wallet_mature,
                          skip_check=args.skip_check)
        if args.visible_wallet:
            # The signet journey only: a second creation run presses "Skip the check". It runs in a
            # fresh process (a second Desktop in this one sees no AT-SPI controls).
            sp.run([os.sys.executable, __file__, str(args.binaries.resolve()), "brian-liz", "--gui",
                    "--skip-check"], check=True)
