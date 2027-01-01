#!/usr/bin/env bash
# plan-w14s2-s5-gate.sh: the gate of the S5 build plan.
#
# Modes:
#   static        parts 1 to 3: plan checks, the spec gate (+ its self-test), red proofs
#   build         part 4: pin, the per-group nextest list counts, the tests that change exist
#   red <group>   the group's rows exist and ALL fail (a RED commit's proof); group = G1..G6
#   manual        step M: the toolkit manual holds the signer line and "Making a lettered seed"
#   green         static (post-S0) + build + part 5 (each group passes, the 8 CHANGE tests, full CI); not manual
#
# Environment (required; the values are in the plan's "Gates" section):
#   PLAN SPEC COV FOLLOWUPS   the plan, the spec, the coverage TSV and the follow-ups file
#   TK                        the mnemonic-toolkit checkout (manual mode; default: the sibling checkout)
# Needs the `nix develop .#` devShell (cargo-deny, MinGW-w64, and the toolchain that links mr-gui's
# tests), with $HOME/.cargo/bin on its PATH for the installed `mr` (93643997 or later) and `mnemonic`
# (0.106.0 or later).
#
# It does NOT cover: what a row's expected text means beyond the quoted texts; layout, spoken
# text, styling; the xvfb, regtest and Windows jobs (CI on the head); the planted-mutant runs at
# each GREEN (the build report lists them); the parked follow-ups; the Copy button's look and
# position (plan S5-E9); the manual page's prose beyond the greps (step M); the toolkit's own CI jobs.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
# Outside the devShell, rustup's cargo comes first. Inside it, the devShell's own 1.92.0 cargo stays
# first (rustup's cargo there links mr-gui test binaries that cannot load libfontconfig).
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
for v in PLAN SPEC COV FOLLOWUPS; do
  [ -n "${!v:-}" ] || { echo "FAIL environment variable $v not set"; exit 2; }
done
TK=${TK:-/scratch/code/shibboleth/mnemonic-toolkit}
SIGNER="Use a signer that can load this wallet's descriptor. For a Coldcard, that means EDGE firmware (6.6.1X or later on a Mk4 or Mk5, 6.6.1QX or later on a Q)."
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }
check() { python3 -I scripts/plan-w14s2-s5-check.py "$@"; }
crate_of() { case $1 in view) echo refugium-view ;; gui) echo mr-gui ;; esac; }
# FILTER and CHANGE lines of the plan
filters() { grep '^FILTER ' "$PLAN"; }
changes() { grep -E '^CHANGE\+? ' "$PLAN"; }
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
# How many of the named tests `cargo nextest list` shows. -T human: on a pipe the default is
# oneline, whose lines are not indented; human prints one indented name per line.
listed() { # crate binary prefix names...
  local c=$1 b=$2 p=$3; shift 3
  cargo nextest list --locked -T human -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" 2>/dev/null | grep -c "^    $p"
}

part_static() {
  echo "== part 1: plan checks"; check "$@" || bad "plan checks"
  echo "== part 2: the spec gate"
  scripts/s5-spec-gate.sh "$SPEC" > "$out/spec-gate.txt" 2>&1 && good "spec gate: $(grep -c '^ok' "$out/spec-gate.txt") ok lines" || { bad "spec gate"; tail -5 "$out/spec-gate.txt"; }
  scripts/s5-spec-gate.sh --self-test > "$out/spec-self.txt" 2>&1 && good "spec gate self-test" || { bad "spec gate self-test"; tail -5 "$out/spec-self.txt"; }
  echo "== part 3: red proofs of the checker"
  local w; w=$(mktemp -d "$out/red.XXXX")
  sed '5d' "$COV" > "$w/cov-missing"
  awk -F'\t' -v OFS='\t' 'NR==5{$3="NO SUCH QUOTE"}1' "$COV" > "$w/cov-quote"
  sed '5s/\t[^\t]*$/\tno_such_row/' "$COV" > "$w/cov-row"
  sed 's/^| `s5_letter_help` | view | G2 |$/| `s5_letter_help_x` | view | G2 |/' "$PLAN" > "$w/plan-row"
  python3 -I - "$PLAN" "$w/plan-disp" "$w/plan-chg" "$w/plan-case" <<'PY'
import sys
t = open(sys.argv[1], encoding="utf-8").read()
open(sys.argv[2], "w", encoding="utf-8").write(t.replace("`s5-spec-r3-m4`: applied", "x: applied"))
open(sys.argv[3], "w", encoding="utf-8").write(t.replace("CHANGE view create_menu s4_templates G3\n", ""))
open(sys.argv[4], "w", encoding="utf-8").write(t.replace("CASE sorted 1 multisig 16 free no\n", ""))
PY
  prove() { # label expected-text env...
    local label=$1 want=$2; shift 2
    local o; o=$(env "$@" python3 -I scripts/plan-w14s2-s5-check.py 2>&1); local rc=$?
    if [ $rc -eq 1 ] && grep -q "$want" <<<"$o"; then good "red proof: $label fails ($want)"; else bad "red proof: $label did not fail as expected (rc=$rc)"; fi
  }
  prove "deleted coverage line" "spec units without a coverage line" COV="$w/cov-missing"
  prove "bad coverage quote" "coverage quote not on line" COV="$w/cov-quote"
  prove "bad coverage row" "is not in the index" COV="$w/cov-row"
  prove "wrong row name" "index s5_ rows differ" PLAN="$w/plan-row"
  prove "removed disposition" "deferred-minor with no disposition" PLAN="$w/plan-disp"
  prove "removed CHANGE line" "CHANGE lines differ" PLAN="$w/plan-chg"
  prove "removed CASE line" "is not caught by the CASE lines" PLAN="$w/plan-case"
}

