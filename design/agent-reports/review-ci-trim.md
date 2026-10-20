ci-trim: 0C/0I/2M/0N

# Review: refugium-wallet PR #28 "ci: cancel superseded runs; skip docs-only changes"

Scope: workflow commit b7f03376 on ci/trim-runs vs origin/main; concurrency and the g13.yml header only.
Question: can this change let a PR's final head merge without a full, completed CI + G-13 run on that head, or cancel a run on main / a manual dispatch? Answer: no, for in-progress runs; findings below are Minor.

## Concurrency, per trigger (both files)

| file | trigger | group | cancel-in-progress |
|---|---|---|---|
| ci.yml | pull_request | `ci-CI-<PR number>` | true |
| ci.yml | push (main, master, ci/**) | `ci-CI-refs/heads/<branch>` | false |
| ci.yml | workflow_dispatch | `ci-CI-refs/heads/<branch>` | false |
| g13.yml | pull_request | `g13-G-13-<PR number>` | true |
| g13.yml | push (main, master) | `g13-G-13-refs/heads/<branch>` | false |
| g13.yml | workflow_dispatch | `g13-G-13-refs/heads/<branch>` | false |

No other triggers in either file. `cancel-in-progress` is evaluated for the incoming run, so only a pull_request run can cancel, and only within its own PR-number group. A PR group (bare integer) can never equal a ref group (`refs/heads/...`), so no PR run can cancel a main push or a dispatch. Two PRs have distinct numbers, so they never share a group. ci and g13 groups have distinct prefixes and never collide.

## Rollup on the head

A superseded run's check runs attach to the older SHA; `statusCheckRollup` on the head lists only the head SHA's checks, so a cancelled older run cannot make the head look green, and a cancelled head run shows CANCELLED (not SUCCESS), which the coordinator refuses. The head's own run can only be cancelled by a newer PR push (which moves the head) or by M2's path.

## g13.yml header

Accurate: in-progress main/manual runs always finish; the newest pending run is kept; a newer PR push cancels the stale PR run.

## Minor

- M1: ci.yml's new comment "runs on pushes to main (and manual runs) are never cancelled" overstates it. With cancel-in-progress false, GitHub still cancels a *pending* run when a newer one joins the same group, and a dispatch on main shares `ci-CI-refs/heads/main` with main pushes. g13.yml's header states this correctly; ci.yml's does not. This was already true before this PR (and ci.yml used to cancel in-progress main runs too), so it is not a regression.
- M2: re-running a superseded PR run ("Re-run jobs" on an older head) joins the same PR group as a pull_request run and cancels the head's in-progress CI/G-13 run. Normally this fails closed: the head shows CANCELLED. It is a gate escape only if the cancel lands before the head's g13 job has created its check run, and only because the coordinator's merge check (n>0, all SUCCESS) does not require a G-13 check by name. Conditions: (1) someone manually re-runs a superseded run; (2) timing before job creation on the head. Remedy, if wanted: have the merge check require the G-13 check name on the head.
