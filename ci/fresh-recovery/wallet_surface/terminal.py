#!/usr/bin/python3
"""Terminal transport for the command actually launched by mr-gui.

Line mode (default): the helper's stdin and stderr are a socket the test reads and writes.
PTY mode (REFUGIUM_TERMINAL=pty): the approval route -2 refuses a line terminal, so the helper
runs on a real pty inside `tmux new-session -d -s walk` (socket $XDG_RUNTIME_DIR/tmux) and a
Python driver (scripts/offline-sitting-journey.py) reads and types its screens.
"""
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import time

WRAP = 'mount -t sysfs sysfs /sys; exec "$@"'


def finish(runtime, code):
    tmp = runtime / "terminal-status.new"
    tmp.write_text(str(code))
    tmp.replace(runtime / "terminal-status")
    return code


def tmux(runtime, *args, check=True):
    return subprocess.run(["tmux", "-S", str(runtime / "tmux"), *args], check=check,
                          capture_output=True, text=True).stdout


def pty_mode(runtime):
    # A real isolated network view allows the offline helper to enforce its normal transport
    # checks. The helper-args.json file is what the driver reads to learn the plan path.
    args = sys.argv[1:]
    # PTY mode only: the SI-PHOTO read-back locks about 400 MB, above this host's 8 MiB hard
    # RLIMIT_MEMLOCK and the CI pool's; the GUI's own argv is unchanged (Q-MEM ruling 12-09).
    at = args.index("sit") + 1
    args = [*args[:at], "--best-effort-memory", *args[at:]]
    (runtime / "helper-args.json").write_text(json.dumps(args[args.index("sit"):]))
    command = ["unshare", "-rnm", "--kill-child=KILL", "sh", "-ec", WRAP, "sh", *args[1:]]
    tmux(runtime, "-f", "/dev/null", "new-session", "-d", "-x", "330", "-y", "98", "-s", "walk",
         *command)
    tmux(runtime, "set", "-g", "status", "off")
    tmux(runtime, "set", "-g", "remain-on-exit", "on")
    deadline = time.monotonic() + 1800
    while time.monotonic() < deadline:
        state = tmux(runtime, "list-panes", "-t", "walk", "-F",
                     "#{pane_dead} #{pane_dead_status} #{pane_pid}", check=False).split()
        if len(state) == 3 and state[0] == "1":
            return finish(runtime, state[1] or "1")
        if (runtime / "interrupt").exists() and len(state) == 3:
            try:
                os.killpg(int(state[2]), signal.SIGTERM)
            except ProcessLookupError:
                pass
        time.sleep(0.05)
    tmux(runtime, "kill-server", check=False)
    return finish(runtime, 124)


def main():
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    if len(sys.argv) < 8 or sys.argv[1:4] != ["-e", "/bin/sh", "-c"]:
        raise ValueError("unexpected terminal invocation")
    if os.environ.get("REFUGIUM_TERMINAL") == "pty":
        return int(pty_mode(runtime))
    # A real isolated network view allows the offline helper to enforce its
    # normal transport checks. No production flag disables its protections.
    with socket.socket(socket.AF_UNIX) as channel:
        channel.connect(str(runtime / "terminal.sock"))
        command = ["unshare", "-rnm", "--kill-child=KILL", "sh", "-ec", WRAP, "sh",
                   *sys.argv[2:]]
        proc = subprocess.Popen(command, stdin=channel, stderr=channel,
                                stdout=subprocess.DEVNULL, start_new_session=True,
                                env={**os.environ, "TERM": "xterm-256color"})
        try:
            deadline = time.monotonic() + 180
            while proc.poll() is None:
                if (runtime / "interrupt").exists() or time.monotonic() >= deadline:
                    os.killpg(proc.pid, signal.SIGTERM)
                    break
                time.sleep(0.025)
            code = proc.wait(timeout=3)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGKILL)
                proc.wait()
    return finish(runtime, code)


if __name__ == "__main__":
    sys.exit(main())
