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
import re
import secrets
import shlex
import shutil
import subprocess as sp
import tempfile
import time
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


def run(work, binaries, layout, cleanup):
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
    args = [
        "env",
        "-u",
        "NO_COLOR",
        "TERM=xterm-256color",
        f"XDG_RUNTIME_DIR={work}",
        f"XDG_STATE_HOME={work}/state",
        "LANG=C.UTF-8",
        str(helper),
        "sit",
        "--plan",
        str(approval),
        "--hand-back",
        str(work / "public-keys.txt"),
        "--closing-in",
        str(work / "in.txt"),
        "--closing-out",
        str(work / "out.txt"),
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
            "font.size=9",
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
            paste("".join(secrets.choice("123456") for _ in range(230)))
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

    assert not verify_photo(True)
    keys("Enter")
    wait(title)
    assert verify_photo(False)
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
    # Block the final public transfer after preparation, then retry with the same wallet.
    collision = work / "out.txt"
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
    print(
        f"{layout}: one screenshot verified in both processes; desktop import matched two receive and two change addresses."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", type=Path)
    parser.add_argument(
        "layout", nargs="?", choices=["draws", "root", "external"], default="draws"
    )
    args = parser.parse_args()
    with (
        tempfile.TemporaryDirectory(prefix="refugium-offline-", dir="/dev/shm") as tmp,
        ExitStack() as cleanup,
    ):
        run(Path(tmp), args.binaries.resolve(), args.layout, cleanup)
