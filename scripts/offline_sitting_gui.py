"""Drive the production Linux wallet and OS folder picker on a private X11 display."""

import ast
import html
import json
import re
import os
import shutil
import signal
import subprocess
import tempfile
import time
from pathlib import Path


def page_strings(page_html):
    """The string under each QR code of a saved wallet restore page (K1), in code order.

    The page prints `<h2>Code <n> of <N>: <label></h2>`, its QR, then `<pre><string></pre>`."""
    pre = [html.unescape(m) for m in re.findall(r"<pre>(.*?)</pre>", page_html, re.S)]
    heads = re.findall(r"<h2>Code (\d+) of (\d+): ", page_html)
    assert pre and len(pre) == len(heads), "the wallet restore page has no codes or an unlabelled one"
    assert [int(n) for n, _ in heads] == list(range(1, len(pre) + 1)), "code numbers out of order"
    assert all(int(total) == len(pre) for _, total in heads), "a code count that is not the page's"
    return pre


class Desktop:
    """The GUI owns the plan and imports the result of the terminal it launched."""

    def __init__(self, work, binaries, xenv, xdotool, cleanup, *, network="signet"):
        import gi

        gi.require_version("Atspi", "2.0")
        from gi.repository import Atspi, GLib

        self.atspi = Atspi
        self.work = work
        self.home = work / "home"
        self.home.mkdir()
        (self.home / "SittingFolder").symlink_to(work, target_is_directory=True)
        self.xd = str(xdotool)
        self.env = dict(
            xenv,
            HOME=str(self.home),
            GTK_A11Y="always",
            GSETTINGS_BACKEND="memory",
            XDG_RUNTIME_DIR=str(work),
            XDG_CONFIG_HOME=str(work / "config"),
            XDG_DATA_HOME=str(work / "data"),
            XDG_STATE_HOME=str(work / "state"),
            XDG_CACHE_HOME=str(work / "cache"),
        )
        # The CLI runner can take photographs but the GUI never receives their pixels.
        # Keep the test terminal executable outside tmpfs mounts configured with noexec.
        termdir = Path(
            cleanup.enter_context(
                tempfile.TemporaryDirectory(
                    prefix="refugium-terminal-",
                    dir=os.environ.get("REFUGIUM_JOURNEY_EXEC_TMP"),
                )
            )
        )
        terminal = termdir / "x-terminal-emulator"
        terminal.write_text("""#!/usr/bin/env python3
import json, os, subprocess, sys
from pathlib import Path
work = Path(os.environ["XDG_RUNTIME_DIR"])
args = sys.argv[1:]
assert args[0] == "-e"
# PTY mode only: the SI-PHOTO read-back locks about 400 MB, above this host's 8 MiB hard
# RLIMIT_MEMLOCK and the CI pool's; mr-gui's own argv is unchanged (Q-MEM ruling 12-09).
at = args.index("sit") + 1
args = args[:at] + ["--best-effort-memory"] + args[at:]
(work / "helper-args.json").write_text(json.dumps(args[args.index("sit"):]))
os.execvp("tmux", ["tmux", "-S", str(work/"tmux"), "-f", "/dev/null", "new-session",
                  "-d", "-x", "330", "-y", "98", "-s", "walk", *args[1:]])
""")
        terminal.chmod(0o700)
        self.env["PATH"] = os.pathsep.join(
            (str(termdir), str(binaries), self.env["PATH"])
        )
        prefs = work / "config" / "refugium" / "app-settings"
        prefs.parent.mkdir(parents=True)
        prefs.write_text(
            json.dumps(
                {"v": 1, "definitions": False, "explained": [], "intro_seen": True}
            )
        )

        def process(argv, stdout=subprocess.DEVNULL):
            proc = subprocess.Popen(
                argv,
                env=self.env,
                stdin=subprocess.DEVNULL,
                stdout=stdout,
                stderr=subprocess.DEVNULL,
                start_new_session=True,
            )

            def stop():
                try:
                    os.killpg(proc.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                proc.wait(timeout=5)

            cleanup.callback(stop)
            return proc

        config = (
            Path(shutil.which("dbus-daemon")).resolve().parents[1]
            / "share/dbus-1/session.conf"
        )
        bus = process(
            ["dbus-daemon", f"--config-file={config}", "--nofork", "--print-address=1"],
            subprocess.PIPE,
        )
        address = bus.stdout.readline().decode().strip()
        assert address
        self.env["DBUS_SESSION_BUS_ADDRESS"] = address
        # libatspi in this test process must attach only to the private desktop.
        original = {
            k: os.environ.get(k)
            for k in (
                "DBUS_SESSION_BUS_ADDRESS",
                "DISPLAY",
                "XAUTHORITY",
                "AT_SPI_BUS_ADDRESS",
            )
        }

        def restore_env():
            for k, v in original.items():
                if v is None:
                    os.environ.pop(k, None)
                else:
                    os.environ[k] = v

        cleanup.callback(restore_env)
        os.environ.pop("AT_SPI_BUS_ADDRESS", None)
        self.env.pop("AT_SPI_BUS_ADDRESS", None)
        for k in ("DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "XAUTHORITY"):
            os.environ[k] = self.env[k]
        self.wait(
            lambda: (
                subprocess.run(
                    [self.xd, "getdisplaygeometry"],
                    env=self.env,
                    check=False,
                    capture_output=True,
                ).returncode
                == 0
            ),
            "private X server",
        )
        self.command(
            [
                "gdbus",
                "call",
                "--session",
                "--dest",
                "org.a11y.Bus",
                "--object-path",
                "/org/a11y/bus",
                "--method",
                "org.freedesktop.DBus.Properties.Set",
                "org.a11y.Status",
                "IsEnabled",
                "<true>",
            ]
        )
        # libatspi and the wallet must register with the same private bus,
        # including on runners with a desktop session of their own.
        (a11y,) = ast.literal_eval(
            self.command(
                [
                    "gdbus",
                    "call",
                    "--session",
                    "--dest",
                    "org.a11y.Bus",
                    "--object-path",
                    "/org/a11y/bus",
                    "--method",
                    "org.a11y.Bus.GetAddress",
                ]
            )
        )
        self.env["AT_SPI_BUS_ADDRESS"] = os.environ["AT_SPI_BUS_ADDRESS"] = a11y
        registry = shutil.which("at-spi2-registryd") or "/usr/lib/at-spi2-registryd"
        process([registry])
        GLib.log_set_handler("atspi", GLib.LogLevelFlags.LEVEL_WARNING, lambda *_: None)
        Atspi.init()
        time.sleep(0.3)
        process([str(binaries / "mr-gui"), "--network", network, "--diagnostic"])
        self.window = self.wait(
            lambda: self.windows("Refugium Wallet"), "wallet window"
        )[-1]
        self.tool("windowsize", self.window, "1530", "1000")
        self.focus(self.window)

    def command(self, args):
        return subprocess.run(
            args,
            check=True,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        ).stdout

    def focus(self, win, tries=25):
        # xdotool windowfocus fails (BadMatch, exit 1) while a just-mapped window is not yet
        # viewable (seen on the folder picker). Retry only this call, bounded, keep the text.
        failures = []
        for _ in range(tries):
            done = subprocess.run([self.xd, "windowfocus", str(win)], env=self.env, text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            if done.returncode == 0:
                return
            failures.append(f"exit {done.returncode}: {done.stderr.strip()}")
            time.sleep(0.2)
        raise RuntimeError(f"xdotool windowfocus {win} failed {tries} times: " + " | ".join(failures[-3:]))

    def tool(self, *args):
        return self.command([self.xd, *args])

    def windows(self, name):
        p = subprocess.run(
            [self.xd, "search", "--onlyvisible", "--name", name],
            check=False,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        return p.stdout.splitlines()

    def wait(self, query, what, timeout=20):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            result = query()
            if result:
                return result
            time.sleep(0.18)
        controls = []
        for o in self.nodes():
            try:
                if o.get_role_name() in ("button", "entry", "check box"):
                    controls.append(f"{o.get_role_name()} {o.get_name()}")
                elif "backup" in (o.get_name() or "").lower():
                    controls.append(f"{o.get_role_name()} {o.get_name()}")
            except Exception:
                continue
        raise RuntimeError(f"GUI did not reach {what}. Visible controls: {controls}")

    def nodes(self, obj=None):
        if obj is None:
            obj = self.atspi.get_desktop(0)
        yield obj
        try:
            count = obj.get_child_count()
        except Exception:
            return
        for i in range(count):
            # A node can vanish between the count and the fetch while the window re-renders
            # (the save dialog closing); such a node is skipped, not an error.
            try:
                child = obj.get_child_at_index(i)
            except Exception:
                continue
            if child is not None:
                yield from self.nodes(child)

    def find(self, text, roles=None):
        found = []
        for o in self.nodes():
            try:
                if roles and o.get_role_name() not in roles:
                    continue
                if text.lower() in (o.get_name() or "").lower():
                    found.append(o)
            except Exception:
                continue
        return found

    def press(self, text):
        controls = ("button", "check box", "radio button", "page tab")
        obj = self.wait(lambda: self.find(text, controls), text)[0]
        assert obj.do_action(0), f"Could not activate {text}"
        time.sleep(0.3)

    def write(self, obj, value):
        self.focus(self.window)
        assert obj.grab_focus()
        rect = obj.get_extents(self.atspi.CoordType.SCREEN)
        if rect.width > 0 and rect.height > 0:
            self.tool(
                "mousemove",
                str(rect.x + rect.width // 2),
                str(rect.y + rect.height // 2),
                "click",
                "1",
            )
        time.sleep(0.15)
        self.tool("key", "ctrl+a")
        self.tool("type", "--", value)
        self.wait(
            lambda: self.atspi.Text.get_text(obj, 0, -1) == value, "edited field", 3
        )

    def scroll(self, button="5"):
        self.tool(
            "mousemove",
            "--window",
            self.window,
            "1000",
            "800",
            "click",
            "--repeat",
            "12",
            "--delay",
            "28",
            button,
        )
        time.sleep(0.2)

    def press_exact(self, name):
        """Activate the one button whose accessible name is exactly `name` (portal dialogs)."""
        for o in self.find(name, ("button",)):
            if o.get_name() == name:
                return bool(o.do_action(0))
        return False

    def portal_picker(self):
        """The folder chooser of an installed xdg-desktop-portal-gtk: a large unnamed window."""
        found = []
        # xdotool search exits 1 when nothing matches: the portal window is simply not up yet, so
        # report no picker and let wait() poll (it still raises after its timeout, naming the picker).
        ids = subprocess.run(
            [self.xd, "search", "--class", "Xdg-desktop-portal-gtk"],
            check=False,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        ).stdout
        for w in ids.split():
            size = self.tool("getwindowgeometry", w).split("Geometry:")[-1].strip()
            if int(size.split("x")[0]) > 200:
                found.append(w)
        return found

    def folder(self):
        # Production rfd uses the desktop picker; the test host provides zenity or a portal.
        self.press("Choose the sitting folder")
        win = self.wait(
            lambda: self.windows("zenity|Select a folder|Choose.*folder|Open Folder") or self.portal_picker(),
            "folder picker",
        )[-1]
        self.tool("windowraise", win)
        self.focus(win)
        self.tool("key", "Alt+Home")
        time.sleep(0.55)

        def click_text(word):
            import csv
            import io

            image = self.work / "test-picker.png"
            subprocess.run(
                ["import", "-silent", "-window", win, str(image)],
                env=self.env,
                check=True,
                timeout=5,
            )
            tsv = self.command(
                ["tesseract", str(image), "stdout", "--psm", "11", "tsv"]
            )
            matches = [
                r
                for r in csv.DictReader(io.StringIO(tsv), delimiter="\t")
                if word in r["text"].lower()
            ]
            if not matches:
                return False
            pos = matches[-1]
            self.tool(
                "mousemove",
                "--window",
                win,
                str(int(pos["left"]) + int(pos["width"]) // 2),
                str(int(pos["top"]) + int(pos["height"]) // 2),
                "click",
                "1",
            )
            return True

        self.wait(
            lambda: click_text("sittingfolder"), "test sitting folder in OS chooser", 8
        )
        self.wait(
            lambda: click_text("select") or click_text("open") or click_text("ok") or self.press_exact("OK"),
            "Select button in OS chooser",
            8,
        )
        self.wait(lambda: win not in self.windows(".*"), "folder selection", 8)
        self.focus(self.window)

    def begin(self, *, heir_height=None):
        self.wait(
            lambda: (
                self.find("Create a Refugium", ("button",))
                or self.find("Back to start", ("button",))
            ),
            "start screen",
        )
        if self.find("Back to start", ("button",)):
            self.press("Back to start")
        self.press("Create a Refugium")
        # SH-1: a preset card adds its refuge and stays on Start (the list is not in the
        # accessibility tree); Next waits for a refuge, so reaching People shows the add.
        self.press("Owner and heir")
        self.press("Continue to People and roles")

        def name_fields():
            fields = self.find("Name", ("entry",))
            return fields if len(fields) == 2 else []

        people = self.wait(name_fields, "two editable people")
        self.write(people[0], "Brian")
        self.write(people[1], "Liz")
        self.press("Continue to Refuges")
        self.wait(
            lambda: self.find("Spending path 1") and self.find("Spending path 2"),
            "both preset spending paths",
        )
        if heir_height is not None:
            # Exercise the real preset editor. Only the visible-wallet drill
            # uses a shorter deadline on its private regtest chain.
            self.press("Edit spending path 2 of")
            deadline = self.wait(
                lambda: self.find("Earliest spending block at Origin", ("entry",)),
                "heir deadline",
            )[0]
            self.write(deadline, str(heir_height))
            self.press("Apply and close")
            self.wait(lambda: not self.find("Apply and close", ("button",)), "saved deadline")
        self.press("Continue to Seeds")
        assert not self.find("Continue to Check and mint", ("button",))
        # SH-4: every seed starts drawn in the sitting. This drill's journey (offline-sitting-
        # journey.py brian-liz) is about the root, so each seed is made "Grown from root 1". Only
        # the pills in view are in the accessibility tree, so pick what shows, scroll, and again
        # (picking the same make twice changes nothing).
        for _ in range(4):
            shown = len(self.find("Grown from root 1", ("page tab",)))
            for i in range(shown):
                pills = self.find("Grown from root 1", ("page tab",))
                if i < len(pills):
                    assert pills[i].do_action(0)
                    time.sleep(0.3)
            self.scroll()
        self.scroll()
        self.scroll()
        assert not self.find("Key record for", ("entry",))
        assert not self.find("No other mr1", ("check box",))
        self.folder()
        self.press("Export the plan and start the sitting")
        self.wait(lambda: self.find("Before your sitting"), "sitting review")
        assert not self.find("Seed-only", ("button",))
        assert self.find("median time past") and not self.find(
            "No other mr1", ("check box",)
        )
        for _ in range(5):
            if self.find("Block height", ("entry",)):
                break
            self.tool(
                "mousemove",
                "--window",
                self.window,
                "770",
                "490",
                "click",
                "--repeat",
                "6",
                "--delay",
                "30",
                "5",
            )
            time.sleep(0.2)
        self.write(
            self.wait(lambda: self.find("Block height", ("entry",)), "block height")[0],
            "1" if heir_height is not None else "200000",
        )
        self.write(self.find("Median block time", ("entry",))[0], "1700000000")

        def diagram_shown():
            return self.find("Seed family tree and public key connections")

        assert diagram_shown(), "The sitting guide must open with the diagram"
        self.press("Next")
        self.wait(diagram_shown, "diagram during wallet approval")
        self.press("View as text")
        self.wait(
            lambda: self.find("Your seeds, keys and refuges"), "text during approval"
        )
        assert not diagram_shown()
        self.press("View diagram")
        self.wait(diagram_shown, "restored diagram during approval")
        self.press("Approve and start sitting")
        # SH-5: with no save file open the save dialog opens first; the approval finishes
        # (and the terminal opens) only after the save succeeds.
        assert not (self.work / "helper-args.json").exists(), (
            "the sitting launched before the Refugium was saved"
        )
        destination = self.work / "gui-wallet"
        field = self.wait(
            lambda: self.find("Save to", ("entry",)), "Save this Refugium first dialog"
        )[0]
        assert not (self.work / "helper-args.json").exists(), "launched before the save"
        self.write(field, str(destination))
        save = [o for o in self.find("Save", ("button",)) if o.get_name() == "Save"]
        assert save[-1].do_action(0)
        self.wait(
            lambda: destination.is_file() and not self.find("Save to", ("entry",)),
            "saved approved draft",
        )
        self.wait(
            lambda: (self.work / "helper-args.json").exists(), "GUI terminal launch"
        )
        # DS-14 (walk-create F13): no seed here is Brought, so the other-cards check is not asked.
        # Asserted here, with the approval still held and the import not yet run: in accept() the
        # card is already Minted and the check could not show.
        assert not self.find("No other mr1", ("check box",)), "an other-cards check was asked"
        print(
            "Actual GUI added Owner and heir on Start, named Brian and Liz, saved the Refugium and launched the approved sitting.",
            flush=True,
        )

    def accept(self):
        self.scroll()
        self.scroll()
        assert not self.find("Result SHA-256", ("entry",)), "no typed result field"
        # SH-4: no seed here is Brought, so the other-cards check is not asked and the
        # hand-back needs no acknowledgment (RW-2 owns the rest of this screen).
        assert not self.find("No other mr1", ("check box",)), "an other-cards check was asked"
        # mr-gui reads the result this computer's mr-sitting delivered, by itself (rw#269/mr#299),
        # and shows A10, the Kits page, first (E17, E18); no result check is offered. Never a
        # typed hash and never a compare button.
        self.wait(lambda: self.find("Show wallet restore page", ("button",)), "the Kits page (A10)", 60)
        assert not self.find("The result check matches", ("button",)), (
            "mr-gui offered a result check, so mr-sitting's delivery mark was not read; "
            "the driver never confirms a result check by hand"
        )
        print("Actual GUI imported the delivered wallet by itself and opened the Kits page.", flush=True)

    def kits_continue(self):
        """A10's Continue goes to A9: the Open walk, with the OP-OK banner at its top."""
        self.press("Continue")
        self.wait(lambda: self.find("Load and register", ("button",)), "the Open walk (A9)", 60)
        # The banner is at the top of the walk; only the controls in view are in the
        # accessibility tree.
        self.scroll("4")
        self.scroll("4")
        self.wait(
            lambda: self.find("Every backup of this wallet was read back in the sitting"),
            "the OP-OK banner after the delivered result",
            60,
        )
        print("Actual GUI went from the Kits page to the Open walk.", flush=True)
