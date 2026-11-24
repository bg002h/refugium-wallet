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
# answers like the Actions "list workflow runs" endpoint and, for
# .../actions/runs/<id>/jobs, the "list jobs" endpoint (pretty-printed, steps
# carry their own conclusion). A table line is "<sha> <conclusion> [WIN]":
# WIN is the conclusion of the run's Windows job (default success; "absent"
# leaves the job out). The run id is the table line number of the sha's last
# line. RD_TEST_JOBS_FAIL=1 fails only the jobs lookup.
mkdir "$work/stub"
cat > "$work/stub/curl" <<'STUB'
#!/usr/bin/env bash
url=${!#}
echo "$*" >> "$RD_TEST_CURL_LOG"
[ "${RD_TEST_CURL_FAIL:-}" = 1 ] && exit 22
if [[ $url =~ /actions/runs/([0-9]+)/jobs ]]; then
  [ "${RD_TEST_JOBS_FAIL:-}" = 1 ] && exit 22
  w=$(awk -v n="${BASH_REMATCH[1]}" 'NR == n { print ($3 == "" ? "success" : $3) }' "$RD_TEST_RUNS")
  printf '{\n  "total_count": 2,\n  "jobs": [\n    {\n      "id": 1,\n      "name": "other job",\n      "conclusion": "success",\n      "steps": [{"name": "s", "conclusion": "success"}]\n    }'
  if [ "$w" != absent ] && [ -n "$w" ]; then
    printf ',\n    {\n      "id": 2,\n      "name": "%s",\n      "conclusion": "%s",\n      "steps": [{"name": "s", "conclusion": "success"}]\n    }' "$WINJOB" "$w"
  fi
  printf '\n  ]\n}\n'
  exit 0
fi
sha=$(sed -n 's/.*head_sha=\([0-9a-f]*\).*/\1/p' <<<"$url")
c=$(awk -v s="$sha" '$1 == s { c = $2; id = NR } END { print c; print id }' "$RD_TEST_RUNS")
id=$(sed -n 2p <<<"$c"); c=$(sed -n 1p <<<"$c")
if [ -z "$c" ]; then echo '{"total_count":0,"workflow_runs":[]}'; exit 0; fi
if [ "$c" = null ]; then cv=null; else cv="\"$c\""; fi
# RD_TEST_OTHER_SHA=1 answers as if GitHub ignored the head_sha filter.
[ "${RD_TEST_OTHER_SHA:-}" = 1 ] && sha=ffffffffffffffffffffffffffffffffffffffff
# The commit message quotes a success conclusion; it must never count.
printf '{"total_count":1,"workflow_runs":[{"id":%s,"head_sha":"%s","status":"x","conclusion":%s,"pull_requests":[],"created_at":"2026-01-01T00:00:00Z","head_commit":{"timestamp":"2000-01-01T00:00:00Z","message":"m \\"conclusion\\": \\"success\\""}}]}\n' "$id" "$sha" "$cv"
STUB
chmod +x "$work/stub/curl"
export PATH="$work/stub:$PATH"
export WINJOB='windows (nextest; x86_64-pc-windows-gnu)'
export RD_TEST_RUNS="$work/runs" RD_TEST_CURL_LOG="$work/curl.log"
: > "$RD_TEST_RUNS"
export RD_API_URL=https://api.example.invalid RD_REPO=o/r RD_WORKFLOW_FILE=ci.yml RD_TOKEN=t
ran() { echo "$*" >> "$RD_TEST_RUNS"; } # ran SHA CONCLUSION [WINDOWS_CONCLUSION]

ZERO=0000000000000000000000000000000000000000
passed=0
failed=0

expect() { # expect WANT NAME EVENT ACTION REF BEFORE AFTER [REASON_TEXT]
  local want=$1 name=$2 out got
  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 RD_BASE=${RD_TEST_BASE-$base} bash "$decide")
  got=$(sed -n 's/^run=//p' <<<"$out")
  # With REASON_TEXT the reason must hold it too, so a row decided by another
  # rule (e.g. the run lookup) fails.
  if [ "$got" = "$want" ] && { [ $# -lt 8 ] || grep -qF -- "$8" <<<"$(sed -n 's/^reason=//p' <<<"$out")"; }; then
    passed=$((passed + 1))
    echo "ok   $name: run=$got ($(sed -n 's/^reason=//p' <<<"$out"))"
  else
    failed=$((failed + 1))
    echo "FAIL $name: want run=$want${8:+ and a reason holding '$8'}, got:" >&2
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

# Path classification (review r2 I-1): each row's before has a passing run,
# so only a path can decide run, and the reason must name that path.
code=$(commit src/main.rs)
ran "$nr" success
expect true "one code file" pull_request synchronize "$PR" "$nr" "$code" "touches src/main.rs"
mixed=$(commit design/x.md Cargo.toml)
ran "$code" success
expect true "mixed (one commit, docs and code)" pull_request synchronize "$PR" "$code" "$mixed" "touches Cargo.toml"
d3=$(commit design/y.md)
c3=$(commit build.rs)
ran "$mixed" success
expect true "mixed (docs commit then code commit)" pull_request synchronize "$PR" "$mixed" "$c3" "touches build.rs"
c4=$(commit .github/workflows/ci.yml)
ran "$c3" success
expect true "workflow file" pull_request synchronize "$PR" "$c3" "$c4" "touches .github/workflows/ci.yml"
up=$(commit README.MD)
ran "$c4" success
expect true "upper-case .MD is not *.md" pull_request synchronize "$PR" "$c4" "$up" "touches README.MD"
nested=$(commit crates/x/design/a.rs)
ran "$up" success
expect true "design/ not at the root" pull_request synchronize "$PR" "$up" "$nested" "touches crates/x/design/a.rs"

git mv src/main.rs design/main.rs
git commit -q -m "move code into design"
mv_out=$(git rev-parse HEAD)
ran "$mv_out" success
ran "$nested" success
expect true "rename out of code into design/" pull_request synchronize "$PR" "$nested" "$mv_out" "touches src/main.rs"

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

# --- push ----------------------------------------------------------------
# A push to the base branch (refs/heads/main) skips when its work already
# ran: a successful run at the pushed sha, or its tree equals its second
# parent's tree (Brian 2026-11-20, batched landing). Every other push runs.
git checkout -q main
git checkout -q -b feat
f1=$(commit src/feat.rs)
ran "$f1" success
git checkout -q main
git merge -q --no-ff --no-edit feat
m_same=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_same^{tree}")" = "$(git rev-parse "$m_same^2^{tree}")" ] || { echo "push setup: tree != parent 2" >&2; exit 1; }
expect false "push to base: merge, tree == parent 2" push "" "$MAIN" "$base" "$m_same" "second parent"
nonmerge=$(commit src/direct.rs)
expect true "push to base: first/direct commit, no prior run" push "" "$MAIN" "$m_same" "$nonmerge" "no successful run"
ran "$nonmerge" success
expect false "push to base: prior green run at the sha" push "" "$MAIN" "$m_same" "$nonmerge" "already has a successful"
grep -qF "https://api.example.invalid/repos/o/r/actions/workflows/ci.yml/runs?head_sha=$nonmerge&status=completed&per_page=1" "$RD_TEST_CURL_LOG" &&
  { passed=$((passed + 1)); echo "ok   push lookup URL asks for the newest completed run at the sha"; } ||
  { failed=$((failed + 1)); echo "FAIL push lookup URL: $(cat "$RD_TEST_CURL_LOG")" >&2; }
# C1: a green run counts only when its Windows job passed.
ran "$nonmerge" success skipped
expect true "push to base: green run but Windows skipped" push "" "$MAIN" "$m_same" "$nonmerge" "no successful run"
grep -qE "https://api.example.invalid/repos/o/r/actions/runs/[0-9]+/jobs\\?per_page=100" "$RD_TEST_CURL_LOG" &&
  { passed=$((passed + 1)); echo "ok   push jobs lookup URL asks for the run's jobs"; } ||
  { failed=$((failed + 1)); echo "FAIL push jobs lookup URL: $(cat "$RD_TEST_CURL_LOG")" >&2; }
ran "$nonmerge" success failure
expect true "push to base: green run but Windows failed" push "" "$MAIN" "$m_same" "$nonmerge" "no successful run"
ran "$nonmerge" success absent
expect true "push to base: green run with no Windows job" push "" "$MAIN" "$m_same" "$nonmerge" "no successful run"
ran "$nonmerge" success success
RD_TEST_JOBS_FAIL=1 expect true "push to base: green run, jobs lookup fails" push "" "$MAIN" "$m_same" "$nonmerge" "no successful run"
expect false "push to base: green run, Windows passed" push "" "$MAIN" "$m_same" "$nonmerge" "Windows job passed"
ran "$nonmerge" failure
expect true "push to base: the sha's newest run failed" push "" "$MAIN" "$m_same" "$nonmerge"
ran "$nonmerge" null
expect true "push to base: the sha's run unfinished" push "" "$MAIN" "$m_same" "$nonmerge"
ran "$nonmerge" success
RD_TEST_CURL_FAIL=1 expect true "push to base: lookup fails" push "" "$MAIN" "$m_same" "$nonmerge"
RD_TOKEN= expect true "push to base: no token" push "" "$MAIN" "$m_same" "$nonmerge"
RD_TEST_OTHER_SHA=1 expect true "push to base: lookup answers for another commit" push "" "$MAIN" "$m_same" "$nonmerge"
expect true "push to base: after not fetchable" push "" "$MAIN" "$m_same" "1234567890abcdef1234567890abcdef12345678"
expect true "push to base: empty after" push "" "$MAIN" "$m_same" ""
# A merge whose tree differs from its second parent's (the base moved on).
git checkout -q -b feat2 "$m_same"
f2=$(commit src/feat2.rs)
git checkout -q main
other=$(commit src/other.rs)
git merge -q --no-ff --no-edit feat2
m_diff=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_diff^{tree}")" != "$(git rev-parse "$m_diff^2^{tree}")" ] || { echo "push setup: tree == parent 2" >&2; exit 1; }
ran "$f2" success
expect true "push to base: merge, tree != parent 2, no run at the sha" push "" "$MAIN" "$other" "$m_diff" "no successful run"
# I1: tree == second parent skips only when the parent's own run passed Windows.
git checkout -q -b feat3 "$m_diff"
f3=$(commit src/feat3.rs)
git checkout -q main
git merge -q --no-ff --no-edit feat3
m_p2none=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_p2none^{tree}")" = "$(git rev-parse "$m_p2none^2^{tree}")" ] || { echo "push setup: tree != parent 2" >&2; exit 1; }
expect true "push to base: tree == parent 2, no run at parent 2" push "" "$MAIN" "$m_diff" "$m_p2none" "no successful run"
ran "$f3" success skipped
expect true "push to base: tree == parent 2, parent 2 green but Windows skipped" push "" "$MAIN" "$m_diff" "$m_p2none" "no successful run"
ran "$f3" success success
expect false "push to base: tree == parent 2, parent 2 Windows-green" push "" "$MAIN" "$m_diff" "$m_p2none" "second parent"
RD_TEST_JOBS_FAIL=1 expect true "push to base: tree == parent 2, parent 2 jobs lookup fails" push "" "$MAIN" "$m_diff" "$m_p2none" "no successful run"
# Every other branch and event decides as before.
ran "$m_same" success
expect true "push to a feature branch: tree == parent 2 and a green run" push "" refs/heads/feat "$base" "$m_same" "push to refs/heads/feat always runs"
expect true "push to a ci/land branch: a green run" push "" refs/heads/ci/land-x-1 "$base" "$m_same" "always runs"
expect true "pull_request opened at a green sha" pull_request opened "$PR" "" "$m_same" "always runs"
expect true "pull_request synchronize with a green after and a code change" pull_request synchronize "$PR" "$f1" "$nonmerge"

