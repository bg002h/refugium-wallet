#!/usr/bin/env bash
# W-38 diagnosis (walk-2 PR 4): run crates/mr-gui/tests/w38_xvfb.rs (ignored)
# in a real winit window under a private Xvfb, driven by real X11 key events.
# Never the desktop: DISPLAY and WAYLAND_DISPLAY are unset first, and the
# display number is scanned from :40 up, skipping any with a lock or socket.
#
#   nix develop .#xvfb -c scripts/w38-xvfb-diag.sh [XDOTOOL [KEYMAP.xkb XKBCOMP]]
#
# XDOTOOL: the xdotool binary; without it, $W38_XDOTOOL (the flake's xvfb
# shell sets it, UI D24-E31 item 6).
# KEYMAP.xkb (optional): a full keymap to load first, e.g.
#   xkbcli compile-keymap --layout us \
#     --options compose:caps,shift:both_capslock_cancel > keymap.xkb
# Not covered: Xvfb's xkbcomp rejects that keymap's <LFSH> in two modifier
# maps ("Using Lock, ignoring Shift") and keeps Shift_L alone, so X11 cannot
# carry Omarchy's keymap; W-38's path is Wayland (see the report).
set -euo pipefail
unset DISPLAY WAYLAND_DISPLAY
xdotool=${1:-${W38_XDOTOOL:-}}
if [ -z "$xdotool" ]; then
  echo "w38: no xdotool (pass its path, or set W38_XDOTOOL)" >&2
  exit 1
fi
n=""
for i in $(seq 0 399); do
  c=$(( 40 + ( $$ + i ) % 400 ))
  if [ ! -e "/tmp/.X$c-lock" ] && [ ! -e "/tmp/.X11-unix/X$c" ]; then n=$c; break; fi
done
[ -n "$n" ] || { echo "w38: no free display number" >&2; exit 1; }
echo "w38: display :$n"
Xvfb ":$n" -screen 0 1920x1080x24 -nolisten tcp > /dev/null 2>&1 &
xp=$!
trap 'kill $xp 2>/dev/null; wait $xp 2>/dev/null || true' EXIT
for _ in $(seq 50); do [ -e "/tmp/.X11-unix/X$n" ] && break; sleep 0.1; done
[ -e "/tmp/.X11-unix/X$n" ] || { echo "w38: Xvfb did not start" >&2; exit 1; }
if [ -n "${2:-}" ]; then
  "$3" -w 0 "$2" ":$n"
  "$3" ":$n" - 2> /dev/null | grep -A2 "key <LFSH>" | head -3
fi
cd "$(git rev-parse --show-toplevel)"
DISPLAY=":$n" W38_XDOTOOL="$xdotool" XMODIFIERS= \
  cargo nextest run --locked -p mr-gui --test gui_tests -E 'test(/^w38_xvfb::/)' --run-ignored only --no-capture \
  --no-fail-fast --no-tests=fail
