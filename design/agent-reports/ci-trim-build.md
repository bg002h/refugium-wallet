# ci-trim build report (PR 28, branch ci/trim-runs)

Approved by Brian (owner) 2026-10-20. Touches `.github/workflows/ci.yml` and `g13.yml` only.

## Finding 1: how paths-ignore is evaluated for pull_request

GitHub docs, "Workflow syntax for GitHub Actions" (docs.github.com/en/actions/writing-workflows/workflow-syntax-for-github-actions), `paths` section:
"GitHub generates the list of changed files using two-dot diffs for pushes and three-dot diffs for pull requests". A three-dot diff for a PR compares the most recent version of the topic branch with the commit where it was last synced with the base branch, i.e. the whole PR diff, not the last push. Consequence: `paths-ignore` skips a docs-only PR, but a docs-only push to a PR that already has code changes still runs. No custom changed-files job was added, as instructed.

Pre-existing state: both workflows already had `paths-ignore: ['design/**', '**/*.md']` on push and pull_request. This PR leaves it unchanged.

## Finding 2: branch protection

`gh api repos/bg002h/refugium-wallet/branches/main/protection` returned HTTP 404 "Branch not protected". There are no required status checks, so a docs-only PR (whose workflows are skipped and, per the docs, would stay "Pending" if required) is not blocked from merging. Protection not changed.

## Diff summary

- ci.yml: `cancel-in-progress: true` became `${{ github.event_name == 'pull_request' }}` (it previously also cancelled pushes to main); group unchanged (workflow + PR number, fallback ref); header comments updated.
- g13.yml: `cancel-in-progress: false` became `${{ github.event_name == 'pull_request' }}`; group now also includes `github.workflow`; header comment rewritten. This reverses the file's stated rationale (a cancelled 20-minute G-13 proves nothing) for PR runs only; main pushes and manual runs still finish.

## Validation

`actionlint .github/workflows/*.yml` exited 0 with no output. Not run: CI itself (draft PR, not waited on).
