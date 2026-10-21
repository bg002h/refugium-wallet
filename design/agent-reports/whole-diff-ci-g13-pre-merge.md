# Whole-diff review: ci-g13-pre-merge (refugium-wallet PR #45)

**0C / 2I / 4M / 1N**

Scope: `git diff origin/main...HEAD` at 8e59a65 (g13.yml, ci.yml comment, build
report) plus the coordinator's merge path
`refugium-coordinator/coordinator/scripts/d23/ci-merge.sh` (commit 1b965c40)
and its sibling `ci-merge-tail.sh`. Reviewer: Opus, medium effort. Read-only.

Question: does the change, with the merge script, deliver "run G-13 only before
a merge not at every push and merge" without letting a PR merge whose final
head has not passed G-13, and without breaking anything else in CI?

Answer: the workflow side does what the ruling asks. G-13 now runs only on
dispatch, and `ci-merge.sh`'s G-13 path itself fails closed. Two merge paths
can still merge a head that never passed G-13: `ci-merge-tail.sh` (I-1) and the
race between the rollup check and `gh pr merge` (I-2). Both need fixing in the
coordinator repo before or alongside this PR's merge. No change to the PR's
YAML is needed.

## Facts checked by machine

- **`workflow_dispatch` check runs are NOT in a PR's `statusCheckRollup`.**
  On bg002h/descriptor-mnemonic commit 220d970 (head of PR 35) there are runs
  `push fuzz-smoke`, `workflow_dispatch fuzz-smoke` (38175498805) and
  `pull_request fuzz-smoke`. The GraphQL commit `statusCheckRollup` lists the
  push and pull_request fuzz-smoke check runs but not the dispatch one. So
  `ci-merge.sh` line 16/17 never sees G-13. The G-13 gate rests entirely on
  line 9 (a successful G-13 run at H) or line 13 (`gh run watch --exit-status`
  on the dispatched run). Both are correct, so this is not itself a defect. But
  the rollup check adds nothing for G-13, and the header "merges only when G-13
  and every PR check are green" is true only because of lines 9 and 13.
- `workflow_dispatch` runs the workflow file at `--ref`, on the branch tip at
  dispatch time; `gh run list --branch B` lists it with `headBranch = B`.
- The cleanup step is still reachable. Dispatch without `-f` gives
  `inputs.runners = 'self-hosted'`, so `inputs.runners != 'github'` is true and
  "Remove read-only G-13 stores" runs first. ci.yml's four copies are
  unchanged. With `cancel-in-progress: true` on every dispatch, stopped runs
  become more likely, and that is exactly the case these steps cover.
- Nothing else depended on G-13's push or pull_request triggers. No
  `workflow_run` or `needs:` crosses workflows (only ci.yml and g13.yml exist).
  There is no branch protection. The repo grep for trigger text (builder's
  step 5) is confirmed. In the coordinator, only `ci-merge.sh` and
  `ci-merge-tail.sh` gate merges (see I-1).
- In-flight PRs whose branches predate this change are fine. pull_request runs
  use the merge ref, which carries main's dispatch-only g13.yml unless the PR
  edits g13.yml.
- `gh pr merge --match-head-commit SHA` exists in the installed gh (used in
  I-2's fix).

## Important

### I-1: `ci-merge-tail.sh` merges with no G-13 run anywhere

- **Where:** `refugium-coordinator/coordinator/scripts/d23/ci-merge-tail.sh:8-16`
  (not touched by 1b965c40).
- **Failure scenario:** A PR's last commits are reports or deferrals, so its
  head has no runs. The coordinator's documented rule sends this case to the
  tail script: continuity line 45, "use ci-merge.sh if it has runs, else
  scripts/d23/ci-merge-tail.sh", which was used live on PR 41 (continuity line
  16). The tail script requires every run at the CI head to be green (line 11)
  and then merges. Before this PR, a G-13 pull_request run sat at the CI head,
  so line 11 required it. After this PR, no G-13 run exists at any head unless
  something dispatched one. Line 11 then passes on ci.yml alone, and the PR
  merges with no G-13 at either head. That breaks the ruling's guarantee
  silently, with no refusal.
