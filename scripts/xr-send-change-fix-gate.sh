#!/usr/bin/env bash
# Needs Bitcoin Core 26.0, which ci/regtest/get-core.sh no longer fetches, and the repository as it was then.
# xr-send-change-fix-gate.sh: the gate of the FIX document for xhigh-review s10 C-1 (Send's change
# stays in the From member's refuge; small-fix track).
#
# Modes:
#   red         every RED row as printed, against BASE plus the FIX's row and test blocks (no
#               production block): each must fail for its stated reason; the Core 26 suite
#               (unchanged) still passes
#   proof       BASE plus every block (the FIX built as written): each row passes; each planted
#               mutant makes its rows fail (PSHAPE: the request without `shape`; PPICK: the pick
#               ignores the shape; PNONE: the `shape.is_some()` guard removed); then the full CI
#               suite of the linux, policy and regtest jobs on that tree
#   self-test   the gate going RED on a broken row: the fast row without its `shape` assertion,
#               so PSHAPE survives it and the gate must print FAIL
#   all         red then proof
#
# Environment:
#   FIX      the FIX document (required; its ```diff fix-<D|T|R>-<key> blocks are extracted in
#            document order: D production, T tests that change, R new rows)
#   BASE     the commit the trees start from (default: 569889ab4b47530f2957b480206b6ed9c376c5d8)
#   CORE31   Bitcoin Core 31.1's bin directory (default: fetched by ci/regtest/get-core.sh 31.1)
#   CORE26   Bitcoin Core 26.0's bin directory (default: fetched by ci/regtest/get-core.sh 26.0)
#   OUT      the output dir (default: a new dir under /scratch/cache)
# Each tree builds in its own target/ (never a shared CARGO_TARGET_DIR: a `git archive` copy
# carries commit-time mtimes, and a shared target can run another tree's binary). Needs the
# `nix develop .#` devShell; checks `cargo --version` against the 1.92.0 pin. Every bitcoind is
# the regtest rows' own (regtest_support), started and stopped by the rows.
#
# It does NOT cover: the windows job (native MinGW nextest and doc tests), the xvfb job and the
# G-13 workflow (CI on the head); the spec delta and FOLLOWUPS annotation (prose, applied by hand
# in the GREEN commit); the Review's "Change, back to this setup" wording, which names no refuge
# (unchanged; s10 N-3); change from a member of another epoch or slot of the same refuge (the open
# half of the FOLLOWUPS ungraded concern); a card with several seatings (each seating's member
# (0, 0) of a shape carries the same `shape k` part: the first in export order is taken, as
# Receive does); signing the built PSBT (s10 M-2).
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
BASE=${BASE:-569889ab4b47530f2957b480206b6ed9c376c5d8}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/xr-send-change-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE^{commit}") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# Core binaries: given, or fetched (and the fetched run dirs removed at exit).
fetched=()
cleanup() { local d; for d in "${fetched[@]}"; do rm -rf "$d"; done; }
trap cleanup EXIT
core() { # $1 version; prints the bin dir
  local bin; bin=$(bash ci/regtest/get-core.sh "$1") || return 1
  fetched+=("$(dirname "$(dirname "$bin")")"); echo "$bin"
}
need_cores() {
  [ -n "${CORE31:-}" ] || CORE31=$(core 31.1) || bad "fetch Core 31.1"
  [ -n "${CORE26:-}" ] || CORE26=$(core 26.0) || bad "fetch Core 26.0"
  "$CORE31/bitcoind" -version 2>/dev/null | head -n 1 | grep -q 'v31\.1\.0' && good "Core 31.1: $CORE31" \
    || bad "CORE31=$CORE31 is not Core 31.1.0"
  "$CORE26/bitcoind" -version 2>/dev/null | head -n 1 | grep -q 'v26\.0\.0' && good "Core 26.0: $CORE26" \
    || bad "CORE26=$CORE26 is not Core 26.0.0"
}

