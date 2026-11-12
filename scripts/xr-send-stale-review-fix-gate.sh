#!/usr/bin/env bash
# xr-send-stale-review-fix-gate.sh: the gate of the FIX document for the stale Review after a Refresh (xhigh-review s8
# OQ-1: a good Balance Refresh that leaves the From member no confirmed output drops Send's Review;
# small-fix track, funds path).
#
# Modes:
#   red         every RED row as printed, against BASE plus the FIX's row and test blocks (no
#               production block): the four new rows fail for their stated reasons, the guard row
#               passes, and the whole stop_1_ family shows 5 passed, 4 failed
#   proof       BASE plus every block (the FIX built as written): every row passes; each planted
#               mutant makes its rows fail (PVIEW: view shows the Review whatever is chosen; PPSBT:
#               psbt holds the bytes whatever is chosen); then the CI jobs that apply to this change
#               on that tree
#   self-test   the gate going RED on a broken row: the gone-drops row without its Review and Save
#               assertions, so PVIEW survives it and the gate must print FAIL
#   all         red then proof
#
# Environment:
#   FIX      the FIX document (required; its ```diff fix-<D|T|R>-<key> blocks are extracted in
#            document order: D production, T tests that change, R new rows)
#   BASE     the commit the trees start from (default: ec0c90880921b209497a8287f3780c60782216b8)
#   OUT      the output dir (default: a new dir under /scratch/cache)
# Each tree builds in its own target/ (never a shared CARGO_TARGET_DIR: a `git archive` copy
# carries commit-time mtimes, and a shared target can run another tree's binary). Needs the
# `nix develop .#` devShell; checks `cargo --version` against the 1.92.0 pin. No bitcoind runs: the
# rows use the scripted core.
#
# It does NOT cover: the windows job (native MinGW nextest and doc tests), the xvfb job, the
# regtest job (scripts/regtest.sh on Core 31.1 and 26.0: no regtest row changes, no Core call
# changes) and the G-13 workflow (CI on the head); the spec delta S1 (proposed wording, P-1) and the
# FOLLOWUPS edits (prose, applied by hand in the GREEN commit); the case of FEWER confirmed
# outputs but some left (a STOP for the architect: no row, no code); a window-level mr-gui row
# (the rows pin SendView and psbt(), which balance_round.rs renders and asks); a Refresh during a
# running Build; a PSBT already saved to a file (left on disk).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
# Outside the devShell, rustup's cargo comes first. Inside it, the devShell's own cargo stays first
# (rustup's cargo there links mr-gui test binaries that cannot load libfontconfig).
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
unset CARGO_TARGET_DIR
mode=${1:-all}
[ -n "${FIX:-}" ] || { echo "FAIL environment variable FIX not set"; exit 2; }
FIX=$(realpath "$FIX")
BASE=${BASE:-ec0c90880921b209497a8287f3780c60782216b8}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/xr-send-stale-review-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE^{commit}") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# Extract the blocks in document order: $out/blocks/NN-<kind>-<key>.diff
extract() {
  rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
  awk -v dir="$out/blocks" '
    /^```diff fix-[DTR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
    inb && /^```$/ { inb = 0; close(f); next }
    inb { print > f }' "$FIX"
  local c; c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
  [ "$c" = 3 ] && good "extracted $c blocks" || bad "extracted $c blocks from $FIX, want 3"
}

