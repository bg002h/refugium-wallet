#!/usr/bin/env bash
# Plan-time gate: run against the plan's merge commit; it fails on purpose once this PR's build lands.
# The machine checks of the D24-E35 + E31 plan (design/PLAN_d24_e35_e31.md), run before a
# review and after every fold. From the repo root:
#
#   FOLLOWUPS_FILE=<the follow-ups file> scripts/plan-gate-d24-e35-e31.sh   (every part)
#   GATE_PARTS=static FOLLOWUPS_FILE=… scripts/plan-gate-d24-e35-e31.sh   (parts 1 to 4)
#
# FOLLOWUPS_FILE names the follow-ups file (the plan says which); this script does not name
# it, so ci/code-docs-check.sh keeps it a docs file. Without it the gate fails.
#
# 1. scripts/plan-d24-e35-e31-check.py check (its header lists each part: coverage, build
#    impact, REQUIRED LINES, PROVISIONAL items, readings and open points, existing tests, the
#    spec-check flips, rows and filters, mutant models, mr's texts and #108, fonts, the
#    max-width rule, the upstream entry);
# 2. both spec checks with --followups (kept green), ci/code-docs-check.sh and
#    ci/run-decision-test.sh;
# 3. S0's printed commands, run as printed: `gh pr view 108 -R bg002h/mnemonic-refugium
#    --json mergeCommit` (merged, eddde265…) and `git merge-base --is-ancestor <it>
#    origin/master` in the mnemonic-refugium checkout beside this repo;
# 4. red proofs: the checker on broken copies of the plan, the coverage map and the
#    follow-ups file, and with a glyph no shipped face has, each exiting 1 with the failure
#    line it must print;
# 5. cargo (inside `nix develop .#`, CARGO_TARGET_DIR off /tmp): each step's filter through
#    `cargo nextest list` (it parses, and matches exactly the step's rows in the tree today);
#    a broken expression, which nextest must refuse;
# 6. part "measure": scripts/plan-d24-e35-e31-measure.rs copied into crates/mr-gui/tests/ for
#    one run (removed after), its MEASURE lines against the plan's "Measured" table, and the
#    comparison shown failing on a log with one count changed.
# PLAN=<file> and TSV=<file> check other copies. It prints a NOT COVERED line last.
set -uo pipefail

ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT"
PARTS=${GATE_PARTS:-all}
PLAN=${PLAN:-design/PLAN_d24_e35_e31.md}
TSV=${TSV:-design/PLAN_d24_e35_e31-coverage.tsv}
BASE=$(dirname "$ROOT")
LOGS=${GATE_LOGS:-$BASE/rw-plan-d24-e35-e31-gate-logs}
TGT=${CARGO_TARGET_DIR:-$BASE/rw-plan-d24-e35-e31-target}
MR_REPO=${MR_REPO:-$BASE/mnemonic-refugium}
NIX=(nix --extra-experimental-features 'nix-command flakes' develop .#)
FU=${FOLLOWUPS_FILE:-}
CHECK=(python3 scripts/plan-d24-e35-e31-check.py)
pass=0; fail=0; failed=()

ok()  { pass=$((pass+1)); echo "PASS $1"; }
bad() { fail=$((fail+1)); failed+=("$1"); echo "FAIL $1${2:+: $2}"; }

if [ -d "$LOGS" ]; then rm -r "$LOGS"; fi
mkdir -p "$LOGS"
echo "plan-gate-d24-e35-e31: $(git rev-parse --short HEAD) plus $(git status --porcelain | wc -l) changed files; plan $PLAN, map $TSV, parts $PARTS"

# ---- 1. the checker -----------------------------------------------------------------------
if [ -z "$FU" ] || [ ! -f "$FU" ]; then bad "FOLLOWUPS_FILE" "set FOLLOWUPS_FILE to the follow-ups file (got '$FU')"; fi
"${CHECK[@]}" check --plan "$PLAN" --tsv "$TSV" --followups "$FU" > "$LOGS/check.log" 2>&1; rc=$?
grep -E '^(FAIL|NOTE)' "$LOGS/check.log"
[ $rc = 0 ] && ok "checker: $(tail -n1 "$LOGS/check.log")" || bad "checker" "see $LOGS/check.log"

# ---- 2. the spec checks and the policy job's doc checks ----------------------------------
for s in e35 e31; do
  if python3 "scripts/spec-d24-$s-check.py" --followups "$FU" > "$LOGS/spec-$s.log" 2>&1; then
    ok "spec-d24-$s-check.py --followups: $(grep -c '^ok ' "$LOGS/spec-$s.log") ok, none FAIL"
  else
    bad "spec-d24-$s-check.py" "$(grep FAIL "$LOGS/spec-$s.log" | head -3)"
  fi
done
if bash ci/code-docs-check.sh > "$LOGS/docs.log" 2>&1; then ok "ci/code-docs-check.sh: $(tail -n1 "$LOGS/docs.log")"; else bad "ci/code-docs-check.sh" "$(grep FAIL "$LOGS/docs.log" | head -3)"; fi
if bash ci/run-decision-test.sh > "$LOGS/rd.log" 2>&1; then ok "ci/run-decision-test.sh: $(tail -n1 "$LOGS/rd.log")"; else bad "ci/run-decision-test.sh" "$(tail -n3 "$LOGS/rd.log")"; fi

# ---- 3. S0's printed commands ------------------------------------------------------------
if gh pr view 108 -R bg002h/mnemonic-refugium --json mergeCommit > "$LOGS/gh.json" 2> "$LOGS/gh.err"; then
  oid=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["mergeCommit"]["oid"])' "$LOGS/gh.json")
  case "$oid" in
    eddde265*) ok "gh pr view 108 … --json mergeCommit: $oid" ;;
    *) bad "gh pr view 108" "merge commit '$oid', the plan says eddde265" ;;
  esac
  if git -C "$MR_REPO" merge-base --is-ancestor "$oid" origin/master 2> "$LOGS/mb.err"; then
    ok "git merge-base --is-ancestor $oid origin/master (in $MR_REPO): exit 0"
  else
    bad "merge-base" "exit non-zero: $(head -1 "$LOGS/mb.err")"
  fi