# Extract the blocks in document order: $out/blocks/NN-<kind>-<key>.diff
extract() {
  rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
  awk -v dir="$out/blocks" '
    /^```diff fix-[DTR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
    inb && /^```$/ { inb = 0; close(f); next }
    inb { print > f }' "$FIX"
  local c; c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
  [ "$c" = 4 ] && good "extracted $c blocks" || bad "extracted $c blocks from $FIX, want 4"
}

# A git tree at $1 from BASE plus the blocks whose kind is in $2 (e.g. "TR" or "DTR").
tree() {
  local dir=$1 kinds=$2 f
  rm -rf "$dir"; mkdir -p "$dir"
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

FAST='test(=send_change_stays_in_its_refuge) | test(=send_change_no_shape_part)'
REG='test(=regtest_send_change_stays_in_its_refuge)'
# RED-1 as printed: the two fast rows.
fast() { # <tree> <log>
  ( cd "$1" && cargo nextest run --locked -j 8 -p refugium-view --test send --no-fail-fast -E "$FAST" ) > "$out/$2.txt" 2>&1
}
# RED-2 as printed: the regtest row on Core 31.1.
reg() { # <tree> <log>
  ( cd "$1" && RW_BITCOIN_BIN=$CORE31 RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 \
      cargo nextest run --locked -j 8 -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest \
      --test regtest_send --run-ignored only --no-fail-fast -E "$REG" ) > "$out/$2.txt" 2>&1
}
# RED-3 as printed: scripts/regtest.sh on one Core.
suite() { # <tree> <log> <core bin dir>
  ( cd "$1" && scripts/regtest.sh "$3" ) > "$out/$2.txt" 2>&1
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

BUILD_RS=crates/refugium-view/src/send/build.rs
MOD_RS=crates/refugium-view/src/send/mod.rs
PSHAPE='/^fn change_request(/,/^}/{/^        shape,$/d}'
PPICK='/^                && shape_of(&w\.label) == shape$/d'
PNONE='/^                && shape\.is_some()$/d'
EVERYDAY0=bcrt1q3mry4gv6tkqgv2wxc6wj03jr4500wx3evhssyq8n84tels2dg8esnfexp6
VAULT0=bcrt1q6crat9cs6qzv63axfxqfzzyhzwnh376yyg888yv7as50t52u430qfsyctc
SHAPE1='shape 1 (id c2a070fd)'
DISAGREE='Refugium (mr) and Bitcoin Core derived different addresses for member (0, 0), index 0.'

part_red() {
  echo "== red: BASE + row and test blocks (no production block)"
  local t="$out/red"; tree "$t" TR
  fast "$t" red-1; rc=$?
  expect_fail "RED-1 fast rows" red-1 '2 tests run: 0 passed, 2 failed' \
    "$SHAPE1: the change chain of member (0, 0) of its own shape" \
    'left: [String("wsh(pk(A00c))#aaaaaaab")]' 'right: [String("wsh(pk(B00c))#aaaaaaaf")]' \
    'member (0, 0) with its shape part: stopped at the change step' \
    'left: [GetBlockchainInfo, ValidateAddress, GetAddressInfo, DeriveAddresses]'
  reg "$t" red-2; rc=$?
  expect_fail "RED-2 regtest row" red-2 '1 test run: 0 passed, 1 failed' \
    "the Vault's change is on the Vault's change chain at index 0, not the Everyday refuge's ($EVERYDAY0)" \
    "left: [\"$EVERYDAY0\"]" "right: [\"$VAULT0\"]"
  suite "$t" red-3 "$CORE31"; rc=$?
  expect_fail "RED-3 scripts/regtest.sh on Core 31.1" red-3 \
    'regtest: FAIL' 'refugium-view::regtest_send regtest_send_change_stays_in_its_refuge' \
    'regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)'
  suite "$t" red-3b "$CORE26"; rc=$?
  expect_pass "RED-3 scripts/regtest.sh on Core 26.0 (unchanged)" red-3b 'regtest: Core 260000: 3 of 3 rows passed'
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof"; tree "$t" DTR
  fast "$t" g-1; rc=$?
  expect_pass "GREEN RED-1 fast rows" g-1 '2 tests run: 2 passed'
  reg "$t" g-2; rc=$?
  expect_pass "GREEN RED-2 regtest row" g-2 '1 test run: 1 passed'
  suite "$t" g-3 "$CORE31"; rc=$?
  expect_pass "GREEN RED-3 scripts/regtest.sh on Core 31.1" g-3 'regtest: Core 310100: 17 of 17 rows passed'
  suite "$t" g-3b "$CORE26"; rc=$?
  expect_pass "GREEN scripts/regtest.sh on Core 26.0" g-3b 'regtest: Core 260000: 3 of 3 rows passed'
  echo "== proof: plants"
  plant "$t" "$BUILD_RS" "$PSHAPE"
  fast "$t" pshape-1; rc=$?
  expect_fail "PSHAPE fast" pshape-1 '2 tests run: 1 passed, 1 failed' \
    "$SHAPE1: api::address given its shape" 'left: None' 'right: Some(1)'
  reg "$t" pshape-2; rc=$?
  expect_fail "PSHAPE regtest" pshape-2 '1 test run: 0 passed, 1 failed' "$DISAGREE" 'shape 0: set id: d61ec4786a1ce74d'
  unplant "$t"
  plant "$t" "$MOD_RS" "$PPICK"
  fast "$t" ppick-1; rc=$?
  expect_fail "PPICK fast" ppick-1 '2 tests run: 1 passed, 1 failed' \
    "$SHAPE1: the change chain of member (0, 0) of its own shape" 'left: [String("wsh(pk(A00c))#aaaaaaab")]'
  reg "$t" ppick-2; rc=$?
  expect_fail "PPICK regtest" ppick-2 '1 test run: 0 passed, 1 failed' "$DISAGREE" 'shape 1: set id: d61ec4786a1ce74d'
  unplant "$t"
  plant "$t" "$MOD_RS" "$PNONE"
  fast "$t" pnone-1; rc=$?
  expect_fail "PNONE fast" pnone-1 '2 tests run: 1 passed, 1 failed' \
    'member (0, 0) without one: stopped at the change step' \
    'left: [GetBlockchainInfo, ValidateAddress, GetAddressInfo, DeriveAddresses]'
  unplant "$t"
  echo "== full CI on the proof tree (linux, policy and regtest jobs)"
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
  echo "== self-test: the fast row without its shape assertion (the gate must go RED)"
  local t="$out/self-test"; tree "$t" DTR
  # Delete the 5-line assert_eq! whose first argument is the recorded request's shape.
  local f="$t/crates/refugium-view/tests/send.rs"
  awk '{ l[NR] = $0 } END { for (i = 1; i <= NR; i++) {
         if (l[i] == "        assert_eq!(" && l[i+1] == "            rec.0.lock().unwrap()[0].shape,") { i += 4; continue }
         print l[i] } }' "$f" > "$f.broken" && mv "$f.broken" "$f"
  grep -q 'api::address given its shape' "$f" && bad "self-test: the assertion is still in the row"
  ( cd "$t" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m broken )
  plant "$t" "$BUILD_RS" "$PSHAPE"
  fast "$t" self-pshape; rc=$?
  expect_fail "PSHAPE fast (broken row)" self-pshape '2 tests run: 1 passed, 1 failed' "$SHAPE1: api::address given its shape"
}

extract
case $mode in
  red) need_cores; part_red ;;
  proof) need_cores; part_proof ;;
  self-test) part_self_test ;;
  all) need_cores; part_red; part_proof ;;
  *) echo "usage: FIX=<doc> $0 red|proof|self-test|all"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