part_build() {
  echo "== part 4: build state"
  local rev; rev=$(grep -o 'mr-codec.*rev = "[0-9a-f]*"' Cargo.toml | grep -o '[0-9a-f]\{40\}' | head -1)
  # old on purpose: This plan checks ancestry from its original minimum revision.
  if [ "$rev" = "93643997723a42eff286ae28d7022a8ab4c6cee2" ] || { [ -d "${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}/.git" ] && git -C "${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}" merge-base --is-ancestor 93643997723a42eff286ae28d7022a8ab4c6cee2 "$rev" 2>/dev/null; }; then
    good "mr-codec pin $rev is 93643997 or a descendant"
  # old on purpose: The failure message names that same minimum revision.
  else bad "mr-codec pin is $rev, not 93643997723a42eff286ae28d7022a8ab4c6cee2 or a descendant"; fi
  grep -q "$rev" Cargo.lock || bad "Cargo.lock does not carry the Cargo.toml pin"
  local g c b names n want got
  while read -r _ g c b names; do
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" s5 $names)
    if [ "$got" = "$want" ]; then good "filter $g lists $got/$want"; else bad "filter $g lists $got of $want"; fi
  done < <(filters)
  # each tests-that-change name is listed in its binary
  local k
  for k in view:create_menu gui:create_menu_behaviour; do
    c=${k%%:*}; b=${k##*:}
    names=$(changes | awk -v c="$c" -v b="$b" '$2==c && $3==b {print $4}' | tr '\n' ' ')
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" s4 $names)
    if [ "$got" = "$want" ]; then good "CHANGE tests of $b: $got/$want listed"; else bad "CHANGE tests of $b: $got of $want listed"; fi
  done
  got=$(listed view create_round create_ create_page_heads create_step1_guided_presets)
  [ "$got" = 2 ] && good "red proof base: the list count sees 2 of 2 built create_round tests" || bad "red proof base: the list count gives $got of 2 built create_round tests"
  got=$(listed view create_round create_ create_page_heads no_such_test_s5)
  [ "$got" = 1 ] && good "red proof: with one name missing the list count gives 1 of 2 (its FILTER would fail)" || bad "red proof: with one name missing the list count gives $got, not 1"
}

run_group() { # group mode(red|green)
  local g c b names want
  read -r _ g c b names < <(filters | awk -v g="$1" '$2==g')
  [ -n "$names" ] || { bad "no FILTER line for group $1"; return; }
  want=$(wc -w <<<"$names")
  local runs="$want tests"; [ "$want" = 1 ] && runs="1 test"   # nextest prints "1 test run:" for one test
  local log="$out/run-$1-$2.txt"
  cargo nextest run --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" --no-fail-fast > "$log" 2>&1
  if [ "$2" = red ]; then
    grep -q "$runs run: 0 passed, $want failed" "$log" && good "RED $1: $want rows run, all fail" || bad "RED $1: expected '$want tests run: 0 passed, $want failed' ($log)"
  else
    grep -q "$runs run: $want passed" "$log" && good "GREEN $1: $want rows pass" || bad "GREEN $1: expected '$want tests run: $want passed' ($log)"
  fi
}

part_manual() {
  echo "== step M: the toolkit manual"
  [ -d "$TK/docs/manual/src" ] || { bad "no manual at $TK/docs/manual/src"; return; }
  grep -rqF -- "$SIGNER" "$TK/docs/manual/src" && good "manual holds the signer line (exact)" || bad "manual lacks the signer line (exact text of spec S5-7)"
  grep -rqE '^#+ .*Making a lettered seed' "$TK/docs/manual/src" && good "manual has a heading 'Making a lettered seed'" || bad "manual has no heading 'Making a lettered seed'"
  grep -rqF 'mnemonic final-word' "$TK/docs/manual/src" && good "manual names mnemonic final-word" || bad "manual does not name mnemonic final-word"
}

part_run() {
  echo "== part 5: run"
  local g; for g in G1 G2 G3 G4 G5 G6; do run_group $g green; done
  local k c b names want runs
  for k in view:create_menu gui:create_menu_behaviour; do
    c=${k%%:*}; b=${k##*:}
    names=$(changes | awk -v c="$c" -v b="$b" '$2==c && $3==b {print $4}' | tr '\n' ' ')
    want=$(wc -w <<<"$names"); runs="$want tests"; [ "$want" = 1 ] && runs="1 test"
    cargo nextest run --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" --no-fail-fast > "$out/change-$b.txt" 2>&1
    grep -q "$runs run: $want passed" "$out/change-$b.txt" && good "$want CHANGE tests of $b pass" || bad "CHANGE tests of $b ($out/change-$b.txt)"
  done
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

out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/plan-w14s2-s5-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
case $mode in
  static) part_static ;;
  build) part_build ;;
  red) run_group "${2:?group}" red ;;
  manual) part_manual ;;
  green) part_static --want-post-edits; part_build; part_run ;;
  *) echo "usage: $0 static|build|red <group>|manual|green"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