- Merges done by hand (as for mr #105, "ci-merge.sh rejects SKIPPED") have the
  same hole. That is a process note for the coordinator.
- **Fix:** in `ci-merge-tail.sh`, after line 12 and before the merge, run the
  same G-13 block as `ci-merge.sh` lines 9-15. It can run on the PR head (only
  design/** or *.md differ from the CI head, which line 15 already enforces)
  with `H` set to the PR head. Alternatively, require a successful G-13 run at
  either `$4` or the PR head. Add the same `--match-head-commit` as in I-2.

### I-2: the head can move between the rollup check and the merge

- **Where:** `ci-merge.sh:16-18`; the same pattern is at `ci-merge-tail.sh:13-16`.
- **Failure scenario:** Line 16 reads `headRefOid` and line 17 confirms it
  equals `$4`. Then `gh pr ready` and `gh pr merge "$2" --merge` run with no
  head pin. A push to the branch in those seconds would be merged even though
  neither G-13 nor CI ran on it. Implementer agents push to PR branches while
  the coordinator runs merges in the background (continuity lines 16 and 20),
  so this is not hypothetical, though the window is narrow. Before this PR, the
  G-13 run on the push to main would have caught such a head after the merge.
  After this PR, nothing ever runs G-13 on it.
- Per the brief's rule, a merge of an un-G-13'd head stays C or I. It does not
  fail closed: line 18's ancestor check tests `$4`, which is still an ancestor,
  so the script prints ANCESTOR and MERGED.
- **Fix:** take the full sha in line 16 (`.headRefOid` without `[0:7]`). Then
  use `gh pr merge "$2" --merge --match-head-commit "$FULL"` and, in the tail
  script, `--match-head-commit "$head"`.

## Minor

### M-1: G-13 is dispatched even when CI failed, contrary to g13.yml's header

- **Where:** `ci-merge.sh:8-10`; `.github/workflows/g13.yml:5-8`.
- **Failure scenario:** Line 8 only prints each run's exit status. Line 9 then
  dispatches G-13 whatever CI's result was. The self-hosted VM spends about 20
  minutes before line 17 refuses with NOT GREEN. It fails closed, and the
  header ("dispatches it ... after the CI workflow is green") is wrong about
  the script.
- **Fix:** before dispatching, refuse if any watched run exited non-zero, or
  run the rollup check (lines 16-17) once before line 9 as well.

### M-2: the dispatched run can be missed, and the refusal names the wrong cause

- **Where:** `ci-merge.sh:11-12`.
- **Failure scenario:** After a fixed `sleep 20`, the script looks for an
  in-progress (`conclusion==""`) G-13 run at H. Two cases miss it:
  - GitHub's API is slow to list the new run.
  - The run has already ended, for example a `startup_failure` from a bad
    workflow file on the branch.

  Either way the script prints "RUN NOT FOUND AT H (head moved?)". It fails
  closed, but the stated cause misdirects the diagnosis.
- **Fix:** poll (up to about 2 minutes) for any G-13 run at H created after the
  dispatch, whatever its conclusion. Then watch it, or report its conclusion.

### M-3: the merged tree is never G-13'd when main has moved

- **Where:** design consequence of g13.yml (no push trigger on main) together
  with `ci-merge.sh` not requiring the branch to contain origin/main.
- **Failure scenario:** PRs A and B are each G-13-green at their own heads.
  A merges. B's head does not contain A, and `--merge` creates a merge commit
  whose tree no G-13 ever built. Before this PR, the run on the push to main
  covered that tree. The ruling explicitly drops merge runs, so this is
  accepted. But the "final head passed G-13" guarantee then covers B's head,
  not what lands on main. It needs two concurrent PRs that interact on build
  inputs, so Minor.
- **Fix (cheap, optional):** before dispatching, require
  `git merge-base --is-ancestor origin/main <H>` (after `git fetch`). When it
  holds, the merge commit's tree equals H's tree, so the tested tree is the
  merged tree. Otherwise refuse with "merge main first".

### M-4: a docs-only PR spends a G-13 run and is then refused

- **Where:** `ci-merge.sh:9-17`; g13.yml lost its `paths-ignore`.
- **Failure scenario:** For a PR touching only design/** or *.md, ci.yml has
  no runs, so the rollup is empty. The script still dispatches G-13 (about 20
  minutes on the VM). Because dispatch runs are absent from the rollup (see
  facts), line 17 then prints "NO CHECKS - no merge". It fails closed, but the
  run is wasted, and such PRs still need a hand merge (see I-1's note).
- **Fix:** check the rollup for n=0 before dispatching. Or, for a PR whose
  whole diff is design/** or *.md, skip G-13 deliberately and say so.

## Nit

### N-1: a cancelled G-13 run is reported as FAILED

- **Where:** `ci-merge.sh:13`.
- A newer dispatch on the same ref cancels the watched run
  (`cancel-in-progress: true`). `gh run watch --exit-status` then exits
  non-zero and the script prints "G-13 run $G FAILED". It fails closed, which
  is correct, but the message should say "FAILED or CANCELLED (newer dispatch
  on this branch?)".

## Not findings (checked)

- Concurrency cancelling a watched pre-merge run fails closed (N-1). A
  re-invoked `ci-merge.sh` for the same PR watches the first invocation's
  in-progress G-13 at line 8 and does not re-dispatch, so it does not cancel
  it.
- Head moving before dispatch: the run lands at the new sha, line 11 finds
  nothing at H and refuses. Head moving after G-13 but before line 16: line 17
  refuses. Only the gap after line 16 is open (I-2).
- A PR branch can edit g13.yml, because dispatch runs the branch's file. A
  same-repo pull_request run already did the same, so this is not new.
- The plan's D23 line (IMPLEMENTATION_PLAN_mr_gui_v1.md:3869), "green CI on
  the phase's head", now needs a dispatch for g13. The plan is frozen and the
  merge script supplies the run, so this is not a defect.
