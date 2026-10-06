#!/usr/bin/env bash
# The real-window tests (crates/mr-gui/tests/xvfb.rs; addendum G-4, G-5a; plan
# U1's Done-when; R1-I9): the launcher with its real UI and message-only
# children under Xvfb, a provoked crash after a real frame and a provoked start
# failure in real windows, each read back off the framebuffer, and a clean
# session. Any file written under HOME, XDG or TMPDIR fails.
#
# Needs Xvfb and G-8's window-system libraries. In CI they come from the
# flake: `nix develop .#xvfb -c scripts/xvfb-tests.sh` (Xvfb, the X11 set,
# Mesa's llvmpipe for femtovg, and a fontconfig with prebuilt caches).
# Locally, any host with Xvfb and the libraries works.
set -euo pipefail
xvfb=${REFUGIUM_XVFB:-Xvfb}
if ! command -v "$xvfb" > /dev/null; then
  echo "xvfb-tests: no $xvfb on PATH (run inside 'nix develop .#xvfb', or set REFUGIUM_XVFB)" >&2
  exit 1
fi
cd "$(git rev-parse --show-toplevel)"
# The ignored tests are exactly the real-window ones; none may be skipped.
cargo nextest run --locked -p mr-gui --test xvfb --run-ignored only \
  --no-fail-fast --no-tests=fail "$@"
