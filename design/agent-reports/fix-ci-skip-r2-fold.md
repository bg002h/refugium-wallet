# fix/ci-skip-redundant-runs: review r2 fold (I-1, I-2)

Brief: `fold-ci-skip-r2` (coordinator scratchpad; Brian ruled 2026-10-20).
Review: `design/agent-reports/whole-diff-fix-ci-skip-r2.md` (dcfa7ff, 0 C / 2 I
/ 1 M / 2 N). This fold covers I-1 and I-2 only. M-1, N-1 and N-2 are not
folded. PR #33, branch `fix/ci-skip-redundant-runs`. CI was not waited on.

Commits: 90fb515 RED, 779abab GREEN (script, two margin-edge rows, workflow
comments), 9af63cb (build report STOP 4 corrected again), then this report.

## STOPs (undecided points; the fail-open choice is implemented)

1. **The rewind bound is earlier than the brief's.** The brief said to compare
   against the covering run's `created_at` or `run_started_at`, whichever is
   earlier-safe. That is `created_at`: it is never later than
   `run_started_at`, which a re-run moves later. Live, a first attempt has
   both equal (`2026-10-20T23:48:31Z` on run 39517385324). I used an even
   earlier bound: the earlier of `created_at` and the oldest committer time
   in parent 1..parent 2, minus 600 seconds. Two reasons:
   - Parent 2's newest run can itself be an (A) skip. The full run that
     really tested the code then ran for an earlier PR head, before that
     `created_at`. A force push between the two would be missed. Every PR
     head was committed after the PR's oldest commit, so the oldest commit
     time bounds that earlier full run too.
   - The PR's merge ref is computed before the run is created. The margin
     covers those seconds, plus a commit clock up to 10 minutes fast.

   Cost: a force push or deletion of main at any point from 10 minutes
   before the PR's first commit makes that PR's merge push run in full. A
   hole remains, and it needs three things at once: a skipped head as parent
   2, a commit clock more than 10 minutes fast, and a force push in that
   window. The coordinator may narrow the bound to `created_at` alone, as
   briefed. If so, drop one line (`[ "$oldest" -lt "$since" ] &&
   since=$oldest`) and the margin rows; the mutation table below shows which
   three rows fail then.
2. **`branch_deletion` is queried as well as `force_push` (beyond the
   brief).** Deleting a branch and creating it again rewinds it as surely as
   a force push. GitHub does not let you delete the default branch (`main`),
   but (B) also covers `master`. So it makes two lookups, and an entry of
   either type at or after the bound means run. `branch_creation` needs no
   lookup, because it can only follow a deletion or a first push.
3. **Paging: one page of 100, and a `rel="next"` link means run.** The skip
   does not rely on the `desc` order. The query has no `time_period`, so if
   the branch ever has more than 100 force pushes (or deletions), (B) never
   skips again. On 2026-10-20 the live `force_push` list for `refs/heads/main`
   was `[]`, with no Link header.
4. **No permission added.** GitHub's "Permissions required for GitHub Apps"
   lists `GET /repos/{owner}/{repo}/activity` under Repository permissions
   for "Contents", read. Both decide jobs already have `contents: read`, so
   the only change is a comment saying so. Not yet verified on real Actions:
   that `GITHUB_TOKEN` with `contents: read` gets a 200 from it. I verified
   the endpoint live only with the coordinator's `gh` token (`repo` scope).
   If the job token gets a 403, (B) silently always runs: it fails open, and
   the step summary gives the reason `the force_push lookup on
   refs/heads/main failed`.
5. **(A) is unchanged.** (A) still does not re-test against a base that moved
   (build STOP 4, accepted). The rewind check is in (B) only, as briefed.
6. **Changes to the tests in the GREEN commit.** Two rows were added there:
   a force push exactly at the bound (run) and one second before it (skip).
   They pin the `-lt` comparison and the margin. One RED row's expected
   reason text was changed from `not a list` to the reason the script prints,
   `did not answer a list`. The decision it expects (run) is unchanged.

## I-1: classification rows can now fail

`ci/run-decision-test.sh` changes:
- The seven path-classification rows each get `ran <before> success` first.
  The rows are: one code file, the two mixed rows, workflow file, `.MD`,
  nested `design/`, and rename.