# --- a pull request that changes ci/run-decision.sh (sec ci-decide-self-test) ---
# The base's copy decides; it never skips while the PR's copy differs from it.
git checkout -q -b pr-script "$base"
s1=$(commit ci/run-decision.sh)
sd=$(commit design/after-script.md)
ran "$s1" success
expect true "docs-only synchronize after the PR changed ci/run-decision.sh" pull_request synchronize "$PR" "$s1" "$sd" "the pull request changes ci/run-decision.sh"
RD_TEST_BASE= expect true "docs-only synchronize, no base commit" pull_request synchronize "$PR" "$c1" "$docs2" "no usable base commit"
RD_TEST_BASE=1234567890abcdef1234567890abcdef12345678 expect true "docs-only synchronize, base not in the clone" pull_request synchronize "$PR" "$c1" "$docs2" "is not in the clone"
git checkout -q -b base-script "$base"
bs=$(commit ci/run-decision.sh)
git checkout -q -b pr-docs "$base"
pd1=$(commit design/p1.md)
pd2=$(commit design/p2.md)
ran "$pd1" success
RD_TEST_BASE=$bs expect false "docs-only synchronize, only the base changed ci/run-decision.sh" pull_request synchronize "$PR" "$pd1" "$pd2" "touch only docs"

# --- workflow_dispatch and unknown events ------------------------------
expect true "workflow_dispatch" workflow_dispatch "" "$MAIN" "" "$m_same"
expect true "unknown event" schedule "" "$MAIN" "" "$m_same"

