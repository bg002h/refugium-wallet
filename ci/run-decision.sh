#!/usr/bin/env bash
# Decides whether a CI or G-13 run does its build and test work, or skips it
# because that exact work has already run. ci.yml and g13.yml call it from
# their "run decision" job; ci/run-decision-test.sh tests it.
#
# Skip (run=false) in exactly two cases, (A) and (B); every other case, and any doubt,
# runs (fail open):
#   (A) pull_request "synchronize": every commit in BEFORE..AFTER is a
#       non-merge commit that touches only docs: design/** or **/*.md, but
#       not a file on the CODE_DOCS list below (renames count as a delete
#       plus an add, so moving code into design/ runs).
#       Runs instead when BEFORE is empty, all zeros or malformed, either
#       commit is missing from the clone, BEFORE is not an ancestor of AFTER
#       (a force-push), the range is empty, or any commit is a merge.
#       Runs too when RD_BASE (the pull request's base commit) is unusable
#       or not in the clone, or when the pull request changes
#       ci/run-decision.sh (RD_BASE...AFTER differs there): for a pull
#       request ci.yml runs the base commit's copy of this script, and
#       that copy never skips while the pull request edits it.
# It also requires that BEFORE has a pull_request run of this same workflow
# whose newest run concluded "success". A run that skipped concludes success
# only through this same rule, so a skipped head is green only when a
# passing full run covers its code. A cancelled, failed, unfinished or
# missing run, or a failed lookup, means run.
#   (B) push to the base branch (BASE_REF below), when its work has already
#       run. A run counts only when it is the newest completed run of this
#       same workflow at that commit (whatever its conclusion, so an older
#       green run never hides a newer red one), concluded success (a skipped
#       Windows job is fine: it runs only nightly). Two rules, the reason
#       text names the one that fired:
#       (1) such a run exists at AFTER (any event, e.g. a batch run
#       dispatched on a ci/land-* branch at the tip that was then
#       fast-forwarded); (2) AFTER's tree equals its second parent's tree (a
#       merge that added nothing to the PR head) and the second parent has
#       such a run. Runs instead when AFTER is unusable or not in the clone,
#       any lookup fails, jq is missing, there is no second parent (a first
#       or direct commit) or the trees differ. (Brian 2026-11-20, batched landing: the fast-forward of an
#       already-tested tree needs no second run.)
# Every other push, to any other branch, runs, and so do workflow_dispatch
# and every other event.
#
# Input (environment): RD_EVENT (github.event_name), RD_ACTION
# (github.event.action), RD_REF (github.ref), RD_BEFORE and RD_AFTER
# (github.event.before and github.event.after), RD_BASE
# (github.event.pull_request.base.sha; pull_request only). It reads the git
# repository in the current directory, which must hold both commits (a full clone).
# The run lookup calls curl on the Actions API with RD_API_URL
# (github.api_url), RD_REPO (github.repository), RD_WORKFLOW_FILE (ci.yml or
# g13.yml) and RD_TOKEN (a token with actions: read); without all four it
# finds no run, so the decision is run.
#
# Output (stdout, for $GITHUB_OUTPUT): two lines, "run=true|false" and
# "reason=<text>". It always exits 0: a failure inside it decides run=true.

set -u

# The base branch of this repository: a push to it may skip (B).
BASE_REF=refs/heads/main

EVENT=${RD_EVENT:-}
ACTION=${RD_ACTION:-}
REF=${RD_REF:-}
BEFORE=${RD_BEFORE:-}
AFTER=${RD_AFTER:-}
BASE=${RD_BASE:-}

# The reason can quote a file name; every non-printable byte (a newline
# would add a line to $GITHUB_OUTPUT) becomes "?".
say() { echo "run=$1"; printf 'reason=%s\n' "$(printf '%s' "$2" | LC_ALL=C tr -c '[:print:]' '?')"; exit 0; }
decide_run() { say true "$1"; }
decide_skip() { say false "$1"; }

is_sha() { [[ $1 =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]]; }
is_zero() { [[ $1 =~ ^0+$ ]]; }
have_commit() { git cat-file -e "$1^{commit}" 2>/dev/null; }

