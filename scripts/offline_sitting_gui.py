"""Drive the production Linux wallet and OS folder picker on a private X11 display."""

import ast
import html
import json
import re
import os
import shlex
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


def page_labelled(page_html):
    """(label, string) of each code of a saved wallet restore page, in code order."""
    heads = re.findall(r"<h2>Code \d+ of \d+: (.*?)</h2>", page_html, re.S)
    return list(zip((html.unescape(h) for h in heads), page_strings(page_html)))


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
        # Where no desktop portal answers, the app's folder chooser is `zenity`: this one picks the
        # test's directory.
        chooser = termdir / "zenity"
        chooser.write_text(f"#!/bin/sh\nprintf '%s\\n' {shlex.quote(str(work))}\n")
        chooser.chmod(0o700)
        self.env["PATH"] = os.pathsep.join(
            (str(termdir), str(binaries), self.env["PATH"])
        )
        prefs = work / "config" / "refugium" / "app-settings"
        prefs.parent.mkdir(parents=True)
        prefs.write_text(
            json.dumps(
                {"v": 1, "definitions": False, "intro_seen": True}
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

    def write(self, obj, value, verify=True):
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
        if not verify:
            # A field that takes a complete code at once clears itself: nothing to compare.
            return
        try:
            self.wait(
                lambda: self.atspi.Text.get_text(obj, 0, -1) == value,
                "edited field",
                3 + len(value) // 20,
            )
        except RuntimeError:
            got = self.atspi.Text.get_text(obj, 0, -1)
            print(f"edited field: wanted {len(value)} characters, holds {len(got)}; same prefix: {value.startswith(got)}", flush=True)
            raise

    def scroll(self, button="5", clicks=12):
        self.tool(
            "mousemove",
            "--window",
            self.window,
            "1000",
            "800",
            "click",
            "--repeat",
            str(clicks),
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

    def block_height(self):
        """A6's height field, once the folder chooser has answered."""
        if self.portal_picker():
            raise RuntimeError(
                "this computer's desktop portal opened the chooser; run this where none is installed"
            )
        return self.find("Today's block height", ("entry",))

    def portal_picker(self):
        """The folder chooser of an installed xdg-desktop-portal-gtk: a large unnamed window."""
        found = []
        # xdotool search exits 1 when nothing matches: the portal window is simply not up yet, so
        # report no picker and let wait() poll (it still raises after its timeout, naming the picker).
        search = subprocess.run(
            [self.xd, "search", "--class", "Xdg-desktop-portal-gtk"],
            check=False,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        if search.returncode and (search.returncode != 1 or search.stderr.strip()):
            raise RuntimeError(f"folder picker search failed: {search.stderr.strip()[:200]}")
        for w in search.stdout.split():
            geometry = subprocess.run(
                [self.xd, "getwindowgeometry", w], env=self.env, capture_output=True, text=True
            )
            if geometry.returncode:
                # A matching window can disappear between enumeration and inspection.
                continue
            size = geometry.stdout.split("Geometry:")[-1].strip()
            if int(size.split("x")[0]) > 200:
                found.append(w)
        return found

    def forward(self):
        """Press the one enabled "Continue to ..." button of the step bar."""
        found = []
        for _ in range(60):
            found = [
                o for o in self.find("Continue to ", ("button",))
                if o.get_state_set().contains(self.atspi.StateType.ENABLED)
            ]
            if found:
                break
            time.sleep(0.2)
        assert len(found) == 1, [o.get_name() for o in found]
        assert found[0].do_action(0)
        time.sleep(0.3)

    def begin(self):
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
        # A2: Owner and heir is already picked, so Continue is enabled at first view: no click on
        # the card (T2).
        self.forward()

        def name_fields():
            fields = self.find("Name", ("entry",))
            return fields if len(fields) == 2 else []

        people = self.wait(name_fields, "two editable people")
        self.write(people[0], "Brian")
        self.write(people[1], "Liz")
        # A3: Continue passes step 3 by and shows step 4.
        self.forward()
        assert not self.find("Continue to Check and mint", ("button",))
        self.wait(lambda: self.find("Grown from root 1", ("page tab", "radio button")), "step 4 rows")
        # A4: both seeds start Grown from root 1 (no clicks), and Brought and Made elsewhere are
        # not offered on this route.
        grown = self.find("Grown from root 1", ("page tab", "radio button"))
        assert grown, "no Grown from root 1 row"
        for o in grown:
            states = o.get_state_set()
            assert states.contains(self.atspi.StateType.SELECTED) or states.contains(
                self.atspi.StateType.CHECKED
            ), "a seed row does not start Grown from root 1"
        assert not self.find("Brought", ("page tab", "radio button"))
        assert not self.find("Key record for", ("entry",))
        assert not self.find("No other mr1", ("check box",))
        # A5: Export asks for the file first, then for the sitting folder. The chooser gives the
        # test's directory, so the approval and the result are where the Rust case reads them.
        destination = self.work / "gui-wallet"
        self.press("Export the plan and start the sitting")
        field = self.wait(
            lambda: self.find("Save to", ("entry",)), "Save this Refugium first dialog"
        )[0]
        assert not (self.work / "helper-args.json").exists(), "the sitting launched before the save"
        self.write(field, str(destination))
        save = [o for o in self.find("Save", ("button",)) if o.get_name() == "Save"]
        assert save[-1].do_action(0)
        self.wait(
            lambda: destination.is_file() and not self.find("Save to", ("entry",)),
            "saved Refugium",
        )
        # A6: no synced node here, so the height and the date are typed. The height fits the
        # release checkpoint of its network (C1); regtest has none.
        height, date = "324700", "2026-10-03"
        self.write(
            self.wait(self.block_height, "block height")[0],
            height,
        )
        self.write(self.wait(lambda: self.find("Today's date", ("entry",)), "date")[0], date)
        assert not (self.work / "helper-args.json").exists(), "launched before the approval"
        self.press("Approve and start the sitting")
        self.wait(
            lambda: (self.work / "helper-args.json").exists(), "GUI terminal launch"
        )
        # DS-14 (walk-create F13): no seed here is Brought, so the other-cards check is not asked.
        # Asserted here, with the approval still held and the import not yet run: in accept() the
        # card is already Minted and the check could not show.
        assert not self.find("No other mr1", ("check box",)), "an other-cards check was asked"
        print(
            "Actual GUI kept Owner and heir, named Brian and Liz, saved the Refugium, approved and launched the sitting.",
            flush=True,
        )

    def accept(self, result_check):
        """A8: the desktop shows the sitting's result check (W-A8-1, rw#330); the holder compares it with
        the one on the sitting's last screen and presses "The result check matches"; then A10 opens."""
        assert not self.find("Result SHA-256", ("entry",)), "no typed result field"
        # SH-4: no seed here is Brought, so the other-cards check is not asked and the
        # hand-back needs no acknowledgment (RW-2 owns the rest of this screen).
        assert not self.find("No other mr1", ("check box",)), "an other-cards check was asked"
        self.confirm_result_check(result_check)
        # Never a typed hash: the check is compared, not typed. The Kits page (A10) opens first
        # after it (E17, E18).
        self.wait(lambda: self.find("Show wallet restore page", ("button",)), "the Kits page (A10)", 60)
        print(
            "Actual GUI showed the result check, the holder compared it with the sitting's and pressed "
            "it, and the Kits page opened.",
            flush=True,
        )

    def confirm_result_check(self, expected, timeout=90):
        """Find "Result check: xxxx xxxx xxxx xxxx" on A8 (scrolling to it; only the controls in view are
        in the accessibility tree), refuse unless it equals `expected` (what mr-sitting printed on its
        last screen), then press "The result check matches"."""
        end = time.monotonic() + timeout
        misses = 0
        shown = None
        while time.monotonic() < end:
            shown = [
                name[len("Result check: "):].strip()
                for o in self.find("Result check: ")
                if (name := o.get_name() or "").startswith("Result check: ")
            ]
            if shown and all(shown) and self.find("The result check matches", ("button",)):
                break
            misses += 1
            # Back to the top every 40 polls, else a few wheel clicks down at a time.
            if misses % 40 == 0:
                self.scroll("4", 36)
            elif misses % 4 == 0:
                self.scroll("5", 4)
            time.sleep(0.18)
        else:
            raise RuntimeError(f"GUI did not show the result check (A8): saw {shown}")
        for got in shown:
            if got != expected:
                raise AssertionError(f"the desktop's result check {got!r} differs from the sitting's {expected!r}")
        self.press("The result check matches")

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