# --- not a git repo -----------------------------------------------------
mkdir "$work/nogit"
out=$(cd "$work/nogit" && GIT_CEILING_DIRECTORIES="$work" RD_EVENT=pull_request RD_ACTION=synchronize RD_REF="$PR" RD_BEFORE="$c1" RD_AFTER="$docs2" bash "$decide")
if grep -qx 'run=true' <<<"$out" && grep -qx 'reason=not a git repository' <<<"$out"; then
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
cp "$here/../.github/workflows/ci.yml" .github/workflows/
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
# A .toml `readme = "..."` key is not a read; a .toml comment naming the file is.
mkdir -p third_party/x
echo 'readme = "GUIDE.md"' > third_party/x/Cargo.toml
git add -A
check_case "a .toml readme key naming an unlisted .md is not flagged" 0 "code-docs check: ok"
printf '# see GUIDE.md\nreadme = "GUIDE.md"\n' > third_party/x/Cargo.toml
git add -A
check_case "a .toml comment naming an unlisted .md is flagged" 1 "third_party/x/Cargo.toml:1:# see GUIDE.md"
git rm -q --cached third_party/x/Cargo.toml; rm -r third_party
# ci.yml's path filters re-include exactly the listed files.
sed -i "s|^\( *\)- 'design/SPEC_ui_refugium_wallet.md'$|&\n\1- 'design/notes/unlisted.md'|" .github/workflows/ci.yml
grep -q "design/notes/unlisted.md" .github/workflows/ci.yml ||
  { failed=$((failed + 1)); echo "FAIL check setup: ci.yml re-includes no listed file" >&2; }
