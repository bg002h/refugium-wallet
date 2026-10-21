# Fold review r2: ci-g13-pre-merge (coordinator fold a48c3872)

**0C / 3I / 0M / 0N**

Fold accounting: all 3 Importants come from the a48c3872 fold (Opus, medium
effort). I-1 and I-2 are new lines; I-3 has a pre-existing root in
ci-merge-tail.sh, and the fold widens it and leaves its I-2 pin open on that
path. Reviewer: Opus, medium effort. Read-only, nothing committed.

Question: does a48c3872 close r1 I-1 and I-2 without adding a new way to merge
a head that has not passed G-13 (or CI), or a script that wrongly refuses a
green PR?

Answer: the logic closes r1 I-1 and I-2 in both worlds (old g13.yml with
push/pull_request + workflow_dispatch, and PR #45's dispatch-only g13.yml). But
the fold breaks the documented way of invoking the scripts (I-1, I-2), so a
green PR is refused as printed. In the tail script, an empty `head` fails open
(I-3).

## Machine-checked

- `cd "$1"` runs before `D=$(dirname "$(readlink -f "$0")")` in both scripts.
  A harness copy of that line, run from a coordinator-like dir with a relative
  `$0` (`scripts/d23/t.sh <wt>`, and `bash scripts/d23/t.sh <wt>`), gives
  `D=[.]` and `./g13-gate.sh: No such file or directory`, then exit 1. With an
  absolute `$0` (`bash /abs/.../t.sh`), D resolves and the gate runs.
- `git show a48c3872` shows `ci-merge.sh` `old mode 100755 / new mode 100644`.
  On disk it is `-rw-r--r--`. A 644 script run directly gives `permission
  denied`, rc=126.
- `git diff --name-only <sha> ""` prints `fatal: ambiguous argument ''` to
  stderr and nothing to stdout, so `other=` is empty and the non-design check
  passes.
- main's g13.yml (pre-#45) has `workflow_dispatch` and `paths-ignore:
  ['design/**', '**/*.md']` on push and pull_request. So in the old world the
  tail's PR head has no G-13 run, and dispatch works. Its concurrency group for
  dispatch (`github.ref`) differs from the PR group (PR number), so a dispatch
  does not cancel a PR run.

## Important

### I-1: relative invocation resolves `D` to `.`, so the gate is never found and every PR is refused

- **Where:** `ci-merge.sh:7` and `ci-merge-tail.sh:9`: `cd "$1" || exit 1; D=$(dirname "$(readlink -f "$0")")`.
- **Scenario:** The continuity file gives the command relative to the
  coordinator dir: line 45, `scripts/d23/ci-merge.sh
  /scratch/code/shibboleth/rw-build-d23-3 26 build/d23-3 <head7>`, and line
  20, `re-run scripts/d23/ci-merge.sh rw-fix-walk1-nits 41 ...`. After
  `cd "$1"`, `readlink -f scripts/d23/ci-merge.sh` resolves against the
  worktree, where that path does not exist. It returns empty, `dirname ""` is
  `.`, and `./g13-gate.sh` is not found (rc 127). `|| exit 1` then refuses. The
  script fails closed, but every green PR is refused, and the only message is
  "No such file or directory", which does not say why. Prefixing `bash` does
  not help. Only an absolute path works.
- **Grade:** this fails closed, but a printed command fails as printed, so the
  likelihood test keeps it at I.
- **Fix:** compute `D` before `cd` in both scripts:
  `D=$(dirname "$(readlink -f "$0")"); cd "$1" || exit 1`.

### I-2: the fold dropped ci-merge.sh's execute bit

- **Where:** a48c3872, `ci-merge.sh` mode 100755 to 100644 (g13-gate.sh and
  ci-merge-tail.sh are 755).
- **Scenario:** Both printed forms (continuity lines 20 and 45) run the script
  directly. They now fail with `permission denied` (rc 126) before anything
  runs, even with an absolute path. This fails closed, but the printed command
  fails, so it is I. If the merge watcher runs in the background, the only
  trace is that rc in its log.
- **Fix:** `chmod +x coordinator/scripts/d23/ci-merge.sh`, committed as mode
  100755.

### I-3: in ci-merge-tail.sh, an empty `head` fails open, through the diff check, the G-13 gate and the pin

- **Where:** `ci-merge-tail.sh:15-19`. `head=$(gh pr view ...)` is never checked
  for empty.
- **Scenario:** `gh pr view` fails once (an API 5xx, a rate limit, a network
  blip) while the `gh` calls around it succeed. Then:
  1. `git diff --name-only "$4" ""` errors with nothing on stdout, so `other`
     is empty and the non-design check passes (machine-checked above). This
     part predates the fold.
  2. `g13-gate.sh "$3" ""` gives `H=""`, and `startswith("")` is true for every
     G-13 run on the branch. Any earlier successful G-13 run on the branch, at
     any head (old world: nearly always present), passes the gate. With none,
     the gate dispatches at the branch tip and accepts that run. This part is
     new in the fold.
  3. `gh pr merge --merge --match-head-commit ""`: the pin is empty. Not
     machine-checked here: if gh treats an empty value as "flag unset" (the
     usual Go string-flag default), the merge is unpinned. That would merge
     whatever head the branch has, including a non-design commit pushed after
     `$4` that ran neither CI nor G-13.
  4. `git merge-base --is-ancestor "" origin/main` then fails, so the script
     prints neither ANCESTOR nor MERGED. But the merge has already happened.
- **Grade:** in the worst case this merges a head without G-13 or CI, which is
  the exact guarantee in question, and it does not fail closed. It needs one
  transient condition. The likelihood test keeps a wrong result at I however
  rare. If the coordinator confirms that gh refuses an empty
  `--match-head-commit`, step 3 fails closed and this drops to Minor (step 2
  still lets a stale G-13 run pass, but the merge then refuses).
- **Fix:** right after `head=`, add
  `[ ${#head} -eq 40 ] || { echo "NO PR HEAD - no merge"; exit 1; }`. For
  defence in depth, `g13-gate.sh` could also refuse an `H` shorter than 7
  characters.

## Checked, not findings

- **r1 I-1 closed (logic).** The tail script runs `g13-gate.sh` at the PR head,
  the same sha that is merged. The diff from `$4` to `head` is limited to
  design/** and *.md. Old world: no G-13 run exists at a design-only head
  (paths-ignore), so the gate dispatches it. New world: likewise.
- **r1 I-2 closed (logic).** `ci-merge.sh` passes the full `headRefOid` as
  `FULL` to `--match-head-commit`, and the `"$4"*` case ties FULL to the head
  that G-13 and the runs were checked on. The tail script pins `$head`. A push
  after the check makes `gh pr merge` refuse.
- **Wrong workflow or wrong head in g13-gate.** `--workflow G-13` matches
  `name: G-13`, on main and in PR #45. `--branch` plus `startswith(H)` with a
  7-character H; a collision on the same branch is negligible. A success from
  an old-world pull_request or push run at H counts, which matches the pre-fold
  behaviour. If the head moves before dispatch, the run lands at another sha,
  `G` is empty, and the script refuses.
- **Wiring.** `B=$1 H=$2` in the gate; `"$3" "$4"` and `"$3" "${head:0:7}"` in
  the callers; `FULL=${R%% *}`. When `gh pr view` fails in ci-merge.sh, `R` is
  empty, the case falls to `*`, and it prints NOT GREEN, so it fails closed.
  `set -u` with missing arguments aborts before any merge. `{ ...; exit 0; }`
  in the gate is a brace group, not a subshell, so it exits the script. The
  callers propagate failure through `|| exit 1`.
- **Order inside ci-merge.sh.** The runs loop watches any in-progress
  old-world G-13 run at the head before the gate. So the gate sees its success
  and does not dispatch a duplicate.
- **r1 deferred items.** The fold does not make M-1..M-4 or N-1 worse. M-4's
  wasted run now happens at the PR head instead of `$4`, at the same cost.
