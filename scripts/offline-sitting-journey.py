#!/usr/bin/env python3
"""Exercise a fresh signet sitting, one real terminal screenshot, and a new desktop importer.

Usage: offline-sitting-journey.py /path/to/paired/linux/bin [draws|root|external|brian-liz]
Requires cargo-nextest, tmux, Xvfb, xauth, xdotool, Alacritty, ImageMagick and pexpect.
Only disposable test secrets are used. The private image exists only in a private tmpfs directory.
"""

import argparse
import hashlib
import json
import os
import random
import re
import secrets
import shlex
import shutil
import subprocess as sp
import tempfile
import time
import xml.etree.ElementTree as ET
from contextlib import ExitStack
from pathlib import Path

import pexpect

REPO = Path(__file__).resolve().parents[1]
PASSWORD = "public offline journey passphrase"
# mr-sitting (mr#296) waits for Enter after the finalize result with this prompt.
# Older mr-sitting builds never show it, so every use below tolerates its absence.
FINALIZE_PROMPT = "Press Enter to write the hand-back and check the wallet."
HANDBACK_PROMPT = "Press Enter to check the wallet."
# mr#299: the offline TUI holds the delivered-result screen until Enter.
DELIVERED_PROMPT = "Press Enter to continue."


def finalize_prompt_shown(state):
    return (
        FINALIZE_PROMPT in state
        or HANDBACK_PROMPT in state
        or DELIVERED_PROMPT in state
    )


def executable(name, store_glob):
    found = shutil.which(name) or next(Path("/nix/store").glob(store_glob), None)
    if not found:
        raise RuntimeError(f"{name} is required")
    return str(found)


