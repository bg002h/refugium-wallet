#!/usr/bin/python3
"""Line-terminal transport for the command actually launched by mr-gui."""
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import time


def main():
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    if len(sys.argv) < 8 or sys.argv[1:4] != ["-e", "/bin/sh", "-c"]:
        raise ValueError("unexpected terminal invocation")
    # A real isolated network view allows the offline helper to enforce its
    # normal transport checks. No production flag disables its protections.
    with socket.socket(socket.AF_UNIX) as channel:
        channel.connect(str(runtime / "terminal.sock"))
        command = ["unshare", "-rnm", "--kill-child=KILL", "sh", "-ec",
                   'mount -t sysfs sysfs /sys; exec "$@"', "sh", *sys.argv[2:]]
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
    tmp = runtime / "terminal-status.new"
    tmp.write_text(str(code))
    tmp.replace(runtime / "terminal-status")
    return code


if __name__ == "__main__":
    sys.exit(main())
