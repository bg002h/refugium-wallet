# fix/ci-skip-redundant-runs: build report

Brief: `coordinator/briefs/ci-skip-redundant-runs.md` (Brian 2026-10-20, "Yes,
both"). Branch `fix/ci-skip-redundant-runs` off `origin/main` babe4de. Draft
PR: https://github.com/bg002h/refugium-wallet/pull/33. This PR changes
`.github/` (stated in the PR description). CI was not waited on.

> **Note (review r3 fold, 2026-10-20): (B) was removed by Brian's ruling.**
> Every push, main and master included, now runs. (B)'s text below (STOP 1's
> parent 2 rule, STOP 4, the push rows of the decision table, and the live
> `push main` row) is kept as history and no longer describes the script.
> (A) and the CODE_DOCS list and check are unchanged. See
> `fix-ci-skip-r3-fold.md`.

## STOPs (undecided points; each is implemented fail-open, as briefed)

1. **The skip needs the covering run to have passed (added beyond the
   brief).** The brief's (A) is unsafe on its own under the existing cancel
   rule. Workflow-level `cancel-in-progress` is true for `pull_request`, so a
   docs-only push cancels the code head's in-progress run, and the new run
   would then skip. The code would never be tested while the head showed no
   failure. A docs push after a *failed* code run would likewise leave a
   SKIPPED, non-failing head. The fail-open fix: (A) skips only when this
   workflow's newest `pull_request` run on `before` concluded `success`, and
   (B) only when the newest one on parent 2 did (Actions API, job permission
   `actions: read`). A run that skipped concludes `success` only through this
   same rule, so by induction **a SKIPPED head always has a passing full run
   covering its code**. Cost: a docs push made while the code run is still
   going cancels it (as today) and then runs fully, so the saving lands only
   when the docs push follows a finished, passing run. Measured on PR 32
   (live API, below): CI's docs head would have skipped, but G-13's would have
   run, because the docs push had cancelled `ffa3d5e`'s 30-minute G-13 run.
   The coordinator decides whether to keep this rule. Dropping it needs a
   different cancel rule and makes the merge script carry the coverage proof.
2. **Concurrency is unchanged.** I considered job-level concurrency, so that
   a docs push would not cancel the code run. I rejected it: with two Linux
   runners, an older run's job can start after a newer one and cancel it, and
   cancel latency would wait for a free runner.
3. **Merge-script contract (see "Skip reporting").** It must accept SKIPPED
   build and test checks only when the same workflow's `run decision` check is
   SUCCESS.
4. **Base movement.** (Its (B) half was removed by Brian's ruling; see the
   note at the top.) (A) does not re-test the PR against a base that moved
   after the covering run. Main is still covered after the merge: (B) skips
   the push only when the merge tree equals parent 2's, parent 1 is an
   ancestor of parent 2 (the PR held all of main), AND GitHub's repository
   activity lists no force push or deletion of the pushed branch at or
   after the earlier of the covering run's `created_at` and the oldest
   commit time in parent 1..parent 2, less 10 minutes; it runs fully
   otherwise, and on any lookup doubt. (Corrected twice. The review r1
   fold, I-1: this build's text said tree != parent 2 always follows base
   movement, which is false when main adds and then reverts a change
   during the PR; the ancestor rule was added then. The review r2 fold,
   I-2: the r1 sentence "Main is still covered" rested on main only moving
   forward; a force-push that rewinds main during the PR leaves parent 1 an
   ancestor of parent 2 while the run tested parent 2 merged with a main
   that held more. Branch protection was declined, so the activity rule
   was added.)
5. **Not exercised on real Actions yet** (CI was not waited on). These are
   unverified: `github.event.before`/`after` in the payload, a full
   `pull_request` checkout holding `before`, and the decide job's runtime.
   Each fails open (the jobs run). Verified live: the API query shape, the
   `head_sha` filter, the compact JSON, and the decision on PR 32's real
   commits.

## What changed

