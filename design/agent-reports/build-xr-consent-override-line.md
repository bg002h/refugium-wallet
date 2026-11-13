# Build report: xr-consent-override-line

Source: coordinator `agent-reports/grade-rw-advanced-reorder-slot.md` section 3. Base main 7c3778f6518fdec266794a960de2021de4663214, branch `fix/xr-consent-override-line`.

## Applied
- RED commit: `red-rows.diff` (four rows appended to `crates/refugium-view/tests/create_menu.rs`).
- GREEN commit: `fix-src.diff` (items 1 and 2, `crates/refugium-view/src/create/mod.rs`); item 4 (`design/SPEC_ui_refugium_wallet.md`), items 5 and 6 (`design/FOLLOWUPS.md`), each old text matching once, `<FIX id>` written as `xr-consent-override-line`; `followups-append.md` appended with `cat >>` (two entries).

## RED (before the fix)
`Summary 4 tests run: 1 passed, 3 failed, 105 skipped`. Failures: `s4_override_bmo_classic_offers_reorder_slot` (left `[]`, right `[ReorderSlot]`), `s4_override_preset_3of5_classic_offers_reorder_slot` (same), `s4_override_lockup_consents_offered` (left `[]`, right `[LockupSlot]`). `s4_override_hot_cold_offered_through_mint` passed.

## GREEN (after the fix)
`Summary 4 tests run: 4 passed, 105 skipped`.

## Local gate (13 commands, logs in /scratch/cache/xr-consent-override/build-logs/)
1. rc=0 workspace nextest: 1090 tests run: 1090 passed (1 slow), 16 skipped
2. rc=0 mr-gui sitting nextest: 341 tests run: 341 passed (1 slow), 15 skipped
3. rc=0 workspace doc tests: all `test result: ok`
4. rc=0 clippy workspace, -D warnings: finished clean
5. rc=0 clippy mr-gui sitting, -D warnings: finished clean
6. rc=0 fmt --check: no output
7. rc=0 codec-check.sh: ok
8. rc=0 codec-check.sh --self-test: ok
9. rc=0 sitting-feature-check.sh: ok
10. rc=0 sitting-feature-check.sh --self-test: ok
11. rc=0 ci/code-docs-check.sh: ok (269 code files, 602 docs files, 26 listed as code)
12. rc=0 regtest Core 31.1: Core 310100: 17 of 17 rows passed
13. rc=0 regtest Core 26.0: Core 260000: 3 of 3 rows passed

## Left to CI and the coordinator
The CI run on the head; the mutation gate and the whole-diff review. No `.github/` file touched.

## STOPs
None.

Counts: Critical 0, Important 0, Minor 0.
