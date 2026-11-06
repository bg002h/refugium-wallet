#!/usr/bin/env bash
# plan-w14s2-s4-gate.sh: the gate of the S4 build plan.
#
# Modes:
#   static        parts 1 to 3: plan checks, the spec gate (+ its self-test), red proofs
#   build         part 4: pin, the per-group nextest list counts, support records, manual grep
#   red <group>   the group's rows exist and ALL fail (a RED commit's proof); group = G1..G8
#   green         static + build + part 5 (each group passes, the 12 existing tests, full CI)
#
# Environment (required; the values are in the plan's "Gates" section):
#   PLAN SPEC COV FOLLOWUPS   the plan, the spec, the coverage TSV and the follow-ups file
#   MANUAL                    the toolkit manual's mr page (default: the sibling checkout)
# Needs $HOME/.cargo/bin first in PATH, the installed `mr` (93643997 or later) and `mnemonic`.
#
# It does NOT cover: what a row's expected text means beyond the quoted texts; layout, spoken
# text, styling; the xvfb, regtest and Windows jobs (CI on the head); the planted-mutant runs at
# each GREEN (the build report lists them); the parked follow-ups.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
for v in PLAN SPEC COV FOLLOWUPS; do
  [ -n "${!v:-}" ] || { echo "FAIL environment variable $v not set"; exit 2; }
done
MANUAL=${MANUAL:-/scratch/code/shibboleth/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md}
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }
check() { python3 -I scripts/plan-w14s2-s4-check.py "$@"; }
crate_of() { case $1 in view) echo refugium-view ;; gui) echo mr-gui ;; esac; }
# FILTER lines of the plan: group crate binary names...
filters() { grep '^FILTER ' "$PLAN"; }
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }

part_static() {
  echo "== part 1: plan checks"; check "$@" || bad "plan checks"
  echo "== part 2: the spec gate"
  scripts/s4-spec-gate.sh "$SPEC" > "$out/spec-gate.txt" 2>&1 && good "spec gate: $(grep -c '^ok' "$out/spec-gate.txt") ok lines" || { bad "spec gate"; tail -5 "$out/spec-gate.txt"; }
  scripts/s4-spec-gate.sh --self-test > "$out/spec-self.txt" 2>&1 && good "spec gate self-test" || { bad "spec gate self-test"; tail -5 "$out/spec-self.txt"; }
  echo "== part 3: red proofs of the checker"
  local w; w=$(mktemp -d "$out/red.XXXX")
  cp "$PLAN" "$w/plan"; cp "$SPEC" "$w/spec"; cp "$FOLLOWUPS" "$w/fol"
  sed '5d' "$COV" > "$w/cov-missing"
  awk -F'\t' -v OFS='\t' 'NR==5{$3="NO SUCH QUOTE"}1' "$COV" > "$w/cov-quote"
  sed '5s/\t[^\t]*$/\tno_such_row/' "$COV" > "$w/cov-row"
  sed 's/^| `s4_days_encoding` | view | G3b |$/| `s4_days_encoding_x` | view | G3b |/' "$PLAN" > "$w/plan-row"
  python3 -I - "$PLAN" "$w/plan-disp" <<'PY'
import sys
t = open(sys.argv[1], encoding="utf-8").read()
open(sys.argv[2], "w", encoding="utf-8").write(t.replace("s4-spec-r1-m5-not-before-low-blocks-hint", "x"))
PY
  prove() { # label expected-text env...
    local label=$1 want=$2; shift 2
    local o; o=$(env "$@" python3 -I scripts/plan-w14s2-s4-check.py 2>&1); local rc=$?
    if [ $rc -eq 1 ] && grep -q "$want" <<<"$o"; then good "red proof: $label fails ($want)"; else bad "red proof: $label did not fail as expected (rc=$rc)"; fi
  }
  prove "deleted coverage line" "spec units without a coverage line" COV="$w/cov-missing"
  prove "bad coverage quote" "coverage quote not on line" COV="$w/cov-quote"
  prove "bad coverage row" "is not in the index" COV="$w/cov-row"
  prove "wrong row name" "index s4_ rows differ" PLAN="$w/plan-row"
  prove "removed disposition" "deferred-minor with no disposition" PLAN="$w/plan-disp"
}

