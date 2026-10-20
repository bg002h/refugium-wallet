#!/usr/bin/env bash
# Tests for ci/run-decision.sh: builds a throwaway git repo and asserts the
# decision (run=true or run=false) for each case. Exits non-zero, naming the
# case, on any wrong decision; prints a count of cases passed.
#
# usage: bash ci/run-decision-test.sh
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
decide="$here/run-decision.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

# A repo that ignores the caller's git config (signing, hooks, identity).
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
git init -q -b main .

commit() { # commit FILE... : write each file, commit, print the new sha
  local f
  for f in "$@"; do
    mkdir -p "$(dirname "$f")"
    echo "$RANDOM $f" >> "$f"
  done
  git add -A
  git commit -q -m "touch $*"
  git rev-parse HEAD
}

ZERO=0000000000000000000000000000000000000000
passed=0
failed=0

expect() { # expect WANT NAME EVENT ACTION REF BEFORE AFTER
  local want=$1 name=$2 out got
  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 bash "$decide")
  got=$(sed -n 's/^run=//p' <<<"$out")
  if [ "$got" = "$want" ]; then
    passed=$((passed + 1))
    echo "ok   $name: run=$got ($(sed -n 's/^reason=//p' <<<"$out"))"
  else
    failed=$((failed + 1))
    echo "FAIL $name: want run=$want, got:" >&2
    echo "$out" >&2
  fi
}

PR=refs/pull/1/merge
MAIN=refs/heads/main

base=$(commit src/lib.rs README.md)

# --- pull_request synchronize -------------------------------------------
git checkout -q -b pr "$base"
c1=$(commit src/lib.rs)
docs=$(commit design/agent-reports/r.md design/FOLLOWUPS.md)
docs2=$(commit docs/notes.md)
expect false "docs-only synchronize" pull_request synchronize "$PR" "$c1" "$docs2"
expect false "docs-only synchronize, one commit" pull_request synchronize "$PR" "$c1" "$docs"
design_nonmd=$(commit design/data.json)
expect false "design/** non-md file" pull_request synchronize "$PR" "$docs2" "$design_nonmd"

code=$(commit src/main.rs)
expect true "one code file" pull_request synchronize "$PR" "$design_nonmd" "$code"
mixed=$(commit design/x.md Cargo.toml)
expect true "mixed (one commit, docs and code)" pull_request synchronize "$PR" "$code" "$mixed"
d3=$(commit design/y.md)
c3=$(commit build.rs)
expect true "mixed (docs commit then code commit)" pull_request synchronize "$PR" "$mixed" "$c3"
c4=$(commit .github/workflows/ci.yml)
expect true "workflow file" pull_request synchronize "$PR" "$c3" "$c4"
up=$(commit README.MD)
expect true "upper-case .MD is not *.md" pull_request synchronize "$PR" "$c4" "$up"
nested=$(commit crates/x/design/a.rs)
expect true "design/ not at the root" pull_request synchronize "$PR" "$up" "$nested"

git mv -q src/main.rs design/main.rs
git commit -q -m "move code into design"
mv_out=$(git rev-parse HEAD)
expect true "rename out of code into design/" pull_request synchronize "$PR" "$nested" "$mv_out"

git commit -q --allow-empty -m empty
empty=$(git rev-parse HEAD)
d4=$(commit design/z.md)
expect false "docs commit after an empty commit" pull_request synchronize "$PR" "$mv_out" "$d4"

expect true "before == after (empty range)" pull_request synchronize "$PR" "$d4" "$d4"

# A merge of main into the PR branch (e.g. "Update branch").
git checkout -q main
mainmove=$(commit design/main-only.md)
git checkout -q pr
git merge -q --no-edit main
prmerge=$(git rev-parse HEAD)
expect true "merge commit in the range" pull_request synchronize "$PR" "$d4" "$prmerge"

# --- pull_request other actions -----------------------------------------
expect true "opened" pull_request opened "$PR" "" "$d4"
expect true "reopened" pull_request reopened "$PR" "" "$d4"
expect true "ready_for_review" pull_request ready_for_review "$PR" "" "$d4"

# --- synchronize with an unusable before --------------------------------
expect true "zero before" pull_request synchronize "$PR" "$ZERO" "$d4"
expect true "empty before" pull_request synchronize "$PR" "" "$d4"
expect true "malformed before" pull_request synchronize "$PR" "not-a-sha" "$d4"
missing=1234567890abcdef1234567890abcdef12345678
expect true "before not fetchable" pull_request synchronize "$PR" "$missing" "$d4"
expect true "after not fetchable" pull_request synchronize "$PR" "$c1" "$missing"

# Force-push: rewrite the branch so the old head is not an ancestor.
git checkout -q -b forced "$c1"
fp=$(commit design/after-force.md)
expect true "force-push (before not an ancestor of after)" pull_request synchronize "$PR" "$d4" "$fp"
expect false "same docs commit, honest before" pull_request synchronize "$PR" "$c1" "$fp"

# --- push to main --------------------------------------------------------
# main did not move during the PR: the PR head already contains main.
git checkout -q main
git checkout -q -b feat
f1=$(commit src/feat.rs)
git checkout -q main
git merge -q --no-ff --no-edit feat
m_same=$(git rev-parse HEAD)
expect false "push: merge, tree == parent 2" push "$MAIN" "$MAIN" "$base" "$m_same"
expect false "push to master: merge, tree == parent 2" push "" refs/heads/master "$base" "$m_same"
expect true "push to a ci/** branch: merge, tree == parent 2" push "" refs/heads/ci/x "$base" "$m_same"

# main moved during the PR: the merge tree differs from the PR head's.
git checkout -q -b feat2
f2=$(commit src/feat2.rs)
git checkout -q main
moved=$(commit src/hotfix.rs)
git merge -q --no-ff --no-edit feat2
m_moved=$(git rev-parse HEAD)
expect true "push: merge, main moved (tree != parent 2)" push "" "$MAIN" "$moved" "$m_moved"

nonmerge=$(commit src/direct.rs)
expect true "push: non-merge commit" push "" "$MAIN" "$m_moved" "$nonmerge"
expect true "push: head not fetchable" push "" "$MAIN" "$m_moved" "$missing"

# Octopus merge whose tree equals parent 2: three parents, so run.
git checkout -q -b oa main
oa=$(commit src/oa.rs)
git checkout -q -b ob main
ob=$(commit src/ob.rs)
git checkout -q main
git merge -q --no-edit oa ob
octo=$(git rev-parse HEAD)
expect true "push: octopus merge" push "" "$MAIN" "$nonmerge" "$octo"

# --- workflow_dispatch and unknown events ------------------------------
expect true "workflow_dispatch" workflow_dispatch "" "$MAIN" "" "$m_same"
expect true "unknown event" schedule "" "$MAIN" "" "$m_same"

# --- not a git repo -----------------------------------------------------
mkdir "$work/nogit"
out=$(cd "$work/nogit" && GIT_CEILING_DIRECTORIES="$work" RD_EVENT=push RD_ACTION= RD_REF="$MAIN" RD_BEFORE="$base" RD_AFTER="$m_same" bash "$decide")
if grep -qx 'run=true' <<<"$out"; then
  passed=$((passed + 1)); echo "ok   no git repo: run=true"
else
  failed=$((failed + 1)); echo "FAIL no git repo: $out" >&2
fi

echo "run-decision tests: $passed passed, $failed failed"
[ "$failed" = 0 ]
