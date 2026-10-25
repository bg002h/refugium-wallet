#!/usr/bin/env bash
# Plan-time gate: run against the plan's merge commit (df9e05e); it fails on purpose once this PR's build lands.
# The machine checks of the walk-2 PR 2 plan (design/PLAN_walk2_pr2.md), run before
# a review and after every fold. From the repo root:
#
#   scripts/plan-gate-walk2-pr2.sh              (every part)
#   GATE_PARTS=static scripts/plan-gate-walk2-pr2.sh   (parts 1 to 3: no cargo)
#
# 1. scripts/plan-walk2-pr2-check.py check: the coverage map against the spec's
#    sentences, the build-impact closures, the PROVISIONAL rows, the greps of
#    "Existing tests it contradicts", the row names, each step's filter against its
#    tables, the mutant models on the rows' values, the screen mutants, the witness
#    map, the quoted texts, the readings R-1 and R-2, erratum D24-E33 (the open
#    points' decisions) and the facts the plan states about the tree (its header lists
#    each);
# 2. the policy job's doc checks this PR's files touch: ci/code-docs-check.sh and
#    ci/run-decision-test.sh;
# 3. red proofs: the checker on broken copies of the plan, its coverage map or its
#    witness map, each exiting 1 with the failure line it must print;
# 4. cargo (inside `nix develop .#`, CARGO_TARGET_DIR off /tmp): each step's filter
#    expression through `cargo nextest list`: it parses, and matches exactly the
#    step's rows that exist in the tree today (the rewritten ones); and a broken
#    expression, which must make nextest fail.
# PLAN=<file>, TSV=<file> and WIT=<file> check other copies (the report's whole-gate red
# run uses them). It prints a NOT COVERED line last.
set -uo pipefail

ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT"
PARTS=${GATE_PARTS:-all}
PLAN=${PLAN:-design/PLAN_walk2_pr2.md}
TSV=${TSV:-design/PLAN_walk2_pr2-coverage.tsv}
WIT=${WIT:-design/PLAN_walk2_pr2-witnesses.tsv}
BASE=$(dirname "$ROOT")
LOGS=${GATE_LOGS:-$BASE/rw-plan-walk2-pr2-gate-logs}
TGT=${CARGO_TARGET_DIR:-$BASE/rw-plan-walk2-pr2-target}
NIX=(nix --extra-experimental-features 'nix-command flakes' develop .#)
CHECK=(python3 scripts/plan-walk2-pr2-check.py)
pass=0; fail=0; failed=()

ok()  { pass=$((pass+1)); echo "PASS $1"; }
bad() { fail=$((fail+1)); failed+=("$1"); echo "FAIL $1${2:+: $2}"; }

if [ -d "$LOGS" ]; then rm -r "$LOGS"; fi
mkdir -p "$LOGS"
echo "plan-gate-walk2-pr2: $(git rev-parse --short HEAD) plus $(git status --porcelain | wc -l) changed files; plan $PLAN, map $TSV, witnesses $WIT, parts $PARTS"

# ---- 1. the static checks -----------------------------------------------------------
"${CHECK[@]}" check --plan "$PLAN" --tsv "$TSV" --wit "$WIT" > "$LOGS/check.log" 2>&1; rc=$?
grep -E '^(FAIL|NOTE|plan-walk2-pr2-check:)' "$LOGS/check.log"
[ $rc = 0 ] && ok "checker: $(tail -n1 "$LOGS/check.log")" || bad "checker" "see $LOGS/check.log"

# ---- 2. the policy job's doc checks ---------------------------------------------------
if bash ci/code-docs-check.sh > "$LOGS/docs.log" 2>&1; then ok "ci/code-docs-check.sh: $(tail -n1 "$LOGS/docs.log")"; else bad "ci/code-docs-check.sh" "$(grep FAIL "$LOGS/docs.log" | head -3)"; fi
if bash ci/run-decision-test.sh > "$LOGS/rd.log" 2>&1; then ok "ci/run-decision-test.sh: $(tail -n1 "$LOGS/rd.log")"; else bad "ci/run-decision-test.sh" "$(tail -n3 "$LOGS/rd.log")"; fi

# ---- 3. red proofs: the checker fails on broken copies ---------------------------------
RED=$LOGS/red
mkdir -p "$RED"
red() { # name, plan copy, map copy, the failure line it must print[, witness map copy]
  local name=$1 plan=$2 tsv=$3 want=$4 wit=${5:-$WIT}
  "${CHECK[@]}" check --plan "$plan" --tsv "$tsv" --wit "$wit" > "$RED/$name.log" 2>&1; local rc=$?
  if [ $rc = 1 ] && grep -qF -- "$want" "$RED/$name.log"; then
    ok "red proof $name: exit 1, $(grep -F -- "$want" "$RED/$name.log" | head -n1 | cut -c1-110)"
  else
    bad "red proof $name" "exit $rc, no line with '$want'"
  fi
}
# A plan copy with one text replaced (it must occur exactly once).
broken() { # name, the text, its replacement, the failure line
  python3 - "$PLAN" "$RED/plan-$1.md" "$2" "$3" <<'PY'
import sys
s = open(sys.argv[1]).read()
assert s.count(sys.argv[3]) == 1, "the text moved: " + sys.argv[3][:60]
open(sys.argv[2], "w").write(s.replace(sys.argv[3], sys.argv[4]))
PY
  red "$1" "$RED/plan-$1.md" "$TSV" "$4"
}
cp "$PLAN" "$RED/plan.md"
grep -v 'Keyboard order: the page' "$TSV" > "$RED/map-no-line.tsv"
red sentence-unmapped "$RED/plan.md" "$RED/map-no-line.tsv" "no map line for sentence in SPEC_ui_refugium_wallet.md: \"Keyboard order: the page's controls first"
sed 's/Step 5 has no status\./Step 5 has a status./' "$TSV" > "$RED/map-bad-quote.tsv"
red quote-not-in-spec "$RED/plan.md" "$RED/map-bad-quote.tsv" "quote not in UI: 'Step 5 has a status."
broken mutant-unnamed '(seat-first) the seat item' 'the seat item' \
  "step2_gate_order: the row's Catches cell does not name mutant 'seat-first'"
broken model-value-moved '"Co-signer 1", "Co-signer 2"' '"Co-signer 1", "Co-signer 3"' \
  "step2_row_titles: value '\"Co-signer 1\", \"Co-signer 2\"' the model uses is not in the row"
broken filter-short ' | test(=step2_glance)' '' \
  "filters: S1's filter names ['step2_glance'] unlike its tables"
broken impact-unclosed 'rail`, closes build impact 3.' 'rail`.' \
  "impact: S5's GREEN commit message does not close item 3"
broken provisional-missing '| P-8c | S1 |' '| P-8x | S1 |' \
  "provisional: no row for ['P-8c']"
broken e33-uncited 'Cites R-7 and D24-E33 (11) and (12).' 'Cites R-7 and D24-E33 (11).' \
  "e33: OP-12 → D24-E33 (12) names S8, whose opening paragraph does not cite it"
broken e33-cite-missing '**OP-17** → D24-E33 (17) (S4)' '**OP-17** → D24-E33 (19) (S4)' \
  "e33: the plan cites D24-E33 (19), which the spec's D24-E33 does not hold"
broken e33-row-mutant-unnamed '(spoken-no-heir-note) `spoken` without the heir-1 line; ' '' \
  "step1_preset_cards: the row's Catches cell does not name mutant 'spoken-no-heir-note'"
broken e33-model-value-moved '(a step 1 change; both key fields show the Cleared text, none holds text) → still' '(a step 1 change) → still' \
  "step2_cleared_notice: value '(a step 1 change; both key fields show the Cleared text, none holds text) → still"
broken reading-uncited '(FOLLOWUPS `walk2-pr2-spec-r3-deferred-minors` M-1, adopted by the brief)' '(adopted by the brief)' \
  "readings: R-1 does not cite walk2-pr2-spec-r3-deferred-minors M-1"
broken quote-dropped 'Tick a seed letter for a person above first.' 'Tick a letter first.' \
  "quotes: the plan does not quote 'Tick a seed letter for a person above first.'"
broken existing-row-missing '| `crates/mr-gui/tests/round_screens.rs` | 1 | G16 | S6 RED: `round_screens_contrast` (row below) |
' '' \
  "existing G16 ('(\"frost\", &[\"on-frost\"])'): tree"
broken catches-unwitnessed '(typed-field) the letter field still there; ' '(typed-field) the letter field still there; (pills-unspoken) the pills spoken by their labels; ' \
  "S7 create_step2_seat_pickers_on_screen: Catches item '(pills-unspoken)"
# Review r1's fold: item (18), the S7 round_type_roles row, the new build mutants, G18.
broken r1-e33-fold-unrowed '| D24-E33 (18) | S4 |' '| D24-E33 (x) | S4 |' \
  "e33: D24-E33 (18) has no row in 'PROVISIONAL items'"
broken r1-e33-fold-unnamed '"R1-1 [PR 2' '"R1-x [PR 2' \
  "e33: 'Open points, decided by D24-E33' does not name D24-E33 (18) and its line R1-1"
broken r1-filter-s7-short ' | test(=round_type_roles)'"'"'` (11 rows).' "'\` (11 rows)." \
  "filters: S7's filter names ['round_type_roles'] unlike its tables"
broken r1-existing-g18-missing '| `crates/mr-gui/tests/round_screens.rs` | 3 | G18 |' '| `crates/mr-gui/tests/round_screens.rs` | 3 | G19 |' \
  "existing G18 ('\"create-card\"'): tree"
grep -vF "A tick's check mark keeps its look" "$TSV" > "$RED/map-no-r1.tsv"
red r1-sentence-unmapped "$RED/plan.md" "$RED/map-no-r1.tsv" "no map line for sentence in SPEC_ui_refugium_wallet.md: \"A tick's check mark keeps its look"
grep -vF "(token-shown) the token \`Text\` kept" "$WIT" > "$RED/wit-no-r1-row.tsv"
red r1-s7-row-unwitnessed "$RED/plan.md" "$TSV" "S7 round_type_roles: Catches item '(token-shown) the token" "$RED/wit-no-r1-row.tsv"
grep -vF "\`signin-value\` with \`font-family: Theme.mono\`" "$WIT" > "$RED/wit-no-r1-build.tsv"
red r1-build-unwitnessed "$RED/plan.md" "$TSV" "S4 round_blocks_keep_their_look: named 1 times in Build mutants, 0 witness lines from them" "$RED/wit-no-r1-build.tsv"
grep -vF "the reason kept beside the buttons at every width	" "$WIT" > "$RED/wit-no-build.tsv"
grep -vF "(pills-one-line)" "$WIT" > "$RED/wit-no-e33.tsv"
red e33-catches-unwitnessed "$RED/plan.md" "$TSV" "S7 create_step2_rows_on_screen: Catches item \"(pills-one-line)" "$RED/wit-no-e33.tsv"
red build-unwitnessed "$RED/plan.md" "$TSV" "S5 create_action_bar_on_screen: named 2 times in Build mutants, 1 witness lines from them" "$RED/wit-no-build.tsv"
sed 's/back to Guided: seats 0 and 1 keep B/back to Guided: seat 1 drops B/' "$WIT" > "$RED/wit-bad-state.tsv"
red witness-state-moved "$RED/plan.md" "$TSV" "S1 step2_seat_choices: state 'back to Guided: seat 1 drops B' is not in the row's Expected" "$RED/wit-bad-state.tsv"

# ---- 4. the filters through nextest ----------------------------------------------------
if [ "$PARTS" = all ]; then
  export CARGO_TARGET_DIR=$TGT
  list() { # selection, expression: matched tests, one per line
    # shellcheck disable=SC2086
    "${NIX[@]}" -c cargo nextest list --locked $1 --all-targets -E "$2" --message-format oneline 2> "$LOGS/list.err" > "$LOGS/list.out"
  }
  while IFS=$'\t' read -r step sel expr now; do
    if list "$sel" "$expr"; then
      c=$(grep -c . "$LOGS/list.out" || true)
      if [ "$c" = "$now" ]; then ok "filter $step parses; matches $c (the rewritten rows that exist now)"; else bad "filter $step" "matched $c, expected $now: $(tr '\n' ' ' < "$LOGS/list.out")"; fi
    else
      bad "filter $step" "nextest failed: $(grep -i error "$LOGS/list.err" | head -2)"
    fi
  done < <("${CHECK[@]}" filters --plan "$PLAN")
  if list "--workspace" "test(=step2_glance) |"; then
    bad "red proof broken-filter" "nextest accepted 'test(=step2_glance) |'"
  else
    ok "red proof broken-filter: nextest exits non-zero, $(grep -i error "$LOGS/list.err" | head -n1 | cut -c1-90)"
  fi
else
  echo "plan-gate-walk2-pr2: part 4 (cargo) not run (GATE_PARTS=$PARTS)"
fi

echo "plan-gate-walk2-pr2: $pass passed, $fail failed${failed:+ (${failed[*]})}"
echo "NOT COVERED: whether a row's Expected is what the spec means beyond the quoted texts and the modelled rules; whether a witness map line's state truly shows its mutant's element (the map is anchored in the rows, not proved); layout values and Slint behaviour (only the build measures them); whether a screen row can fail (the build mutants at each GREEN show it); the full suite, Windows and xvfb jobs (no code changes in this PR; CI runs them on the PR); FOLLOWUPS' entries the readings and D24-E33 cite (not on CI's code-docs list; the reports quote them); whether D24-E33's decisions are the right ones (PROVISIONAL owed-to-brian: rulings, not checks)."
[ $fail = 0 ]
