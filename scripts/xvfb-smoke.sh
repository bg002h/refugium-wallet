#!/usr/bin/env bash
# A real-window smoke run of the launcher under Xvfb (addendum G-4, G-5a):
# the femtovg child draws its first frame; the script then kills it, as a crash;
# the launcher must show UI §10.3's crash text through the message-only child.
# Needs Xvfb, a GL library and G-8's X11 set on the host (`mr-gui --check-libs`).
# usage: [SMOKE_ARGS=--software-render] scripts/xvfb-smoke.sh path/to/mr-gui [display-number]
set -euo pipefail
exe=$(realpath "$1")
n=${2:-87}
work=$(mktemp -d "${TMPDIR:-/tmp}/refugium-xvfb.XXXXXX")
cleanup() {
  pkill -KILL -f -- "^$exe" 2>/dev/null || true
  kill "$xvfb" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT
Xvfb ":$n" -screen 0 1440x1080x24 > "$work/xvfb.log" 2>&1 &
xvfb=$!
sleep 1
mkdir -p "$work/home"
DISPLAY=":$n" HOME="$work/home" XDG_CACHE_HOME="$work/home/.cache" \
  "$exe" --diagnostic ${SMOKE_ARGS:-} > "$work/out.log" 2> "$work/err.log" &
for _ in $(seq 60); do grep -q 'first frame' "$work/err.log" && break; sleep 0.5; done
grep -q 'first frame' "$work/err.log" || { cat "$work/err.log" >&2; echo "smoke: no first frame" >&2; exit 1; }
pkill -KILL -f -- "^$exe --internal-ui-child"
for _ in $(seq 60); do pgrep -f -- "^$exe --internal-message-child" > /dev/null && break; sleep 0.5; done
pgrep -f -- "^$exe --internal-message-child" > /dev/null \
  || { cat "$work/err.log" >&2; echo "smoke: no message window" >&2; exit 1; }
grep -q '^Refugium stopped unexpectedly\.$' "$work/err.log" || { cat "$work/err.log" >&2; exit 1; }
echo "smoke: first frame, crash, message window: ok"
if [ -n "$(find "$work/home" -type f)" ]; then
  echo "smoke: files written under HOME (residuals to record, UI §10.3):" >&2
  find "$work/home" -type f >&2
fi
