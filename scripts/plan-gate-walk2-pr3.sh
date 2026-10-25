#!/usr/bin/env bash
# Plan-time gate: run against the plan's merge commit (3f14286); it fails on purpose once this PR's build lands.
# The machine checks of the walk-2 PR 3 plan (design/PLAN_walk2_pr3.md), run before
# a review and after every fold. From the repo root:
#
#   FOLLOWUPS_FILE=<the follow-ups file> scripts/plan-gate-walk2-pr3.sh   (every part)
#   GATE_PARTS=static FOLLOWUPS_FILE=… scripts/plan-gate-walk2-pr3.sh   (parts 1 to 3)
#
# FOLLOWUPS_FILE names the follow-ups file (the plan says which); this script does not
# name it, so ci/code-docs-check.sh keeps it a docs file. Without it the gate fails.
#
# 1. scripts/plan-walk2-pr3-check.py check: the coverage map against the spec's
#    sentences, the build-impact closures, the PROVISIONAL rows, the greps of
#    "Existing tests it contradicts", the row names, each step's filter against its
#    tables, the mutant models on the rows' values, the screen mutants, the witness
#    map, the quoted texts, the reading R-1, the open points as erratum D24-E34 decides
#    them (spec items, plan map, rows, FOLLOWUPS lines) and the deferred minors'
#    placement, the font coverage of every new text, and the mr facts the rows quote
#    (its header lists each);
# 2. the spec's own check (scripts/spec-walk2-pr3-check.py --followups
#    "$FOLLOWUPS_FILE", kept green) and the policy job's doc checks this PR's files
#    touch: ci/code-docs-check.sh and ci/run-decision-test.sh;
# 3. red proofs: the checker on broken copies of the plan, its coverage map or its
#    witness map or the follow-ups file, and with --card-mark set to the concept's mark,
#    each exiting 1 with the failure line it must print;
# 4. cargo (inside `nix develop .#`, CARGO_TARGET_DIR off /tmp): each step's filter
#    expression through `cargo nextest list`: it parses, and matches exactly the
#    step's rows that exist in the tree today (the rewritten ones); and a broken
#    expression, which must make nextest fail.
# PLAN=<file>, TSV=<file> and WIT=<file> check other copies. It prints a NOT COVERED line
# last.
set -uo pipefail

ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT"
PARTS=${GATE_PARTS:-all}
PLAN=${PLAN:-design/PLAN_walk2_pr3.md}
TSV=${TSV:-design/PLAN_walk2_pr3-coverage.tsv}
WIT=${WIT:-design/PLAN_walk2_pr3-witnesses.tsv}
BASE=$(dirname "$ROOT")
LOGS=${GATE_LOGS:-$BASE/rw-plan-walk2-pr3-gate-logs}
TGT=${CARGO_TARGET_DIR:-$BASE/rw-plan-walk2-pr3-target}
NIX=(nix --extra-experimental-features 'nix-command flakes' develop .#)
FU=${FOLLOWUPS_FILE:-}
CHECK=(python3 scripts/plan-walk2-pr3-check.py)
pass=0; fail=0; failed=()

ok()  { pass=$((pass+1)); echo "PASS $1"; }
bad() { fail=$((fail+1)); failed+=("$1"); echo "FAIL $1${2:+: $2}"; }

if [ -d "$LOGS" ]; then rm -r "$LOGS"; fi
mkdir -p "$LOGS"
echo "plan-gate-walk2-pr3: $(git rev-parse --short HEAD) plus $(git status --porcelain | wc -l) changed files; plan $PLAN, map $TSV, witnesses $WIT, parts $PARTS"

# ---- 1. the static checks -----------------------------------------------------------
if [ -z "$FU" ] || [ ! -f "$FU" ]; then bad "FOLLOWUPS_FILE" "set FOLLOWUPS_FILE to the follow-ups file (got '$FU')"; fi
"${CHECK[@]}" check --plan "$PLAN" --tsv "$TSV" --wit "$WIT" --followups "$FU" > "$LOGS/check.log" 2>&1; rc=$?
grep -E '^(FAIL|NOTE|plan-walk2-pr3-check:)' "$LOGS/check.log"
[ $rc = 0 ] && ok "checker: $(tail -n1 "$LOGS/check.log")" || bad "checker" "see $LOGS/check.log"

# ---- 2. the spec's check and the policy job's doc checks -------------------------------
if python3 scripts/spec-walk2-pr3-check.py --followups "$FU" > "$LOGS/spec.log" 2>&1; then
  ok "spec-walk2-pr3-check.py --followups: $(grep -c '^ok ' "$LOGS/spec.log") ok, none FAIL"
else
  bad "spec-walk2-pr3-check.py" "$(grep FAIL "$LOGS/spec.log" | head -3)"
fi
if bash ci/code-docs-check.sh > "$LOGS/docs.log" 2>&1; then ok "ci/code-docs-check.sh: $(tail -n1 "$LOGS/docs.log")"; else bad "ci/code-docs-check.sh" "$(grep FAIL "$LOGS/docs.log" | head -3)"; fi
if bash ci/run-decision-test.sh > "$LOGS/rd.log" 2>&1; then ok "ci/run-decision-test.sh: $(tail -n1 "$LOGS/rd.log")"; else bad "ci/run-decision-test.sh" "$(tail -n3 "$LOGS/rd.log")"; fi

# ---- 3. red proofs: the checker fails on broken copies ---------------------------------
RED=$LOGS/red
mkdir -p "$RED"
red() { # name, plan copy, map copy, the failure line it must print[, witness map copy[, extra flag]]
  local name=$1 plan=$2 tsv=$3 want=$4 wit=${5:-$WIT} extra=${6:-}
  # shellcheck disable=SC2086
  "${CHECK[@]}" check --plan "$plan" --tsv "$tsv" --wit "$wit" --followups "$FU" $extra > "$RED/$name.log" 2>&1; local rc=$?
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
grep -v 'Each disclosure is closed when Refugium starts' "$TSV" > "$RED/map-no-line.tsv"
red sentence-unmapped "$RED/plan.md" "$RED/map-no-line.tsv" "no map line for sentence in SPEC_ui_refugium_wallet.md: 'Each disclosure is closed when Refugium starts"
sed 's/Step 5 reads the Minted card/Step 5 reads the Minted text/' "$TSV" > "$RED/map-bad-quote.tsv"
red quote-not-in-spec "$RED/plan.md" "$RED/map-bad-quote.tsv" "quote not in UI: 'Step 5 reads the Minted text"
broken mutant-unnamed "(last-match) the last matching line's row; " "the last matching line's row; " \
  "mint_refusal_lead: the row's Catches cell does not name mutant 'last-match'"
broken model-value-moved '"Plates to engrave: 4" (3 + 1)' '"Plates to engrave: 4" (3 + 2)' \
  "step5_read_kits_rules: value '\"Plates to engrave: 4\" (3 + 1)' the model uses is not in the row"
broken filter-short ' | test(=minted_todo_list)' '' \
  "filters: S4's filter names ['minted_todo_list'] unlike its tables"
broken impact-unclosed 'closes build impact 1, 8' 'closes build impact 8' \
  "impact: S9's GREEN commit message does not close item 1"
broken provisional-missing '| P-23 | S1' '| P-2x | S1' \
  "provisional: no row for ['P-23']"
broken e34-uncited 'Cites D24-E34 (7). Spec:' 'Cites nothing. Spec:' \
  "e34: OP-7 → D24-E34 (7) names S4, whose opening paragraph does not cite it"
broken e34-op-unmapped '(save-line-kept) the save to-do after the save' '(save-line-kept) the save to-do after the save (OP-10)' \
  "e34: OP-10 is cited but not mapped"
broken e34-row-uncited '(step 2)" (D24-E34 (6)) | (executor-row-token)' '(step 2)" | (executor-row-token)' \
  "e34: OP-6's row mint_summary_heir_modes does not cite D24-E34 (6)"
broken e34-row-mutant-unnamed '; (none-no-line) no line for the heir whose mode names no row' '' \
  "mutants: mint_summary_heir_modes: the row's Catches cell does not name mutant 'none-no-line'"
broken e34-model-value-moved 'with B → "" (no kit holds B) → the line itself' 'with B → "Ann" (no kit holds B) → the line itself' \
  "mutants: minted_todo_list: value"
broken minor-unplaced 'M-5 (secret-handling class' 'M-x (secret-handling class' \
  "e34: walk2-pr3-spec-r1-deferred-minors M-5 is placed nowhere"
# The follow-ups file without one of D24-E34's OP lines.
grep -v '^- OP-5 \[PR 3, D24-E34 (5)\]' "$FU" > "$RED/followups-no-op5.md"
"${CHECK[@]}" check --plan "$PLAN" --tsv "$TSV" --wit "$WIT" --followups "$RED/followups-no-op5.md" > "$RED/e34-followups.log" 2>&1; rc=$?
want="e34: FOLLOWUPS walk2-fix-provisional has no line OP-5 [PR 3, D24-E34 (5)] (owed-to-brian)"
if [ $rc = 1 ] && grep -qF -- "$want" "$RED/e34-followups.log"; then ok "red proof e34-followups: exit 1, $want"; else bad "red proof e34-followups" "exit $rc, no line with '$want'"; fi
broken reading-uncited 'M-4, adopted by the brief' 'adopted by the brief' \
  "readings: R-1 does not cite walk2-pr3-spec-r1-deferred-minors M-4"
broken quote-dropped "Engrave the card and each kit's plates, and do every item of the closing checklist: step 5 shows both." "Engrave everything." \
  "quotes: the plan does not quote \"Engrave the card and each kit's plates"
broken existing-row-missing '| `crates/refugium-view/tests/create_round.rs` | 1 | G28 |' '| `crates/refugium-view/tests/create_round.rs` | 1 | G99 |' \
  "existing G28 ('s.tokens'): tree"
broken catches-unwitnessed '(shared-state) one state for every disclosure:' '(phantom) a mutant with no witness; (shared-state) one state for every disclosure:' \
  "S1 create_disclosures_state: Catches item '(phantom)"
grep -vF "the reason left as §4.1.1's	" "$WIT" > "$RED/wit-no-build.tsv"
red build-unwitnessed "$RED/plan.md" "$TSV" "S7 create_step4_order_on_screen: named 3 times in Build mutants, 2 witness lines from them" "$RED/wit-no-build.tsv"
sed 's/pressing the lower opens only it/pressing the upper opens both/' "$WIT" > "$RED/wit-bad-state.tsv"
red witness-state-moved "$RED/plan.md" "$TSV" "S8 create_remint_refused_on_screen: state 'pressing the upper opens both' is not in the row's Expected" "$RED/wit-bad-state.tsv"
red card-mark-concept "$RED/plan.md" "$TSV" "fonts: Cinzel-700.ttf lacks ['◈']" "$WIT" "--card-mark ◈"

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
  if list "--workspace" "test(=minted_todo_list) |"; then
    bad "red proof broken-filter" "nextest accepted 'test(=minted_todo_list) |'"
  else
    ok "red proof broken-filter: nextest exits non-zero, $(grep -i error "$LOGS/list.err" | head -n1 | cut -c1-90)"
  fi
else
  echo "plan-gate-walk2-pr3: part 4 (cargo) not run (GATE_PARTS=$PARTS)"
fi

echo "plan-gate-walk2-pr3: $pass passed, $fail failed${failed:+ (${failed[*]})}"
echo "NOT COVERED: whether a row's Expected is what the spec means beyond the quoted texts, the modelled rules and the mr facts; whether a witness map line's state truly shows its mutant's element (the map is anchored in the rows, not proved); layout values and Slint behaviour (only the build measures them); whether a screen row can fail (the build mutants at each GREEN show it); the full suite, Windows and xvfb jobs (no code changes in this PR; CI runs them on the PR); whether D24-E34's decisions (OP-1 to OP-9) are the right ones (PROVISIONAL owed-to-brian, Brian's to rule); FOLLOWUPS' entries the readings cite beyond their ids (the deferred minors' placement is checked, their wording is not)."
[ $fail = 0 ]