git add -A
check_case "ci.yml's path filter re-includes an unlisted file" 1 "ci.yml: its path filters"
cp "$here/../.github/workflows/ci.yml" .github/workflows/
git add -A
check_case "the real workflows again" 0 "code-docs check: ok"
cd "$work/repo"

# --- the Decide step of ci.yml's decide job (sec ci-decide-self-test) ---
# Runs the step's own run: block from the real ci.yml, as GitHub does
# (bash -e), in a repo whose PR head carries a ci/run-decision.sh that
# always says run=false. The base's copy (this checkout's script) decides.
awk '
  /^ *- name: Decide$/ { s = 1; next }
  s == 1 && match($0, /^ *run: \|$/) { s = 2; ind = RLENGTH - length("run: |"); next }
  s == 2 { if ($0 ~ /^ *$/) { print ""; next }
           match($0, /^ */); if (RLENGTH <= ind) exit; print substr($0, ind + 3) }
' "$here/../.github/workflows/ci.yml" > "$work/decide-step.sh"
grep -q . "$work/decide-step.sh" || { failed=$((failed + 1)); echo "FAIL decide step: no run block found in ci.yml" >&2; }
grep -qF 'RD_BASE: ${{ github.event.pull_request.base.sha }}' "$here/../.github/workflows/ci.yml" &&
  { passed=$((passed + 1)); echo "ok   decide step: env RD_BASE is the pull request's base sha"; } ||
  { failed=$((failed + 1)); echo "FAIL decide step: ci.yml's Decide step does not set RD_BASE from github.event.pull_request.base.sha" >&2; }
