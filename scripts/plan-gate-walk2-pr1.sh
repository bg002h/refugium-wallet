#!/usr/bin/env bash
# Plan-time gate: run against the plan's merge commit (586d934); it fails on purpose once this PR's build lands.
# The machine checks of the walk-2 PR 1 plan (design/PLAN_walk2_pr1.md), run before
# a review and after every fold. From the repo root:
#
#   scripts/plan-gate-walk2-pr1.sh              (every part)
#   GATE_PARTS=static scripts/plan-gate-walk2-pr1.sh   (parts 1 to 3: no cargo)
#
# 1. scripts/plan-walk2-pr1-check.py check: the coverage map against the spec's
#    sentences, the build-impact closures, the PROVISIONAL rows, the greps of
#    "Existing tests it contradicts", the selectable-text inventory against the
#    tree's .slint text elements, the row names, each step's filter against its
#    tables, the mutant models on the rows' values, the quoted texts, erratum
#    D24-E32's items against the plan's cites, the mutant witness map (review r2's
#    class sweep) (its header lists each);
# 2. the policy job's doc checks this PR's files touch: ci/code-docs-check.sh and
#    ci/run-decision-test.sh;
# 3. red proofs: the checker on seventeen broken copies of the plan, its coverage map or
#    its witness map, each exiting 1 with the failure line it must print;
# 4. cargo (inside `nix develop .#`, CARGO_TARGET_DIR off /tmp): each step's filter
#    expression through `cargo nextest list`: it parses, and matches exactly the
#    step's rows that exist in the tree today (the rewritten ones); and a broken
#    expression, which must make nextest fail.
# PLAN=<file>, TSV=<file> and WIT=<file> check other copies (the report's whole-gate red run
# uses them). It prints a NOT COVERED line last.
set -uo pipefail

ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT"
PARTS=${GATE_PARTS:-all}
PLAN=${PLAN:-design/PLAN_walk2_pr1.md}
TSV=${TSV:-design/PLAN_walk2_pr1-coverage.tsv}
WIT=${WIT:-design/PLAN_walk2_pr1-witnesses.tsv}
BASE=$(dirname "$ROOT")
LOGS=${GATE_LOGS:-$BASE/rw-plan-walk2-pr1-gate-logs}
TGT=${CARGO_TARGET_DIR:-$BASE/rw-plan-walk2-pr1-target}
NIX=(nix --extra-experimental-features 'nix-command flakes' develop .#)
CHECK=(python3 scripts/plan-walk2-pr1-check.py)
pass=0; fail=0; failed=()

ok()  { pass=$((pass+1)); echo "PASS $1"; }
bad() { fail=$((fail+1)); failed+=("$1"); echo "FAIL $1${2:+: $2}"; }

if [ -d "$LOGS" ]; then rm -r "$LOGS"; fi
mkdir -p "$LOGS"
echo "plan-gate-walk2-pr1: $(git rev-parse --short HEAD) plus $(git status --porcelain | wc -l) changed files; plan $PLAN, map $TSV, witnesses $WIT, parts $PARTS"

# ---- 1. the static checks -----------------------------------------------------------
"${CHECK[@]}" check --plan "$PLAN" --tsv "$TSV" --wit "$WIT" > "$LOGS/check.log" 2>&1; rc=$?
grep -E '^(FAIL|plan-walk2-pr1-check:)' "$LOGS/check.log"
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
cp "$PLAN" "$RED/plan.md"; cp "$TSV" "$RED/map.tsv"
grep -v 'No page sets `mouse-drag-pan-enabled`.' "$TSV" > "$RED/map-no-line.tsv"
red sentence-unmapped "$RED/plan.md" "$RED/map-no-line.tsv" "no map line for sentence in SPEC_ui_refugium_wallet.md: 'No page sets"
sed 's/The column is 720 px wide/The column is 700 px wide/' "$TSV" > "$RED/map-bad-quote.tsv"
red quote-not-in-spec "$RED/plan.md" "$RED/map-bad-quote.tsv" "quote not in UI: 'The column is 700 px wide"
sed 's/(kind-first) //' "$PLAN" > "$RED/plan-no-mutant.md"
red mutant-unnamed "$RED/plan-no-mutant.md" "$RED/map.tsv" "cookie_read_failure_kinds: the row's Catches cell does not name mutant 'kind-first'"
grep -v '^| create.slint:488 |' "$PLAN" > "$RED/plan-no-row.md"
red inventory-row-missing "$RED/plan-no-row.md" "$RED/map.tsv" "inventory: create.slint:488 is a text element with no inventory row"
sed 's/ | test(=remembered_rows_and_use)//' "$PLAN" > "$RED/plan-short-filter.md"
red filter-short "$RED/plan-short-filter.md" "$RED/map.tsv" "filters: S2's filter names ['remembered_rows_and_use'] unlike its tables"
sed 's/→ D24-E32 (20) (S4c/→ D24-E32 (21) (S4c/' "$PLAN" > "$RED/plan-bad-e32.md"
red e32-cite-missing "$RED/plan-bad-e32.md" "$RED/map.tsv" "e32: the plan cites D24-E32 (21), which the spec's D24-E32 does not hold"
# r1 fold: I-6's save rule, I-4's Windows case, I-7's screen-row mutants
sed 's/(save-on-change) //' "$PLAN" > "$RED/plan-no-save-mutant.md"
red save-mutant-unnamed "$RED/plan-no-save-mutant.md" "$RED/map.tsv" "node_remembers_on_synced: the row's Catches cell does not name mutant 'save-on-change'"
sed 's/`from_raw_os_error(5)` (`ERROR_ACCESS_DENIED`/`from_raw_os_error(55)` (`ERROR_ACCESS_DENIED`/' "$PLAN" > "$RED/plan-no-windows.md"
red windows-case-missing "$RED/plan-no-windows.md" "$RED/map.tsv" "cookie_read_failure_kinds: value 'from_raw_os_error(5)' the model uses is not in the row"
python3 - "$PLAN" "$RED/plan-no-wheel-mutant.md" <<'PY'
import sys
s = open(sys.argv[1]).read()
a = "is twice its height\n(`selectable_text_wheel_scrolls_page`); a"
assert s.count(a) == 1, "the wheel row's Build mutant text moved"
open(sys.argv[2], "w").write(s.replace(a, "is twice its height; a"))
PY
red screen-mutant-missing "$RED/plan-no-wheel-mutant.md" "$RED/map.tsv" "screen mutants: S5a: row selectable_text_wheel_scrolls_page is named by no Build mutant"
# r2 fold: the witness map. Each of I-1, I-2, I-3 and the sweep's elapsed-time state
# reverted in a plan copy must strand its witness; an unwitnessed Catches item and an
# unwitnessed Build mutant must fail; I-4's rewritten rows must stay in S5b's filter;
# a two-digit grep id (G11) must be read from the Existing tests table.
cp "$WIT" "$RED/wit.tsv"
revert() { # name, the fold's text, the text it replaced, the failure line
  python3 - "$PLAN" "$RED/plan-$1.md" "$2" "$3" <<'PY'
import sys
s = open(sys.argv[1]).read()
assert s.count(sys.argv[3]) == 1, "the fold's text moved: " + sys.argv[3][:60]
open(sys.argv[2], "w").write(s.replace(sys.argv[3], sys.argv[4]))
PY
  red "$1" "$RED/plan-$1.md" "$RED/map.tsv" "$4"
}
revert i1-reverted ", then Cookie file edited to \`/other\` (the note \"Not used until you press Connect.\" shows under it, and the latest Connect's path shows as a remembered row) and then a Connect started and held (\`ScriptedCore::hold\` before its first reply; the running job's line shows, the state is still Synced, so the Connected line and the challenge line still show; review r2 I-1)" '' \
  "S5a node_form_selectable_blocks: state 'then Cookie file edited to"
revert i2-reverted 'pressed: Restore step 3, the card kept' 'pressed: Restore step 2, the card kept' \
  "S4b continue_after_synced_connect: state 'pressed: Restore step 3, the card kept' is not in the row's Expected"
revert i3-reverted '; then "Show details" pressed: the challenge line' '; the challenge line' \
  "S4a node_form_order: state 'then \"Show details\" pressed"
revert elapsed-reverted ', and for `held_run(Held::Rescan)`' ', and for a held run' \
  "S5b round_screens_selectable_blocks: state \"\`held_run(Held::Rescan)\`'s window"
revert catches-unwitnessed '| a field note or the job line made a block; (first-run-text)' '| a field note or the job line made a block; a block per line; (first-run-text)' \
  "S5a node_form_selectable_blocks: Catches item 'a block per line' has no witness line"
grep -vF "the running job's line a \`SelectableText\`	" "$WIT" > "$RED/wit-no-build.tsv"
red build-unwitnessed "$RED/plan.md" "$RED/map.tsv" "S5a node_form_selectable_blocks: named 3 times in Build mutants, 2 witness lines from them" "$RED/wit-no-build.tsv"
revert g11-row-missing '| `crates/mr-gui/tests/common/mod.rs` | 1 | G11 | unchanged: `shows_line` reads any read-only block'"'"'s lines |
' '' \
  "existing G11 ('accessible_read_only() == Some(true)'): tree"
revert i4-row-unfiltered ' | test(=mr_panel_widget_lines) | test(=walk1_i1_panel_text_and_icons)' '' \
  "filters: S5b's filter names ['mr_panel_widget_lines', 'walk1_i1_panel_text_and_icons'] unlike its tables"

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
      if [ "$c" = "$now" ]; then ok "filter $step parses; matches $c (the rewritten rows that exist now)"; else bad "filter $step" "matched $c, expected $now: $(cat "$LOGS/list.out" | tr '\n' ' ')"; fi
    else
      bad "filter $step" "nextest failed: $(grep -i error "$LOGS/list.err" | head -2)"
    fi
  done < <("${CHECK[@]}" filters --plan "$PLAN")
  if list "--workspace" "test(=node_form_order) |"; then
    bad "red proof broken-filter" "nextest accepted 'test(=node_form_order) |'"
  else
    ok "red proof broken-filter: nextest exits non-zero, $(grep -i error "$LOGS/list.err" | head -n1 | cut -c1-90)"
  fi
else
  echo "plan-gate-walk2-pr1: part 4 (cargo) not run (GATE_PARTS=$PARTS)"
fi

echo "plan-gate-walk2-pr1: $pass passed, $fail failed${failed:+ (${failed[*]})}"
echo "NOT COVERED: whether a row's Expected is what the spec means beyond the quoted texts; whether a witness map line's state truly shows its mutant's element (the map is anchored in the rows, not proved); layout values (only the build measures them); whether a screen row can fail (the build mutants at each GREEN show it); the full suite, Windows and xvfb jobs (no code changes in this PR; CI runs them on the PR); FOLLOWUPS' walk2-fix-provisional OP lines (not on CI's code-docs list; the D24-E32 decide report checks them once)."
[ $fail = 0 ]
