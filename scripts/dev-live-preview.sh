#!/usr/bin/env bash
# Development only. The live-preview dependencies (including notify and the
# Slint interpreter) are not pinned in the normal workspace lock. A locked
# invocation may refuse rather than modifying the shipping dependency set.
# Runs the wallet with Slint's live preview: the UI is read from crates/mr-gui-ui/ui
# at run time and reloads when a .slint file is saved, so a UI edit costs no
# rebuild.
#
# DEVELOPMENT ONLY. Never in CI, tests, review evidence or screenshots: the
# interpreter is a different code path from the compiled UI that ships. The
# window title ends with " (live preview)". crates/mr-gui-ui/build.rs refuses a
# non-debug build with SLINT_LIVE_PREVIEW set. A save by rename (some editors)
# may not reload: restart this script then.
#
# Own target directory, so the normal build is not recompiled on each switch.
set -euo pipefail
for arg in "$@"; do
    case "$arg" in
        --) break ;;
        --release|-r|--profile|--profile=*)
            echo "Do not pass $arg to scripts/dev-live-preview.sh. Live preview is for debug builds only." >&2
            exit 2 ;;
    esac
done
cd "$(dirname "$0")/.."
export SLINT_LIVE_PREVIEW=1
export CARGO_TARGET_DIR=target/live-preview
# Arguments go to mr-gui after --network signet.
exec cargo run --locked -p mr-gui --features slint/live-preview -- --network signet "$@"