- `expect` takes an optional 8th argument. The row passes only if the reason
  contains that text.
- Each of the seven rows asserts `touches <path>` for its path, so a run
  decided by the lookup no longer passes.

Output (SHAs elided):

```
ok   one code file: run=true (commit <sha> touches src/main.rs)
ok   mixed (one commit, docs and code): run=true (commit <sha> touches Cargo.toml)
ok   mixed (docs commit then code commit): run=true (commit <sha> touches build.rs)
ok   workflow file: run=true (commit <sha> touches .github/workflows/ci.yml)
ok   upper-case .MD is not *.md: run=true (commit <sha> touches README.MD)
ok   design/ not at the root: run=true (commit <sha> touches crates/x/design/a.rs)
ok   rename out of code into design/: run=true (commit <sha> touches src/main.rs)
```

These rows pass on correct code, so the RED commit could not show them
failing. The evidence that they now work is the mutation table: the same
mutants run against the dcfa7ff suite and against the new one.

## I-2: (B) skips only if the branch was not rewound since

`ci/run-decision.sh`:
- `run_lookup` replaces `run_conclusion`. It sets `RUN_CONCLUSION` and
  `RUN_CREATED`, each from the first match in the run JSON. Live check: a run
  object's `pull_requests` entries hold no `created_at`, and `head_commit`
  comes after it.
- After `require_passed_run "$3"`, `push_main` calls `not_rewound "$2" "$3"`.
  It computes the bound (STOP 1), then calls `no_activity_since` once for
  `force_push` and once for `branch_deletion`.
- `no_activity_since` requests
  `GET $RD_API_URL/repos/$RD_REPO/activity?ref=$REF&activity_type=<type>&direction=desc&per_page=100`,
  writing the headers to a temporary file with `curl -D`. `$REF` is the
  pushed ref, `refs/heads/main` or `refs/heads/master`. GitHub accepts that
  form, and live entries carry `"ref":"refs/heads/main"`.
- It decides run when any of these holds:
  - the lookup fails;
  - a `rel="next"` link is present;
  - the body is not a JSON list;
  - a non-empty list has a different count of `activity_type` keys, entries
    of the requested type, entries with `ref` equal to `$REF`, and
    `timestamp`s;
  - a timestamp is not `YYYY-MM-DDTHH:MM:SS[.f]Z` or GNU `date` cannot read
    it;
  - any timestamp is at or after the bound.
- An empty list `[]` passes. A missing or unreadable `created_at` means run.
- The skip reason now ends with `; refs/heads/main was not rewound since`.

Verified live against GitHub's REST docs and the endpoint, on 2026-10-20:
- Path, query parameters, and accepted `ref` forms (both `refs/heads/X` and
  `X`).
- The `activity_type` values: `push`, `force_push`, `branch_creation`,
  `branch_deletion`, `pr_merge`, `merge_queue_merge`.
- `per_page` max 100, with cursor paging through the Link header.
- Compact JSON with `"timestamp":"2026-10-20T22:57:43Z"`.

Workflows: both decide jobs carry a comment on `contents: read`, and ci.yml's
header gains "when main was not force-pushed since". No other change.

New rows (SHAs elided). The PR commit is dated 12:00, its run was created at
14:00, and the bound is 11:50:

