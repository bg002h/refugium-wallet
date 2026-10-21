# ci-g13-dedicated-runner build

PR: https://github.com/bg002h/refugium-wallet/pull/46 (draft, base main, stacked on #45)
Branch: ci/g13-dedicated-runner, started from origin/ci/g13-pre-merge-only (9941999; #45 not merged). Code head e9acd45.

## Changes
- `.github/workflows/g13.yml`: `g13` job `runs-on` self-hosted alternative is now `'["g13"]'` (github alternative unchanged); 4-line comment added directly above it.
- Comments updated (wording only, no step touched), all in `.github/workflows/ci.yml`: the "The Linux jobs share this runner's workspace, and a stopped G-13 run..." comment above "Remove read-only G-13 stores left by a stopped run", in four jobs (linux, deny/codec/unwrap, real windows (Xvfb), regtest; originally at lines 84, 200, 231, 269). New text says G-13 now runs on its own runner and the step only clears target/g13 trees left by pre-dedicated-runner G-13 runs.
- Left as is, still true: g13.yml's own clean-up step comment (a stopped G-13 run still leaves read-only trees in the g13 runner's workspace); g13.yml header ("self-hosted Linux VM": same VM); ci.yml header prerequisites (the /var/lib/refugium-g13-build line).

## Verification
- python3 yaml parses both files.
- actionlint 1.7.12 on g13.yml and ci.yml: no unknown-label warning (labels inside fromJSON are not checked). One finding, pre-existing and untouched: `ci.yml:304:9: shellcheck reported issue in this script: SC2016:info:1:78: Expressions don't expand in single quotes`. No `.github/actionlint.yaml` exists, so none was created.

## STOPS (1)
1. The four "Remove read-only G-13 stores" steps in ci.yml are probably redundant now that G-13 no longer runs in the ci runners' workspace. Left unchanged, as instructed; Brian or the coordinator decides whether to delete them once stale target/g13 trees are known to be gone from those workspaces.
