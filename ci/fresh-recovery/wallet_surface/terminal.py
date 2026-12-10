#!/usr/bin/python3
"""Terminal transport for the command actually launched by mr-gui.

Line mode (default): the helper's stdin and stderr are a socket the test reads and writes.
PTY mode (REFUGIUM_TERMINAL=pty, or the file $XDG_RUNTIME_DIR/terminal-pty, which survives the launcher's
environment): the approval route -2 refuses a line terminal, so the helper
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
    # The launcher starts the helper under `env -i` with no HOME or XDG_STATE_HOME, and inside this
    # user namespace the home directory is not writable: give the helper a private state directory
    # (the approval route keeps its public wallet there).
    state = runtime / "helper-state"
    state.mkdir(exist_ok=True)
    marker = "/usr/bin/env -i "
    assert marker in args[3], "unexpected helper launch command"
    args[3] = args[3].replace(marker, f"{marker}XDG_STATE_HOME={state} ", 1)
    (runtime / "helper-args.json").write_text(json.dumps(args[args.index("sit"):]))
    command = ["unshare", "-rnm", "--kill-child=KILL", "sh", "-ec", WRAP, "sh", *args[1:]]
    # A sitting before this one leaves its dead pane (remain-on-exit) in the same server: end it
    # here, where this launch is the only one that can race with it.
    tmux(runtime, "kill-server", check=False)
    (runtime / "tmux").unlink(missing_ok=True)
    tmux(runtime, "-f", "/dev/null", "new-session", "-d", "-x", "330", "-y", "98", "-s", "walk",
         *command)
    tmux(runtime, "set", "-g", "status", "off")
    tmux(runtime, "set", "-g", "remain-on-exit", "on")
    deadline = time.monotonic() + 1800
    while time.monotonic() < deadline:
        # tmux leaves pane_pid and pane_dead_status empty while they do not apply, and a pane a
        # signal ended has pane_dead_signal instead: split on | to keep the fields in place.
        fields = tmux(runtime, "list-panes", "-t", "walk", "-F",
                      "#{pane_dead}|#{pane_pid}|#{pane_dead_status}|#{pane_dead_signal}",
                      check=False).strip().split("|")
        if len(fields) == 4 and fields[0] == "1":
            # A signal ends the helper as 128 + N, the shell's way of saying it.
            return finish(runtime, fields[2] or (str(128 + int(fields[3])) if fields[3] else "1"))
        if (runtime / "interrupt").exists() and len(fields) == 4 and fields[1]:
            try:
                os.killpg(int(fields[1]), signal.SIGTERM)
            except ProcessLookupError:
                pass
        time.sleep(0.05)
    tmux(runtime, "kill-server", check=False)
    return finish(runtime, 124)


def main():
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    if len(sys.argv) < 8 or sys.argv[1:4] != ["-e", "/bin/sh", "-c"]:
        raise ValueError("unexpected terminal invocation")
    # The launcher passes the terminal only a small environment, so the PTY driver also marks the
    # mode with a file in the private runtime directory.
    if os.environ.get("REFUGIUM_TERMINAL") == "pty" or (runtime / "terminal-pty").exists():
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
