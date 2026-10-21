# fix/ci-skip-redundant-runs: review r3 fold (remove (B))

Brief: `fold-ci-skip-r3` (coordinator scratchpad). Review:
`design/agent-reports/whole-diff-fix-ci-skip-r3.md` (021aaf0, 0 C / 2 I / 0 M
/ 0 N). Brian ruled 2026-10-20: drop (B), the push-to-main/master skip,
entirely; keep (A), the docs-only `pull_request` synchronize skip, and the
C-1 CODE_DOCS list and check unchanged. That closes r3 I-1 and I-2, both in
(B). PR #33, branch `fix/ci-skip-redundant-runs`. Author: Opus, high. CI was
not waited on.

Commits: 78904fc RED, 7c61670 GREEN (script and workflows), 121e360 (build
report note), then this report.

## What was removed

`ci/run-decision.sh` (255 -> 165 lines):

- `push_main` (ref case, head checks, two-parent check, tree == parent 2,
  parent-1-ancestor check, `require_passed_run` on parent 2). The `push`
  event now decides run directly: `reason=push to <ref> always runs`.
- `not_rewound`, `no_activity_since`, `to_epoch`, `REWIND_MARGIN` (the r2
  I-2 activity-API lookup, used only by (B)).
- From (A)'s run lookup, only what (B) used: `RUN_CREATED` (the
  `created_at` read) and `api_get`'s optional header-file (`-D`) parameter.
  The lookup URL, `head_sha` check and conclusion read are unchanged.
- Header comment: one skip case; every push runs; no GNU `date` or
  `contents: read` for the activity lookup.

`ci/run-decision-test.sh` (467 -> 323 lines):

- Removed (B)'s rows (31: push merge/master/ci/**/failed run/lookup failure,
  main moved, non-merge, head not fetchable, octopus, add-and-revert, PR
  brought main in, the 22 force-push/activity rows and the activity URL
  row) and the stub's activity endpoint, `-D` handling, `RD_TEST_ACTS`,
  `acts`, `RD_TEST_NO_CREATED` and `ran`'s created_at column. The stub's run
  JSON keeps a fixed `created_at` field, as the real answer has one.
- Added: "push to main: merge, tree == parent 2, parent 2's run passed" ->
  run, and "push to main: non-merge commit" -> run, each asserting the
  reason `push to refs/heads/main always runs`.
- Changed (beyond the brief): the "no git repo" row used a push event,
  which now decides run without reaching the git check, so the row would
  pass for the wrong rule (r3 I-1's class). It now uses `pull_request
  synchronize` and asserts `reason=not a git repository`; the mutant below
  confirms it can fail.
- Every (A) row is unchanged.

Workflows (`ci.yml`, `g13.yml`): the decide jobs' `contents: read` stays (a
job-level `permissions` block replaces the workflow's, and checkout needs
it); its comment now says `# checkout` instead of naming the activity
lookup. `actions: read` stays ((A)'s run lookup). Header and decide-job
comments say every push, main included, runs. The checkout comment says
the decision reads every commit in the pushed range (still `fetch-depth:
0`, which (A) needs for `before`). No step or env removed: none was (B)-only.

Build report: one note under the title says (B) was removed by Brian's
ruling and its text is kept as history, with one-line pointers at STOP 4
and the decision table.

## RED / GREEN

RED (78904fc tests on 021aaf0's script):

```
FAIL push to main: merge, tree == parent 2, parent 2's run passed: want run=true and a reason holding 'push to refs/heads/main always runs', got:
run=true
reason=the force_push lookup on refs/heads/main did not answer a list
FAIL push to main: non-merge commit: want run=true and a reason holding 'push to refs/heads/main always runs', got:
run=true
reason=pushed head has 1 parent(s), not a two-parent merge
run-decision tests: 62 passed, 2 failed
```

The merge row fails on its reason, not its run value, because the RED
commit had already removed the stub's activity endpoint, so the old (B)
failed open there. With the old stub it decided run=false.

GREEN (7c61670 and this head):

```
$ bash ci/run-decision-test.sh
ok   push to main: merge, tree == parent 2, parent 2's run passed: run=true (push to refs/heads/main always runs)
ok   push to main: non-merge commit: run=true (push to refs/heads/main always runs)
...
run-decision tests: 64 passed, 0 failed        (exit 0)
$ bash ci/code-docs-check.sh
code-docs check: ok (153 code files, 240 docs files, 11 listed as code)
$ actionlint .github/workflows/ci.yml .github/workflows/g13.yml
(no output, exit 0; actionlint 1.7.12)
```

`shellcheck` is not installed (as in the build report).

## Mutants (on copies of the GREEN script; every one killed)

| mutation | failed rows |
| --- | --- |
| push decides skip | 2 |
| push reason drops the ref | 2 |
| merges in the (A) range allowed | 1 |
| `head_sha` answer check removed | 1 |
| `&event=pull_request` dropped from the lookup URL | 1 |
| (A) ancestor (force-push) check removed | 1 |
| reason sanitising removed | 1 |
| CODE_DOCS exclusion removed from `docs_path` | 17 |
| `--no-renames` changed to `-M` | 1 |
| run-success check removed | 8 |
| not-a-git-repo check removed | 1 |
| skip prints run=true | 7 |

## For the coordinator

- PR #33's description still describes Skip (B) (its "Skip (B): a push to
  main/master ..." sentence). Not changed here; it needs a one-line edit.
- r1 M-3, re-graded to r3 I-2, was a (B) path; with (B) gone, (A) still
  carries build STOP 4's accepted base-movement limit, unchanged.
