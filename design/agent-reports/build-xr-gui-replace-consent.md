# Build report: mr-gui Replace writes only the file asked about; on-screen hot/cold tick mints (xhigh review s9 I-1, I-2)

Branch `fix/xr-gui-replace-consent`, base 569889ab4b47530f2957b480206b6ed9c376c5d8. No spec, Slint or holder-text change.

## Rows (names in the neighbouring tests' style, no `xr_s9_` prefix)
- `create_replace_writes_only_the_file_asked` (save_load_behaviour.rs, from xr_s9_i1_create_replace)
- `send_replace_writes_only_the_file_asked` (send_behaviour.rs, from xr_s9_i1_send_replace)
- `hot_cold_tick_on_screen_mints` (create_menu_behaviour.rs, from xr_s9_i2_hot_cold_tick)
The rows' doc comments lost their "RED at 5fb33a1b" parentheticals; the send row's temp dir name changed. Rows were passed through `cargo fmt` (the originals failed `fmt --check`) before the RED commit.

## Command
`cargo nextest run --locked -j 8 --no-fail-fast -p mr-gui --features sitting -E 'test(/create_replace_writes_only_the_file_asked|send_replace_writes_only_the_file_asked|hot_cold_tick_on_screen_mints/)'`

## RED (unmodified code, before the fmt pass)
`3 tests run: 0 passed, 3 failed, 346 skipped`. Reasons match report :412-417: "Replace overwrote .../b.txt while the question on screen said: A file already exists at .../a.txt" (create), the same for b.psbt (send), and "the on-screen tick ... did not mint".

## GREEN
Hunks of /scratch/cache/xr-s9/plants/fix-i1-i2.diff applied unchanged (`git apply`, clean on both files): `3 tests run: 3 passed, 346 skipped`.

## Gate
Run on the final head (logs under /scratch/cache/wt-rw-fix-gui-replace-consent-logs), all inside `nix develop`:
- fmt --check: pass (after the formatting pass on the rows)
- nextest workspace all-targets: 1052 passed; nextest mr-gui --features sitting all-targets: 334 passed
- doc tests: pass
- clippy workspace, clippy mr-gui sitting, clippy workspace for x86_64-pc-windows-gnu: pass, -D warnings
- deny.sh --self-test, codec-check.sh and --self-test, sitting-feature-check.sh and --self-test, check-unwrap-deny.sh, check-unwrap-deny-plant-target-test.sh, ci/run-decision-test.sh, ci/code-docs-check.sh: pass
- xvfb-tests.sh and w38-xvfb-diag.sh in `.#xvfb`: pass
- regtest.sh on Core 31.1 (16 of 16) and Core 26.0 (3 of 3); regtest clippy with test-regtest; no release graph enables test-regtest (cargo tree count 0); no Cargo.toml dependency enables test-regtest: pass
Not run: `scripts/ci-fetch.sh` (needs the read token; the dependencies were already present), the Windows job's mingw nextest and doc tests (`ci-windows-mingw.sh`; only its clippy target was run), the `decide` job.

## Findings
None. No STOP point arose.

Critical 0, Important 0, Minor 0.

## Fold of whole-diff I-1
Commits: a8dcd41 (test rows: I-1 assertions appended to the Create and Send Replace rows; N-1 comment fixes), eacc1ea (five Minors M-1..M-5 filed in design/FOLLOWUPS.md as deferred-minor). Test rows and FOLLOWUPS only.

Step 2, on the head (`-E 'test(/replace_writes_only_the_file_asked$/) | test(hot_cold_tick_on_screen_mints)'`):
`Summary 3 tests run: 3 passed, 346 skipped`
With plant P1 (`let replace = false && replace && ...` in create_round.rs and balance_round.rs, scratch, restored by `git checkout --`):
`Summary 3 tests run: 1 passed, 2 failed, 346 skipped` (both Replace rows FAIL)

Gate (logs in /scratch/cache/xr-gui-replace-consent-fold-logs):
- cargo fmt --check: pass
- clippy workspace all-targets, and mr-gui --features sitting all-targets, -D warnings: pass
- nextest mr-gui --features sitting --all-targets: `Summary 334 tests run: 334 passed (4 slow), 15 skipped`
- xvfb-tests.sh in .#xvfb: `Summary 9 tests run: 9 passed, 0 skipped`
No test was killed by a timeout.

STOPs: none.
