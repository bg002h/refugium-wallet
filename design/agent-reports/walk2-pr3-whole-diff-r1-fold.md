# Walk-2 PR 3 whole-diff r1 fold (M-1, M-2, N-1)

Fold commit 6f1413c (code, script); FOLLOWUPS status commit after it. Base 831e44b.

## Per finding

- **M-1.** `crates/refugium-view/tests/create_round.rs`: new test-only `Fake::OtherCard`
  (code 0, set id `0000000000000001`, digest `0000000000000002`). In
  `minted_save_name_and_saved_to`, after the refused-Mint check, it is queued and a Mint run;
  the test asserts `saved_to()` is `None` and `todo()[0]` equals `TODO_SAVE_LINE`. The test did
  not assert the save line before the save, so the existing const `TODO_SAVE_LINE` is used. It
  then re-mints the example card and saves to `c.txt`, so the closing `set_name` check still
  clears a real path. Only that test and the `Fake` helper changed.
- **M-1 mutant.** `saved_path = self.minted.as_ref().and_then(|m| m.saved_path.clone())` at
  `crates/refugium-view/src/create/mod.rs:1832`. Result: FAIL, `assertion `left == right`
  failed: a Mint giving another card drops it`, left `Some("Saved to .../saved-to/b.txt.")`,
  right `None`. Reverted (`git checkout`); tree clean of it.
- **M-2.** `scripts/spec-walk2-pr3-check.py`: item 12 passes on `owed-to-build`, or
  `closed (<sha>)` where `<sha>` is a 7+ hex prefix of
  `ee08048b4a18468ffb763e24d63750b6aaf2ecbb` and `git cat-file -e <sha>^{commit}` succeeds.
  The script has no self-test, so the red proof is on copies of FOLLOWUPS:
  - `closed (3f14286)` (a real commit): exit 1, `FAIL FOLLOWUPS walk2-pr3-build-impact item 12
    is owed-to-build, or closed by its GREEN commit ee08048 (a 7+ character prefix that git
    finds); got closed (3f14286)`.
  - `closed (ee08049)`: the same FAIL.
  - `owed-to-build`, `closed (ee08048)` and the full sha: ok.
- **N-1.** Comment above `step3_path_line_panel`: runs at tip 324,700 (`connected(TIP.blocks)`);
  its 4-line count holds only at that tip (height 100: two tip warnings, 6 lines). Plan not edited.
- **FOLLOWUPS.** M-1, M-2, N-1 are `closed (6f1413c)`; design-concern line unchanged.

## Gate (each captured once)

- `cargo nextest run --locked`: 676 passed, 9 skipped.
- `cargo fmt --check`: ok.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and the same with
  `--target x86_64-pc-windows-gnu`: ok, both inside `nix develop .#` as CI runs them. Outside
  nix the host clippy reports `clippy::needless_late_init` in
  `crates/mr-gui/tests/restore_behaviour.rs:396` (not touched here), and the windows-gnu
  target there does not build for lack of the cross toolchain.
- `spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`: 139 ok, 0 FAIL (also after the
  FOLLOWUPS commit).
- `bash ci/code-docs-check.sh`: ok (the file is not executable; run with bash).
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/plan-gate-walk2-pr3.sh`: 33 passed, 2 failed, 66
  FAIL lines. **Not green, and not caused by this fold:** the FAIL lines are identical (diffed)
  on the unchanged 831e44b. They are the plan gate's pre-build tree-vs-table greps ("existing G*",
  "names: ... already a test function") and the checker red proof `existing-row-missing`; the
  build changed the tree they describe. Flagged for the coordinator.

## STOPs

None.
