#!/usr/bin/env bash
# plan-w14s2-s6-gate.sh: the gate of the S6 build plan.
#
# Modes:
#   static        parts 1 to 3: plan checks, the spec gate (+ its self-test), red proofs
#   s0            parts 1 to 3 with the post-S0 checks: E1-E9, F1, T1
#   build         part 4: pin, the per-group nextest list counts, the tests that change exist
#   red <group>   the group's rows and its CHANGE tests exist and ALL fail (a RED commit's proof);
#                 group = G1..G7; `red G0` expects the one row to PASS (it is written GREEN)
#   green         static (post-S0) + build + part 5 (each group passes, the CHANGE tests, twins, full CI)
#
# Environment: FOLLOWUPS and SPEC_UI (required; the follow-ups file and SPEC_ui, in the plan's
# "Gates" section); PLAN, SPEC, COV (default: the plan, the spec and the coverage map);
# OUT (output directory; default a new directory under /scratch/cache).
# Needs the `nix develop .#` devShell (cargo-deny, MinGW-w64, and the toolchain that links mr-gui's
# tests), with $HOME/.cargo/bin on its PATH only OUTSIDE the devShell, and the installed `mr`
# (93643997 or later) and `mnemonic` for the spec gate.
#
# It does NOT cover: what a row's expected text means beyond the quoted texts; layout, spoken
# text, styling; the xvfb, regtest and Windows jobs (CI on the head); the planted-mutant runs at
# each GREEN (the build report lists them) and the controller's mutation gate; the parked
# follow-ups; the Preset flow beyond the existing tests; the E3 cite (no "(at", so the spec gate
# does not read it); a spec sentence the coverage author did not list.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
export PLAN=${PLAN:-design/PLAN_w14s2_s6.md}
export SPEC=${SPEC:-design/SPEC_w14s2_s6_kits.md}
export COV=${COV:-design/PLAN_w14s2_s6-coverage.tsv}
for v in FOLLOWUPS SPEC_UI; do
  [ -n "${!v:-}" ] || { echo "FAIL environment variable $v not set"; exit 2; }
done
export FOLLOWUPS SPEC_UI
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }
check() { python3 -I scripts/plan-w14s2-s6-check.py "$@"; }
crate_of() { case $1 in view) echo refugium-view ;; gui) echo mr-gui ;; esac; }
filters() { grep '^FILTER ' "$PLAN"; }
changes() { grep -E '^CHANGE\+? ' "$PLAN"; }
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
# How many of the named tests `cargo nextest list` shows. -T human: one indented name per line.
listed() { # crate binary names...
  local c=$1 b=$2; shift 2
  cargo nextest list --locked -T human -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" 2>/dev/null | grep -c "^    [a-z]"
}