have_api() {
  [ -n "${RD_API_URL:-}" ] && [ -n "${RD_REPO:-}" ] && [ -n "${RD_WORKFLOW_FILE:-}" ] &&
    [ -n "${RD_TOKEN:-}" ]
}

api_get() { # api_get URL: the body on stdout; non-zero on failure
  # The token reaches curl on stdin (-H @-), never on its command line,
  # which any user of the runner can read.
  printf 'Authorization: Bearer %s\n' "$RD_TOKEN" |
    curl -fsS --max-time 30 --retry 2 \
      -H @- -H "Accept: application/vnd.github+json" "$1"
}

# Sets RUN_CONCLUSION from this workflow's newest run on commit $1
# that matches the query filter $2 (default: event=pull_request), or leaves
# it empty. A run object has no nested "conclusion" or
# "head_sha" key before its own (its pull_requests entries hold none;
# head_commit comes after), and a quote inside a string value is escaped, so
# the first match of each is the run's own. The run must be for commit $1
# (the head_sha filter honoured).
RUN_CONCLUSION=
run_lookup() {
  RUN_CONCLUSION=
  have_api || return 0
  local json head
  json=$(api_get "$RD_API_URL/repos/$RD_REPO/actions/workflows/$RD_WORKFLOW_FILE/runs?head_sha=$1&${2:-event=pull_request}&per_page=1") ||
    return 0
  head=$(grep -o '"head_sha": *"[0-9a-f]*"' <<<"$json" | head -n 1 | sed 's/.*"\([0-9a-f]*\)"$/\1/')
  [ "$head" = "$1" ] || return 0
  RUN_CONCLUSION=$(grep -o '"conclusion": *"[a-z_]*"' <<<"$json" | head -n 1 | sed 's/.*"\([a-z_]*\)"$/\1/')
}

# True when commit $1 has a qualifying run: its newest completed run of this
# workflow (any event) concluded success. The Windows job runs only nightly or
# on full=true, so its being skipped does not matter.
has_green_run() {
  run_lookup "$1" "status=completed"
  [ "$RUN_CONCLUSION" = success ]
}

require_passed_run() { # $1 sha, $2 what it is
  run_lookup "$1"
  [ "$RUN_CONCLUSION" = success ] ||
    decide_run "$2 $1 has no successful ${RD_WORKFLOW_FILE:-?} pull_request run (newest: '${RUN_CONCLUSION}')"
}

