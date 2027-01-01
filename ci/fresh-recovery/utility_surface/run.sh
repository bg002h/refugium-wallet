#!/usr/bin/env bash
# Build the AccessKit whole-window tests from a clean snapshot of the selected GUI revision.
set -euo pipefail
umask 077
ulimit -c 0
here=$(cd -- "$(dirname -- "$0")" && pwd)
python3 -B "$here/test_transcript.py"
workspace=$(realpath "$here/../..")
src=${MNEMONIC_GUI_SRC:-"$workspace/fresh-utility-work/mnemonic-gui"}
gui_rev=$(git -C "$src" rev-parse --verify HEAD)
: "${CORE_BIN:?set CORE_BIN to Bitcoin Core bin directory}"
: "${MNEMONIC:?set MNEMONIC to the toolkit executable}"
: "${MS:?set MS to the ms executable}"
: "${TOOLKIT_SRC:?set TOOLKIT_SRC to a checkout with the vendored BIP39 wordlist}"
scratch=$(mktemp -d "${TMPDIR:-/tmp}/utility-operator.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/src"
git -C "$src" archive "$gui_rev" | tar -x -C "$scratch/src"
# The GUI's integration tests are modules of one program (tests/all). This one is built as a
# program of its own, beside the helper module that the tutorial file uses.
cat "$scratch/src/tests/all/gui_tutorial_snapshots.rs" "$here/operator.inc.rs" > "$scratch/src/tests/all/fresh_operator.rs"
cat > "$scratch/src/tests/fresh_operator.rs" <<'RS'
#[path = "all/fresh_operator.rs"]
mod journey;
#[path = "tutorial/mod.rs"]
mod tutorial;
RS
export CARGO_TARGET_DIR=${UTILITY_GUI_TARGET:-"${FRESH_BUILD_ROOT:-$workspace/.build}/utility-operator-target"}
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} RUSTC_WRAPPER=
(cd "$scratch/src" && cargo test --locked --test fresh_operator --no-run --message-format=json) > "$scratch/build.jsonl"
driver=$(python3 - "$scratch/build.jsonl" <<'PY'
import json, sys
with open(sys.argv[1]) as stream:
    print(next(r["executable"] for r in map(json.loads, stream)
               if r.get("target", {}).get("name") == "fresh_operator" and r.get("executable")))
PY
)
printf 'mnemonic-gui %s\n' "$gui_rev"
# This machine and the other drill groups use the Linux /usr merge.
# No host profile, RPC cookie, GUI display, wallet or network in this namespace.
exec_flags=(--die-with-parent --unshare-all --clearenv --ro-bind /usr /usr
    --symlink usr/lib /lib --ro-bind /lib64 /lib64 --ro-bind-try /nix/store /nix/store --symlink usr/bin /bin
    --dev /dev --proc /proc --tmpfs /tmp --setenv HOME /tmp --setenv LANG C.UTF-8
    --setenv PATH /tools:/usr/bin --dir /tools --dir /work)
exec_flags+=(--ro-bind "$(command -v bwrap)" /tools/bwrap --ro-bind "$driver" /tools/gui --ro-bind "$(realpath "$MNEMONIC")" /tools/mnemonic
    --ro-bind "$(realpath "$MS")" /tools/ms --ro-bind "$CORE_BIN/bitcoind" /tools/bitcoind
    --ro-bind "$CORE_BIN/bitcoin-cli" /tools/bitcoin-cli
    --ro-bind "$TOOLKIT_SRC/vendor/bip39/src/language/english.rs" /work/words
    --ro-bind "$here/journey.py" /work/journey.py)
bwrap "${exec_flags[@]}" /usr/bin/python3 -I /work/journey.py "${FRESH_UTILITY_BYTES:-16}"
