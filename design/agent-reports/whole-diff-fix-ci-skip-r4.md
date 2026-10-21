wd-ci-skip-r4: 0C/0I/1M/0N

# Whole-diff review r4 (narrow): CI skip PR, r3 fold (B removed)

Reviewer: Opus, medium effort. Head e7e5bb0 on `fix/ci-skip-redundant-runs`;
range reviewed `git diff 021aaf0..e7e5bb0`. Read-only; scratch copies under
`/scratch/code/shibboleth/review-ci-skip-r4/` were removed.

## Question

Did the r3 fold remove (B) completely and change nothing else in (A)'s
behaviour, its tests' ability to fail, or the workflows' gating?

Answer: yes.

## Evidence

- Diff outside `design/` touches only `.github/workflows/ci.yml`,
  `.github/workflows/g13.yml`, `ci/run-decision.sh` and
  `ci/run-decision-test.sh` (50+/291-). `ci/code-docs-check.sh` is unchanged.
- `ci/run-decision.sh`: `push_main`, `not_rewound`, `no_activity_since`,
  `to_epoch`, `REWIND_MARGIN`, `RUN_CREATED` and `api_get`'s `-D` header file
  are gone. `push)` is now an unconditional
  `decide_run "push to ${REF} always runs"`, so every push decides run,
  whatever the ref. `pr_synchronize`, `docs_path`, `is_code_doc`,
  `CODE_DOCS`, `require_passed_run` and the `run_lookup` head_sha and
  conclusion parsing are unchanged except that the `created_at` line was dropped.
  The not-a-git-repository guard still precedes the event dispatch.
- Workflows: the only changes are comments, the `contents: read` comment
  (now "checkout"; the permission itself stays, and checkout needs it), and the
  checkout comment. Triggers, path filters, `needs`/`if` gating,
  concurrency and the other permissions are unchanged. `actionlint` on both
  files is clean.
- Leftover sweep (`git grep`, design/agent-reports excluded): no activity
  API, force-push window, created_at use, parent-2 or "main's merge" skip
  claim remains in code, env, permissions or docs. The only mentions of the
  removed skip say it was removed (`ci/run-decision.sh:20-21`,
  `ci/run-decision-test.sh:217-219`, workflow header comments).
- Tests: `bash ci/run-decision-test.sh` gives `64 passed, 0 failed`, exit 0.
  Every (A) row is unchanged. The stub keeps a constant `created_at` (it is not read; harmless).
  The not-a-git-repo row moved from a push to a docs-only PR synchronize and
  now also asserts `reason=not a git repository`. That is stronger: it would
  skip if the guard were removed.
- Own mutants, each on a scratch copy of `ci/` and `.github/`:
  1. Delete `require_passed_run "$BEFORE" "before"` in `pr_synchronize`:
     killed (several FAILs, exit 1).
  2. Make the merge-in-range check a no-op (`true || decide_run`): killed
     ("merge commit in the range", 63/1, exit 1).
  3. (extra) Make `push)` call `decide_skip`: killed (both push rows, 62/2,
     exit 1).

## Findings

Critical: none. Important: none.

- M-1 (from the r3 fold): the push section now tests only `refs/heads/main`.
  The removed master and `ci/**` push rows have no replacement. The code is
  ref-independent (`push) decide_run`), so no current defect, but a future
  ref-based `case` would go untested for master.

Findings from the r3 fold: M-1 (1 of 1).
