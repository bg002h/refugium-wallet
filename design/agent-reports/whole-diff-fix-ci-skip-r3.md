wd-ci-skip-r3: 0C/2I/0M/0N

# Whole-diff adversarial review r3: refugium-wallet PR #33 (fix/ci-skip-redundant-runs, head ad85b6a)

Reviewer: Opus, medium. Read-only; scratch copies under
`/scratch/code/shibboleth/review-ci-skip/` (removed). Settled points (STOP 1
kept, STOPs 2-5, r1/r2 fold STOPs, no branch protection, merge-script change
out of scope) not re-derived. r1 M-1..M-5, N-1, N-2 and r2 M-1, N-1, N-2 not
re-raised, except r1 M-3, re-graded below under the RULES re-grade rule
because the r2 fold rewrote `run_lookup` and the header text that states
what the covering run tested.

## Answers

- **Q1 (green on an untested tree):** yes, in one path: a PR whose run
  tested it against a base other than main (retargeted to main with no
  push) and is then merged; (B) skips on a tree no run tested (I-2).
  Separately, the tree-equality guard in (B) has no row that can fail (I-1).
  Otherwise the induction holds: lookup is scoped to this workflow file,
  `event=pull_request`, and `head_sha` (checked in the answer); an
  in-progress, cancelled or failed newest run means run; a skip concludes
  success only through the same rule.
- **Q2 (skips in the two targeted cases):** yes. "docs-only synchronize" and
  "push: merge, tree == parent 2" / "no force push on main (empty list)"
  decide run=false with a passing run on the relied-on commit. (B)'s skip on
  real Actions still depends on `GITHUB_TOKEN` reading `/activity` (fold
  STOP 4, accepted; fails open).

## r2 closure

- **I-1 closed.** The seven classification rows now carry `ran <before>
  success` and a `touches <path>` reason. My re-run of r2's survivors:
  `-M` for `--no-renames` -> 1 FAIL; `.github/*` as docs -> 1 FAIL.
- **I-2 closed** for main rewinds. `push_main` calls `not_rewound` after
  `require_passed_run`; removing that call -> 16 FAIL. Every error path in
  `not_rewound`/`no_activity_since` (no API settings, mktemp, lookup failure,
  next page, non-list, field counts, unreadable or late timestamp, missing
  `created_at`) decides run.

## Machine checks run

- `bash ci/run-decision-test.sh` on ad85b6a: `run-decision tests: 93 passed,
  0 failed`, exit 0.
- Own mutations of `ci/run-decision.sh` on scratch copies:

