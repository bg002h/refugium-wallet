#!/usr/bin/env bash
# Needs Bitcoin Core 26.0, which ci/regtest/get-core.sh no longer fetches, and the repository as it was then.
# xr-send-stale-review-fix-gate.sh: the gate of the FIX document for the stale Review after a Refresh (xhigh-review s8
# OQ-1, ruled further by architect xr-send-stale-review-s1: a Refresh that no longer lists every
# coin the PSBT spends withholds Send's Review and shows COINS_GONE_TEXT; small-fix track, funds path).
#
# Modes:
#   red         the RED row run as printed (the stop_1_ family), against BASE plus the FIX's row and
#               test blocks (no production block): ten rows fail for their stated reasons, the guard
#               rows pass, and the family shows 8 passed, 10 failed
#   proof       BASE plus every block (the FIX built as written): all 18 rows pass; each of the seven
#               planted mutants makes its rows fail (PVIEW: view shows the Review whatever
#               coins_gone says; PPSBT: psbt holds the bytes; PREAD: coins_gone compares a read that
#               did not end after the Build; PANY: coins_gone is true after any read; PUNCONF: a read
#               records an output at 0 confirmations as confirmed; PSWAP: coins_gone compares the From
#               member's confirmed count with the spent count in place of membership; PNOTEXT: no COINS_GONE_TEXT in
#               result); then the CI jobs that apply to this change on that tree
#   self-test   the gate going RED on a broken row: the gone-drops row without its Review, Save and
#               coins-gone-line assertions, so PVIEW survives it and the gate must print FAIL.
#               It exits 0 exactly when that one FAIL line is printed (PVIEW (broken row): <the
#               gone-drops row> should fail) and the failure count is 1; it exits non-zero
#               otherwise (a compile error or a mis-applied block is then a failure)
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
# changes) and the G-13 workflow (CI on the head); the spec delta S1 and the FOLLOWUPS edits
# (prose, applied by hand in the GREEN commit); a window-level mr-gui row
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
bad() { echo "FAIL $*"; echo "FAIL $*" >> "$out/fail-lines.txt"; fails=$((fails + 1)); }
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
PVIEW='s/} if self\.coins_gone(built, \*read, balance, restore, node) => {$/} if false => {/'
PPSBT='s/^                if !self\.coins_gone(built, \*read, balance, restore, node) =>$/                if true =>/'
PREAD='/^        if balance\.reads() == read {$/,+2d'
PANY='s/\.any(|p| !c\.confirmed_outpoints\.contains(p))/.any(|_| true)/'
PUNCONF='s/^            row\.unconfirmed = row\.unconfirmed\.saturating_add(o\.sats);$/&\n            if let Some(p) = \&o.outpoint {\n                confirmed_outpoints.insert(p.clone());\n            }/'
PSWAP='/^            built$/,/^                \.any(|p| !c\.confirmed_outpoints\.contains(p))$/c\            c.confirmed_outputs.first().copied().unwrap_or(0) < built.spent.len()'
PNOTEXT='s/^                    v\.result = vec!\[COINS_GONE_TEXT\.to_owned()\];$/                    let _ = COINS_GONE_TEXT;/'
READ_RS=crates/refugium-view/src/balance/read.rs
FAM='test(/^stop_1_/)'
# RED-1 as printed.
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
FEWD=stop_1_refresh_fewer_outputs_drops_review
FEWR=stop_1_refresh_fewer_outputs_returns_shows_review
NEWO=stop_1_refresh_new_output_keeps_review
OLDR=stop_1_build_after_older_read_shows_review
SWAP=stop_1_swap_same_count_hidden
SAVF=stop_1_saved_lines_hidden_fewer
GFG=stop_1_gone_then_failed_read_then_good
SECB=stop_1_second_build_after_gone_shows_new_review
REBF=stop_1_rebuild_fail_after_gone_shows_reason

