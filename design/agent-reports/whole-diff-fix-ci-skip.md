wd-ci-skip: 1C/1I/5M/2N

# Whole-diff adversarial review: refugium-wallet PR #33 (fix/ci-skip-redundant-runs, head 4059eda)

Reviewer: Opus, medium. Read-only; scratch work under
`/scratch/code/shibboleth/review-ci-skip/` (removed). Settled points (STOP 1
kept, STOPs 2-5 accepted, merge-script change out of scope, no branch
protection) were not re-derived.

## Answers

- **Q1 (green on an untested tree): yes, two ways.** C-1 (a docs path that a
  test reads) and I-1 (main's merge tree never tested when main added and then
  reverted a change during the PR).
- **Q2 (skips in the two targeted cases): yes.** Docs-only synchronize after a
  passing run on `before` skips; a push of a two-parent merge with tree ==
  parent 2 whose PR run passed skips. Confirmed by the test suite and by
  running the script on a hand-built repo (I-1 setup).

## Machine checks run

- `bash ci/run-decision-test.sh` on 4059eda: `46 passed, 0 failed`.
- Ten mutations of my own on a scratch copy of `ci/run-decision.sh`:
  caught: ancestor check removed (1 fail), `head_sha` match removed (1),
  merge-in-range check removed (1), `ci/*` ref allowed (1), parent 1's tree
  used for parent 2's (2), output sanitising removed (1). Survived:
  `is_zero` guard removed, `$ACTION = synchronize` guard removed, diff-tree
  status check removed, conclusion taken from the last match instead of the
  first. See M-1, M-2.
- Revert scenario (I-1) reproduced with git and a stub curl: the script
  printed `run=false` ("merge ... has the tree of its second parent ...,
  whose run passed") while `git merge-base --is-ancestor <p1> <p2>` was false.
- `git grep` for repo files that read `design/` or `*.md`: one test reads a
  design file (C-1).

## Fail-open (check 1)

Every error path decides run: missing env (`${VAR:-}` and the four-var guard
in `run_conclusion`), not a repo, unfetchable commits, `rev-list` failures,
diff-tree failure (trailing `status=`), curl failure (`-f`, `|| return 0`),
unparsable JSON (empty conclusion), wrong `head_sha`. The workflow side: if
the Decide step fails or writes nothing, `needs.decide.outputs.run` is empty,
`!= 'false'` holds, and `!cancelled()` lets the jobs run; the run then
concludes failure. Output writing cannot inject: `reason=` is the line's first
`=`, which the runner parses before any `<<`, and non-printables become `?`.

## Wiring (check 3)

All five ci.yml jobs (linux, windows, policy, xvfb, regtest) and g13.yml's
`g13` carry `needs: decide` and the same `if`; no job is missed and none had
an earlier `needs`, so `!cancelled()` changes no other dependency. `decide`
narrows permissions to `contents: read`, `actions: read`; other jobs keep the
workflow's `contents: read`.

## Injection (check 5)

The SHAs reaching the API URL are validated (`is_sha`) or come from
`git rev-list` output; repo and workflow file are constants; branch names and
paths reach only `reason=`, sanitised. Nothing PR-controlled is interpolated
into a `run:` script (all via `env:`).

## Critical

### C-1. A docs-only push can change a file a test reads; the head (and then main) shows green with a failing test

- Location: `ci/run-decision.sh:80` (`docs_path`: `design/*` or `*.md`),
  against `crates/refugium-view/tests/wizard_texts.rs:8-14`, which reads
  `design/SPEC_ui_refugium_wallet.md` and asserts every wizard text in it
  (`spec_texts_are_verbatim`).
- Scenario: a phase PR's code head passes. A later commit edits
  `design/SPEC_ui_refugium_wallet.md` (a spec erratum, as 909b459 and
  3714000 did on main) and rewords a §8 text the wizard quotes. The
  synchronize range is docs-only and `before`'s run passed, so CI skips;
  the head is green while `spec_texts_are_verbatim` fails on that tree. On
  merge, (B) skips main too (tree == parent 2, and parent 2's run is the
  skip that concluded success). The induction in STOP 1 holds only if docs
  paths cannot change a test's outcome; here one does.
- Fix: narrow the skip set to paths no build or test reads, for example
  `design/agent-reports/**`, `design/FOLLOWUPS.md` and `*.md` outside
  `design/` except any read by code, OR keep the globs but list the
  test-read files as code in `run-decision.sh` (start with
  `design/SPEC_ui_refugium_wallet.md`) and add a policy-job check that
  fails when `git grep` finds a `design/` or `.md` path read by a crate,
  test or build script that the list does not name. Add a test row:
  docs-only push touching the listed spec file -> run. (The existing
  `paths-ignore` on `push` has the same blind spot for a design-only push
  straight to main; pre-existing, not introduced here.)

## Important

### I-1. (B) skips main's push when main added and reverted a change during the PR; that tree never ran

- Location: `ci/run-decision.sh:123-131` (`push_main`): tree == parent 2 is
  taken as "the PR head already ran on this exact tree".
- Scenario: PR branches from main at `base`. Main gains X, the PR's last full
  run happens (it tests `refs/pull/N/merge` = base-with-X merged with the PR
  head), then main reverts X. The PR is merged with a merge commit: its tree
  equals parent 2's (main's net change since the merge base is nothing), so
  the push skips. Parent 2's tree (the PR without X) never ran a full CI or
  G-13; main is green on it. The build report's STOP 4 claim "Main is still
  covered after the merge: the push then has tree != parent 2 and runs
  fully" is false for this sequence. Reproduced (see machine checks). Not
  the accepted STOP 4: that covers PR heads, and this is main.
- Fix: in `push_main`, also require `git merge-base --is-ancestor "$2" "$3"`
  (parent 1 is an ancestor of parent 2: the PR was up to date with main, so
  any base the PR run merged with is contained in parent 2 and the tested
  merge tree equals parent 2's tree); otherwise run. Costs nothing in the
  targeted case (main did not move, so parent 1 is the PR's base). Add the
  revert case as a test row expecting run, and correct STOP 4's sentence.

## Minor

- M-1: Test rows `opened`, `reopened`, `ready_for_review` pass `before=""`
  and `zero before` passes via `have_commit`, so removing the action guard
  or `is_zero` leaves all 46 green (false-PASS rows); give them a real
  `before` sha.
- M-2: The diff-tree failure path (`status=` check) and a response with more
  than one `conclusion` key have no test; both mutations survived.
- M-3: The run lookup is not scoped to this PR: a newer `pull_request` run of
  the same sha in another PR (other base) can stand in for this PR's run.
  Conditions: same commit heads two PRs, and the other's run is newer.
- M-4: A PR that edits `ci/run-decision.sh` is judged by its own edited
  script, and the `policy` job that runs the script's test is gated by it, so
  a regression that answers `run=false` skips its own test. Fix: run the
  base's script (`git show <base sha>:ci/run-decision.sh`) or never gate the
  self-test step.
- M-5: Coverage is not revoked: if the covering run is later re-run and
  fails, downstream skips already concluded success stay green and later
  docs pushes still skip on them.

## Nit

- N-1: `RD_TOKEN` is passed to curl in argv (`-H "Authorization: ..."`),
  visible in the self-hosted runner's process list; secret-handling class,
  non-gating; follow-up only (`-H @file` or `--config`).
- N-2: The step summary wraps `reason` in a ``` fence; a file name holding
  backticks can close the fence (cosmetic only).