| mutation | result |
| --- | --- |
| merges in the (A) range allowed | killed (1) |
| `head_sha` answer check removed | killed (1) |
| `&event=pull_request` dropped from the lookup URL | killed (1, URL row) |
| (A) ancestor (force-push) check removed | killed (1) |
| (B) parent-1-ancestor check removed | killed (1) |
| reason sanitising removed | killed (1) |
| oldest-commit bound removed | killed (3) |
| CODE_DOCS exclusion removed from `docs_path` | killed (17) |
| r2 survivors `-M`, `.github/*` | killed (1 each) |
| rewind check removed | killed (16) |
| (B) `tree == p2tree` check removed | **survived** (I-1) |
| `n_ref` count check removed | survived (fails toward run: other refs' entries would only add run decisions; not a defect) |
| diff-tree `status=0` check removed | survived (r1 M-2, not re-raised) |

- Fail-open (check 1): every exit is `say`, which exits 0; `decide_run`
  inside `$(...)` is only reached through `||` in the main shell; the path
  loop reads fd 3, not a pipe, so its `decide_run` exits the script. A
  failed `decide` job leaves `outputs.run` empty, and `'' != 'false'` runs.
- Wiring (check 3): all five ci.yml jobs (linux, windows, policy, xvfb,
  regtest) and g13's `g13` have `needs: decide` and
  `if: ${{ !cancelled() && needs.decide.outputs.run != 'false' }}`; `decide`
  alone has `contents: read`, `actions: read`; checkout
  `persist-credentials: false`.
- Injection (check 5): `BEFORE`/`AFTER` pass `is_sha` before any URL use;
  parent 2 comes from `git rev-list`; `REF` reaches the activity URL only
  after the `main|master` case guard; file names reach only the `reason=`
  line, sanitised to printable bytes, never at a line start (so no
  `::workflow-command`, no extra `$GITHUB_OUTPUT` line). PR title and branch
  name in the run JSON are JSON-escaped, so a quoted `"conclusion":` inside
  them cannot match the grep (needs an unescaped `"` before `:`).
- Live: `gh pr list --state all` -> 35 PRs, all base `main`. Newest ci.yml
  pull_request run object carries `pull_requests[0].base.ref = "main"` and
  `base.sha`.

## Important

### I-1. No row can fail for (B)'s tree-equality rule; removing it passes 93/93

- Location: `ci/run-decision.sh:241` (`[ "$tree" = "$p2tree" ] || decide_run
  "merge tree differs ..."`); `ci/run-decision-test.sh` row "push: merge,
  main moved (tree != parent 2)" (from 8e727b3).
- Scenario: since the r1 fold added the parent-1-ancestor rule (d80c976,
  line 242), the "main moved" row is also decided by that rule, and no row
  has parent 1 an ancestor of parent 2 with a different merge tree. Remove
  the tree check and the suite stays green; production then skips an "evil"
  merge (conflict resolution or a hand edit in the merge commit) or a `git
  merge -s ours`, whose tree (parent 1's, or hand-made) no run tested. Same
  class as r2 I-1 (a row passing for the wrong rule), graded I by that
  precedent.
- Fix: add a row: main ⊂ PR head, `ran <head> success`, build the merge with
  `git merge --no-ff --no-commit`, change a file, commit; expect run=true
  with reason text `merge tree differs`. Also give the "main moved" row its
  reason text. Mutant "tree check removed" must then fail.

### I-2. (B) trusts a pull_request run that tested parent 2 against another base (re-grade of r1 M-3, now in touched text)

- Location: `ci/run-decision.sh` `run_lookup` (newest pull_request run for
  `head_sha`, any PR, any base) and the r2-fold header/comment text at lines
  15-25 and 106-111 ("The covering run tested parent 2 merged with the main
  of that moment"). `pull_request` in both workflows has no `branches`
  filter, and its default types do not include `edited`.
- Scenario (one PR): PR B has base `a` (stacked on PR A); `a` gains commit F
  not in B's head P; P is pushed, its run tests merge(a+F, P) and passes. B
  is retargeted to `main` (an `edited` event: no run) and merged with a merge
  commit before A. Parent 1 = main ⊂ P, tree(M) = tree(P), P's newest run
  passed, main was not rewound -> CI and G-13 skip; main is green on tree(P),
  which no run tested (only P+F). r1's M-3 variant (same head in two PRs,
  other one newer) reaches the same result. Conditions: a non-main base
  (none of 35 PRs so far), that base ahead of the head at run time, and a
  retarget-then-merge with no push. The likelihood test cannot make it Minor
  (it is a false green, not a refusal), so it is I.
- Fix (either): (a) in `run_lookup` also read the run's
  `pull_requests[].base.ref` and require an entry equal to the pushed
  branch's short name (for (A), this PR's base), empty array or no match ->
  run; verify live whether `base.sha` in the run object is the run-time base,
  and if so also require it to be an ancestor of parent 1; or (b) add
  `edited` to `pull_request.types` (with opened, synchronize, reopened) so a
  retarget re-runs, at the cost of a full run on title edits. Correct the
  header sentence either way.

## Fold accounting

Of r3's 0 C / 2 I / 0 M / 0 N, none comes from the r2 fold commits
(90fb515..ad85b6a, Opus, high). I-1 arose from the r1 fold (d80c976, which
added the ancestor rule that shadows the row). I-2 is r1 M-3 (present since
9291f56), re-graded because the r2 fold rewrote `run_lookup` and added the
header claim it falsifies.
