#!/usr/bin/env bash
# sec-rw-mrgui-zero-free-fix-gate.sh: the gate of the FIX document for unit sec-rw-mrgui-zero-free
# (secret rows secfix-rw-sldlg-zxcvbn-copies and secfix-rw-sldlg-model-draft-churn: mr-gui's
# global allocator zeroes every block it frees and moves every resize; small-fix track).
#
# Modes:
#   red     BASE plus the FIX's row block (no production block: `ZeroFree` defers to the inner
#           allocator, as the base's System does): the seven rows run as printed in FIX
#           section 6; six fail, each for its stated reason, and the guard row passes
#   proof   BASE plus every block (the FIX built as written): the seven rows pass; each of
#           five planted mutants makes its rows fail (PHALF: dealloc zeroes only the block's
#           second half; PSKIP: dealloc zeroes from byte 32 on; PINNER: realloc defers to the
#           inner realloc; PFREEFAIL: realloc frees the old block when the new one is null;
#           PNOGLOBAL: main.rs loses its #[global_allocator] line; and, printed as info only,
#           PNOBAR: the optimization barrier removed); then cargo fmt --check,
#           clippy -D warnings on the workspace for the Linux and the x86_64-pc-windows-gnu
#           targets, scripts/check-unwrap-deny.sh --static-only, and mr-gui's whole nextest
#           suite on that tree
#   all     red then proof
#
# Environment:
#   FIX   the FIX document (required; its ```diff fix-<D|R>-<key> blocks are extracted in
#         document order and applied R first, then D: D production and spec, R rows)
#   BASE  the commit the trees start from (default: 3400a779, origin/main when the FIX was written)
#   OUT   the output dir (default: a new dir under /scratch/cache)
#   JOBS  nextest build and run jobs (default: 2; the host is RAM-bound)
# Each tree builds in its own target/ (never a shared CARGO_TARGET_DIR). Checks `cargo --version`
# against the 1.92.0 pin. Run it inside the dev shell (`nix develop "git+file://$PWD" -c bash <this>`), with no
# DISPLAY or WAYLAND_DISPLAY, as CI's linux job does.
#
# It does NOT cover: the windows job (MinGW nextest and doc tests: the main.rs row is Linux only,
# the other six rows run there in CI), the xvfb job, the regtest job, the G-13 workflow, the
# other crates' nextest suites (CI on the head: no code outside mr-gui changes), the
# deny/codec jobs and check-unwrap-deny's planted clippy runs, a mutant that drops the
# optimization barrier (the info plant PNOBAR shows no row sees it; FIX section 3 argues it), and
# residue outside the allocator (FIX section 8).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
unset CARGO_TARGET_DIR
mode=${1:-all}
[ -n "${FIX:-}" ] || { echo "FAIL environment variable FIX not set"; exit 2; }
FIX=$(realpath "$FIX")
BASE=${BASE:-3400a779335e11d21b481aec482aa468bb6f432c}
JOBS=${JOBS:-2}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/sec-rw-mrgui-zero-free-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
fails=0
bad() { echo "FAIL $*"; echo "FAIL $*" >> "$out/fail-lines.txt"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE^{commit}") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# Extract the blocks in document order: $out/blocks/NN-<kind>-<key>.diff
extract() {
  rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
  awk -v dir="$out/blocks" '
    /^```diff fix-[DR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
    inb && /^```$/ { inb = 0; close(f); next }
    inb { print > f }' "$FIX"
  local c; c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
  [ "$c" = 3 ] && good "extracted $c blocks" || bad "extracted $c blocks from $FIX, want 3"
}

# A git tree at $1 from BASE plus the blocks whose kind is in $2 ("R" or "DR").
tree() {
  local dir=$1 kinds=$2 f
  [ ! -e "$dir" ] || { echo "FAIL tree $dir exists (give a fresh OUT)"; exit 2; }
  mkdir -p "$dir"
  git archive "$base_sha" | tar -x -C "$dir"
  find "$dir" -type f -exec touch {} +
  ( cd "$dir" && git init -q -b main . && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m base )
  # The row block first: it creates zero_free.rs, which the code block then changes.
  for f in "$out"/blocks/*-R-*.diff "$out"/blocks/*-D-*.diff; do
    [ -e "$f" ] || continue
    case "$(basename "$f" | cut -d- -f2)" in [$kinds]) ;; *) continue ;; esac
    ( cd "$dir" && git apply --recount "$f" ) && good "applied $(basename "$f") to $(basename "$dir")" \
      || bad "block $(basename "$f") does not apply to $(basename "$dir")"
  done
  ( cd "$dir" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m blocks )
}

has() { local l=$1 s; shift; for s in "$@"; do grep -qF -- "$s" "$out/$l.txt" || return 1; done; }
expect_fail() { # <label> <log> <fixed string>...
  local label=$1 log=$2; shift 2
  if [ "$rc" -ne 0 ] && has "$log" "$@"; then good "$label: fails ($*)"
  else bad "$label: expected a failure showing: $* (rc $rc, see $out/$log.txt)"; fi
}
expect_pass() { # <label> <log> <fixed string>...
  local label=$1 log=$2; shift 2
  if [ "$rc" -eq 0 ] && has "$log" "$@"; then good "$label: $*"
  else bad "$label: expected rc 0 and: $* (rc $rc, see $out/$log.txt)"; fi
}
plant() { # <tree> <file> <sed program>: the gate checks that it changed the file
  ( cd "$1" && sed -i "$3" "$2" && ! git diff --quiet -- "$2" ) || bad "plant did not change $2"
}
unplant() { ( cd "$1" && git checkout -q -- . ); }

ZF=crates/mr-gui/src/zero_free.rs
MAIN=crates/mr-gui/src/main.rs
PHALF='s/^    unsafe { std::ptr::write_bytes(p, 0, len) };$/    unsafe { std::ptr::write_bytes(p.add(len \/ 2), 0, len - len \/ 2) };/'
PSKIP='s/^    unsafe { std::ptr::write_bytes(p, 0, len) };$/    if len > 32 { unsafe { std::ptr::write_bytes(p.add(32), 0, len - 32) } };/'
PINNER='s/^        let q = unsafe { self\.0\.alloc(new) };$/        let q = unsafe { self.0.realloc(ptr, layout, new_size) };\n        return q;/'
PFREEFAIL='s/^        \/\/ A null `q` leaves `ptr` live and unchanged, as `GlobalAlloc` requires\.$/        if q.is_null() { unsafe { self.dealloc(ptr, layout) } }/'
PNOBAR='/^    zeroize::optimization_barrier(/d'
PNOGLOBAL='/^#\[global_allocator\]$/d'
ROWS='test(/(^|::)zf_/)'
# The rows as printed in FIX section 6.
run() { # <tree> <log>
  ( cd "$1" && cargo nextest run --locked --build-jobs "$JOBS" -j "$JOBS" -p mr-gui --lib --bins \
      --test zero_free_residue --no-fail-fast -E "$ROWS" ) > "$out/$2.txt" 2>&1
}
row_fails() { # <label> <log> <row>
  if grep -qE "FAIL .*[ :]$3\$" "$out/$2.txt"; then good "$1: $3 fails"; else bad "$1: $3 should fail (see $out/$2.txt)"; fi
}
row_passes() { # <label> <log> <row>
  if grep -qE "PASS .*[ :]$3\$" "$out/$2.txt"; then good "$1: $3 passes"; else bad "$1: $3 should pass (see $out/$2.txt)"; fi
}
RED_ROWS="zf_free_zeroes_whole_block zf_realloc_grow_zeroes_old zf_realloc_shrink_zeroes_old
 zf_main_installs_zero_free zf_zxcvbn_frees_no_password zf_create_draft_frees_no_name"
ALL="$RED_ROWS zf_realloc_fail_keeps_block"

part_red() {
  echo "== red: BASE + the row block (no production block)"
  local t="$out/red" r; tree "$t" R
  run "$t" red; rc=$?
  expect_fail "RED" red '7 tests run: 1 passed, 6 failed' \
    'freed block keeps 4096 of 4096 bytes nonzero' 'old block keeps 4096 of 4096 bytes nonzero' \
    'freed block keeps 4064 marker bytes' \
    'blocks freed holding the password after the strength check: 144' \
    'blocks freed holding the name after a draft: 4'
  for r in $RED_ROWS; do row_fails RED red "$r"; done
  row_passes RED red zf_realloc_fail_keeps_block
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof" r; tree "$t" DR
  run "$t" green; rc=$?
  expect_pass "GREEN" green '7 tests run: 7 passed'
  for r in $ALL; do row_passes GREEN green "$r"; done
  echo "== proof: plants"
  # main.rs only first: the lib built for GREEN is reused.
  plant "$t" "$MAIN" "$PNOGLOBAL"; run "$t" pnoglobal; rc=$?
  expect_fail PNOGLOBAL pnoglobal 'freed block keeps 4064 marker bytes'
  row_fails PNOGLOBAL pnoglobal zf_main_installs_zero_free; unplant "$t"
  plant "$t" "$ZF" "$PHALF"; run "$t" phalf; rc=$?
  expect_fail PHALF phalf 'freed block keeps 2048 of 4096 bytes nonzero'
  for r in zf_free_zeroes_whole_block zf_realloc_grow_zeroes_old zf_realloc_shrink_zeroes_old \
    zf_main_installs_zero_free zf_zxcvbn_frees_no_password zf_create_draft_frees_no_name; do row_fails PHALF phalf "$r"; done; unplant "$t"
  plant "$t" "$ZF" "$PSKIP"; run "$t" pskip; rc=$?
  expect_fail PSKIP pskip 'freed block keeps 32 of 4096 bytes nonzero'
  for r in zf_free_zeroes_whole_block zf_realloc_grow_zeroes_old zf_realloc_shrink_zeroes_old zf_zxcvbn_frees_no_password zf_create_draft_frees_no_name; do
    row_fails PSKIP pskip "$r"; done; unplant "$t"
  plant "$t" "$ZF" "$PINNER"; run "$t" pinner; rc=$?
  expect_fail PINNER pinner 'old block keeps 4096 of 4096 bytes nonzero'
  for r in zf_realloc_grow_zeroes_old zf_realloc_shrink_zeroes_old zf_zxcvbn_frees_no_password zf_create_draft_frees_no_name; do
    row_fails PINNER pinner "$r"; done; unplant "$t"
  plant "$t" "$ZF" "$PFREEFAIL"; run "$t" pfreefail; rc=$?
  expect_fail PFREEFAIL pfreefail 'the old block was freed when the resize failed'
  row_fails PFREEFAIL pfreefail zf_realloc_fail_keeps_block; unplant "$t"
  # Not gating (header): with the barrier gone, does any row see it? Printed for FIX section 6.
  plant "$t" "$ZF" "$PNOBAR"; run "$t" pnobar; rc=$?
  echo "info PNOBAR: rc $rc; $(grep -E '^ +Summary' "$out/pnobar.txt" | tail -1)"; unplant "$t"
  echo "== proof: CI jobs on the tree (Linux)"
  ( cd "$t" && cargo fmt --all --check ) > "$out/fmt.txt" 2>&1; rc=$?
  [ "$rc" -eq 0 ] && good "cargo fmt --check" || bad "cargo fmt --check (see $out/fmt.txt)"
  ( cd "$t" && cargo clippy --locked --workspace --all-targets -j "$JOBS" -- -D warnings ) > "$out/clippy.txt" 2>&1; rc=$?
  [ "$rc" -eq 0 ] && good "clippy -D warnings" || bad "clippy -D warnings (see $out/clippy.txt)"
  ( cd "$t" && cargo clippy --locked --workspace --all-targets -j "$JOBS" --target x86_64-pc-windows-gnu \
      -- -D warnings ) > "$out/clippy-win.txt" 2>&1; rc=$?
  [ "$rc" -eq 0 ] && good "clippy -D warnings (x86_64-pc-windows-gnu)" \
    || bad "clippy -D warnings x86_64-pc-windows-gnu (see $out/clippy-win.txt)"
  ( cd "$t" && bash scripts/check-unwrap-deny.sh --static-only ) > "$out/unwrap-deny.txt" 2>&1; rc=$?
  [ "$rc" -eq 0 ] && good "check-unwrap-deny --static-only" || bad "check-unwrap-deny (see $out/unwrap-deny.txt)"
  ( cd "$t" && cargo nextest run --locked --build-jobs "$JOBS" -j "$JOBS" -p mr-gui --all-targets \
      --no-fail-fast ) > "$out/mrgui.txt" 2>&1; rc=$?
  if [ "$rc" -eq 0 ]; then good "mr-gui nextest: $(grep -E '^ +Summary' "$out/mrgui.txt" | tail -1)"
  else bad "mr-gui nextest (see $out/mrgui.txt)"; fi
}

extract
case "$mode" in
  red) part_red ;;
  proof) part_proof ;;
  all) part_red; part_proof ;;
  *) echo "usage: FIX=<doc> $0 [red|proof|all]"; exit 2 ;;
esac
echo "fails: $fails"
[ "$fails" -eq 0 ]
