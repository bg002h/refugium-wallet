#!/usr/bin/env python3
"""Exercise a fresh signet sitting, one real terminal screenshot, and a new desktop importer.

Usage: offline-sitting-journey.py /path/to/paired/linux/bin [draws|root|external]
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


def executable(name, store_glob):
    found = shutil.which(name) or next(Path("/nix/store").glob(store_glob), None)
    if not found:
        raise RuntimeError(f"{name} is required")
    return str(found)


def run(work, binaries, layout, cleanup, public_demo=None):
    # Only the isolated public drill can export screenshots. The regular drill
    # keeps its independently generated test secrets inside the temporary directory.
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

    desktop()
    (approval,) = work.glob("refugium-approval-*.json")
    assert json.loads(approval.read_text())["network"] == "signet"
    assert not list(work.glob("*closing*")) and not list(work.glob("*result*"))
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
    gui_args = json.loads((work / "helper-args.json").read_text())
    assert gui_args[gui_args.index("--plan") + 1] == str(approval)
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
    chose = False
    last_step = None
    for _ in range(85):
        state = screen()
        marker = next(
            (
                m
                for m in (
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
        if "Enter to continue to mint" in state:
            break
        if "Roll one die" in state:
            paste("".join(choose_roll("123456") for _ in range(230)))
            roll_count += 1
            wait("100%")
            keys("Enter")
            wait("Choose seed passphrase")
            continue
        if "Choose seed passphrase" in state:
            # Equip the first drawn key or the root with a password.
            if not chose:
                keys("y")
                yes.add("root 1" if layout == "root" else "key B")
                chose = True
            else:
                keys("n")
            continue
        if "Enter seed passphrase" in state or "Confirm seed passphrase" in state:
            paste(PASSWORD)
        keys("Enter")
    else:
        raise RuntimeError("Seed creation did not reach the creator sheet")
    assert chose and roll_count
    keys("Enter")
    title = "EXTERNAL SIGNING KEYS" if layout == "external" else "ALL HOLDERS"
    for _ in range(80):
        state = screen()
        if title in state:
            break
        if any(
            prompt in state
            for prompt in ("press Enter to go on", "Enter  Continue", "verify: passed")
        ):
            keys("Enter")
        else:
            time.sleep(0.15)
    s = wait(title)
    for name in ("Brian", "Robin") if layout != "external" else ("Brian",):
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

    def verify_photo(wrong):
        keys("f")
        wait("JPEG or PNG")
        paste(str(photo))
        keys("Enter")
        slot_prompt = re.compile(r"Type the passphrase for (root \d+|key [A-P])")
        deadline = time.monotonic() + 30
        last = None
        while time.monotonic() < deadline:
            state = screen()
            if "CREATOR SHEET NOT VERIFIED" in state:
                return False
            if "CREATOR SHEET VERIFIED" in state:
                return True
            prompts = slot_prompt.findall(state)
            if prompts and prompts[-1] != last:
                last = prompts[-1]
                if last in yes:
                    paste("incorrect public test value" if wrong else PASSWORD)
                keys("Enter")
            else:
                time.sleep(0.1)
        raise RuntimeError("Photo readback did not finish")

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
        wait("Still needed:")
        capture("02-missing")
        paste(seeds[1] + "\n")
        keys("C-d")
        answer_scanned_sheet()
        wait("Repaired 1")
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
        r"Public result SHA-256 for desktop import:\s*([0-9a-f]{64})", verified
    )
    assert identity
    (work / "offline-comparison.txt").write_text(identity[1])
    keys("Enter")
    wait(title)
    for name, other in [("Brian", "Robin"), ("Robin", "Brian")]:
        print("Opening kit for", name, flush=True)
        keys("h")
        wait("Type show")
        paste("show")
        keys("Enter")
        holder = wait(f"Holder kit: {name}")
        assert other not in holder
        if public_demo:
            capture("07-kit-" + name.lower())
    # Block the final public transfer after preparation, then retry with the same wallet.
    collision = Path(gui_args[gui_args.index("--closing-out") + 1])
    if layout == "draws":
        collision.mkdir()
    keys("Enter")
    wait("type finish")
    paste("finish")
    keys("Enter")
    if layout == "draws":
        wait("Public transfer pending")
        assert not list(work.glob("refugium-result-*.json"))
        collision.rmdir()
        keys("Enter")
    wait("Press Enter to wipe")
    assert list(work.glob("refugium-result-*.json"))
    keys("Enter")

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
                r"Public result SHA-256 recorded on this sheet: ([0-9a-f]{64})",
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
    assert child.exitstatus == 0 and (work / "restored-public.txt").stat().st_size > 0
    desktop()
    if public_demo:
        assert not list(work.rglob("*.html")), (
            "Terminal journey unexpectedly created a recovery HTML file"
        )
    print(
        f"{layout}: one screenshot verified in both processes; desktop import matched two receive and two change addresses."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", type=Path)
    parser.add_argument(
        "layout", nargs="?", choices=["draws", "root", "external"], default="draws"
    )
    parser.add_argument(
        "--public-demo-dir",
        type=Path,
        help="Export this disposable, reproducible two-holder signet example to a new directory.",
    )
    args = parser.parse_args()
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
        )