| file | change |
| --- | --- |
| `ci/run-decision.sh` (new) | The one decision script. Env in: `RD_EVENT RD_ACTION RD_REF RD_BEFORE RD_AFTER`, plus the lookup's `RD_API_URL RD_REPO RD_WORKFLOW_FILE RD_TOKEN`. Prints `run=true\|false` and `reason=…`, and always exits 0. Any failure inside it decides run. |
| `ci/run-decision-test.sh` (new) | Throwaway git repo plus a stub `curl` on PATH answering like the Actions "list workflow runs" endpoint. 46 cases. |
| `.github/workflows/ci.yml` | New `decide` job (name `run decision`): self-hosted Linux (hosted on `runners: github`), the G-13 store clean-up step, checkout `fetch-depth: 0`, then the script, with output and step summary. `linux`, `windows`, `policy`, `xvfb` and `regtest` each gain `needs: decide` and `if: ${{ !cancelled() && needs.decide.outputs.run != 'false' }}`. `policy` gains one step, `bash ci/run-decision-test.sh` (the existing script self-test job). Header comment updated. Triggers, `paths-ignore`, concurrency and the other steps are unchanged. |
| `.github/workflows/g13.yml` | The same `decide` job (`RD_WORKFLOW_FILE: g13.yml`). `g13` gains the same `needs`/`if`. Header comment updated. |

Commits: 8e727b3 RED, 9291f56 GREEN, 28ac81b (fix: a file name with a
newline injected `run=false` into `$GITHUB_OUTPUT`, RED case first),
9029b5d (workflows), 6d09b8d (fix: the run lookup must be for the requested
`head_sha`, RED case first), then this report.

## Decision table

Rows are checked top to bottom; the first match decides. (The push rows
below `ci/**` are (B), removed by Brian's ruling; see the note at the top.
Every push now runs.)

| event / case | decision |
| --- | --- |
| no git repo, or any git or API failure | run |
| `workflow_dispatch`, or any event other than `pull_request`/`push` | run |
| `pull_request`, action other than `synchronize` (opened, reopened, ready_for_review, …) | run |
| synchronize: `before` empty, malformed, or all zeros | run |
| synchronize: `before` or `after` not in the clone | run |
| synchronize: `before == after` (empty range) | run |
| synchronize: `before` not an ancestor of `after` (force-push) | run |
| synchronize: any merge commit in `before..after` | run |
| synchronize: any path outside `design/**`, `*.md` (case-sensitive; renames count as delete + add) | run |
| synchronize, docs-only: newest `pull_request` run of this workflow on `before` is not `success` (none, unfinished, cancelled, failed, lookup failed, or answered for another sha) | run |
| synchronize, docs-only, `before`'s run passed | **skip** |
| `push` to a ref other than `refs/heads/main` or `refs/heads/master` (e.g. `ci/**`) | run |
| push: head is not in the clone, or is not a two-parent merge (non-merge, octopus) | run |
| push: merge tree != parent 2's tree (main moved) | run |
| push: tree == parent 2's tree, but parent 2's newest `pull_request` run is not `success` | run |
| push: tree == parent 2's tree, and parent 2's run passed | **skip** |

## Skip reporting choice

Job-level `if:`. A skipped build or test job has the check conclusion
**SKIPPED**, under its unchanged name (e.g. `linux (nextest, clippy, clippy
windows-gnu, fmt)`, `G-13 reproducibility + G-8 (…)`). Each workflow adds one
check named **`run decision`** (SUCCESS, its reason in the step summary).
Both workflows use that same name, so tell them apart by `workflowName`
(`CI`, `G-13`). The workflow run concludes `success`. If `run decision`
fails, every job runs anyway (`!cancelled()`), and the run concludes
`failure`.