part_red() {
  echo "== red: BASE + row and test blocks (no production block)"
  local t="$out/red"; tree "$t" TR
  run "$t" red-1 "$FAM"; rc=$?
  expect_fail "RED-1 stop_1_ family" red-1 '18 tests run: 8 passed, 10 failed' \
    'gone: no Review' 'no Saved lines' 'spent: no Review' 'fewer: no Review' 'swap: no Review' \
    'fewer again: no PSBT' 'rebuild failed: no Review'
  row_fails "RED-1" red-1 "$GONE"; row_fails "RED-1" red-1 "$OTHER"
  row_fails "RED-1" red-1 "$BACK"; row_fails "RED-1" red-1 "$SAVED"
  row_fails "RED-1" red-1 "$FEWD"; row_fails "RED-1" red-1 "$FEWR"
  row_fails "RED-1" red-1 "$SWAP"; row_fails "RED-1" red-1 "$SAVF"
  row_fails "RED-1" red-1 "$GFG"; row_fails "RED-1" red-1 "$REBF"
  row_passes "RED-1 (guard)" red-1 "$SAME"; row_passes "RED-1 (guard)" red-1 "$NEWO"
  row_passes "RED-1 (guard)" red-1 "$OLDR"; row_passes "RED-1 (guard)" red-1 "$SECB"
  [ "$(grep -cF 'no Review' "$out/red-1.txt")" -ge 2 ] && good "RED-1: 'no Review' panics" || bad "RED-1: no 'no Review' panic"
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof"; tree "$t" DTR
  run "$t" g-1 "$FAM"; rc=$?
  expect_pass "GREEN RED-1 stop_1_ family" g-1 '18 tests run: 18 passed'
  echo "== proof: plants"
  plant "$t" "$MOD_RS" "$PVIEW"
  run "$t" pview "$FAM"; rc=$?
  expect_fail "PVIEW" pview '18 tests run: 9 passed, 9 failed'
  for r in "$GONE" "$OTHER" "$BACK" "$SAVED" "$FEWD" "$FEWR" "$SWAP" "$SAVF" "$REBF"; do row_fails PVIEW pview "$r"; done
  unplant "$t"
  plant "$t" "$MOD_RS" "$PPSBT"
  run "$t" ppsbt "$FAM"; rc=$?
  expect_fail "PPSBT" ppsbt '18 tests run: 12 passed, 6 failed'
  for r in "$FEWD" "$GONE" "$OTHER" "$SWAP" "$GFG" "$REBF"; do row_fails PPSBT ppsbt "$r"; done
  unplant "$t"
  plant "$t" "$MOD_RS" "$PREAD"
  run "$t" pread "$FAM"; rc=$?
  expect_fail "PREAD" pread '18 tests run: 16 passed, 2 failed'
  row_fails PREAD pread "$OLDR"; row_fails PREAD pread "$SECB"
  unplant "$t"
  plant "$t" "$MOD_RS" "$PANY"
  run "$t" pany "$FAM"; rc=$?
  expect_fail "PANY" pany '18 tests run: 11 passed, 7 failed'
  for r in stop_1_balance_refresh_hides_then_restores "$FEWR" "$SAVED" "$BACK" "$NEWO" "$SAME" "$GFG"; do row_fails PANY pany "$r"; done
  unplant "$t"
  plant "$t" "$READ_RS" "$PUNCONF"
  run "$t" punconf "$FAM"; rc=$?
  expect_fail "PUNCONF" punconf '18 tests run: 17 passed, 1 failed' 'unconfirmed: no Review'
  row_fails PUNCONF punconf "$FEWD"
  unplant "$t"
  plant "$t" "$MOD_RS" "$PSWAP"
  run "$t" pswap "$FAM"; rc=$?
  expect_fail "PSWAP" pswap '18 tests run: 17 passed, 1 failed'
  row_fails PSWAP pswap "$SWAP"
  unplant "$t"
  plant "$t" "$MOD_RS" "$PNOTEXT"
  run "$t" pnotext "$FAM"; rc=$?
  expect_fail "PNOTEXT" pnotext '18 tests run: 14 passed, 4 failed'
  for r in "$FEWD" "$GONE" "$OTHER" "$SAVF"; do row_fails PNOTEXT pnotext "$r"; done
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
  echo "== self-test: the gone-drops row without its Review, Save and coins-gone-line assertions (the gate must go RED)"
  local t="$out/self-test"; tree "$t" DTR
  local f="$t/$PUB"
  awk -v row="fn $GONE" '
    $0 ~ "^"row"\\(" { inrow = 1 }
    inrow && /^}/ { inrow = 0 }
    inrow && ($0 == "    assert!(v.review.is_none(), \"no Review\");" || $0 == "    assert!(v.save_label.is_none(), \"no Save\");" || $0 == "    assert_eq!(v.result, owned(&[COINS_GONE]), \"the coins-gone line\");") { next }
    { print }' "$f" > "$f.broken" && mv "$f.broken" "$f"
  [ "$(grep -cF 'assert!(v.review.is_none(), "no Review");' "$f")" = 1 ] && good "self-test: the first row lost its Review assertion" \
    || bad "self-test: the Review assertion count is not 1"
  ( cd "$t" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m broken )
  plant "$t" "$MOD_RS" "$PVIEW"
  run "$t" self-pview "$FAM"; rc=$?
  expect_fail "PVIEW (broken row)" self-pview '18 tests run: 10 passed, 8 failed'
  row_fails "PVIEW (broken row)" self-pview "$GONE"
}

extract
case $mode in
  red) part_red ;;
  proof) part_proof ;;
  self-test)
    part_self_test
    echo "RESULT: $fails failure(s)"
    # Exit 0 exactly when the one expected FAIL line was printed and it is the only failure; a compile
    # error, a mis-applied block or any other FAIL line exits non-zero.
    if [ "$fails" -eq 1 ] && grep -qF "FAIL PVIEW (broken row): $GONE should fail" "$out/fail-lines.txt"; then
      echo "self-test: the one expected FAIL line was printed"; exit 0
    fi
    echo "self-test: NOT the one expected FAIL line"; exit 1 ;;
  all) part_red; part_proof ;;
  *) echo "usage: FIX=<doc> $0 red|proof|self-test|all"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
