#!/usr/bin/env bash
# Decides whether a CI or G-13 run does its build and test work, or skips it
# because that exact work has already run. ci.yml and g13.yml call it from
# their "run decision" job; ci/run-decision-test.sh tests it.
#
# Skip (run=false) in exactly two cases; every other case, and any doubt,
# runs (fail open):
#   (A) pull_request "synchronize": every commit in BEFORE..AFTER is a
#       non-merge commit that touches only docs: design/** or **/*.md, but
#       not a file on the CODE_DOCS list below (renames count as a delete
#       plus an add, so moving code into design/ runs).
#       Runs instead when BEFORE is empty, all zeros or malformed, either
#       commit is missing from the clone, BEFORE is not an ancestor of AFTER
#       (a force-push), the range is empty, or any commit is a merge.
#   (B) push to refs/heads/main or refs/heads/master: AFTER is a merge commit
#       with exactly two parents, its tree equals its second parent's, and
#       its first parent is an ancestor of its second (the PR held all of
#       main, so the PR head's run already tested this tree; without the
#       ancestor rule, main adding and reverting a change during the PR
#       would leave a tree no run tested).
# Both also require that the commit relied on (BEFORE for A, the second
# parent for B) has a pull_request run of this same workflow whose newest run
# concluded "success". A run that skipped concludes success only through this
# same rule, so a skipped head is green only when a passing full run covers
# its code. A cancelled, failed, unfinished or missing run, or a failed
# lookup, means run.
# workflow_dispatch and every other event run.
#
# Input (environment): RD_EVENT (github.event_name), RD_ACTION
# (github.event.action), RD_REF (github.ref), RD_BEFORE and RD_AFTER
# (github.event.before and github.event.after). It reads the git repository
# in the current directory, which must hold both commits (a full clone).
# The run lookup calls curl on the Actions API with RD_API_URL
# (github.api_url), RD_REPO (github.repository), RD_WORKFLOW_FILE (ci.yml or
# g13.yml) and RD_TOKEN (a token with actions: read); without all four it
# finds no run, so the decision is run.
#
# Output (stdout, for $GITHUB_OUTPUT): two lines, "run=true|false" and
# "reason=<text>". It always exits 0: a failure inside it decides run=true.

set -u

EVENT=${RD_EVENT:-}
ACTION=${RD_ACTION:-}
REF=${RD_REF:-}
BEFORE=${RD_BEFORE:-}
AFTER=${RD_AFTER:-}

# The reason can quote a file name; every non-printable byte (a newline
# would add a line to $GITHUB_OUTPUT) becomes "?".
say() { echo "run=$1"; printf 'reason=%s\n' "$(printf '%s' "$2" | LC_ALL=C tr -c '[:print:]' '?')"; exit 0; }
decide_run() { say true "$1"; }
decide_skip() { say false "$1"; }

is_sha() { [[ $1 =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]]; }
is_zero() { [[ $1 =~ ^0+$ ]]; }
have_commit() { git cat-file -e "$1^{commit}" 2>/dev/null; }

# The conclusion of this workflow's newest pull_request run on commit $1, or
# nothing. A run object has no nested "conclusion" or "head_sha" key, and a
# quote inside a string value is escaped, so the first match of each is the
# run's own. The run must be for commit $1 (the head_sha filter honoured).
run_conclusion() {
  [ -n "${RD_API_URL:-}" ] && [ -n "${RD_REPO:-}" ] && [ -n "${RD_WORKFLOW_FILE:-}" ] &&
    [ -n "${RD_TOKEN:-}" ] || return 0
  local json head
  json=$(curl -fsS --max-time 30 --retry 2 \
    -H "Authorization: Bearer $RD_TOKEN" -H "Accept: application/vnd.github+json" \
    "$RD_API_URL/repos/$RD_REPO/actions/workflows/$RD_WORKFLOW_FILE/runs?head_sha=$1&event=pull_request&per_page=1") ||
    return 0
  head=$(grep -o '"head_sha": *"[0-9a-f]*"' <<<"$json" | head -n 1 | sed 's/.*"\([0-9a-f]*\)"$/\1/')
  [ "$head" = "$1" ] || return 0
  grep -o '"conclusion": *"[a-z_]*"' <<<"$json" | head -n 1 | sed 's/.*"\([a-z_]*\)"$/\1/'
}

require_passed_run() { # $1 sha, $2 what it is
  local c
  c=$(run_conclusion "$1")
  [ "$c" = success ] ||
    decide_run "$2 $1 has no successful ${RD_WORKFLOW_FILE:-?} pull_request run (newest: '${c}')"
}

# Docs files that count as code (review r1 C-1): every docs file a tracked
# code file names, whether it reads it or only cites it. Both workflows' path
# filters re-include the same files, and the policy job's
# ci/code-docs-check.sh fails when a code file names a docs file this list
# does not hold, or when the workflows' lists differ from it. Exact paths.
CODE_DOCS=(
  # Read by a test: crates/refugium-view/tests/wizard_texts.rs (and by
  # scripts/plan-d23-*.py and scripts/plan-gate-d23.sh).
  design/SPEC_ui_refugium_wallet.md
  # Read by scripts/plan-d23-*.py and scripts/plan-gate-d23.sh (not run by CI).
  design/IMPLEMENTATION_PLAN_mr_gui_v1.md
  # Run by scripts/plan-gate-d23.sh (not run by CI).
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
  require_passed_run "$BEFORE" "before"
  decide_skip "all $n commit(s) in $BEFORE..$AFTER touch only docs (design/** or **/*.md, none listed as code), and before's run passed"
}

push_main() {
  case "$REF" in
    refs/heads/main | refs/heads/master) ;;
    *) decide_run "push to $REF always runs" ;;
  esac
  is_sha "$AFTER" || decide_run "no usable pushed head ('${AFTER}')"
  have_commit "$AFTER" || decide_run "pushed head $AFTER is not in the clone"
  local parents tree p2tree
  parents=$(git rev-list --parents -n 1 "$AFTER") || decide_run "cannot read the parents of $AFTER"
  set -- $parents
  [ $# -eq 3 ] || decide_run "pushed head has $(($# - 1)) parent(s), not a two-parent merge"
  tree=$(git rev-parse "$AFTER^{tree}") || decide_run "cannot read the tree of $AFTER"
  p2tree=$(git rev-parse "$3^{tree}") || decide_run "cannot read the tree of $3"
  [ "$tree" = "$p2tree" ] || decide_run "merge tree differs from its second parent's (main moved)"
  git merge-base --is-ancestor "$2" "$3" 2>/dev/null ||
    decide_run "first parent $2 is not an ancestor of second parent $3 (main moved during the PR)"
  require_passed_run "$3" "second parent"
  decide_skip "merge $AFTER has the tree of its second parent $3, which holds its first parent, and whose run passed"
}

case "$EVENT" in
  pull_request) pr_synchronize ;;
  push) push_main ;;
  workflow_dispatch) decide_run "manual run always runs" ;;
  *) decide_run "event '${EVENT}' always runs" ;;
esac
decide_run "no decision reached"
