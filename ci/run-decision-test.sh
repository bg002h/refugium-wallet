#!/usr/bin/env bash
# Tests for ci/run-decision.sh: builds a throwaway git repo and asserts the
# decision (run=true or run=false) for each case. Exits non-zero, naming the
# case, on any wrong decision; prints a count of cases passed. The Actions API
# lookup is answered by a stub curl on PATH, from a table of "<sha>
# <conclusion>" lines (the last line for a sha wins; "null" = unfinished).
# The last section tests ci/code-docs-check.sh in a second throwaway repo.
#
# usage: bash ci/run-decision-test.sh
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
decide="$here/run-decision.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/repo"
cd "$work/repo"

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

# The stub curl: logs the URL it was asked for, fails when told to, and
# answers like the Actions "list workflow runs" endpoint.
mkdir "$work/stub"
cat > "$work/stub/curl" <<'STUB'
#!/usr/bin/env bash
url=${!#}
echo "$*" >> "$RD_TEST_CURL_LOG"
[ "${RD_TEST_CURL_FAIL:-}" = 1 ] && exit 22
sha=$(sed -n 's/.*head_sha=\([0-9a-f]*\).*/\1/p' <<<"$url")
c=$(awk -v s="$sha" '$1 == s { c = $2 } END { print c }' "$RD_TEST_RUNS")
if [ -z "$c" ]; then echo '{"total_count":0,"workflow_runs":[]}'; exit 0; fi
if [ "$c" = null ]; then cv=null; else cv="\"$c\""; fi
# RD_TEST_OTHER_SHA=1 answers as if GitHub ignored the head_sha filter.
[ "${RD_TEST_OTHER_SHA:-}" = 1 ] && sha=ffffffffffffffffffffffffffffffffffffffff
# The commit message quotes a success conclusion; it must never count.
printf '{"total_count":1,"workflow_runs":[{"id":7,"head_sha":"%s","status":"x","conclusion":%s,"head_commit":{"message":"m \\"conclusion\\": \\"success\\""}}]}\n' "$sha" "$cv"
STUB
chmod +x "$work/stub/curl"
export PATH="$work/stub:$PATH"
export RD_TEST_RUNS="$work/runs" RD_TEST_CURL_LOG="$work/curl.log"
: > "$RD_TEST_RUNS"
export RD_API_URL=https://api.example.invalid RD_REPO=o/r RD_WORKFLOW_FILE=ci.yml RD_TOKEN=t
ran() { echo "$1 $2" >> "$RD_TEST_RUNS"; } # ran SHA CONCLUSION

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
ran "$c1" success
ran "$docs2" success
expect false "docs-only synchronize" pull_request synchronize "$PR" "$c1" "$docs2"
expect false "docs-only synchronize, one commit" pull_request synchronize "$PR" "$c1" "$docs"
design_nonmd=$(commit design/data.json)
expect false "design/** non-md file" pull_request synchronize "$PR" "$docs2" "$design_nonmd"
grep -qF -- "-H Authorization: Bearer t" "$RD_TEST_CURL_LOG" ||
  { failed=$((failed + 1)); echo "FAIL lookup sends no token" >&2; }
grep -qF "https://api.example.invalid/repos/o/r/actions/workflows/ci.yml/runs?head_sha=$docs2&event=pull_request&per_page=1" "$RD_TEST_CURL_LOG" &&
  { passed=$((passed + 1)); echo "ok   lookup URL names the workflow, before and the pull_request event"; } ||
  { failed=$((failed + 1)); echo "FAIL lookup URL: $(cat "$RD_TEST_CURL_LOG")" >&2; }

# --- docs-only synchronize, but before's run did not pass ---------------
nr=$(commit design/no-run.md)
expect true "docs-only, before has no run" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" null
expect true "docs-only, before's run unfinished" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" cancelled
expect true "docs-only, before's run cancelled" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" failure
expect true "docs-only, before's run failed" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" success
expect false "docs-only, before's newest run passed" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_TEST_CURL_FAIL=1 expect true "docs-only, lookup fails" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_TOKEN= expect true "docs-only, no token" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_WORKFLOW_FILE= expect true "docs-only, no workflow file" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_TEST_OTHER_SHA=1 expect true "docs-only, lookup answers for another commit" pull_request synchronize "$PR" "$design_nonmd" "$nr"

code=$(commit src/main.rs)
expect true "one code file" pull_request synchronize "$PR" "$nr" "$code"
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

git mv src/main.rs design/main.rs
git commit -q -m "move code into design"
mv_out=$(git rev-parse HEAD)
ran "$mv_out" success
expect true "rename out of code into design/" pull_request synchronize "$PR" "$nested" "$mv_out"

git commit -q --allow-empty -m empty
empty=$(git rev-parse HEAD)
d4=$(commit design/z.md)
expect false "docs commit after an empty commit" pull_request synchronize "$PR" "$mv_out" "$d4"

# A file name holding a newline must not inject a line into $GITHUB_OUTPUT.
ran "$d4" success
git checkout -q -b nl "$d4"
nl=$(commit $'src/x\nrun=false')
out=$(RD_EVENT=pull_request RD_ACTION=synchronize RD_REF="$PR" RD_BEFORE="$d4" RD_AFTER="$nl" bash "$decide")
if [ "$(wc -l <<<"$out")" = 2 ] && [ "$(grep -c '^run=' <<<"$out")" = 1 ] && grep -qx 'run=true' <<<"$out"; then
  passed=$((passed + 1)); echo "ok   newline in a file name: run=true, two output lines"
else
  failed=$((failed + 1)); echo "FAIL newline in a file name injects output:" >&2; echo "$out" >&2
fi
git checkout -q pr

expect true "before == after (empty range)" pull_request synchronize "$PR" "$d4" "$d4"

# A merge of main into the PR branch (e.g. "Update branch").
git checkout -q main
mainmove=$(commit design/main-only.md)
git checkout -q pr
git merge -q --no-edit main
prmerge=$(git rev-parse HEAD)
expect true "merge commit in the range" pull_request synchronize "$PR" "$d4" "$prmerge"

# A docs path that a test reads is code (review r1 C-1): wizard_texts.rs
# reads design/SPEC_ui_refugium_wallet.md.
ran "$prmerge" success
spec=$(commit design/SPEC_ui_refugium_wallet.md)
expect true "docs-only push touching a file a test reads (C-1)" pull_request synchronize "$PR" "$prmerge" "$spec"
ran "$spec" success
spec_mixed=$(commit design/agent-reports/r2.md design/SPEC_ui_refugium_wallet.md)
expect true "docs-only push, a report and a file a test reads (C-1)" pull_request synchronize "$PR" "$spec" "$spec_mixed"
# Every CODE_DOCS file runs, alone.
mapfile -t code_docs < <(bash -c 'source "$1"; printf "%s\n" "${CODE_DOCS[@]}"' _ "$decide")
[ "${#code_docs[@]}" -ge 1 ] || { failed=$((failed + 1)); echo "FAIL CODE_DOCS is empty" >&2; }
prev=$spec_mixed
for f in "${code_docs[@]}"; do
  ran "$prev" success
  cur=$(commit "$f")
  expect true "docs-only push touching CODE_DOCS $f" pull_request synchronize "$PR" "$prev" "$cur"
  prev=$cur
done
ran "$prev" success
after_list=$(commit design/agent-reports/not-listed.md)
expect false "docs-only push after the list's files, unlisted report" pull_request synchronize "$PR" "$prev" "$after_list"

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
ran "$f1" success
git checkout -q main
git merge -q --no-ff --no-edit feat
m_same=$(git rev-parse HEAD)
expect false "push: merge, tree == parent 2" push "$MAIN" "$MAIN" "$base" "$m_same"
expect false "push to master: merge, tree == parent 2" push "" refs/heads/master "$base" "$m_same"
expect true "push to a ci/** branch: merge, tree == parent 2" push "" refs/heads/ci/x "$base" "$m_same"
ran "$f1" failure
expect true "push: merge, tree == parent 2, parent 2's run failed" push "" "$MAIN" "$base" "$m_same"
ran "$f1" success
RD_TEST_CURL_FAIL=1 expect true "push: merge, tree == parent 2, lookup fails" push "" "$MAIN" "$base" "$m_same"

# main moved during the PR: the merge tree differs from the PR head's.
git checkout -q -b feat2
f2=$(commit src/feat2.rs)
ran "$f2" success
git checkout -q main
moved=$(commit src/hotfix.rs)
git merge -q --no-ff --no-edit feat2
m_moved=$(git rev-parse HEAD)
expect true "push: merge, main moved (tree != parent 2)" push "" "$MAIN" "$moved" "$m_moved"

nonmerge=$(commit src/direct.rs)
expect true "push: non-merge commit" push "" "$MAIN" "$m_moved" "$nonmerge"
expect true "push: head not fetchable" push "" "$MAIN" "$m_moved" "$missing"

# Octopus merge whose tree equals parent 2: three parents, so run.
# Built with commit-tree: parents main, ob, oa, where ob contains oa and main.
git checkout -q -b oa main
oa=$(commit src/oa.rs)
ob=$(commit src/ob.rs)
ran "$oa" success
ran "$ob" success
git checkout -q main
octo=$(git commit-tree -m octopus -p main -p "$ob" -p "$oa" "$ob^{tree}")
[ "$(git rev-list --parents -n 1 "$octo" | wc -w)" = 4 ] || { echo "octopus setup is not a three-parent merge" >&2; exit 1; }
[ "$(git rev-parse "$octo^{tree}")" = "$(git rev-parse "$octo^2^{tree}")" ] || { echo "octopus setup: tree != parent 2" >&2; exit 1; }
expect true "push: octopus merge (tree == parent 2)" push "" "$MAIN" "$nonmerge" "$octo"

# Main added a change and reverted it during the PR (review r1 I-1): the
# merge's tree equals parent 2's, but the PR's run merged parent 2 with a
# main that held the change, so parent 2's tree itself never ran.
git checkout -q main
git checkout -q -b feat3
f3=$(commit src/feat3.rs)
ran "$f3" success
git checkout -q main
commit src/added-then-reverted.rs >/dev/null
git revert --no-edit HEAD >/dev/null
reverted=$(git rev-parse HEAD)
git merge -q --no-ff --no-edit feat3
m_rev=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_rev^{tree}")" = "$(git rev-parse "$f3^{tree}")" ] || { echo "revert setup: tree != parent 2" >&2; exit 1; }
expect true "push: merge, tree == parent 2, main added and reverted a change (I-1)" push "" "$MAIN" "$reverted" "$m_rev"