else
  bad "gh pr view 108" "$(head -1 "$LOGS/gh.err")"
fi

# ---- 4. red proofs: the checker fails on broken copies -----------------------------------
RED=$LOGS/red
mkdir -p "$RED"
red() { # name, plan copy, map copy, the failure line it must print[, follow-ups copy[, extra flag]]
  local name=$1 plan=$2 tsv=$3 want=$4 fu=${5:-$FU} extra=${6:-}
  if [ -n "$extra" ]; then
    "${CHECK[@]}" check --plan "$plan" --tsv "$tsv" --followups "$fu" --tip-note-text "$extra" > "$RED/$name.log" 2>&1
  else
    "${CHECK[@]}" check --plan "$plan" --tsv "$tsv" --followups "$fu" > "$RED/$name.log" 2>&1
  fi
  local rc=$?
  if [ $rc = 1 ] && grep -qF -- "$want" "$RED/$name.log"; then
    ok "red proof $name: exit 1, $(grep -F -- "$want" "$RED/$name.log" | head -n1 | cut -c1-110)"
  else
    bad "red proof $name" "exit $rc, no line with '$want'"
  fi
}
broken() { # name, the text, its replacement, the failure line (the text must occur once)
  python3 - "$PLAN" "$RED/plan-$1.md" "$2" "$3" <<'PY'
import sys
s = open(sys.argv[1]).read()
assert s.count(sys.argv[3]) == 1, "the text moved: " + sys.argv[3][:60]
open(sys.argv[2], "w").write(s.replace(sys.argv[3], sys.argv[4]))
PY
  red "$1" "$RED/plan-$1.md" "$TSV" "$4"
}
grep -v 'One note stands at each place however many tip warning lines' "$TSV" > "$RED/map-no-line.tsv"
red sentence-unmapped "$PLAN" "$RED/map-no-line.tsv" "no map line for sentence in SPEC_ui_refugium_wallet.md: 'One note stands at each place"
sed 's/The panel keeps every line (nothing in it is dropped)/The panel keeps each line (nothing in it is dropped)/' "$TSV" > "$RED/map-bad-quote.tsv"
red quote-not-in-spec "$PLAN" "$RED/map-bad-quote.tsv" "quote not in UI: 'The panel keeps each line"
broken mutant-unnamed '(note-on-first-tip) the note on the first tip warning; ' '' \
  "warning_lines_rules: the row's Catches cell does not name mutant 'note-on-first-tip'"
broken model-value-moved '(`W2`, true), ("warning: seats @0' '(`W2`, false), ("warning: seats @0' \
  "warning_lines_rules' Expected does not give → [(\`W1\`, false), (\`W2\`, true)"
broken filter-short " | test(=create_minted_warnings_on_screen)'" "'" \
  "filters: S2's filter names ['create_minted_warnings_on_screen'] unlike its tables"
broken impact-unclosed 'd24-e35-build-impact 5, 6, 7)' 'd24-e35-build-impact 5, 6)' \
  "impact: S3's GREEN commit message does not close d24-e35-build-impact 7"
broken provisional-missing '| P-27 | S1 |' '| P-2x | S1 |' "provisional: no row for P-27"
broken required-reworded 'which. One Shift+Tab only.' 'which.' "required: REQUIRED (c) is not in the plan verbatim"
broken existing-count '| `crates/refugium-view/tests/create_round.rs` | 8 | G1 |' '| `crates/refugium-view/tests/create_round.rs` | 9 | G1 |' \
  "existing G1 ('PathLine::Paths {'): tree"
