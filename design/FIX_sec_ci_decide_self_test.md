# FIX_sec_ci_decide_self_test: a pull request never decides its own CI run with its own ci/run-decision.sh

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23. Base: origin/main `3400a779`.
Unit: security sweep `ci-decide-self-test` (coordinator `reports/security-sweep/grade/routing.md`,
graded I as `rw-ci-run-decision-self-edited`, row 20 of `agent-reports/grade-security-sweep-rw-misc.md`).

## 0. Track

Small-fix. No new flag, type, command or public API; no spec in `design/SPEC_*` names the run
decision (grep `run-decision` in `design/SPEC_*`: no hit), so the "spec" is the header comments of
`ci/run-decision.sh` and `.github/workflows/ci.yml`, given verbatim in section 3. No holder-visible
text: the new texts appear only in CI logs and the step summary. No `mr`/`md-cli` flag or printed
text changes, so no toolkit manual lockstep.

This FIX edits `.github/workflows/ci.yml`. That is allowed inside a normally reviewed PR; the PR
description must say so (RULES.md, Builds and tests).

## 1. The defect (measured on origin/main 3400a779)

The `decide` job runs `bash ci/run-decision.sh` from the checked-out tree (`ci.yml:226`). For a
`pull_request` event that tree is the PR's merge commit (GitHub docs, events that trigger
workflows: `GITHUB_REF` "PR merge branch `refs/pull/PULL_REQUEST_NUMBER/merge`", `GITHUB_SHA`
"Last merge commit on the `GITHUB_REF` branch"). So a PR that edits `ci/run-decision.sh` runs its
own edited copy, which decides whether every other job runs. If the edited copy says `run=false`,
the `policy` job (which holds the script's own test, `ci.yml:398-399`) and every build job are
SKIPPED, and the run concludes success. RED row S1 below shows exactly that: a PR head whose
script prints `run=false` gets `run=false reason=self-approved` from the real Decide step.

## 2. The rule (decided here)

D1. For a `pull_request` event the Decide step never runs the PR's copy. It reads
`ci/run-decision.sh` from the PR's base commit (`github.event.pull_request.base.sha`, passed as
`RD_BASE`) into `$RUNNER_TEMP/run-decision-base.sh` and runs that. Every other event (push,
workflow_dispatch, others) runs the checked-out `ci/run-decision.sh` as today.

D2. If `RD_BASE` is not a 40- or 64-hex sha, or `git show "$RD_BASE:ci/run-decision.sh"` fails,
the step prints the error annotation of section 4 (W3) and exits 1. The job fails; its `run`
output is empty, so every job runs (their condition is `needs.decide.outputs.run != 'false'`, as
today: "If this job fails, the jobs still run"), and the run is red. The sha check is required,
not cosmetic: with an empty `RD_BASE`, `git show ":ci/run-decision.sh"` reads the INDEX, i.e. the
PR's copy (mutant M4 below proves it).

D3. `ci/run-decision.sh` gains a fourth input `RD_BASE` and, in the `pull_request synchronize`
path, after the per-commit docs check and before the before-run lookup, three new run reasons:
`RD_BASE` not a sha -> W1a; `RD_BASE` not in the clone -> W1b; the PR changes the script,
i.e. `git diff --quiet "$BASE...$AFTER" -- ci/run-decision.sh` exits 1 -> W1c; any other non-zero
exit -> W1d. Three-dot (merge base to AFTER) so a change made only on the base after the PR forked
does not count (row R4 and mutant M1).

Why both D1 and D3. D1 alone (base copy, no rule) would judge a PR's docs-only pushes with the
BASE's `CODE_DOCS` list: a PR that adds a docs file to `CODE_DOCS` (because its new test reads it)
and later pushes an edit to only that file would be skipped by the base copy. D3 makes the base
copy run every job while the PR's script differs from the base's, so that case runs. D3 alone does
nothing: the PR's copy is the one that runs.

Placement in `pr_synchronize`: after the docs loop, so every existing row that is decided by a
path, a range or a merge keeps its reason unchanged; only rows that reach the run lookup need
`RD_BASE` (section 6).