# Docs files that count as code (review r1 C-1): every docs file a tracked
# code file names, whether it reads it or only cites it. Both workflows' path
# filters re-include the same files, and the policy job's
# ci/code-docs-check.sh fails when a code file names a docs file this list
# does not hold, or when the workflows' lists differ from it. Exact paths.
CODE_DOCS=(
  # Read by a test: crates/refugium-view/tests/wizard_texts.rs.
  design/SPEC_ui_refugium_wallet.md
  # Cited by scripts/spec-saveload-gate.sh (not run by CI).
  design/IMPLEMENTATION_PLAN_mr_gui_v1.md
  design/SPEC_framework_slint.md
  # Cited by scripts/spec-gate-w2.sh (not run by CI).
  design/SPEC_w2_mr_gui_sitting.md
  # Read by scripts/s4-spec-gate.sh (not run by CI).
  design/SPEC_w14s2_s4_create.md
  # Read by scripts/s5-spec-gate.sh (not run by CI).
  design/SPEC_w14s2_s5_seeds.md
  # Read by scripts/spec-saveload-gate.sh (not run by CI).
  design/SPEC_gui_save_load_v0.md
  # Read by scripts/preset-spec-gate.sh (not run by CI).
  design/SPEC_preset_multi_role.md
  # Read by scripts/plan-preset-gate.sh (not run by CI).
  design/PLAN_preset_multi_role.md
  design/PLAN_preset_multi_role-coverage.tsv
  # Named by the MOH tests and gate scripts (scripts/spec-gate-minimal-owner-heir.sh,
  # scripts/plan-gate-minimal-owner-heir.sh), which read them; not run by CI.
  design/SPEC_minimal_owner_heir.md
  design/PLAN_minimal_owner_heir.md
  design/PLAN_minimal_owner_heir-coverage.tsv
  # Read by scripts/s6-spec-gate.sh (not run by CI).
  design/SPEC_w14s2_s6_kits.md
  # Read by scripts/plan-w14s2-s6-gate.sh (not run by CI).
  design/PLAN_w14s2_s6.md
  design/PLAN_w14s2_s6-coverage.tsv
  # Read by scripts/w14s4-spec-gate.sh and plan-w14s4-gate.sh (not run by CI).
  design/SPEC_w14s4_root.md
  design/PLAN_w14s4.md
  design/PLAN_w14s4-coverage.tsv
  # Read by scripts/plan-saveload-gate.sh and plan-saveload-check.py (not run by CI).
  design/PLAN_gui_save_load_v0.md
  design/PLAN_gui_save_load_v0-coverage.tsv
  # Named by scripts/spec-gate-grid.sh (Q-11 self-test plant; not run by CI).
  design/SPEC_screens_plan.md
  # Read by a test: crates/refugium-view/tests/grid.rs (include_str!); named in grid code comments.
  design/SPEC_grid.md
  # Named in comments (crates/refugium-view/tests/regtest_grid.rs).
  design/PLAN_grid.md
  # Named by scripts/plan-gate-variants-move-in.sh (not run by CI).
  design/PLAN_variants_move_in.md
  design/SPEC_variants_move_in.md
  # A design/ script: ci/run-decision-test.sh uses it as the listed-code case.
  design/agent-reports/ui-spec-create-restore-cite-check.py
  # Only cited in comments (crates/**, scripts/g13-repro.sh).
  design/agent-reports/GUI-M1-ci-fix.md
  design/agent-reports/GUI-M1-shell-R1-fold.md
  design/agent-reports/gui-d23-2-stops-decided.md
  design/agent-reports/gui-d23-3-stop-4.md
  design/agent-reports/gui-d23-3-stop-5.md
  design/agent-reports/gui-d23-3-stop-7.md
  design/agent-reports/gui-d23-3-stops-decided.md
  design/agent-reports/gui-d23-4-stops-decided.md
  # Loaded by the Slint UI at build time (@image-url in crates/mr-gui-ui/ui/dashboard/lock-symbol.slint and widgets.slint).
  design/assets/map-stations/calendar.svg
  design/assets/map-stations/stopwatch.svg
  design/assets/small-marks/calendar-shield-ink.svg
  design/assets/small-marks/calendar-shield.svg
  design/assets/small-marks/clock-shield.svg
  design/assets/small-marks/countdown-clock-shield-amber.svg
  design/assets/small-marks/faceted-shield.svg
  design/assets/small-marks/inline-refugium.svg
  # README.md is read by scripts/release-publish.sh; the check goes by file name, so every README.md is listed.
  README.md
  ci/fresh-recovery/README.md
  ci/fresh-recovery/engraving_surface/README.md
  ci/fresh-recovery/fresh/README.md
  ci/fresh-recovery/utility_surface/README.md
  ci/fresh-recovery/wallet_surface/README.md
  ci/regtest/recovery-fixtures/README.md
  design/assets/small-marks/README.md
  design/mockups/README.md
  design/recovery-package/README.md
  scripts/README.md
  third_party/accesskit_atspi_common/README.md
)

is_code_doc() {
  local f
  for f in "${CODE_DOCS[@]}"; do [ "$1" = "$f" ] && return 0; done
  return 1
}

