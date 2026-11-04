# Build report: fix-heir-date (create_step4_summary_on_screen)

Implementer: Sonnet. Brief: `fix-rw-heir-date.md` (coordinator briefs). Source of truth: Opus grade
`grade-2026-11-03-rw-heir-date.md`, sections (a)-(c). Nothing blocks.

## Commits on `fix/heir-date-test` (from `origin/triage/heir-date` 17081af4)

1. 17081af4 report: triage (already on the base, the persist commit).
2. 9e22be80 the fix plus the two FOLLOWUPS entries, gate output in the message.
3. This report (final commit; the PR head is this commit).

## RED

Unmodified branch, `cargo nextest run --locked -p mr-gui -E 'test(/(^|::)create_step4_summary_on_screen$/)'`:

- `FAIL [   0.129s] (1/1) mr-gui::create_round_behaviour create_step4_summary_on_screen`
- panic at `create_round_behaviour.rs:2733:5`: `"Your heir: from block 1,260,000, about Oct 2042": None`
- `Summary [   0.129s] 1 test run: 0 passed, 1 failed, 245 skipped`

## Fix

`crates/mr-gui/tests/create_round_behaviour.rs` L2609 (12-space indent kept):
`time: i64::try_from(TIP_TIME).unwrap(),` -> `time: i64::try_from(now()).unwrap() - 660,`.
Nothing else in that file. `TIP_TIME` still has 6 other uses; no warnings.

## GREEN

- `PASS [   0.120s] (1/1) mr-gui::create_round_behaviour create_step4_summary_on_screen`
- `Summary [   0.121s] 1 test run: 1 passed, 245 skipped`

## Gate (run locally at 9e22be80; logs in `/scratch/cache/rw-fix-heir-date-logs/`)

Rust 1.92.0 (matches `rust-toolchain.toml`). Nix steps ran inside the flake devShells.

| ci.yml job | step | result |
|---|---|---|
| linux | `cargo fmt --all --check` | ok |
| linux | `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | 698 tests run: 698 passed (1 slow), 15 skipped |
| linux | `cargo test --locked --workspace --doc` | ok (3 crates, 0 doctests) |
| linux | `cargo clippy ... -D warnings` (native) | clean |
| linux | `cargo clippy ... --target x86_64-pc-windows-gnu -D warnings` (devShell mingw) | clean |
| policy | `scripts/deny.sh --self-test` | pass |
| policy | `scripts/codec-check.sh` and `--self-test` | pass |
| policy | `scripts/check-unwrap-deny.sh` | pass (planted unwraps fail, unplanted tree passes) |
| policy | `ci/run-decision-test.sh` | 77 passed, 0 failed |
| policy | `ci/code-docs-check.sh` | ok (222 code files, 372 docs files, 23 listed as code) |
| xvfb | `scripts/xvfb-tests.sh` | 9 tests run: 9 passed |
| xvfb | `scripts/w38-xvfb-diag.sh` | 6 tests run: 6 passed |

Not run locally, with the reason:

- `windows` job (native Windows run): no Windows host here. The change is a test-file expression; the
  windows-gnu clippy above compiles it for that target. CI on the PR head is the Windows run.
- `regtest` job: this change touches no `refugium-node` or `refugium-view` code or test, and the job
  needs Core downloads. CI on the PR head runs it.
- `g13.yml`: dispatch-only reproducibility build of the shipped binaries; a file under
  `crates/mr-gui/tests/` is not an input to them. Dispatched by the coordinator's merge script.

## FOLLOWUPS filed (`design/FOLLOWUPS.md`, deferred-minor, ownerless)

- `create-tests-read-clock-twice` (the grade's F1-M, with the `synced_but` remedy).
- `ui-spec-session-tip-sentence` (the grade's O1 Nit). The sentence is in
  `design/SPEC_ui_refugium_wallet.md` L1919-1920 (verified; "only" is on L1920). The grade's cites
  L4423 and L4745 were also checked.

## Deviations and notes

- The brief's commit trailer names a different model than the one running this build. The trailer on
  commit 2 is the one in this session's attribution instruction (the Co-Authored-By line,
  plus the session link); it is a commit-message line, not a repo file. Say if the brief's line is wanted.
- Commit 2's message carries the gate counts (the brief asks for commit 2 after the report commit, and
  the gate ran before it).
- The PR number below was read as the next free number (63 was the newest) when this report was written.

## Result

- PR: 64 (`fix/heir-date-test` -> `main`)
- Fix commit: 9e22be80a1af848b861b2f35b26e2ea95c40fb06
- PR head: the commit that adds this file; see the PR.
- PR 63 needs "Update branch" after this merges.