broken flip-stale '"crates/mr-gui/src/modifiers.rs does not exist yet"' '"crates/mr-gui/src/modifiers.rs is absent"' \
  "flips: e31 prints no 'crates/mr-gui/src/modifiers.rs is absent'"
broken op-unrecommended 'Recommendation: (A)
  (Brian asked' 'Leaning (A)
  (Brian asked' "readings: OP-2 lacks its options or its recommendation"
broken text-moved 'more than 180 days"
- `W2`' 'more than 180"
- `W2`' "texts: the plan does not quote W1 as the checker holds it"
grep -v '^- Status: filed: https://github.com/slint-ui/slint/issues/14429' "$FU" > "$RED/followups-unfiled.md"
red upstream-unfiled "$PLAN" "$TSV" "upstream: slint-modifier-release-upstream is not filed with #14429" "$RED/followups-unfiled.md"
red glyph-missing "$PLAN" "$TSV" "fonts: IBMPlexSans-400.ttf lacks ['◈']" "$FU" "a tip note with ◈ in it"

# ---- 5. the filters through nextest ------------------------------------------------------
if [ "$PARTS" = all ]; then
  export CARGO_TARGET_DIR=$TGT
  list() { # selection, expression: matched tests, one per line
    # shellcheck disable=SC2086
    "${NIX[@]}" -c cargo nextest list --locked $1 --all-targets -E "$2" --message-format oneline 2> "$LOGS/list.err" > "$LOGS/list.out"
  }
  while IFS=$'\t' read -r step sel expr now; do
    if list "$sel" "$expr"; then
      c=$(grep -c . "$LOGS/list.out" || true)
      if [ "$c" = "$now" ]; then ok "filter $step parses; matches $c (its rows in the tree today)"; else bad "filter $step" "matched $c, expected $now: $(tr '\n' ' ' < "$LOGS/list.out")"; fi
    else
      bad "filter $step" "nextest failed: $(grep -i error "$LOGS/list.err" | head -2)"
    fi
  done < <("${CHECK[@]}" filters --plan "$PLAN")
  if list "-p mr-gui" "test(=create_usage_warnings_on_screen) |"; then
    bad "red proof broken-filter" "nextest accepted 'test(=create_usage_warnings_on_screen) |'"
  else
    ok "red proof broken-filter: nextest exits non-zero, $(grep -i error "$LOGS/list.err" | head -n1 | cut -c1-90)"
  fi

  # ---- 6. the measurement ---------------------------------------------------------------
  M=crates/mr-gui/tests/plan_measure_d24_e35_e31.rs
  cp scripts/plan-d24-e35-e31-measure.rs "$M"
  trap 'rm -f "$ROOT/$M"' EXIT
  "${NIX[@]}" -c cargo nextest run --locked -p mr-gui --test plan_measure_d24_e35_e31 --no-capture > "$LOGS/measure.log" 2>&1; mrc=$?
  rm -f "$M"
  if [ $mrc = 0 ] && "${CHECK[@]}" measure --plan "$PLAN" --log "$LOGS/measure.log" > "$LOGS/measure-check.log" 2>&1; then
    ok "measure: $(grep '^PASS' "$LOGS/measure-check.log" | head -n1 | cut -c6-)"
  else
    bad "measure" "run exit $mrc; $(grep -E '^FAIL' "$LOGS/measure-check.log" | head -3)"
  fi
  sed 's/^MEASURE screen=Start stops=3 /MEASURE screen=Start stops=4 /' "$LOGS/measure.log" > "$RED/measure-moved.log"
  if "${CHECK[@]}" measure --plan "$PLAN" --log "$RED/measure-moved.log" > "$RED/measure.log" 2>&1; then
    bad "red proof measure-moved" "the comparison accepted Start at 4 stops"
  else
    ok "red proof measure-moved: exit 1, $(grep -F 'measure: Start: 4 stops' "$RED/measure.log" | head -n1 | cut -c1-100)"
  fi
  if [ -n "$(git status --porcelain -- crates)" ]; then bad "tree" "the measurement left files under crates/"; fi
else
  echo "plan-gate-d24-e35-e31: parts 5 and 6 (cargo) not run (GATE_PARTS=$PARTS)"
fi

echo "plan-gate-d24-e35-e31: $pass passed, $fail failed${failed:+ (${failed[*]})}"
echo "NOT COVERED: whether a row's Expected is what the spec means beyond the quoted texts, the modelled rules and the measured stops; layout values and Slint behaviour on screen (only the build measures them); whether a screen row can fail (the build mutants at each GREEN show it); the real-window rows under Xvfb and the CI xvfb step (no xdotool in this gate: the build runs them); the full suite, Windows and regtest jobs (no product code changes in this PR; CI runs them on the PR); whether OP-1 and OP-2 are ruled the way their recommendations say (Brian's or a decider's); the FOLLOWUPS entries' wording beyond the checked lines."
[ $fail = 0 ]