## 3. Comment (spec) delta, exact texts

C1. `ci/run-decision.sh` header, after the line ending "(a force-push), the range is empty, or any
commit is a merge." insert:

    #       Runs too when RD_BASE (the pull request's base commit) is unusable
    #       or not in the clone, or when the pull request changes
    #       ci/run-decision.sh (RD_BASE...AFTER differs there): for a pull
    #       request ci.yml runs the base commit's copy of this script, and
    #       that copy never skips while the pull request edits it.

C2. `ci/run-decision.sh` Input paragraph: "RD_BEFORE and RD_AFTER (github.event.before and
github.event.after)." becomes "RD_BEFORE and RD_AFTER (github.event.before and
github.event.after), RD_BASE (github.event.pull_request.base.sha; pull_request only)." (reflow
to the file's width).

C3. `ci/run-decision.sh`, directly above the new checks in `pr_synchronize`:

    # ci.yml runs the base commit's copy of this script for a pull request; it
    # never skips while the pull request's own copy differs from it.

C4. `ci.yml` decide job comment, after "If this job fails, the jobs still run." append:

    # A pull request never decides with its own ci/run-decision.sh: this job
    # runs the base commit's copy (github.event.pull_request.base.sha), which
    # decides run=true while the pull request changes the script. If that
    # copy cannot be read, this job fails, so the jobs run and the run is red.

C5. `ci.yml` header paragraph "Redundant runs", after "Every other push runs." insert
"A pull request's decision is made by the base commit's copy of the script, never the pull
request's own."

## 4. New texts (exact) and WORDING_REVIEW row proposals

Reason texts (`reason=` line, step summary, decide log); `<BASE>` and `<AFTER>` are the shas:

- W1a `no usable base commit ('<BASE>')`
- W1b `base <BASE> is not in the clone`
- W1c `the pull request changes ci/run-decision.sh (<BASE>...<AFTER>), so the jobs run`
- W1d `cannot compare ci/run-decision.sh across <BASE>...<AFTER>`

Error annotation of the Decide step (D2), one line on stdout:

- W3 `::error::run decision: cannot read ci/run-decision.sh at base commit '<RD_BASE>'; the jobs run, and this job fails`

