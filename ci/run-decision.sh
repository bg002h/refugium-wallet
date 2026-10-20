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
#       would leave a tree no run tested), and the pushed branch was not
#       force-pushed or deleted at or after the earlier of the covering run's
#       created_at and the oldest commit time in parent 1..parent 2, less 10
#       minutes (review r2 I-2: a rewound main can leave parent 1 an
#       ancestor of parent 2 while the run tested parent 2 merged with a main
#       that held more).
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
# g13.yml) and RD_TOKEN (a token with actions: read, and contents: read for
# (B)'s repository activity lookup); without all four it finds no run, so
# the decision is run. (B) needs GNU date.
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

have_api() {
  [ -n "${RD_API_URL:-}" ] && [ -n "${RD_REPO:-}" ] && [ -n "${RD_WORKFLOW_FILE:-}" ] &&
    [ -n "${RD_TOKEN:-}" ]
}

api_get() { # api_get URL [HEADER_FILE]: the body on stdout; non-zero on failure
  curl -fsS --max-time 30 --retry 2 ${2:+-D "$2"} \
    -H "Authorization: Bearer $RD_TOKEN" -H "Accept: application/vnd.github+json" "$1"
}

# Sets RUN_CONCLUSION and RUN_CREATED from this workflow's newest
# pull_request run on commit $1, or leaves them empty. A run object has no
# nested "conclusion", "head_sha" or "created_at" key before its own (its
# pull_requests entries hold none; head_commit comes after), and a quote
# inside a string value is escaped, so the first match of each is the run's
# own. The run must be for commit $1 (the head_sha filter honoured).
RUN_CONCLUSION= RUN_CREATED=
run_lookup() {
  RUN_CONCLUSION= RUN_CREATED=
  have_api || return 0
  local json head
  json=$(api_get "$RD_API_URL/repos/$RD_REPO/actions/workflows/$RD_WORKFLOW_FILE/runs?head_sha=$1&event=pull_request&per_page=1") ||
    return 0
  head=$(grep -o '"head_sha": *"[0-9a-f]*"' <<<"$json" | head -n 1 | sed 's/.*"\([0-9a-f]*\)"$/\1/')
  [ "$head" = "$1" ] || return 0
  RUN_CONCLUSION=$(grep -o '"conclusion": *"[a-z_]*"' <<<"$json" | head -n 1 | sed 's/.*"\([a-z_]*\)"$/\1/')
  RUN_CREATED=$(grep -o '"created_at": *"[^"]*"' <<<"$json" | head -n 1 | sed 's/.*"\([^"]*\)"$/\1/')
}

require_passed_run() { # $1 sha, $2 what it is
  run_lookup "$1"
  [ "$RUN_CONCLUSION" = success ] ||
    decide_run "$2 $1 has no successful ${RD_WORKFLOW_FILE:-?} pull_request run (newest: '${RUN_CONCLUSION}')"
}

# An API time stamp (UTC, "Z") in seconds since the epoch, or non-zero.
to_epoch() {
  [[ $1 =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?Z$ ]] &&
    date -u -d "$1" +%s 2>/dev/null
}

# Review r2 I-2. The covering run tested parent 2 merged with the main of
# that moment. That main is an ancestor of parent 1 unless the branch was
# rewound (a force push, or a deletion and re-creation) after that moment,
# which is no earlier than the oldest commit in the PR and no later than the
# run's created_at. So both bound it; the margin covers a clock skew in a
# commit time and the seconds between the PR's merge ref and its run.
REWIND_MARGIN=600
not_rewound() { # $1 parent 1, $2 parent 2 (after require_passed_run "$2")
  local since oldest type
  since=$(to_epoch "$RUN_CREATED") ||
    decide_run "the run of second parent $2 has no usable created_at ('${RUN_CREATED}')"
  oldest=$(git log --format=%ct "$1..$2" 2>/dev/null | sort -n | head -n 1)
  [[ $oldest =~ ^[0-9]+$ ]] || decide_run "cannot read the commit times in $1..$2"
  [ "$oldest" -lt "$since" ] && since=$oldest
  since=$((since - REWIND_MARGIN))
  for type in force_push branch_deletion; do
    no_activity_since "$type" "$since"
  done
}

# Runs unless GitHub's repository activity for the pushed branch lists no
# $1 at or after epoch $2. One page of 100 is read; a further page, a failed
# lookup, or an answer it cannot read in full means run.
no_activity_since() { # $1 activity type, $2 epoch
  local hdr json next stamps n_type n_ref n_ts ts e
  have_api || decide_run "no API settings for the $1 lookup on $REF"
  hdr=$(mktemp) || decide_run "cannot create a temporary file"
  json=$(api_get "$RD_API_URL/repos/$RD_REPO/activity?ref=$REF&activity_type=$1&direction=desc&per_page=100" "$hdr") ||
    { rm -f "$hdr"; decide_run "the $1 lookup on $REF failed"; }
  next=$(grep -ic '^link:.*rel="next"' "$hdr")
  rm -f "$hdr"
  [ "$next" = 0 ] || decide_run "the $1 lookup on $REF has more than one page"
  json=$(tr -d '\r\n' <<<"$json")
  [[ $json =~ ^[[:space:]]*\[.*\][[:space:]]*$ ]] ||
    decide_run "the $1 lookup on $REF did not answer a list"
  [[ $json =~ ^[[:space:]]*\[[[:space:]]*\][[:space:]]*$ ]] && return 0
  # Every entry must carry this type, this ref and a time stamp.
  n_type=$(grep -o "\"activity_type\": *\"[a-z_]*\"" <<<"$json" | grep -c "\"$1\"$")
  n_ref=$(grep -o '"ref": *"[^"]*"' <<<"$json" | grep -cF "\"$REF\"")
  stamps=$(grep -o '"timestamp": *"[^"]*"' <<<"$json" | sed 's/.*"\([^"]*\)"$/\1/')
  n_ts=$(grep -c . <<<"$stamps")
  [ "$n_ts" -ge 1 ] && [ "$(grep -o '"activity_type":' <<<"$json" | wc -l)" = "$n_ts" ] &&
    [ "$n_type" = "$n_ts" ] && [ "$n_ref" = "$n_ts" ] ||
    decide_run "cannot read the $1 lookup on $REF in full"
  for ts in $stamps; do
    e=$(to_epoch "$ts") || decide_run "the $1 lookup on $REF gave an unreadable timestamp"
    [ "$e" -lt "$2" ] ||
      decide_run "$REF had a $1 at $ts, at or after $(date -u -d "@$2" +%FT%TZ) (the covering run's base may not be in it)"
  done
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
  not_rewound "$2" "$3"
  decide_skip "merge $AFTER has the tree of its second parent $3, which holds its first parent, and whose run passed; $REF was not rewound since"
}

case "$EVENT" in
  pull_request) pr_synchronize ;;
  push) push_main ;;
  workflow_dispatch) decide_run "manual run always runs" ;;
  *) decide_run "event '${EVENT}' always runs" ;;
esac
decide_run "no decision reached"