Merge-script adjustment: accept a SKIPPED build or test check only when the
same workflow's `run decision` check is SUCCESS. Under STOP 1 that already
implies a passing covering run, so no history walk is needed. `main` has no
branch protection (`GET …/branches/main/protection`: 404 "Branch not
protected"), so there are no required checks to adjust.

## Test output

`bash ci/run-decision-test.sh` (SHAs elided):

```
ok   docs-only synchronize: run=false (all 2 commit(s) in <sha>..<sha> touch only design/** or **/*.md, and before's run passed)
ok   docs-only synchronize, one commit: run=false (...)
ok   design/** non-md file: run=false (...)
ok   lookup URL names the workflow, before and the pull_request event
ok   docs-only, before has no run: run=true (before <sha> has no successful ci.yml pull_request run (newest: ''))
ok   docs-only, before's run unfinished: run=true (... (newest: ''))
ok   docs-only, before's run cancelled: run=true (... (newest: 'cancelled'))
ok   docs-only, before's run failed: run=true (... (newest: 'failure'))
ok   docs-only, before's newest run passed: run=false (...)
ok   docs-only, lookup fails: run=true (...)
ok   docs-only, no token: run=true (...)
ok   docs-only, no workflow file: run=true (...)
ok   docs-only, lookup answers for another commit: run=true (...)
ok   one code file: run=true (commit <sha> touches src/main.rs)
ok   mixed (one commit, docs and code): run=true (commit <sha> touches Cargo.toml)
ok   mixed (docs commit then code commit): run=true (commit <sha> touches build.rs)
ok   workflow file: run=true (commit <sha> touches .github/workflows/ci.yml)
ok   upper-case .MD is not *.md: run=true (commit <sha> touches README.MD)
ok   design/ not at the root: run=true (commit <sha> touches crates/x/design/a.rs)
ok   rename out of code into design/: run=true (commit <sha> touches src/main.rs)
ok   docs commit after an empty commit: run=false (...)
ok   newline in a file name: run=true, two output lines
ok   before == after (empty range): run=true (empty range (before == after))
ok   merge commit in the range: run=true (the range holds a merge commit)
ok   opened: run=true (pull_request action 'opened' always runs)
ok   reopened: run=true (pull_request action 'reopened' always runs)
ok   ready_for_review: run=true (pull_request action 'ready_for_review' always runs)
ok   zero before: run=true (before is all zeros)
ok   empty before: run=true (no usable before commit (''))
ok   malformed before: run=true (no usable before commit ('not-a-sha'))
ok   before not fetchable: run=true (before <sha> is not in the clone)
ok   after not fetchable: run=true (after <sha> is not in the clone)
ok   force-push (before not an ancestor of after): run=true (before is not an ancestor of after (force-push))
ok   same docs commit, honest before: run=false (...)
ok   push: merge, tree == parent 2: run=false (merge <sha> has the tree of its second parent <sha>, whose run passed)
ok   push to master: merge, tree == parent 2: run=false (...)
ok   push to a ci/** branch: merge, tree == parent 2: run=true (push to refs/heads/ci/x always runs)
ok   push: merge, tree == parent 2, parent 2's run failed: run=true (... (newest: 'failure'))
ok   push: merge, tree == parent 2, lookup fails: run=true (...)
ok   push: merge, main moved (tree != parent 2): run=true (merge tree differs from its second parent's (main moved))
ok   push: non-merge commit: run=true (pushed head has 1 parent(s), not a two-parent merge)
ok   push: head not fetchable: run=true (pushed head <sha> is not in the clone)
ok   push: octopus merge (tree == parent 2): run=true (pushed head has 3 parent(s), not a two-parent merge)
ok   workflow_dispatch: run=true (manual run always runs)
ok   unknown event: run=true (event 'schedule' always runs)
ok   no git repo: run=true
run-decision tests: 46 passed, 0 failed
```

The RED run (8e727b3, before the script existed) exited 127. Mutation
checks: the test suite failed on each of these mutations of the script.

| mutation | failed |
| --- | --- |
| skip prints run=true | 7 |
| run prints run=false | 26 |
| `--no-renames` changed to `-M` | 1 |
| octopus parent check changed to `-ge 3` | 1 |
| run-success check removed | 9 |

Live decisions against the real API and PR 32's commits (token from
`gh auth token`):

| case | ci.yml | g13.yml |
| --- | --- | --- |
| synchronize ffa3d5e..07095d9 (report and FOLLOWUPS heads) | skip | run (ffa3d5e's run was `cancelled`) |
| push main babe4de (merge of 07095d9) | skip | skip |
| synchronize b6b3b7e..ffa3d5e | run (`touches crates/mr-gui/src/lib.rs`) | not checked |

## actionlint

`actionlint` 1.7.12 is installed. `actionlint .github/workflows/ci.yml
.github/workflows/g13.yml` printed nothing and exited 0 on the final head.
`shellcheck` is not installed, so actionlint's shellcheck pass on `run:`
blocks and a shellcheck pass on the two scripts did not run.
