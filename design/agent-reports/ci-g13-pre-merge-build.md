# ci-g13-pre-merge build report

PR: https://github.com/bg002h/refugium-wallet/pull/45 (draft), branch `ci/g13-pre-merge-only`, off origin/main a2dcdfb.

## Changes (commit 1, `ci: run G-13 only when dispatched before a merge`)
- `.github/workflows/g13.yml`: `push:` and `pull_request:` removed; `workflow_dispatch:` with `runners` input unchanged. Concurrency group `g13-${{ github.workflow }}-${{ github.ref }}`, `cancel-in-progress: true`. Header comment and the comment above `on:` rewritten as specified (dispatch-only, merge script dispatches on final head after CI is green, Brian's quote, no run on push to main, `gh workflow run g13.yml --ref <branch>`, triggers/runners/secrets/offline rules stay ci.yml's).
- `.github/workflows/ci.yml`: only the line-40 comment sentence changed. No job or trigger touched.

## Verify
- PyYAML parse of both files: ok.
- `actionlint` (/usr/bin/actionlint) on both files: no output, exit 0.
- No Rust changes, so no cargo gate was run.

## Step 5 grep (excluding target/, vendor/, agent-reports/)
Searched for G-13/g13 near push, pull_request, every, trigger, cancel, merge, plus all `g13.yml` references. Hits, none edited:
- `.github/workflows/ci.yml:86,202,233,271` "see g13.yml" (about read-only store clean-up, not triggers).
- `design/IMPLEMENTATION_PLAN_mr_gui_v1.md:3869` D23 gates say CI jobs "from ci.yml and g13.yml" run locally or as green CI on the phase's head. Does not state the trigger.
- `design/SPEC_framework_slint.md:1890` "the one-machine G-13 gate runs in CI alongside" and `:1006` "G-13 Reproducibility gate (CI, permanent)". Not a trigger claim.
- `flake.nix:212`, `scripts/g13-repro.sh:2`: describe the job's tools, not triggers.
- README and docs/: no G-13 trigger text.

No hit describes G-13 as running on every push, on pull_request or on push to main.

## STOPS
None. One note for the coordinator, not a decision: the plan's D23 line (design/IMPLEMENTATION_PLAN_mr_gui_v1.md:3869) says "green CI on the phase's head" for g13 jobs; with dispatch-only G-13, a phase-head G-13 run now needs a manual dispatch. The plan is frozen text and was left alone.