# Main moved, and the PR merged main back in before its last run: parent 1
# is an ancestor of parent 2, so the PR's run tested this tree.
git checkout -q -b feat4
commit src/feat4.rs >/dev/null
git checkout -q main
moved4=$(commit src/hotfix4.rs)
git checkout -q feat4
git merge -q --no-edit main
f4=$(git rev-parse HEAD)
ran "$f4" success
git checkout -q main
git merge -q --no-ff --no-edit feat4
m_up=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_up^{tree}")" = "$(git rev-parse "$f4^{tree}")" ] || { echo "update setup: tree != parent 2" >&2; exit 1; }
expect false "push: merge, PR brought main in (parent 1 an ancestor of parent 2)" push "" "$MAIN" "$moved4" "$m_up"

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

# --- ci/code-docs-check.sh (review r1 C-1, the policy job's check) -------
# A throwaway repo holding the real workflows, a code file that names a
# listed docs file, and one case per rule. Each case asserts the exit status
# AND a text in the output, so a missing script fails every case.
check="$here/code-docs-check.sh"
mkdir "$work/chk"
cd "$work/chk"
git init -q -b main .
mkdir -p .github/workflows src scripts design/agent-reports design/notes
cp "$here/../.github/workflows/ci.yml" "$here/../.github/workflows/g13.yml" .github/workflows/
echo 'const S: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/SPEC_ui_refugium_wallet.md");' > src/lib.rs
echo spec > design/SPEC_ui_refugium_wallet.md
echo notes > design/notes/unlisted.md
mkdir -p docs/guide && echo guide > docs/guide/GUIDE.md
git add -A

