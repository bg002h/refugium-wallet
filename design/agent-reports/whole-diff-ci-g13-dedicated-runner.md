# Whole-diff review: ci-g13-dedicated-runner (PR #46)

**Counts: 0 Critical / 0 Important / 2 Minor / 1 Nit**

Scope: `git diff origin/ci/g13-pre-merge-only..HEAD` at 109b7d9 (g13.yml
`runs-on` + comment; four ci.yml comments; build report). Reviewer: Opus,
read-only. Gate script read: coordinator/scripts/d23/g13-gate.sh.

## Answer to the one question

Yes, with one qualification. Once #45 and #46 are merged, a G-13 dispatched by
`g13-gate.sh` (`gh workflow run g13.yml --ref <branch>`) runs the g13.yml
**at that branch's head**. For any branch that contains #46 the job's
`runs-on` evaluates to `fromJSON('["g13"]')` = `["g13"]`; GitHub assigns a job
to a runner carrying every listed label, and `refugium-wallet-ci-linux-g13`
carries exactly `g13` (checked: `gh api .../actions/runners` -> labels
`["g13"]`, online). No step assumes `self-hosted`, `Linux` or `X64`, or the
shared runners' workspace: every path is workspace-relative (`target/g13`) or
the fixed `/var/lib/refugium-g13-build` (settled: exists, runner-owned, 0755),
and g13-repro.sh's host preconditions (nix, `unshare -Urm`, build dir,
zoneinfo) are host-wide on the shared VM. The gate script's queued-run lookup
(`conclusion==""`) still finds a run queued behind another G-13 on the single
runner, and `gh run watch` waits for it. ci.yml's jobs are unchanged apart
from comments; their `[self-hosted, Linux]` set cannot match the g13 runner
(no default labels), and the github-hosted alternative (`'"ubuntu-latest"'`)
is untouched in both files.

The qualification (M1): branches that do not yet contain #46 dispatch their
own older g13.yml and run G-13 on the shared runners. They still pass there,
as today, so the gate is not weakened.

PR #46's own pre-merge G-13 runs on the dedicated runner, because the dispatch
uses the branch's g13.yml. That run is the end-to-end proof of the new runner
(credentials, RUSTUP_HOME copy, TMPDIR, hook), and it fails closed. PR #45's
gate run uses #45's file and runs on the shared runners, which is fine.

Not verified (the auto-mode classifier denied a read-only ssh to the VM):
whether `/home/runner/home-6` actually holds the deploy key and `.gitconfig`.
add-g13-runner.sh copies them from home-5 only `[ -e ]`. The repo has **zero
Actions secrets** (`gh api .../actions/secrets` -> total_count 0), so
ci-fetch.sh's only credential path on the g13 runner is that copied deploy
key. If it is missing, "Fetch dependencies" fails with ci-fetch's clear
message: fails closed, and #46's own gate run would expose it before merge.
No grade. The coordinator should simply not treat #46 as gate-green without
that run.

## Minor

**M1. ci.yml's new comment states something false for open PR branches.**
The four new comments (ci.yml ~84, ~201, ~233, ~272) say "G-13 now runs on its
own runner (see g13.yml), so a stopped G-13 run no longer touches this
workspace", and that the step only clears trees "that G-13 runs from before
that runner left here". `workflow_dispatch --ref <branch>` uses the branch's
own g13.yml. Open PRs #42 (fix/lock-diagnostics) and #33
(fix/ci-skip-redundant-runs) carry main's current g13.yml
(`["self-hosted", "Linux"]`), so until each merges main, its pre-merge G-13
runs in the shared runners' workspaces, and a stopped one still leaves
read-only stores there. Today this is harmless, because the cleanup steps are
kept. But the comment is exactly what a future reader would cite to delete
them (the build report's STOP already suggests that). Wrong comment, fails
closed (checkout fails loudly), and the condition is real now (two open PRs),
so Minor rather than Nit. Suggested wording: "...G-13 runs on its own runner
from #46 on; a branch whose g13.yml predates that still runs it here, and runs
from before then may have left trees...".

**M2. The VM now runs three heavy jobs at once, on 16 GB until a cold start.**
Before this change, at most two wallet Linux jobs (the two shared runners)
shared refugium-ci-linux. Now G-13 (Nix builds of three targets, twice each)
runs alongside both ci.yml runners. The RAM raise to 24 GB is `--config` only
and applies "at next cold start" (runner memory note). An OOM or slowdown
gives a red or timed-out run, not a wrong result (fails closed), but on an
ordinary day this is not an unusual condition. The diff does not cause it, but
its routing exposes it. Recommend doing the cold start before relying on
G-13 timing. No change to the diff is required.

## Nit

**N1.** g13.yml header line 11, unchanged: "Triggers, runners, secrets and
offline rules are ci.yml's (see its header)". For runners this is no longer
true: G-13's self-hosted runner is one that ci.yml never uses. A clause like
"runners: the dedicated `g13` runner, see the job's comment" would fix it.

## Checked, no finding

- `fromJSON('["g13"]')` yields a one-element label array; a label-only runner
  matches it. `g13` is not a GitHub-hosted image label, so it routes to
  self-hosted.
- The new g13.yml comment is accurate: the runner has no default labels, so
  ci.yml jobs never wait on it, and it never waits on them.
- Serialising every G-13 on one runner removes a latent conflict: two
  concurrent G-13s on the two shared runners used the same
  `/var/lib/refugium-g13-build`.
- g13.yml's own "Remove read-only G-13 stores" step is still needed and still
  correctly worded (a stopped run leaves trees in the g13 runner's workspace).
- concurrency group `g13-G-13-<ref>`: unchanged. Different branches queue
  rather than cancel each other.
- YAML/actionlint: settled, not re-run.