part_static() {
  echo "== part 1: plan checks"; check "$@" || bad "plan checks"
  echo "== part 2: the spec gate"
  mkdir -p "$out/spec-tmp"
  TMPDIR="$out/spec-tmp" scripts/s6-spec-gate.sh "$SPEC" > "$out/spec-gate.txt" 2>&1 && good "spec gate: $(grep -c '^ok' "$out/spec-gate.txt") ok lines" || { bad "spec gate"; tail -5 "$out/spec-gate.txt"; }
  TMPDIR="$out/spec-tmp" scripts/s6-spec-gate.sh --self-test > "$out/spec-self.txt" 2>&1 && good "spec gate self-test" || { bad "spec gate self-test"; tail -5 "$out/spec-self.txt"; }
  if [ "${1:-}" = --want-post-edits ]; then
    if [ -z "$(ls -A "$out/spec-tmp")" ]; then good "spec gate (T1): no temp directory left behind"; else bad "spec gate (T1): left $(ls "$out/spec-tmp" | wc -l) temp entries"; fi
  fi
  echo "== part 3: red proofs of the checker"
  local w; w=$(mktemp -d "$out/red.XXXX")
  sed '5d' "$COV" > "$w/cov-missing"
  awk -F'\t' -v OFS='\t' 'NR==5{$1="NO SUCH QUOTE"}1' "$COV" > "$w/cov-quote"
  sed '5s/\t[^\t]*$/\tno_such_row/' "$COV" > "$w/cov-row"
  sed 's/^| `s6_closing_line` | view | G4 |$/| `s6_closing_line_x` | view | G4 |/' "$PLAN" > "$w/plan-row"
  python3 -I - "$PLAN" "$w/plan-disp" "$w/plan-chg" "$w/plan-item" "$w/plan-err" <<'PY'
import sys
t = open(sys.argv[1], encoding="utf-8").read()
def w(i, s):
    open(sys.argv[i], "w", encoding="utf-8").write(s)
w(2, t.replace("DISP s6-spec-r3-m4 ", "DISP x-m4 "))
w(3, t.replace("CHANGE view create_menu s4_rail_ten_steps G1\n", ""))
w(4, t.replace("ITEM 7 G2", "ITEM X G2"))
w(5, t.replace("ERRATUM S6-E5 G4", "ERRATUM S6-EX G4"))
PY
  prove() { # label expected-text env...
    local label=$1 want=$2; shift 2
    local o; o=$(env "$@" python3 -I scripts/plan-w14s2-s6-check.py 2>&1); local rc=$?
    if [ $rc -eq 1 ] && grep -q "$want" <<<"$o"; then good "red proof: $label fails ($want)"; else bad "red proof: $label did not fail as expected (rc=$rc)"; fi
  }
  prove "deleted coverage line" "has no coverage line" COV="$w/cov-missing"
  prove "bad coverage quote" "occurs 0 times in the spec" COV="$w/cov-quote"
  prove "bad coverage row" "is not in the index" COV="$w/cov-row"
  prove "wrong row name" "index s6_ rows differ" PLAN="$w/plan-row"
  prove "removed disposition" "has no DISP line" PLAN="$w/plan-disp"
  prove "removed CHANGE line" "CHANGE lines differ" PLAN="$w/plan-chg"
  prove "removed ITEM line" "no .ITEM 7. line" PLAN="$w/plan-item"
  prove "removed ERRATUM line" "no .ERRATUM S6-E5. line" PLAN="$w/plan-err"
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
  local g c b names want got
  while read -r _ g c b names; do
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" $names)
    if [ "$got" = "$want" ]; then good "filter $g lists $got/$want"; else bad "filter $g lists $got of $want"; fi
  done < <(filters)
  local k
  for k in $(changes | awk '{print $2 ":" $3}' | sort -u); do
    c=${k%%:*}; b=${k##*:}
    names=$(changes | awk -v c="$c" -v b="$b" '$2==c && $3==b {print $4}' | tr '\n' ' ')
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" $names)
    if [ "$got" = "$want" ]; then good "CHANGE tests of $b: $got/$want listed"; else bad "CHANGE tests of $b: $got of $want listed"; fi
  done
  got=$(listed view create_round create_page_heads create_action_bar)
  [ "$got" = 2 ] && good "red proof base: the list count sees 2 of 2 built create_round tests" || bad "red proof base: the list count gives $got of 2 built create_round tests"
  got=$(listed view create_round create_page_heads no_such_test_s6)
  [ "$got" = 1 ] && good "red proof: with one name missing the list count gives 1 of 2 (its FILTER would fail)" || bad "red proof: with one name missing the list count gives $got, not 1"
}

# The group's FILTER rows plus its CHANGE tests, one nextest run per (crate, binary).
run_group() { # group mode(red|green)
  local g=$1 m=$2 k c b names want runs any=0 log
  for k in $( { filters | awk -v g="$g" '$2==g {print $3 ":" $4}'; changes | awk -v g="$g" '$NF==g {print $2 ":" $3}'; } | sort -u); do
    c=${k%%:*}; b=${k##*:}; any=1
    names=$( { filters | awk -v g="$g" -v c="$c" -v b="$b" '$2==g && $3==c && $4==b {for (i=5;i<=NF;i++) print $i}'; changes | awk -v g="$g" -v c="$c" -v b="$b" '$NF==g && $2==c && $3==b {print $4}'; } | tr '\n' ' ')
    want=$(wc -w <<<"$names"); runs="$want tests"; [ "$want" = 1 ] && runs="1 test"
    log="$out/run-$g-$m-$b.txt"
    cargo nextest run --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of $names)" --no-fail-fast -j 8 > "$log" 2>&1
    if [ "$m" = red ] && [ "$g" != G0 ]; then
      grep -q "$runs run: 0 passed, $want failed" "$log" && good "RED $g $b: $want tests run, all fail" || bad "RED $g $b: expected '$runs run: 0 passed, $want failed' ($log)"
    else
      grep -q "$runs run: $want passed" "$log" && good "GREEN $g $b: $want tests pass" || bad "GREEN $g $b: expected '$runs run: $want passed' ($log)"
    fi
  done
  [ "$any" = 1 ] || bad "no FILTER line for group $g"
}

part_run() {
  echo "== part 5: run"
  local g; for g in G0 G1 G2 G3 G4 G5 G6 G7; do run_group $g green; done
  echo "== twins: no literal step-6 title in the Build my own tests"
  awk 'FNR==1{f=""} /^(async )?fn /{f=$0} /Plate plan|What each kit gets/ && f !~ /^fn s6_page_title_intro\(/ {print FILENAME ":" FNR ": " $0}' crates/refugium-view/tests/create_menu.rs crates/mr-gui/tests/create_menu_behaviour.rs > "$out/twins.txt"
  if [ -s "$out/twins.txt" ]; then
    bad "twins: $(wc -l < "$out/twins.txt") old-title hits in the Build my own tests ($out/twins.txt)"
  else good "twins: no old step-6 title in create_menu.rs or create_menu_behaviour.rs"; fi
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

out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/plan-w14s2-s6-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
case $mode in
  static) part_static ;;
  build) part_build ;;
  red) run_group "${2:?group}" red ;;
  s0) part_static --want-post-edits ;;
  green) part_static --want-post-edits --want-green-docs; part_build; part_run ;;
  *) echo "usage: $0 static|s0|build|red <group>|green"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
