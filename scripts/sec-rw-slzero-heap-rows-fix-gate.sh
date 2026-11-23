#!/usr/bin/env bash
# sec-rw-slzero-heap-rows-fix-gate.sh: the gate of the FIX document for the slzero heap rows (secret rows
# rw163-s2-i1-record-drop-untested and rw163-s2-i3-plain-clone-untested; small-fix track, tests only).
#
# Modes:
#   red    BASE as it is (no block): each of the four plants leaves every slzero row green, which is
#          the defect (P1: Record's Drop without `self.data.zeroize()`; P2: preview_save makes and drops
#          a plain Vec<u8> of the body's record bytes; P3: commit does the same; P4: commit
#          encodes the body into a plain Vec<u8>, not a SecretBytes)
#   proof  BASE plus the FIX's blocks: the slzero family passes REPEAT times in a row, and under each
#          plant it fails REPEAT times in a row with the rows and messages the FIX document states;
#          then cargo fmt --check and clippy -D warnings (native) on that tree
#   all    red then proof
#
# Environment:
#   FIX     the FIX document (required; its ```diff fix-<T|R>-<key> blocks are extracted in document
#           order: T the test that changes, R the new rows; exactly 2 blocks)
#   BASE    the commit the tree starts from (default: 4656cd30, origin/main when the FIX was written)
#   OUT     the output dir (default: a new dir under /scratch/cache)
#   REPEAT  runs per state in proof (default 20)
#   JOBS    cargo build and nextest jobs (default 2)
# One tree, built in its own target/: red runs first on BASE, then the blocks are applied and
# committed, so each plant is a one-file change and an incremental build. Needs the `nix develop .#`
# devShell; checks `cargo --version` against the 1.92.0 pin. Linux only (the rows read /proc/self).
#
# It does NOT cover: the windows job (the new rows and helpers are cfg(target_os = "linux") and compile
# out there; clippy for x86_64-pc-windows-gnu is not run), the xvfb, regtest and G-13 jobs (no row of
# theirs changes) and the rest of the workspace suite (CI on the head); plain `cargo test` (libtest
# threads share one heap, so the whole-memory count in the preview/save row is only meant for
# nextest's one-test-per-process runs); preview_inputs, set_inputs, add_item and delete_item (no plant
# targets them); a plain copy that is freed and whose chunk a later same-size allocation reuses before
# the scan is not seen (with a kept-kind marker, edit_rewrite's old.clone() reuses the chunk and P2/P3
# pass): the rows catch the plants as placed and are not a proof that no freed plain copy exists.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
unset CARGO_TARGET_DIR
mode=${1:-all}
[ -n "${FIX:-}" ] || { echo "FAIL environment variable FIX not set"; exit 2; }
FIX=$(realpath "$FIX")
BASE=${BASE:-4656cd30}
REPEAT=${REPEAT:-20}
JOBS=${JOBS:-2}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/sec-rw-slzero-heap-rows-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
fails=0
bad() { echo "FAIL $*"; echo "FAIL $*" >> "$out/fail-lines.txt"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE^{commit}") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# The blocks in document order: $out/blocks/NN-<kind>-<key>.diff
rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
awk -v dir="$out/blocks" '
  /^```diff fix-[TR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
  inb && /^```$/ { inb = 0; close(f); next }
  inb { print > f }' "$FIX"
c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
[ "$c" = 2 ] && good "extracted $c blocks" || bad "extracted $c blocks from $FIX, want 2"

tree=$out/tree
[ ! -e "$tree" ] || { echo "FAIL tree $tree exists (give a fresh OUT)"; exit 2; }
mkdir -p "$tree"
git archive "$base_sha" | tar -x -C "$tree"
find "$tree" -type f -exec touch {} +
( cd "$tree" && git init -q -b main . && git -c core.hooksPath=/dev/null add -A \
    && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m base )

FMT=crates/refugium-view/src/saveload/format.rs
FILE=crates/refugium-view/src/saveload/file.rs
LEAK='        let plain: Vec<u8> = body.items.iter().flat_map(|i| i.records.iter()).flat_map(|r| r.data.iter().copied()).collect(); std::hint::black_box(\&plain); drop(plain);'
# Each plant names its file and a sed program anchored on BASE's line and text.
P1="$FMT|327{/^        self\.data\.zeroize();\$/d}"
P2="$FILE|619{/^        let mut body = self\.body\.clone();\$/a\\
$LEAK
}"
P3="$FILE|679{/^        let mut body = self\.body\.clone();\$/a\\
$LEAK
}"
P4="$FILE|683{s/let plain = SecretBytes::new(body\.encode()\.map_err(|_| SaveError::Full)?);\$/let plain = body.encode().map_err(|_| SaveError::Full)?;/}"
plant() { # <name> <file|sed>: the gate checks that it changed the file
  local f=${2%%|*} prog=${2#*|}
  ( cd "$tree" && sed -i "$prog" "$f" && ! git diff --quiet -- "$f" ) && good "plant $1 applied to $f" \
    || bad "plant $1 did not change $f"
}
unplant() { ( cd "$tree" && git checkout -q -- . ); }
run() { # <log>
  ( cd "$tree" && cargo nextest run --locked --build-jobs "$JOBS" -j "$JOBS" -p refugium-view \
      --test save_file --no-fail-fast slzero_ ) > "$out/$1.txt" 2>&1
}
has() { grep -qF -- "$2" "$out/$1.txt"; }

red() {
  local p
  for p in P1 P2 P3 P4; do
    plant "$p" "${!p}"
    run "red-$p"; rc=$?
    if [ "$rc" -eq 0 ] && has "red-$p" "6 tests run: 6 passed"; then
      good "red $p: no slzero row catches it (6 tests run: 6 passed)"
    else bad "red $p: expected rc 0 and 6 tests run: 6 passed (rc $rc, see $out/red-$p.txt)"; fi
    unplant
  done
}

# expect <label> <log> <rc 0|1> <fixed string>...
expect() {
  local label=$1 log=$2 want=$3 s; shift 3
  if { [ "$want" = 0 ] && [ "$rc" -eq 0 ]; } || { [ "$want" = 1 ] && [ "$rc" -ne 0 ]; }; then :; else
    bad "$label: rc $rc (see $out/$log.txt)"; return; fi
  for s in "$@"; do has "$log" "$s" || { bad "$label: missing '$s' (see $out/$log.txt)"; return; }; done
  return 0
}

proof() {
  local f i p ok
  for f in "$out"/blocks/*.diff; do
    ( cd "$tree" && git apply --recount "$f" ) && good "applied $(basename "$f")" \
      || bad "block $(basename "$f") does not apply"
  done
  ( cd "$tree" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m blocks )
  ok=0
  for i in $(seq 1 "$REPEAT"); do
    run "green-$i"; rc=$?
    expect "green run $i" "green-$i" 0 "9 tests run: 9 passed" && ok=$((ok + 1))
  done
  [ "$ok" = "$REPEAT" ] && good "green: 9 tests run: 9 passed, $ok of $REPEAT runs"
  for p in P1 P2 P3 P4; do
    plant "$p" "${!p}"
    ok=0
    for i in $(seq 1 "$REPEAT"); do
      run "proof-$p-$i"; rc=$?
      case $p in
        P1) expect "proof $p run $i" "proof-$p-$i" 1 "9 tests run: 6 passed, 3 failed" \
              "drop left 48 of the record's 48 checked bytes" \
              "preview_save left a plaintext copy: before 1, after 2" \
              "save (commit) left a copy of the encoded body: before 1, after 3" ;;
        P2) expect "proof $p run $i" "proof-$p-$i" 1 "9 tests run: 8 passed, 1 failed" \
              "preview_save left a plaintext copy: before 1, after 2" ;;
        P3) expect "proof $p run $i" "proof-$p-$i" 1 "9 tests run: 8 passed, 1 failed" \
              "save (commit) left a plaintext copy: before 1, after 1" ;;
        P4) expect "proof $p run $i" "proof-$p-$i" 1 "9 tests run: 8 passed, 1 failed" \
              "save (commit) left a copy of the encoded body: before 1, after 2" ;;
      esac && ok=$((ok + 1))
    done
    [ "$ok" = "$REPEAT" ] && good "proof $p: fails as stated, $ok of $REPEAT runs"
    unplant
  done
  ( cd "$tree" && cargo fmt --all --check ) > "$out/fmt.txt" 2>&1 && good "cargo fmt --check" \
    || bad "cargo fmt --check (see $out/fmt.txt)"
  ( cd "$tree" && cargo clippy --locked -j "$JOBS" -p refugium-view --all-targets -- -D warnings ) \
    > "$out/clippy.txt" 2>&1 && good "clippy -p refugium-view --all-targets -D warnings" \
    || bad "clippy (see $out/clippy.txt)"
}

case $mode in
  red) red ;;
  proof) proof ;;
  all) red; proof ;;
  *) echo "FAIL unknown mode $mode"; exit 2 ;;
esac
echo "gate: $fails failure(s)"
[ "$fails" = 0 ]