WORDING_REVIEW proposals (CI-log texts, not holder-visible; rw has no `design/WORDING_REVIEW.md`,
so these are proposals for the coordinator's list): CIDS-W1a, CIDS-W1b, CIDS-W1c, CIDS-W1d, CIDS-W3,
each "Prints: refugium-wallet CI, decide job (reason line / error annotation); Source:
FIX_sec_ci_decide_self_test; Status: proposed".

## 5. Code delta

`ci.yml` Decide step: env gains `RD_BASE: ${{ github.event.pull_request.base.sha }}` after
`RD_AFTER`; its `run:` block's first line `out=$(bash ci/run-decision.sh)` is replaced by: set
`script=ci/run-decision.sh`; if `RD_EVENT` is `pull_request`, set `script` to
`$RUNNER_TEMP/run-decision-base.sh` and, unless `RD_BASE` matches `^([0-9a-f]{40}|[0-9a-f]{64})$`
AND `git show "$RD_BASE:ci/run-decision.sh" > "$script"` succeeds, echo W3 and `exit 1`; then
`out=$(bash "$script")`. The rest of the block is unchanged. The step keeps GitHub's default
shell (`bash -e {0}`, GitHub docs, workflow syntax, `jobs.<job_id>.steps[*].shell`).

`ci/run-decision.sh`: `BASE=${RD_BASE:-}` after `AFTER=`; the D3 checks (C3 comment, W1a-W1d)
before `require_passed_run "$BEFORE" "before"`.

The exact prototype diff that produced every GREEN result in this document is in the Appendix
(it was applied in the worktree, run, and reverted; nothing of it is committed). The builder may
reproduce it as written, plus the comments of section 3.

## 6. Tests

All in `ci/run-decision-test.sh` (run by the `policy` job). Row names are exact.

Tests that change: `expect()` passes `RD_BASE=${RD_TEST_BASE-$base}` to the script (the first
commit on `main`; the throwaway repo has no `ci/run-decision.sh`, so the three-dot diff is empty
and every existing row decides as before; `-` not `:-`, so `RD_TEST_BASE=` gives an empty base).
No existing row's expectation or name changes: 112 existing rows pass both before and after.

New rows, section "a pull request that changes ci/run-decision.sh (sec ci-decide-self-test)",
inserted before "workflow_dispatch and unknown events":

- R1 `docs-only synchronize after the PR changed ci/run-decision.sh`: branch from `$base`, commit
  `ci/run-decision.sh` (s1), then `design/after-script.md` (sd); s1's run passed; synchronize
  s1..sd. Want run=true, reason holds "the pull request changes ci/run-decision.sh".
- R2 `docs-only synchronize, no base commit`: `RD_TEST_BASE=`, range c1..docs2 (a skip row
  today). Want run=true, "no usable base commit".
- R3 `docs-only synchronize, base not in the clone`: `RD_TEST_BASE=1234567890abcdef1234567890abcdef12345678`,
  same range. Want run=true, "is not in the clone".
- R4 `docs-only synchronize, only the base changed ci/run-decision.sh`: branch base-script from
  `$base` commits `ci/run-decision.sh` (bs); branch pr-docs from `$base` commits `design/p1.md`
  (pd1), `design/p2.md` (pd2); pd1's run passed; `RD_TEST_BASE=$bs`, synchronize pd1..pd2. Want
  run=false, "touch only docs". GREEN before and after (guard row for the three-dot choice).

New section "the Decide step of ci.yml's decide job (sec ci-decide-self-test)", after the
code-docs-check section: extract the Decide step's `run: |` block from the real
`.github/workflows/ci.yml` (awk: from `- name: Decide` to its `run: |`, then every line indented
deeper than the `run:` key, de-indented), run it with `bash -e` in a second throwaway repo whose
`main` holds the script under test copied as `ci/run-decision.sh` (sb) and whose `pr` branch
replaces it with a script printing `run=false` / `reason=self-approved` (ss), then commits
`design/n.md` (sdoc); ss's run passed. `GITHUB_OUTPUT`, `GITHUB_STEP_SUMMARY`, `RUNNER_TEMP` point
into the work dir. A `true`/`false` case wants exit 0 and `run=<want>` plus the text in
`GITHUB_OUTPUT`; a `fail` case wants a non-zero exit, no `run=` line in `GITHUB_OUTPUT`, and the
text in the step's output.

- S0 `decide step: env RD_BASE is the pull request's base sha`: ci.yml holds
  `RD_BASE: ${{ github.event.pull_request.base.sha }}` (the one thing the throwaway repo cannot
  execute: GitHub's expression substitution).
- S1 `decide step: synchronize, the PR's own script says run=false`: synchronize ss..sdoc, base sb.
  Want true, "the pull request changes ci/run-decision.sh".
- S2 `decide step: opened, the PR's own script says run=false`: opened, after ss, base sb. Want
  true, "always runs".
- S3 `decide step: pull_request with no base sha`: synchronize ss..sdoc, base "". Want fail,
  "cannot read ci/run-decision.sh at base commit ''".
- S4 `decide step: pull_request whose base is not in the clone`: base
  1234567890abcdef1234567890abcdef12345678. Want fail, "cannot read ci/run-decision.sh at base
  commit '1234567890abcdef1234567890abcdef12345678'".
- S5 `decide step: push to a feature branch runs the checked-out script`: main checked out, push
  to refs/heads/feat, base "". Want true, "push to refs/heads/feat always runs". GREEN before and
  after (pins D1's "every other event runs the checked-out copy").

## 7. RED rows (run on unmodified origin/main 3400a779 with only the new test rows added)

Command: `bash ci/run-decision-test.sh` (exit 1). Final line:
`run-decision tests: 112 passed, 8 failed`. The failures, verbatim except that the `reason=` lines of the second and third rows (the same docs-only skip text as the first) and the `GITHUB_OUTPUT:` echo of each decide-step row are cut (shas vary per run):

    FAIL docs-only synchronize after the PR changed ci/run-decision.sh: want run=true and a reason holding 'the pull request changes ci/run-decision.sh', got:
    run=false
    reason=all 1 commit(s) in f7e365e7fd05c62da98acb1e683cf861ab895372..656a553adc059ddfcb2e638b4d023ad4103aa084 touch only docs (design/** or **/*.md, none listed as code), and before's run passed
    FAIL docs-only synchronize, no base commit: want run=true and a reason holding 'no usable base commit', got:
    run=false
    FAIL docs-only synchronize, base not in the clone: want run=true and a reason holding 'is not in the clone', got:
    run=false
    FAIL decide step: ci.yml's Decide step does not set RD_BASE from github.event.pull_request.base.sha
    FAIL decide step: synchronize, the PR's own script says run=false: want true and 'the pull request changes ci/run-decision.sh', got exit 0, output:
    run=false
    reason=self-approved
    FAIL decide step: opened, the PR's own script says run=false: want true and 'always runs', got exit 0, output:
    run=false
    reason=self-approved
    FAIL decide step: pull_request with no base sha: want fail and 'cannot read ci/run-decision.sh at base commit ''', got exit 0, output:
    run=false
    reason=self-approved
    FAIL decide step: pull_request whose base is not in the clone: want fail and 'cannot read ci/run-decision.sh at base commit '1234567890abcdef1234567890abcdef12345678'', got exit 0, output:
    run=false
    reason=self-approved

R4 and S5 pass at RED (guard rows, by design). S1/S2 are the self-approval itself: the PR's
script decided `run=false` for its own run.

Expected after the fix (prototype run): exit 0, `run-decision tests: 120 passed, 0 failed`, with

    ok   docs-only synchronize after the PR changed ci/run-decision.sh: run=true (the pull request changes ci/run-decision.sh (<BASE>...<AFTER>), so the jobs run)
    ok   docs-only synchronize, no base commit: run=true (no usable base commit (''))
    ok   docs-only synchronize, base not in the clone: run=true (base 1234567890abcdef1234567890abcdef12345678 is not in the clone)
    ok   docs-only synchronize, only the base changed ci/run-decision.sh: run=false (all 1 commit(s) in <pd1>..<pd2> touch only docs (design/** or **/*.md, none listed as code), and before's run passed)
    ok   decide step: env RD_BASE is the pull request's base sha
    ok   decide step: synchronize, the PR's own script says run=false
    ok   decide step: opened, the PR's own script says run=false
    ok   decide step: pull_request with no base sha
    ok   decide step: pull_request whose base is not in the clone
    ok   decide step: push to a feature branch runs the checked-out script

`bash ci/code-docs-check.sh` after the fix: `code-docs check: ok (353 code files, 681 docs files, 32 listed as code)`.

Mutants run against the prototype (each one row fails, as named):

- M1 two-dot `"$BASE..$AFTER"` in D3: R4 fails (`run-decision tests: 119 passed, 1 failed`).
- M4 the Decide step without the sha check (D2): S3 fails, exit 0 with the PR's `run=false`
  (`git show ":ci/run-decision.sh"` read the index) (`119 passed, 1 failed`).
- M0 no fix (origin/main): section 7 above.
- Not run but caught by construction: D1 without D3 (base copy, no rule) -> S1 fails (ss's run
  passed, the range is docs-only, so the base copy would skip); D3 comparing BEFORE instead of
  BASE -> R1 fails (s1..sd does not touch the script).

## 8. Proof that the decide job cannot be self-approved by a PR that edits ci/run-decision.sh

For a `pull_request` event the Decide step executes either nothing (D2: the job fails, `run` is
empty, every job runs, the run is red) or the bytes of `ci/run-decision.sh` at
`github.event.pull_request.base.sha`, a commit already on the base branch. Those bytes are not
the PR's edit, whatever the PR's tree holds (S1, S2: the PR copy prints `run=false` and is not
run). With this FIX on the base, those bytes decide `run=true` for every synchronize whose
`BASE...AFTER` changes the script (R1, S1), and every non-synchronize action already runs (S2).
So while a PR edits `ci/run-decision.sh`, every job of its runs runs, including the `policy`
job's `bash ci/run-decision-test.sh` on the PR's edited copy.

Boundary (not covered, and why it is acceptable):

- A PR that also edits `.github/workflows/ci.yml` can change the Decide step itself, because a
  `pull_request` run uses the PR's workflow file. That is the reviewed-`.github/` boundary every
  workflow already has (RULES.md: a `.github/` change inside a PR is said in its description); the
  graded defect is a regression in the script, which no reviewer of a `ci/` change is told to
  treat as a workflow change.
- Push events still run the checked-out copy (S5). A push to `main` carries a script that came
  through a PR whose runs this FIX forced to run in full; the (B) skip at that push needs a green
  run with a passing Windows job at the same tree, which that full run supplies.
- The PR that lands this FIX is itself judged by origin/main's copy, which has no D3: its
  docs-only pushes after a passing full run may skip. Its first push touches `ci/` and runs.

## 9. Gate

`bash ci/run-decision-test.sh` and `bash ci/code-docs-check.sh` locally, then full CI on the PR
(the PR touches `ci/` and `.github/`, so every job runs). No Rust changes; no cargo run needed.

## 10. FOLLOWUPS

None owed-to-build. Proposed (direct-pushed after merge, not in the PR):

- [ci-decide-self-test-ci-yml-boundary] status=open grade=N kind=tooling owner=none filed=2026-11-23 src=design/FIX_sec_ci_decide_self_test.md#8 repo=rw :: a PR that edits .github/workflows/ci.yml can still rewrite the Decide step (pull_request uses the PR's workflow file); covered only by review of .github/ changes.

## Appendix: prototype diff (applied, run to 120 passed / 0 failed, reverted)

~~~diff
diff --git i/.github/workflows/ci.yml w/.github/workflows/ci.yml
index 76dfca47..30fbb60d 100644
--- i/.github/workflows/ci.yml
+++ w/.github/workflows/ci.yml
@@ -218,12 +218,21 @@ jobs:
           RD_REF: ${{ github.ref }}
           RD_BEFORE: ${{ github.event.before }}
           RD_AFTER: ${{ github.event.after }}
+          RD_BASE: ${{ github.event.pull_request.base.sha }}
           RD_API_URL: ${{ github.api_url }}
           RD_REPO: ${{ github.repository }}
           RD_WORKFLOW_FILE: ci.yml
           RD_TOKEN: ${{ github.token }}
         run: |
-          out=$(bash ci/run-decision.sh)
+          script=ci/run-decision.sh
+          if [ "$RD_EVENT" = pull_request ]; then
+            script="$RUNNER_TEMP/run-decision-base.sh"
+            if ! { [[ $RD_BASE =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]] && git show "$RD_BASE:ci/run-decision.sh" > "$script"; }; then
+              echo "::error::run decision: cannot read ci/run-decision.sh at base commit '$RD_BASE'; the jobs run, and this job fails"
+              exit 1
+            fi
+          fi
+          out=$(bash "$script")
           echo "$out"
           echo "$out" >> "$GITHUB_OUTPUT"
           { echo '### Run decision'; echo; echo '```'; echo "$out"; echo '```'; } >> "$GITHUB_STEP_SUMMARY"
diff --git i/ci/run-decision-test.sh w/ci/run-decision-test.sh
index 91e346c7..8bc12439 100755
--- i/ci/run-decision-test.sh
+++ w/ci/run-decision-test.sh
@@ -81,7 +81,7 @@ failed=0
 
 expect() { # expect WANT NAME EVENT ACTION REF BEFORE AFTER [REASON_TEXT]
   local want=$1 name=$2 out got
-  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 bash "$decide")
+  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 RD_BASE=${RD_TEST_BASE-$base} bash "$decide")
   got=$(sed -n 's/^run=//p' <<<"$out")
   # With REASON_TEXT the reason must hold it too, so a row decided by another
   # rule (e.g. the run lookup) fails.
@@ -303,6 +303,23 @@ expect true "push to a ci/land branch: a green run" push "" refs/heads/ci/land-x
 expect true "pull_request opened at a green sha" pull_request opened "$PR" "" "$m_same" "always runs"
 expect true "pull_request synchronize with a green after and a code change" pull_request synchronize "$PR" "$f1" "$nonmerge"
 
+# --- a pull request that changes ci/run-decision.sh (sec ci-decide-self-test) ---
+# The base's copy decides; it never skips while the PR's copy differs from it.
+git checkout -q -b pr-script "$base"
+s1=$(commit ci/run-decision.sh)
+sd=$(commit design/after-script.md)
+ran "$s1" success
+expect true "docs-only synchronize after the PR changed ci/run-decision.sh" pull_request synchronize "$PR" "$s1" "$sd" "the pull request changes ci/run-decision.sh"
+RD_TEST_BASE= expect true "docs-only synchronize, no base commit" pull_request synchronize "$PR" "$c1" "$docs2" "no usable base commit"
+RD_TEST_BASE=1234567890abcdef1234567890abcdef12345678 expect true "docs-only synchronize, base not in the clone" pull_request synchronize "$PR" "$c1" "$docs2" "is not in the clone"
+git checkout -q -b base-script "$base"
+bs=$(commit ci/run-decision.sh)
+git checkout -q -b pr-docs "$base"
+pd1=$(commit design/p1.md)
+pd2=$(commit design/p2.md)
+ran "$pd1" success
+RD_TEST_BASE=$bs expect false "docs-only synchronize, only the base changed ci/run-decision.sh" pull_request synchronize "$PR" "$pd1" "$pd2" "touch only docs"
+
 # --- workflow_dispatch and unknown events ------------------------------
 expect true "workflow_dispatch" workflow_dispatch "" "$MAIN" "" "$m_same"
 expect true "unknown event" schedule "" "$MAIN" "" "$m_same"
@@ -395,5 +412,55 @@ git add -A
 check_case "the real workflows again" 0 "code-docs check: ok"
 cd "$work/repo"
 
+# --- the Decide step of ci.yml's decide job (sec ci-decide-self-test) ---
+# Runs the step's own run: block from the real ci.yml, as GitHub does
+# (bash -e), in a repo whose PR head carries a ci/run-decision.sh that
+# always says run=false. The base's copy (this checkout's script) decides.
+awk '
+  /^ *- name: Decide$/ { s = 1; next }
+  s == 1 && match($0, /^ *run: \|$/) { s = 2; ind = RLENGTH - length("run: |"); next }
+  s == 2 { if ($0 ~ /^ *$/) { print ""; next }
+           match($0, /^ */); if (RLENGTH <= ind) exit; print substr($0, ind + 3) }
+' "$here/../.github/workflows/ci.yml" > "$work/decide-step.sh"
+grep -q . "$work/decide-step.sh" || { failed=$((failed + 1)); echo "FAIL decide step: no run block found in ci.yml" >&2; }
+grep -qF 'RD_BASE: ${{ github.event.pull_request.base.sha }}' "$here/../.github/workflows/ci.yml" &&
+  { passed=$((passed + 1)); echo "ok   decide step: env RD_BASE is the pull request's base sha"; } ||
+  { failed=$((failed + 1)); echo "FAIL decide step: ci.yml's Decide step does not set RD_BASE from github.event.pull_request.base.sha" >&2; }
+mkdir "$work/step" "$work/runner-temp"
+cd "$work/step"
+git init -q -b main .
+mkdir ci
+cp "$decide" ci/run-decision.sh
+git add -A
+git commit -q -m base
+sb=$(git rev-parse HEAD)
+git checkout -q -b pr
+printf '#!/usr/bin/env bash\necho run=false\necho reason=self-approved\n' > ci/run-decision.sh
+git commit -q -am self
+ss=$(git rev-parse HEAD)
+sdoc=$(commit design/n.md)
+ran "$ss" success
+step_case() { # step_case WANT(true|false|fail) NAME EVENT ACTION REF BEFORE AFTER BASE TEXT
+  local want=$1 name=$2 out st=0
+  : > "$work/gh-out"; : > "$work/gh-summary"
+  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 RD_BASE=$8 \
+    GITHUB_OUTPUT="$work/gh-out" GITHUB_STEP_SUMMARY="$work/gh-summary" RUNNER_TEMP="$work/runner-temp" \
+    bash -e "$work/decide-step.sh" 2>&1) || st=$?
+  if { [ "$want" = fail ] && [ "$st" != 0 ] && ! grep -q '^run=' "$work/gh-out" && grep -qF -- "$9" <<<"$out"; } ||
+     { [ "$want" != fail ] && [ "$st" = 0 ] && grep -qx "run=$want" "$work/gh-out" && grep -qF -- "$9" "$work/gh-out"; }; then
+    passed=$((passed + 1)); echo "ok   decide step: $name"
+  else
+    failed=$((failed + 1)); echo "FAIL decide step: $name: want $want and '$9', got exit $st, output:" >&2
+    echo "$out" >&2; echo "GITHUB_OUTPUT:" >&2; cat "$work/gh-out" >&2
+  fi
+}
+step_case true "synchronize, the PR's own script says run=false" pull_request synchronize "$PR" "$ss" "$sdoc" "$sb" "the pull request changes ci/run-decision.sh"
+step_case true "opened, the PR's own script says run=false" pull_request opened "$PR" "" "$ss" "$sb" "always runs"
+step_case fail "pull_request with no base sha" pull_request synchronize "$PR" "$ss" "$sdoc" "" "cannot read ci/run-decision.sh at base commit ''"
+step_case fail "pull_request whose base is not in the clone" pull_request synchronize "$PR" "$ss" "$sdoc" 1234567890abcdef1234567890abcdef12345678 "cannot read ci/run-decision.sh at base commit '1234567890abcdef1234567890abcdef12345678'"
+git checkout -q main
+step_case true "push to a feature branch runs the checked-out script" push "" refs/heads/feat "$sb" "$sb" "" "push to refs/heads/feat always runs"
+cd "$work/repo"
+
 echo "run-decision tests: $passed passed, $failed failed"
 [ "$failed" = 0 ]
diff --git i/ci/run-decision.sh w/ci/run-decision.sh
index c2a6f553..e99181b4 100755
--- i/ci/run-decision.sh
+++ w/ci/run-decision.sh
@@ -57,6 +57,7 @@ ACTION=${RD_ACTION:-}
 REF=${RD_REF:-}
 BEFORE=${RD_BEFORE:-}
 AFTER=${RD_AFTER:-}
+BASE=${RD_BASE:-}
 
 # The reason can quote a file name; every non-printable byte (a newline
 # would add a line to $GITHUB_OUTPUT) becomes "?".
@@ -227,6 +228,14 @@ pr_synchronize() {
     [ "$path" = "status=0" ] || decide_run "cannot read the paths of commit $c"
     exec 3<&-
   done
+  # ci.yml runs the base commit's copy of this script for a pull request; it
+  # never skips while the pull request's own copy differs from it.
+  is_sha "$BASE" || decide_run "no usable base commit ('${BASE}')"
+  have_commit "$BASE" || decide_run "base $BASE is not in the clone"
+  local st=0
+  git diff --quiet "$BASE...$AFTER" -- ci/run-decision.sh 2>/dev/null || st=$?
+  [ "$st" != 1 ] || decide_run "the pull request changes ci/run-decision.sh ($BASE...$AFTER), so the jobs run"
+  [ "$st" = 0 ] || decide_run "cannot compare ci/run-decision.sh across $BASE...$AFTER"
   require_passed_run "$BEFORE" "before"
   decide_skip "all $n commit(s) in $BEFORE..$AFTER touch only docs (design/** or **/*.md, none listed as code), and before's run passed"
 }
~~~