```
ok   push: merge, no force push on main (empty list): run=false (merge <sha> has the tree of its second parent <sha>, which holds its first parent, and whose run passed; refs/heads/main was not rewound since)
ok   push: merge, main force-pushed after the run (I-2): run=true (refs/heads/main had a force_push at 2026-06-01T14:30:00Z, at or after 2026-06-01T11:50:00Z (the covering run's base may not be in it))
ok   push: merge, main force-pushed only before the PR's commits: run=false (... refs/heads/main was not rewound since)
ok   push: merge, force push after the PR's commit, before its run: run=true (... force_push at 2026-06-01T13:00:00Z ...)
ok   push: merge, force push 5 minutes before the PR's commit (margin): run=true (... force_push at 2026-06-01T11:55:00Z ...)
ok   push: merge, force push exactly 10 minutes before the PR's commit (at the bound): run=true (... force_push at 2026-06-01T11:50:00Z, at or after 2026-06-01T11:50:00Z ...)
ok   push: merge, force push just before the bound: run=false (... was not rewound since)
ok   push: merge, force push at the run's created_at: run=true (... force_push at 2026-06-01T14:00:00Z ...)
ok   push: merge, force push on another branch only: run=false (... was not rewound since)
ok   push to master: merge, master force-pushed after the run: run=true (refs/heads/master had a force_push at 2026-06-01T14:30:00Z ...)
ok   push: merge, the branch deleted after the run: run=true (refs/heads/main had a branch_deletion at 2026-06-01T14:30:00Z ...)
ok   push: merge, two force pushes, the newer after the run: run=true (... force_push at 2026-06-01T15:00:00Z ...)
ok   push: merge, the activity lookup fails: run=true (the force_push lookup on refs/heads/main failed)
ok   push: merge, the activity answer has a next page: run=true (the force_push lookup on refs/heads/main has more than one page)
ok   push: merge, the activity answer is not a list: run=true (the force_push lookup on refs/heads/main did not answer a list)
ok   push: merge, an unparseable timestamp: run=true (the force_push lookup on refs/heads/main gave an unreadable timestamp)
ok   push: merge, an entry without the expected fields: run=true (cannot read the force_push lookup on refs/heads/main in full)
ok   push: merge, the activity_type filter ignored: run=true (cannot read the force_push lookup on refs/heads/main in full)
ok   push: merge, the run has no created_at: run=true (the run of second parent <sha> has no usable created_at (''))
ok   activity lookup URL names the pushed ref and force_push
```

The brief's four required rows map to these: "force push after the run ->
run", "force push only before -> skip", "lookup fails -> run" and "empty
list -> skip".

## Test output

- RED (90fb515): `run-decision tests: 76 passed, 15 failed`. The failures
  were the 14 I-2 rows and the activity-URL row. Each failed with run=false,
  or with a reason that did not match.
- GREEN (779abab): `run-decision tests: 93 passed, 0 failed`, exit 0.
- `bash ci/code-docs-check.sh`: `code-docs check: ok (153 code files, 238
  docs files, 11 listed as code)`.

## Mutants

Each mutant was applied to a scratch copy of `ci/` and `.github/` and run
through the full test script. Old suite = dcfa7ff's test and script; new suite
= 779abab.

| finding | mutant | old suite | new suite |
| --- | --- | --- | --- |
| I-1 | `-M` instead of `--no-renames` | survived (0 FAIL) | killed (1: rename) |
| I-1 | `.github/*` treated as docs | survived (0) | killed (1: workflow file) |
| I-1 | `*/design/*` treated as docs | survived (0) | killed (1: design/ not at the root) |
| I-1 | `*.MD` treated as docs | survived (0) | killed (1: upper-case .MD) |
| I-1 | `src/*`, `*.toml`, `build.rs` treated as docs | killed (3, incidental rows only) | killed (7, including the 3 classification rows) |
| I-2 | rewind check removed | n/a | killed (16) |
| I-2 | bound from `created_at` only | n/a | killed (3) |
| I-2 | no margin | n/a | killed (2) |
| I-2 | at the bound counts as before (`-le`) | n/a | killed (1) |
| I-2 | `branch_deletion` not queried | n/a | killed (1) |
| I-2 | next page ignored | n/a | killed (1) |
| I-2 | non-list answer accepted | n/a | killed (1) |
| I-2 | field-count check removed | n/a | killed (2) |
| I-2 | type filter not checked | n/a | killed (1) |
| I-2 | only the first timestamp checked | n/a | killed (1) |
| I-2 | unreadable timestamp skipped | n/a | killed (1) |
| I-2 | missing `created_at` ignored | n/a | killed (1) |
| I-2 | activity lookup failure ignored | n/a | killed (1) |
| I-2 | empty list treated as run | n/a | killed (8: every (B) skip row) |

All 19 mutants are killed by the new suite. The four the reviewer reported
as survivors survive the dcfa7ff suite, which reproduces the finding.

## actionlint

`actionlint .github/workflows/ci.yml .github/workflows/g13.yml` (actionlint
1.7.12) printed nothing and exited 0 on 779abab. `shellcheck` is not
installed, so actionlint's shellcheck pass did not run, and no shellcheck
pass ran on the scripts. Both scripts pass `bash -n`.