# A git tree at $1 from BASE plus the blocks whose kind is in $2 (e.g. "TR" or "DTR").
tree() {
  local dir=$1 kinds=$2 f
  [ ! -e "$dir" ] || { echo "FAIL tree $dir exists (give a fresh OUT)"; exit 2; }
  mkdir -p "$dir"
  git archive "$base_sha" | tar -x -C "$dir"
  find "$dir" -type f -exec touch {} +
  ( cd "$dir" && git init -q -b main . && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m base )
  for f in "$out"/blocks/*.diff; do
    case "$(basename "$f" | cut -d- -f2)" in [$kinds]) ;; *) continue ;; esac
    ( cd "$dir" && git apply --recount "$f" ) && good "applied $(basename "$f") to $(basename "$dir")" \
      || bad "block $(basename "$f") does not apply to $(basename "$dir")"
  done
  ( cd "$dir" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m blocks )
}

# has <log> <fixed string>...: every string is in the log.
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


PUB=crates/refugium-view/tests/send.rs
MOD_RS=crates/refugium-view/src/send/mod.rs
PVIEW='/^                Shows::Built { \.\. } if chosen\.is_none() => {}$/d'
PPSBT='/^        self\.chosen(&self\.listed(balance, restore, node))?;$/d'
NEW='test(/^stop_1_refresh_/)'
FAM='test(/^stop_1_/)'
# RED-1 / RED-2 as printed.
run() { # <tree> <log> <filter>
  ( cd "$1" && cargo nextest run --locked -j 8 -p refugium-view --test send --no-fail-fast -E "$3" ) > "$out/$2.txt" 2>&1
}
# failed_row <log> <row>: the row's line in the log is a FAIL line.
failed_row() { grep -E "FAIL .*send $2\$" "$out/$1.txt" > /dev/null; }
row_fails() { # <label> <log> <row>
  if failed_row "$2" "$3"; then good "$1: $3 fails"; else bad "$1: $3 should fail (see $out/$2.txt)"; fi
}
row_passes() { # <label> <log> <row>
  if grep -qE "PASS .*send $3\$" "$out/$2.txt"; then good "$1: $3 passes"; else bad "$1: $3 should pass (see $out/$2.txt)"; fi
}
GONE=stop_1_refresh_from_member_gone_drops_review
OTHER=stop_1_refresh_other_member_left_drops_review
BACK=stop_1_refresh_from_member_returns_shows_review
SAME=stop_1_refresh_same_outputs_keeps_review
SAVED=stop_1_refresh_from_member_gone_hides_saved_lines

part_red() {
  echo "== red: BASE + row and test blocks (no production block)"
  local t="$out/red"; tree "$t" TR
  run "$t" red-1 "$NEW"; rc=$?
  expect_fail "RED-1 new rows" red-1 '5 tests run: 1 passed, 4 failed' \
    'gone: no Review' 'no Saved lines'
  row_fails "RED-1" red-1 "$GONE"; row_fails "RED-1" red-1 "$OTHER"
  row_fails "RED-1" red-1 "$BACK"; row_fails "RED-1" red-1 "$SAVED"
  row_passes "RED-1 (guard)" red-1 "$SAME"
  [ "$(grep -cF 'no Review' "$out/red-1.txt")" -ge 2 ] && good "RED-1: 'no Review' panics" || bad "RED-1: no 'no Review' panic"
  run "$t" red-2 "$FAM"; rc=$?
  expect_fail "RED-2 stop_1_ family" red-2 '9 tests run: 5 passed, 4 failed'
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof"; tree "$t" DTR
  run "$t" g-1 "$NEW"; rc=$?
  expect_pass "GREEN RED-1 new rows" g-1 '5 tests run: 5 passed'
  run "$t" g-2 "$FAM"; rc=$?
  expect_pass "GREEN RED-2 stop_1_ family" g-2 '9 tests run: 9 passed'
  echo "== proof: plants"
  plant "$t" "$MOD_RS" "$PVIEW"
  run "$t" pview "$NEW"; rc=$?
  expect_fail "PVIEW" pview '5 tests run: 1 passed, 4 failed'
  row_fails PVIEW pview "$GONE"; row_fails PVIEW pview "$OTHER"; row_fails PVIEW pview "$BACK"; row_fails PVIEW pview "$SAVED"
  unplant "$t"
  plant "$t" "$MOD_RS" "$PPSBT"
  run "$t" ppsbt "$NEW"; rc=$?
  expect_fail "PPSBT" ppsbt '5 tests run: 3 passed, 2 failed' 'no PSBT held out'
  row_fails PPSBT ppsbt "$GONE"; row_fails PPSBT ppsbt "$OTHER"
  unplant "$t"
  echo "== CI jobs that apply, on the proof tree"
  step() { local l=$1; shift; ( cd "$t" && "$@" ) > "$out/ci-$l.txt" 2>&1 && good "ci: $l" || bad "ci: $l (see $out/ci-$l.txt)"; }
  local F=refugium-node/test-regtest,refugium-view/test-regtest
  step fmt cargo fmt --all --check
  step nextest cargo nextest run --locked --workspace --all-targets --no-fail-fast
  step nextest-sitting cargo nextest run --locked -p mr-gui --features sitting --all-targets --no-fail-fast
  step doc cargo test --locked --workspace --doc
  step clippy cargo clippy --locked --workspace --all-targets -- -D warnings
  step clippy-sitting cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings
  step clippy-windows cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
  step clippy-regtest cargo clippy --locked -p refugium-node -p refugium-view --features "$F" --all-targets -- -D warnings
  step regtest-release-graph bash -c 'test "$(cargo tree --locked -p mr-gui -e normal,build,features --target all | grep -c test-regtest)" = 0'
  step regtest-no-dep-enables bash -c "! git grep -nE '(^|[{,[:space:]])features *= *\\[[^]]*test-regtest' -- '*Cargo.toml'"
  step deny-self-test bash scripts/deny.sh --self-test
  step codec-check bash scripts/codec-check.sh
  step codec-check-self-test bash scripts/codec-check.sh --self-test
  step sitting-feature-check bash scripts/sitting-feature-check.sh
  step sitting-feature-check-self-test bash scripts/sitting-feature-check.sh --self-test
  step unwrap-deny bash scripts/check-unwrap-deny.sh
  step unwrap-deny-plant bash scripts/check-unwrap-deny-plant-target-test.sh
  step run-decision-test bash ci/run-decision-test.sh
  step code-docs-check bash ci/code-docs-check.sh
  grep -h 'tests run' "$out/ci-nextest.txt" | tail -1
  grep -h 'tests run' "$out/ci-nextest-sitting.txt" | tail -1
  # This checkout (the FIX document and this script) must pass the docs-naming policy too.
  bash ci/code-docs-check.sh > "$out/ci-code-docs-head.txt" 2>&1 && good "code-docs-check on this checkout" \
    || bad "code-docs-check on this checkout (see $out/ci-code-docs-head.txt)"
}

part_self_test() {
  echo "== self-test: the gone-drops row without its Review and Save assertions (the gate must go RED)"
  local t="$out/self-test"; tree "$t" DTR
  local f="$t/$PUB"
  awk -v row="fn $GONE" '
    $0 ~ "^"row"\\(" { inrow = 1 }
    inrow && /^}/ { inrow = 0 }
    inrow && ($0 == "    assert!(v.review.is_none(), \"no Review\");" || $0 == "    assert!(v.save_label.is_none(), \"no Save\");") { next }
    { print }' "$f" > "$f.broken" && mv "$f.broken" "$f"
  [ "$(grep -cF 'assert!(v.review.is_none(), "no Review");' "$f")" = 1 ] && good "self-test: the first row lost its Review assertion" \
    || bad "self-test: the Review assertion count is not 1"
  ( cd "$t" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m broken )
  plant "$t" "$MOD_RS" "$PVIEW"
  run "$t" self-pview "$NEW"; rc=$?
  expect_fail "PVIEW (broken row)" self-pview '5 tests run: 2 passed, 3 failed'
  row_fails "PVIEW (broken row)" self-pview "$GONE"
}

extract
case $mode in
  red) part_red ;;
  proof) part_proof ;;
  self-test) part_self_test ;;
  all) part_red; part_proof ;;
  *) echo "usage: FIX=<doc> $0 red|proof|self-test|all"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