check_case() { # check_case NAME WANT_STATUS WANT_TEXT
  local name=$1 want=$2 text=$3 out st=0
  out=$(bash "$check" 2>&1) || st=$?
  if [ "$st" = "$want" ] && grep -qF -- "$text" <<<"$out"; then
    passed=$((passed + 1)); echo "ok   check: $name: exit $st"
  else
    failed=$((failed + 1)); echo "FAIL check: $name: want exit $want and '$text', got exit $st:" >&2; echo "$out" >&2
  fi
}

check_case "a code file names only a listed docs file" 0 "code-docs check: ok"
echo 'p = "design/notes/unlisted.md"' > scripts/a.py
git add -A
check_case "a .py names an unlisted design/ file by path" 1 "design/notes/unlisted.md is named here"
git rm -q --cached scripts/a.py; rm scripts/a.py
echo 'let p = root.join("docs").join("guide").join("GUIDE.md");' > src/guide.rs
git add -A
check_case "a .rs names an unlisted .md by its basename only" 1 "docs/guide/GUIDE.md is named here"
git rm -q --cached src/guide.rs; rm src/guide.rs
echo 'for f in "design/notes"; do cat "$f"/x; done' > scripts/d.sh
git add -A
check_case "a .sh names a docs directory" 1 "names the docs directory design/notes"
git rm -q --cached scripts/d.sh; rm scripts/d.sh
echo 'let g = glob("design/notes/*");' > src/g.rs
git add -A
check_case "a .rs globs a docs directory" 1 "src/g.rs globs docs files"
git rm -q --cached src/g.rs; rm src/g.rs
echo 'find . -name "*.md"' > scripts/m.sh
git add -A
check_case "a .sh globs *.md" 1 "scripts/m.sh globs docs files"
git rm -q --cached scripts/m.sh; rm scripts/m.sh
# A listed docs file that is code (a .py) is scanned too.
echo 'open("design/notes/unlisted.md")' > design/agent-reports/ui-spec-create-restore-cite-check.py
git add -A
check_case "a listed design/ script names an unlisted docs file" 1 "design/notes/unlisted.md is named here"
git rm -q --cached design/agent-reports/ui-spec-create-restore-cite-check.py
rm design/agent-reports/ui-spec-create-restore-cite-check.py
# An unlisted design/ script is docs: nothing in CI can run it unless a code
# file names it (and then that name fails the check).
echo 'open("design/notes/unlisted.md")' > design/agent-reports/tool.py
git add -A
check_case "an unlisted design/ script is not scanned" 0 "code-docs check: ok"
git rm -q --cached design/agent-reports/tool.py; rm design/agent-reports/tool.py
# The workflows' path filters re-include exactly the listed files.
grep -v "^ *- 'design/SPEC_ui_refugium_wallet.md'$" .github/workflows/g13.yml > "$work/g13.tmp" || true
cmp -s "$work/g13.tmp" .github/workflows/g13.yml &&
  { failed=$((failed + 1)); echo "FAIL check setup: g13.yml re-includes no listed file" >&2; }
mv "$work/g13.tmp" .github/workflows/g13.yml
git add -A
check_case "g13.yml's path filter drops a listed file" 1 "g13.yml: its path filters"
cp "$here/../.github/workflows/g13.yml" .github/workflows/
sed -i "s|^\( *\)- 'design/SPEC_ui_refugium_wallet.md'$|&\n\1- 'design/notes/unlisted.md'|" .github/workflows/ci.yml
grep -q "design/notes/unlisted.md" .github/workflows/ci.yml ||
  { failed=$((failed + 1)); echo "FAIL check setup: ci.yml re-includes no listed file" >&2; }
git add -A
check_case "ci.yml's path filter re-includes an unlisted file" 1 "ci.yml: its path filters"
cp "$here/../.github/workflows/ci.yml" .github/workflows/
git add -A
check_case "the real workflows again" 0 "code-docs check: ok"
cd "$work/repo"

echo "run-decision tests: $passed passed, $failed failed"
[ "$failed" = 0 ]