part_build() {
  echo "== part 4: build state"
  local pin; pin=$(grep -A1 'name = "mr-codec"' Cargo.lock | tail -1)
  local rev; rev=$(grep -o 'mr-codec.*rev = "[0-9a-f]*"' Cargo.toml | grep -o '[0-9a-f]\{40\}' | head -1)
  if [ "$rev" = "93643997723a42eff286ae28d7022a8ab4c6cee2" ] || { [ -d "${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}/.git" ] && git -C "${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}" merge-base --is-ancestor 93643997723a42eff286ae28d7022a8ab4c6cee2 "$rev" 2>/dev/null; }; then
    good "mr-codec pin $rev is 93643997 or a descendant"
  else bad "mr-codec pin is $rev, not 93643997723a42eff286ae28d7022a8ab4c6cee2 or a descendant"; fi
  grep -q "$rev" Cargo.lock || bad "Cargo.lock does not carry the Cargo.toml pin"
  local g c b names n want got
  while read -r _ g c b names; do
    want=$(wc -w <<<"$names")
    got=$(cargo nextest list --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" 2>/dev/null | grep -c '^    s4')
    if [ "$got" = "$want" ]; then good "filter $g lists $got/$want"; else bad "filter $g lists $got of $want"; fi
  done < <(filters)
  grep -q 'W-LOUD' "$MANUAL" && grep -q -- '--hot-cold-seed' "$MANUAL" && good "manual already holds W-LOUD and --hot-cold-seed (no lockstep)" || bad "manual lacks W-LOUD or --hot-cold-seed"
}

run_group() { # group mode(red|green)
  local g c b names want
  read -r _ g c b names < <(filters | awk -v g="$1" '$2==g')
  want=$(wc -w <<<"$names")
  local log="$out/run-$1-$2.txt"
  cargo nextest run --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" --no-fail-fast > "$log" 2>&1
  if [ "$2" = red ]; then
    grep -q "$want tests run: 0 passed, $want failed" "$log" && good "RED $1: $want rows run, all fail" || bad "RED $1: expected '$want tests run: 0 passed, $want failed' ($log)"
  else
    grep -q "$want tests run: $want passed" "$log" && good "GREEN $1: $want rows pass" || bad "GREEN $1: expected '$want tests run: $want passed' ($log)"
  fi
}

part_run() {
  echo "== part 5: run"
  local g; for g in G1 G2 G3a G3b G3c G4 G5 G6 G7 G8; do run_group $g green; done
  cargo nextest run --locked -p refugium-view --test create_round -E 'test(=create_step1_guided_presets) | test(=create_step1_advanced_choices) | test(=step1_preset_cards) | test(=create_step1_change_clears_shown) | test(=create_keys_cleared_on_step1_change) | test(=create_page_heads)' > "$out/existing-view.txt" 2>&1
  grep -q '6 tests run: 6 passed' "$out/existing-view.txt" && good "6 existing view tests pass" || bad "existing view tests"
  cargo nextest run --locked -p mr-gui -E 'test(=create_step1_cards_on_screen) | test(=create_step1_cards_per_row) | test(=picking_a_preset_selects_it_and_shows_its_own_notes) | test(=screens_match_their_goldens_at_scale_1) | test(=screens_match_their_goldens_at_scale_1_5) | test(=screens_match_their_goldens_at_scale_2)' > "$out/existing-gui.txt" 2>&1
  grep -q '6 tests run: 6 passed' "$out/existing-gui.txt" && good "6 existing gui tests pass" || bad "existing gui tests"
  echo "== full CI (RULES: Builds and tests)"
  step() { local l=$1; shift; "$@" > "$out/ci-$l.txt" 2>&1 && good "ci: $l" || bad "ci: $l (see $out/ci-$l.txt)"; }
  step fmt cargo fmt --all --check
  step nextest cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8
  step doc cargo test --locked --workspace --doc
  step clippy cargo clippy --locked --workspace --all-targets -- -D warnings
  step clippy-windows cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
  step deny-self-test bash scripts/deny.sh --self-test
  step codec-check bash scripts/codec-check.sh
  step codec-check-self-test bash scripts/codec-check.sh --self-test
  step unwrap-deny bash scripts/check-unwrap-deny.sh
  step run-decision-test bash ci/run-decision-test.sh
  step code-docs-check bash ci/code-docs-check.sh
  grep -h 'tests run' "$out/ci-nextest.txt" | tail -1
}

out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/plan-w14s2-s4-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
case $mode in
  static) part_static ;;
  build) part_build ;;
  red) run_group "${2:?group}" red ;;
  green) part_static --want-post-edits; part_build; part_run ;;
  *) echo "usage: $0 static|build|red <group>|green"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
