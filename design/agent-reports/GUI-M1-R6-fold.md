# GUI-M1 R6 fold

Review: `GUI-M1-R6.md` (0 Critical, 0 Important, 2 Minor, 2 Nit), folded by the coordinator.

- **Minor 1 (fixed):** `ask()` in `crates/refugium-view/src/wizard/machine.rs` now always gives A9 `reached = max(draft.reached, furthest)`, so a reach that an A9 echoed back before the user went on can't make an earlier-step edit free. New test `a_free_pick_on_the_furthest_step_does_not_freeze_the_reach_for_later_edits` (`crates/refugium-view/tests/wizard_model.rs`). It failed before the fix, on its final assert.
- **Minor 2 (documented):** `scripts/check-unwrap-deny.sh` now records in its header that an attribute which starts mid-line and spans lines is not caught. rustfmt never writes that form.
- **Nit 1 (documented):** the same header notes that the attribute text inside a string or comment is flagged, a loud false positive that is fixed by rewording.
- **Nit 2 (follow-up for the UI work):** while a step-1 pick waits for confirmation, the screen should disable the other step-1 control, since the model answers `Pending`. This is not changed here.

Gates (each run once): nextest 178 run, 178 passed, 4 skipped; workspace clippy -D warnings rc 0; fmt clean; `bash -n` clean.