mkdir "$work/step" "$work/runner-temp"
cd "$work/step"
git init -q -b main .
mkdir ci
cp "$decide" ci/run-decision.sh
git add -A
git commit -q -m base
sb=$(git rev-parse HEAD)
git checkout -q -b pr
printf '#!/usr/bin/env bash\necho run=false\necho reason=self-approved\n' > ci/run-decision.sh
git commit -q -am self
ss=$(git rev-parse HEAD)
sdoc=$(commit design/n.md)
ran "$ss" success
step_case() { # step_case WANT(true|false|fail) NAME EVENT ACTION REF BEFORE AFTER BASE TEXT
  local want=$1 name=$2 out st=0
  : > "$work/gh-out"; : > "$work/gh-summary"
  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 RD_BASE=$8 \
    GITHUB_OUTPUT="$work/gh-out" GITHUB_STEP_SUMMARY="$work/gh-summary" RUNNER_TEMP="$work/runner-temp" \
    bash -e "$work/decide-step.sh" 2>&1) || st=$?
  if { [ "$want" = fail ] && [ "$st" != 0 ] && ! grep -q '^run=' "$work/gh-out" && grep -qF -- "$9" <<<"$out"; } ||
     { [ "$want" != fail ] && [ "$st" = 0 ] && grep -qx "run=$want" "$work/gh-out" && grep -qF -- "$9" "$work/gh-out"; }; then
    passed=$((passed + 1)); echo "ok   decide step: $name"
  else
    failed=$((failed + 1)); echo "FAIL decide step: $name: want $want and '$9', got exit $st, output:" >&2
    echo "$out" >&2; echo "GITHUB_OUTPUT:" >&2; cat "$work/gh-out" >&2
  fi
}
step_case true "synchronize, the PR's own script says run=false" pull_request synchronize "$PR" "$ss" "$sdoc" "$sb" "the pull request changes ci/run-decision.sh"
step_case true "opened, the PR's own script says run=false" pull_request opened "$PR" "" "$ss" "$sb" "always runs"
step_case fail "pull_request with no base sha" pull_request synchronize "$PR" "$ss" "$sdoc" "" "cannot read ci/run-decision.sh at base commit ''"
step_case fail "pull_request whose base is not in the clone" pull_request synchronize "$PR" "$ss" "$sdoc" 1234567890abcdef1234567890abcdef12345678 "cannot read ci/run-decision.sh at base commit '1234567890abcdef1234567890abcdef12345678'"
git checkout -q main
step_case true "push to a feature branch runs the checked-out script" push "" refs/heads/feat "$sb" "$sb" "" "push to refs/heads/feat always runs"
cd "$work/repo"

echo "run-decision tests: $passed passed, $failed failed"
[ "$failed" = 0 ]