def run(
    work,
    binaries,
    layout,
    cleanup,
    public_demo=None,
    gui=False,
    spend_kits=False,
    visible_wallet=False,
):
    # Only the isolated public drill can export screenshots. The regular drill
    # keeps its independently generated test secrets inside the temporary directory.
    preset = layout == "brian-liz"
    heir = "Liz" if preset else "Robin"
    choose_roll = secrets.choice
    if public_demo:
        public_demo.mkdir(mode=0o700, parents=True, exist_ok=False)
        choose_roll = random.Random("public Refugium QR gallery 2026-12-06").choice
    env = dict(
        os.environ, REFUGIUM_OFFLINE_JOURNEY=str(work), REFUGIUM_JOURNEY_LAYOUT=layout
    )
    driver = [
        "cargo",
        "nextest",
        "run",
        "--locked",
        "-p",
        "refugium-view",
        "--test",
        "w2_sitting",
        "--run-ignored",
        "only",
        "-E",
        "test(offline_sitting_journey)",
    ]
    if executable_driver := env.get("REFUGIUM_JOURNEY_TEST_BINARY"):
        driver = [executable_driver, "--ignored", "--exact", "offline_sitting_journey"]

    def desktop():
        sp.run(driver, cwd=REPO, env=env, check=True)

    helper = binaries / "mr-sitting"
    socket = str(work / "tmux")
    tm = ["tmux", "-S", socket]

    def command(args, **kwargs):
        return sp.check_output(args, **kwargs)

    def keys(k):
        command(tm + ["send-keys", "-t", "walk", k])
        time.sleep(0.18)

    def paste(text):
        command(tm + ["load-buffer", "-"], input=text.encode())
        command(tm + ["paste-buffer", "-d", "-t", "walk"])
        time.sleep(0.12)

    def screen():
        return command(tm + ["capture-pane", "-p", "-t", "walk"]).decode()

    def wait(label, limit=30):
        deadline = time.monotonic() + limit
        while time.monotonic() < deadline:
            state = screen()
            if "could not be prepared" in state:
                raise RuntimeError(
                    next(
                        line.strip()
                        for line in state.splitlines()
                        if "could not be prepared" in line
                    )
                )
            if label in state:
                return state
            time.sleep(0.12)
        raise RuntimeError(f"Did not reach {label!r}; private screen omitted")

    def wait_through_finalize(label, limit=30):
        """Like wait(), but presses Enter at mr-sitting's finalize prompt when shown."""
        deadline = time.monotonic() + limit
        while time.monotonic() < deadline:
            state = screen()
            if label in state:
                return state
            if finalize_prompt_shown(state):
                keys("Enter")
                # Let the screen move on so one prompt takes exactly one Enter.
                gone = time.monotonic() + 5
                while time.monotonic() < gone and finalize_prompt_shown(screen()):
                    time.sleep(0.12)
                continue
            time.sleep(0.12)
        raise RuntimeError(f"Did not reach {label!r}; private screen omitted")

    # A private X server for the real terminal; no host clipboard or camera.
    xvfb = executable("Xvfb", "*-xorg-server-*/bin/Xvfb")
    xdotool = executable("xdotool", "*-xdotool-*/bin/xdotool")
    n = next(
        i
        for i in range(520, 900)
        if not Path(f"/tmp/.X{i}-lock").exists()
        and not Path(f"/tmp/.X11-unix/X{i}").exists()
    )
    display = f":{n}"
    auth = work / "auth"
    auth.touch(mode=0o600)
    command(["xauth", "-f", auth, "add", display, ".", secrets.token_hex(16)])

    def background(args, runenv):
        proc = sp.Popen(args, env=runenv, stdout=sp.DEVNULL, stderr=sp.DEVNULL)

        def stop():
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except sp.TimeoutExpired:
                proc.kill()
                proc.wait()

        cleanup.callback(stop)

    background(
        [
            xvfb,
            display,
            "-auth",
            auth,
            "-screen",
            "0",
            "2800x1700x24",
            "-nolisten",
            "tcp",
        ],
        env,
    )
    xenv = dict(
        env,
        DISPLAY=display,
        XAUTHORITY=str(auth),
        WINIT_UNIX_BACKEND="x11",
        LIBGL_ALWAYS_SOFTWARE="1",
    )
    xenv.pop("WAYLAND_DISPLAY", None)
    window = None
    if gui:
        from offline_sitting_gui import Desktop

        window = Desktop(work, binaries, xenv, xdotool, cleanup)
        window.begin()
    else:
        desktop()
    (approval,) = work.glob("refugium-approval-*.json")
    assert json.loads(approval.read_text())["network"] == "signet"
    assert not list(work.glob("*closing*")) and not list(work.glob("*result*"))
    gui_args = json.loads((work / "helper-args.json").read_text())
    assert Path(gui_args[gui_args.index("--plan") + 1]).samefile(approval)
    args = [
        "env",
        "-u",
        "NO_COLOR",
        "TERM=xterm-256color",
        f"XDG_RUNTIME_DIR={work}",
        f"XDG_STATE_HOME={work}/state",
        "LANG=C.UTF-8",
        str(helper),
        *gui_args,
    ]
    if not gui:
        command(
            tm
            + [
                "-f",
                "/dev/null",
                "new-session",
                "-d",
                "-x",
                "330",
                "-y",
                "98",
                "-s",
                "walk",
                shlex.join(args),
            ]
        )
    cleanup.callback(
        lambda: sp.run(
            tm + ["kill-server"], check=False, stdout=sp.DEVNULL, stderr=sp.DEVNULL
        )
    )
    command(tm + ["set", "status", "off"])
    command(tm + ["set", "remain-on-exit", "on"])
    time.sleep(0.4)
    background(
        [
            "alacritty",
            "--config-file",
            "/dev/null",
            "-o",
            "font.size=6" if public_demo else "font.size=7",
            "-o",
            "window.dimensions.columns=330",
            "-o",
            "window.dimensions.lines=98",
            "-T",
            "Refugium offline journey",
            "-e",
            *tm,
            "attach",
            "-t",
            "walk",
        ],
        xenv,
    )

    yes = set()
    roll_count = 0
    password_choices = 0
    saw_brian = False
    saw_liz = False
    last_step = None
    tip_done = False
    for _ in range(85):
        state = screen()
        if preset:
            saw_brian |= bool(re.search(r"seed b.{0,40}brian", state, re.IGNORECASE))
            saw_liz |= bool(re.search(r"seed c.{0,40}liz", state, re.IGNORECASE))
        marker = next(
            (
                m
                for m in (
                    "Create your backups",
                    "Enter to continue to mint",
                    "Confirm seed passphrase",
                    "Enter seed passphrase",
                    "Choose seed passphrase",
                    "Roll one die",
                    "Choose a randomness source",
                    "Prepare for the sitting",
                    "Review the approved wallet",
                    "press Enter to go on",
                    "Verify the creator recovery sheet",
                    "Choose your backup copies",
                    "try again",
                    "Enter the second",
                    "Choose seed passphrase",
                    "Read the warning",
                    "Enter dice rolls",
                )
                if m in state
            ),
            "other",
        )
        if marker != last_step:
            print("Sitting step:", marker, flush=True)
            last_step = marker
        if (
            "create your backups" in state.lower()
            or "Enter to continue to mint" in state
            or "Hand back to the wallet" in state
        ):
            break
        if "Type today's block height" in state and not tip_done:
            # mr#278 chain-tip step: confirm the approval's own height and date.
            approved = re.search(
                r"block height ([0-9,]+), median block time (\d{4}-\d\d-\d\d)", state
            )
            paste(approved[1].replace(",", ""))
            keys("Enter")
            wait("Type today's date, UTC, as YYYY-MM-DD:")
            paste(approved[2])
            keys("Enter")
            tip = wait("Chain tip: block height")
            if "type KEEP APPROVED LOCKS" in tip:
                paste("KEEP APPROVED LOCKS")
                keys("Enter")
            tip_done = True
            continue
        if "Roll one die" in state:
            paste("".join(choose_roll("123456") for _ in range(230)))
            roll_count += 1
            wait("100%")
            keys("Enter")
            wait("Choose seed passphrase")
            continue
        if "Choose seed passphrase" in state:
            # Equip the first drawn key or the root with a password.
            if not preset and password_choices == 0:
                keys("y")
                yes.add("root 1" if layout == "root" else "key B")
            else:
                keys("n")
            password_choices += 1
            continue
        if "Enter seed passphrase" in state or "Confirm seed passphrase" in state:
            paste(PASSWORD)
        keys("Enter")
    else:
        raise RuntimeError("Seed creation did not reach the creator sheet")
    assert password_choices and roll_count
    if preset:
        assert saw_brian and saw_liz and password_choices == 2 and not yes
    keys("Enter")
    title = "EXTERNAL SIGNING KEYS" if layout == "external" else "ALL HOLDERS"
    for _ in range(80):
        state = screen()
        if title in state:
            break
        if any(
            prompt in state
            for prompt in (
                "press Enter to go on",
                "Enter  Continue",
                "verify: passed",
                FINALIZE_PROMPT,
                HANDBACK_PROMPT,
            )
        ):
            keys("Enter")
        else:
            time.sleep(0.15)
    s = wait(title)
    for name in ("Brian", heir) if layout != "external" else ("Brian",):
        assert name in s
    photo = work / "creator.png"
    wid = (
        command([xdotool, "search", "--name", "Refugium offline journey"], env=xenv)
        .splitlines()[-1]
        .decode()
    )
    if public_demo or "Page 1/" in s:
        # The cold one-photo drill needs every record in its original image.
        # Larger root layouts carry an extra seed and recovery metadata.
        size = ["1920", "1080"] if public_demo else ["2750", "1640"]
        command([xdotool, "windowsize", wid, *size], env=xenv)
        time.sleep(0.6)
    s = wait("QR codes are in this frame")
    time.sleep(0.35)
    command(["import", "-silent", "-window", wid, str(photo)], env=xenv)

    photo_sha = hashlib.sha256(photo.read_bytes()).digest()

    def native_password(label):
        match = re.search(r"(?:letter |root-grown key )([A-P])", label)
        assert match
        slot = "root 1" if match[1] == "A" else f"key {match[1]}"
        return PASSWORD if slot in yes else ""

    external_checks = {}

    def verify_photo(wrong=False, source=photo, holder=False):
        if spend_kits:
            # Drive the supported multiline scanner with records read from actual
            # pixels, also on hosts below the helper's locked image-decode budget.
            xml = command(
                ["zbarimg", "--quiet", "--xml", str(source)], stderr=sp.DEVNULL
            )
            codes = [
                x.text for x in ET.fromstring(xml).iter() if x.tag.endswith("}data")
            ]
            keys("s")
            wait("Enter ends a record")
            paste("\n".join(codes) + "\n")
            keys("Enter")
        else:
            keys("f")
            wait("JPEG or PNG")
            paste(str(source))
            keys("Enter")
        slot_prompt = re.compile(
            r"Type the passphrase for (root \d+|key [A-P]|scanned MS1 \d+ \(letter [A-P]\)|root-grown key [A-P])"
        )
        deadline = time.monotonic() + 30
        last = None
        while time.monotonic() < deadline:
            state = screen()
            if (
                "HOLDER KIT NOT VERIFIED" if holder else "CREATOR SHEET NOT VERIFIED"
            ) in state:
                return False
            if ("HOLDER KIT VERIFIED" if holder else "CREATOR SHEET VERIFIED") in state:
                return True
            check = re.search(
                r"Scan the independently confirmed seat check for @(\d+)", state
            )
            if check and last != check[0]:
                last = check[0]
                paste(external_checks[int(check[1])])
                keys("Enter")
                continue
            prompts = slot_prompt.findall(state)
            if prompts and prompts[-1] != last:
                last = prompts[-1]
                password = (
                    native_password(last)
                    if source != photo and not holder
                    else PASSWORD
                    if last in yes
                    else ""
                )
                # An empty-password wallet still needs to reject an unrelated password.
                if wrong or password:
                    paste("incorrect public test value" if wrong else password)
                keys("Enter")
            else:
                time.sleep(0.1)
        raise RuntimeError("Photo readback did not finish")

    if preset and not spend_kits:
        # Decode exactly what the physical creator backup contains. Deliberately
        # omit one seed and damage another; verification must keep the good input.
        xml = command(["zbarimg", "--quiet", "--xml", str(photo)], stderr=sp.DEVNULL)
        codes = [x.text for x in ET.fromstring(xml).iter() if x.tag.endswith("}data")]
        seeds = sorted(code for code in codes if code.startswith("ms1"))
        assert len(seeds) == 3
        damaged = seeds[0][:22] + seeds[0][26:]
        batch = [code for code in reversed(codes) if code not in seeds[:2]]
        batch.extend([damaged, seeds[2]])
        keys("s")
        wait("Enter ends a record")
        paste("\n".join(batch) + "\n")
        keys("Enter")
        wait("CORRECTION NEEDED")
        assert not list(work.glob("refugium-result-*.json"))
        paste(seeds[0] + "\n")
        keys("Enter")
        wait("Still needed")
        assert not list(work.glob("refugium-result-*.json"))
        paste(seeds[1] + "\n")
        keys("Enter")
        last_prompt = None
        for _ in range(120):
            state = screen()
            if "CREATOR SHEET VERIFIED" in state:
                break
            prompts = re.findall(r"Type the passphrase for (root 1|key [BC])", state)
            if prompts and last_prompt != prompts[-1]:
                last_prompt = prompts[-1]
                keys("Enter")
            else:
                time.sleep(0.1)
        else:
            raise RuntimeError("Complete reread failed to verify the creator backup")
        keys("Enter")
        wait(title)
        print(
            "Unordered duplicate scans retained. Correction required a clean reread; missing seed remained pending.",
            flush=True,
        )

    if not spend_kits:
        native = work / "native-plates.png"
        if layout == "external":
            assert verify_photo(False)
            keys("Enter")
            wait(title)
            # Oracle for this drill only: take the previously verified checks from the
            # full backup. Never compute the expected answer from the loose MK1 plate.
            xml = command(
                ["zbarimg", "--quiet", "--xml", str(photo)], stderr=sp.DEVNULL
            )
            parts = sorted(
                x.text.split("\n", 1)
                for x in ET.fromstring(xml).iter()
                if x.tag.endswith("}data") and x.text.startswith("refugium-sheet-v1 ")
            )
            records = json.loads("".join(body for _, body in parts))["public_records"]
            external_checks = {
                1: next(
                    line
                    for line in records
                    if line.startswith("--seat-check ") and ":@1=" in line
                )
            }
        keys("n")
        wait("Native plates")
        wait("QR codes are in this frame")
        time.sleep(0.35)
        command(["import", "-silent", "-window", wid, str(native)], env=xenv)
        # Confirm the screenshot physically contains only the native records.
        xml = command(["zbarimg", "--quiet", "--xml", str(native)], stderr=sp.DEVNULL)
        decoded = [x.text for x in ET.fromstring(xml).iter() if x.tag.endswith("}data")]
        assert decoded and all(s.startswith(("ms1", "mr1", "@")) for s in decoded)
        assert any(s.startswith("mr1") for s in decoded)
        assert verify_photo(False, native)
        keys("Enter")
        wait("Native plates")
        keys("n")
        wait("Recovery data")
        if public_demo:
            shutil.copyfile(native, public_demo / "08-native-plates.png")

    def capture(name):
        time.sleep(0.35)
        command(
            ["import", "-silent", "-window", wid, str(public_demo / (name + ".png"))],
            env=xenv,
        )

    def answer_scanned_sheet():
        wait("Type the passphrase for key B")
        paste(PASSWORD)
        keys("Enter")
        wait("Type the passphrase for key C")
        keys("Enter")
        wait("CREATOR SHEET VERIFIED")

    if public_demo:
        geometry = command(
            [xdotool, "getwindowgeometry", "--shell", wid], env=xenv
        ).decode()
        original_width = int(re.search(r"WIDTH=(\d+)", geometry)[1])
        original_height = int(re.search(r"HEIGHT=(\d+)", geometry)[1])
        assert "All " in s and "QR codes are in this frame" in s
        shutil.copyfile(photo, public_demo / "01-creator.png")
        # Read exactly what the camera sees. No access to the helper's process or seed files.
        xml = command(["zbarimg", "--quiet", "--xml", str(photo)], stderr=sp.DEVNULL)
        codes = [
            elem.text
            for elem in ET.fromstring(xml).iter()
            if elem.tag.endswith("}data")
        ]
        seeds = sorted(v for v in codes if v.startswith("ms1"))
        metadata = [v for v in codes if v.startswith("refugium-sheet-v1 ")]
        public = [v for v in codes if v.startswith(("mr1", "@"))]
        assert len(seeds) == 2 and metadata and any(v.startswith("mr1") for v in public)
        assert any("=mk1" in v for v in public)
        assert len(codes) == int(re.search(r"All (\d+) QR codes", s)[1])
        keys("s")
        wait("Ctrl-D")
        # One missing seed, an exact duplicate, and four omitted seed characters.
        damaged = seeds[0][:22] + seeds[0][26:]
        paste("\n".join([*metadata, *public, damaged, damaged]) + "\n")
        keys("C-d")
        wait("CORRECTION NEEDED")
        paste(seeds[0] + "\n")
        keys("C-d")
        wait("Still needed:")
        capture("02-missing")
        paste(seeds[1] + "\n")
        keys("C-d")
        answer_scanned_sheet()
        capture("03-repaired")
        keys("Enter")
        wait(title)

        # Photograph every page at laptop size and submit the first image.
        command([xdotool, "windowsize", wid, "1220", "775"], env=xenv)
        pager = wait("Page 1/")
        pages = int(re.search(r"Page 1/(\d+)", pager)[1])
        assert 1 < pages <= 40, pages
        shots = []
        for index in range(1, pages + 1):
            wait(f"Page {index}/{pages}")
            name = f"04-page-{index:02}"
            capture(name)
            shots.append(public_demo / (name + ".png"))
            if index < pages:
                keys("]")
        # The first numbered page can already contain a complete native wallet.
        # Start with a metadata-only page to exercise accumulation of incomplete input.
        shots = shots[1:] + shots[:1]
        # The scanner retains the first image and accepts additional photographs.
        keys("f")
        wait("JPEG or PNG")
        paste(str(shots[0]))
        keys("Enter")
        wait("Scan recovery codes")
        for shot in shots[1:]:
            keys("C-o")
            wait("JPEG or PNG")
            paste(str(shot))
            keys("Enter")
            wait("Photo added")
        keys("C-d")
        answer_scanned_sheet()
        capture("05-pages-verified")
        keys("Enter")
        command(
            [xdotool, "windowsize", wid, str(original_width), str(original_height)],
            env=xenv,
        )
        wait("QR codes are in this frame")
        (public_demo / "evidence.json").write_text(
            json.dumps(
                {
                    "pages": pages,
                    "seeds": len(seeds),
                    "metadata": len(metadata),
                    "public": len(public),
                    "total": len(codes),
                }
            )
        )
    if not spend_kits:
        assert not verify_photo(True)
        if public_demo:
            capture("06-wrong-password")
        keys("Enter")
        wait(title)
    assert verify_photo(False)
    if public_demo:
        capture("06-photo-verified")
    # Read the independent comparison from the TUI, never from the returned packet.
    verified = screen()
    identity = re.search(
        r"Result check for the desktop:\s*([0-9a-f]{4} [0-9a-f]{4} [0-9a-f]{4} [0-9a-f]{4})", verified
    )
    assert identity
    (work / "offline-comparison.txt").write_text(identity[1])
    keys("Enter")
    wait(title)
    for name, other in [("Brian", heir), (heir, "Brian")]:
        print("Opening kit for", name, flush=True)
        keys("h")
        wait("Type show")
        paste("show")
        keys("Enter")
        holder = wait(f"Holder kit: {name}")
        assert other not in holder
        if public_demo:
            capture("07-kit-" + name.lower())
        if preset:
            holder_photo = work / f"{name}-kit.png"
            wait("QR codes are in this frame")
            time.sleep(0.35)
            command(["import", "-silent", "-window", wid, str(holder_photo)], env=xenv)
            if name == heir:
                assert not verify_photo(source=work / "Brian-kit.png", holder=True), (
                    "Brian's kit passed as Liz's"
                )
                keys("Enter")
                wait(f"Holder kit: {name}")
            assert verify_photo(source=holder_photo, holder=True), (
                f"{name}'s kit failed in the sitting"
            )
            keys("Enter")
            wait(f"Holder kit: {name}")
            if spend_kits:
                continue
            check = pexpect.spawn(
                str(helper),
                [
                    "restore-sheet",
                    "--holder",
                    "--network",
                    "signet",
                    "--photo",
                    str(holder_photo),
                ],
                env=dict(env, XDG_RUNTIME_DIR=str(work)),
                encoding="utf-8",
                timeout=45,
            )
            verified = False
            while True:
                gate = check.expect(
                    [
                        "press Enter to go on",
                        "Passphrase for ",
                        "all included signing-key records reproduced",
                        pexpect.EOF,
                    ]
                )
                if gate == 3:
                    break
                if gate == 2:
                    verified = True
                else:
                    check.sendline()
            check.close()
            assert verified and check.exitstatus == 0, (
                f"{name}'s individual backup did not verify"
            )
    # Block the final public transfer after preparation, then retry with the same wallet.
    collision = Path(gui_args[gui_args.index("--closing-out") + 1])
    if layout == "draws":
        collision.mkdir()
    keys("Enter")
    if layout == "draws":
        wait_through_finalize("Public transfer pending")
        assert not list(work.glob("refugium-result-*.json"))
        collision.rmdir()
        keys("Enter")
    wait_through_finalize("Press Enter to wipe")
    assert list(work.glob("refugium-result-*.json"))
    keys("Enter")

    if not spend_kits:
        # The original sitting is gone. Recover in a new process from this same image.
        child = pexpect.spawn(
            str(helper),
            [
                "restore-sheet",
                "--network",
                "signet",
                "--photo",
                str(photo),
                "--public-out",
                str(work / "restored-public.txt"),
            ],
            env=dict(env, XDG_RUNTIME_DIR=str(work)),
            encoding="utf-8",
            timeout=40,
        )
        recovered_identity = None
        while True:
            i = child.expect(
                [
                    "press Enter to go on",
                    r"Passphrase for (root \d+|key [A-P])",
                    r"Result check recorded on this sheet: ([0-9a-f]{4} [0-9a-f]{4} [0-9a-f]{4} [0-9a-f]{4})",
                    pexpect.EOF,
                ]
            )
            if i == 0:
                child.sendline()
            elif i == 1:
                child.sendline(PASSWORD if child.match[1] in yes else "")
            elif i == 2:
                recovered_identity = child.match[1]
            else:
                break
        child.close()
        assert identity[1] == recovered_identity
        assert photo_sha == hashlib.sha256(photo.read_bytes()).digest()
        assert (
            child.exitstatus == 0 and (work / "restored-public.txt").stat().st_size > 0
        )
        native_kit = work / "native-public.txt"
        child = pexpect.spawn(
            str(helper),
            [
                "restore-sheet",
                "--network",
                "signet",
                "--photo",
                str(native),
                "--public-out",
                str(native_kit),
            ],
            env=dict(env, XDG_RUNTIME_DIR=str(work)),
            encoding="utf-8",
            timeout=40,
        )
        while True:
            idx = child.expect(
                [
                    "press Enter to go on",
                    r"Passphrase for (scanned MS1 \d+ \(letter [A-P]\)|root-grown key [A-P])",
                    r"Independent seat check for @(\d+) of set",
                    pexpect.EOF,
                ]
            )
            if idx == 3:
                break
            if idx == 2:
                child.sendline(external_checks[int(child.match[1])])
                continue
            child.sendline(native_password(child.match[1]) if idx == 1 else "")
        child.close()
        assert child.exitstatus == 0
        assert native_kit.read_bytes() == (work / "restored-public.txt").read_bytes()
        print(
            "Native-only screenshot reproduced the manifest-backed public kit byte for byte."
        )
    if public_demo:
        missing_network = work / "implicit-network.txt"
        no_net = pexpect.spawn(
            str(helper),
            [
                "restore-sheet",
                "--photo",
                str(native),
                "--public-out",
                str(missing_network),
            ],
            env=dict(env, XDG_RUNTIME_DIR=str(work)),
            encoding="utf-8",
            timeout=40,
        )
        # The legacy default is main for manifest restores. An online host may
        # refuse at preflight before the native reader checks the absent network.
        while True:
            gate = no_net.expect(
                [
                    "press Enter to go on",
                    "require an explicit --network",
                    "type the sentence above exactly",
                    "type this phrase: ACCEPT MEMORY RISK",
                ]
            )
            if gate == 0:
                no_net.sendline()
                continue
            if gate != 1:
                no_net.sendline("stop")
            break
        no_net.expect(pexpect.EOF)
        no_net.close()
        assert no_net.exitstatus != 0 and not missing_network.exists()
        # Trusted checks for the drills come from the separately verified recovery
        # kit. The production prompt never supplies the answer from the tested plates.
        trusted = {
            int(re.search(r"@(\d+)=", line)[1]): line
            for line in (work / "restored-public.txt").read_text().splitlines()
            if line.startswith("--seat-check ")
        }
        assert len(trusted) == 2
        for wrong_check in (True, False):
            output = work / (
                "wrong-public.txt" if wrong_check else "checked-public.txt"
            )
            scan = pexpect.spawn(
                str(helper),
                [
                    "restore-sheet",
                    "--scan",
                    "--network",
                    "signet",
                    "--public-out",
                    str(output),
                ],
                env=dict(env, XDG_RUNTIME_DIR=str(work)),
                encoding="utf-8",
                timeout=40,
            )
            while scan.expect(["press Enter to go on", "Scan recovery codes"]) == 0:
                scan.sendline()
            scan.send("\r".join([*public, public[0]]) + "\r")
            scan.sendcontrol("d")
            seen = set()
            while True:
                got = scan.expect(
                    [
                        r"Independent seat check for @(\d+) of set",
                        "Type add to keep these scans",
                        pexpect.EOF,
                    ]
                )
                if got == 2:
                    break
                if got == 1:
                    assert wrong_check
                    scan.sendline()
                else:
                    seat = int(scan.match[1])
                    assert seat not in seen
                    seen.add(seat)
                    scan.sendline(trusted[1 - seat] if wrong_check else trusted[seat])
            scan.close()
            if wrong_check:
                assert scan.exitstatus != 0 and not output.exists()
            else:
                assert seen == set(trusted) and scan.exitstatus == 0
                assert (
                    output.read_bytes() == (work / "restored-public.txt").read_bytes()
                )
        print(
            "Public-only scanner required independent checks and refused a mismatched seat without writing a kit."
        )
    if visible_wallet:
        from visible_wallet_journey import journeys

        journeys(window, work, binaries, xvfb, xdotool)
        return
    if window:
        window.accept()
    desktop()
    if spend_kits:
        sp.run(
            [
                os.sys.executable,
                str(REPO / "ci/fresh-recovery/wallet_surface/kit_spend.py"),
                str(work),
            ],
            env=env,
            check=True,
        )
    if public_demo:
        assert not list(work.rglob("*.html")), (
            "Terminal journey unexpectedly created a recovery HTML file"
        )
    if window:
        assert (work / "reopen-wallet").is_file(), (
            "The desktop test binary did not reopen the saved GUI wallet"
        )
        print(
            f"{layout}: reloaded the saved GUI wallet and matched the minted card and digest; independent cold restore matched."
        )
    else:
        print(
            f"{layout}: one screenshot verified in both processes; desktop import matched two receive and two change addresses."
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", type=Path)
    parser.add_argument(
        "layout",
        nargs="?",
        choices=["draws", "root", "external", "brian-liz"],
        default="draws",
    )
    parser.add_argument(
        "--public-demo-dir",
        type=Path,
        help="Export this disposable, reproducible two-holder signet example to a new directory.",
    )
    parser.add_argument(
        "--gui",
        action="store_true",
        help="Run the Brian/Liz journey through the production GUI on a private X11 display (Linux, AT-SPI and Zenity).",
    )
    parser.add_argument(
        "--spend-kits",
        action="store_true",
        help="Spend regtest funds from each captured personal kit in isolation.",
    )
    parser.add_argument(
        "--visible-wallet",
        action="store_true",
        help="Follow creation and two optical restores into Receive and test the heir on the GUI payment.",
    )
    args = parser.parse_args()
    if args.visible_wallet:
        args.spend_kits = True
    if args.spend_kits and not args.gui:
        parser.error("--spend-kits requires the real --gui journey")

    if args.gui and args.layout != "brian-liz":
        parser.error("--gui exercises the Brian/Liz owner-and-heir preset")
    if args.public_demo_dir and args.layout != "draws":
        parser.error("The public example uses draws.")
    with (
        tempfile.TemporaryDirectory(prefix="refugium-offline-", dir="/dev/shm") as tmp,
        ExitStack() as cleanup,
    ):
        run(
            Path(tmp),
            args.binaries.resolve(),
            args.layout,
            cleanup,
            args.public_demo_dir.resolve() if args.public_demo_dir else None,
            args.gui,
            args.spend_kits,
            args.visible_wallet,
        )