# design/** or **/*.md (case-sensitive, as GitHub's path filters are), less
# the CODE_DOCS files.
docs_path() { ! is_code_doc "$1" && [[ $1 == design/* || $1 == *.md ]]; }

# Sourced (ci/code-docs-check.sh reads CODE_DOCS and docs_path): stop here.
[ "${BASH_SOURCE[0]}" = "$0" ] || return 0

git rev-parse --git-dir >/dev/null 2>&1 || decide_run "not a git repository"

pr_synchronize() {
  [ "$ACTION" = synchronize ] || decide_run "pull_request action '${ACTION}' always runs"
  is_sha "$BEFORE" || decide_run "no usable before commit ('${BEFORE}')"
  is_zero "$BEFORE" && decide_run "before is all zeros"
  is_sha "$AFTER" || decide_run "no usable after commit ('${AFTER}')"
  have_commit "$BEFORE" || decide_run "before $BEFORE is not in the clone"
  have_commit "$AFTER" || decide_run "after $AFTER is not in the clone"
  [ "$BEFORE" != "$AFTER" ] || decide_run "empty range (before == after)"
  git merge-base --is-ancestor "$BEFORE" "$AFTER" 2>/dev/null ||
    decide_run "before is not an ancestor of after (force-push)"

  local commits merges c path n=0
  commits=$(git rev-list "$BEFORE..$AFTER") || decide_run "cannot list $BEFORE..$AFTER"
  [ -n "$commits" ] || decide_run "no commits in $BEFORE..$AFTER"
  merges=$(git rev-list --min-parents=2 "$BEFORE..$AFTER") || decide_run "cannot list merges"
  [ -z "$merges" ] || decide_run "the range holds a merge commit"

  for c in $commits; do
    n=$((n + 1))
    # NUL-separated so no file name can split or hide a path.
    exec 3< <(git diff-tree --no-commit-id --name-only -r --no-renames -z "$c"; echo -n "status=$?")
    while IFS= read -r -d '' path <&3; do
      docs_path "$path" || decide_run "commit $c touches $path"
    done
    # The trailing status (no NUL after it) is left in $path.
    [ "$path" = "status=0" ] || decide_run "cannot read the paths of commit $c"
    exec 3<&-
  done
  # ci.yml runs the base commit's copy of this script for a pull request; it
  # never skips while the pull request's own copy differs from it.
  is_sha "$BASE" || decide_run "no usable base commit ('${BASE}')"
  have_commit "$BASE" || decide_run "base $BASE is not in the clone"
  local st=0
  git diff --quiet "$BASE...$AFTER" -- ci/run-decision.sh 2>/dev/null || st=$?
  [ "$st" != 1 ] || decide_run "the pull request changes ci/run-decision.sh ($BASE...$AFTER), so the jobs run"
  [ "$st" = 0 ] || decide_run "cannot compare ci/run-decision.sh across $BASE...$AFTER"
  require_passed_run "$BEFORE" "before"
  decide_skip "all $n commit(s) in $BEFORE..$AFTER touch only docs (design/** or **/*.md, none listed as code), and before's run passed"
}

push_to_base() {
  is_sha "$AFTER" || decide_run "push to ${REF}: no usable after commit ('${AFTER}')"
  have_commit "$AFTER" || decide_run "push to ${REF}: after $AFTER is not in the clone"
  local p2 t t2
  if p2=$(git rev-parse -q --verify "$AFTER^2^{commit}" 2>/dev/null); then
    t=$(git rev-parse "$AFTER^{tree}" 2>/dev/null) && t2=$(git rev-parse "$p2^{tree}" 2>/dev/null) &&
      [ "$t" = "$t2" ] && has_green_run "$p2" &&
      decide_skip "push to ${REF}: $AFTER has the tree of its second parent $p2, whose ${RD_WORKFLOW_FILE:-?} run succeeded"
  fi
  has_green_run "$AFTER" &&
    decide_skip "push to ${REF}: $AFTER already has a successful ${RD_WORKFLOW_FILE:-?} run"
  decide_run "push to ${REF}: no successful run at $AFTER, and its tree is not that of a second parent with one"
}

case "$EVENT" in
  pull_request) pr_synchronize ;;
  push) if [ "$REF" = "$BASE_REF" ]; then push_to_base; else decide_run "push to ${REF} always runs"; fi ;;
  workflow_dispatch) decide_run "manual run always runs" ;;
  *) decide_run "event '${EVENT}' always runs" ;;
esac
decide_run "no decision reached"
