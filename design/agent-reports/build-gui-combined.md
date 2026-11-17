Author: Claude Sonnet 5.5 (claude-sonnet-5-5), implementer, medium. Brief: coordinator/briefs/build-gui-combined.md.

**⚠ Two gate rows (2, 3) failed once on my own change's test; fixed in 3e24e92 and rerun green. No STOP.**

# Build: combined GUI PR (close-and-open + rename + four folds), branch fix/close-and-open

STOPs: none. Points for the coordinator are listed at the end (none blocked the work).

## Merges (no rebase, no force)
- b822b00 `git merge --no-ff origin/main` (2658f409). One conflict: crates/refugium-view/tests/save_file.rs (both sides appended tests at the same place): both kept.
- a72205d `git merge --no-ff origin/fix/gui-rename` (d0f86b41). Conflicts, all resolved keeping both changes:
  - saveload/texts.rs: T8, T8c, T8c Restore form (removed by close-and-open; the rename's edits to them dropped with them). T32 to T35 already use the rename's words (Refugium, Refugium Wallet); no new word needed, no STOP.
  - tests/save_file.rs and mr-gui save_load_behaviour.rs: removed tests stay removed; T15 Restore text, the `T15_RESTORE_TEXT` pin and the Restore button label take the rename's words.
  - design/SPEC_gui_save_load_v0.md: close-and-open's SL-5 and SL-9 sentences kept. The rename's erratum SL-E35 (GUI holder words) is now SL-E37 (placed after SL-E36); the "SL-E1 to SL-E37" count in saveload-errata-fold follows. The rename added no rulings-table row, so there was none to fix. SPEC_ui's D24-E36 untouched. SL-E35 and SL-E36 stay close-and-open's.
- 87a2bae test fixup: close-and-open's own rows pressed "Create a setup" and pinned "Refugium could not write ": changed to "Create a Refugium", "Refugium Wallet could not write ".

## Install (before any test ran)
- Merged head a72205d installed first (`OK: mr-gui 0.1.0-alpha.1 (a72205de)`, logs/install-combined-merge.txt), before the RED run, because RED rows are tests.
- Final: `OK: mr-gui 0.1.0-alpha.1 (593e62d9)`, sha 593e62d9ec84c72af6d5154444dec4da09d5f0c5, installed-combined.txt. Code changed once after the first fold install (593e62d fix of fold d, GREEN found it); reinstalled before the gate. Later commits: design/ cite (cf74eef) and test code only (3e24e92), no src or ui.

## Folds (one commit each; RED rows on the old code, logs/red.txt)
RED run: code files reverted to the merged head, tests and spec new. mr-gui `cargo nextest run`, 18 rows, 11 FAIL, 7 PASS (the 7 are controls or other rows picked by the filter).
- 8cadf08 e: s5 cite now SPEC_ui:1967. Spec-gates FAIL lines (stripped of ` (line: ...)`): head 47, main (824bd1b) 49, 0 on head that main lacks, after one more cite fix: texts.rs:121 `const HEIR_ANY_TIME` moved by the rename to line 108 (SPEC_preset_multi_role.md:216, cf74eef; merely moved).
- fd69750 b: Restore step 3 "Plates" -> "Key plates" (rail and page title), "Plate" -> "Key plate". RED: restore_rail_six_steps, restore_screens_render_model, length_rule_restore_plate_is_a_block, round_fields_take_seed_rule, walk1_n1_steps_open_at_top (all FAIL before). Spec SPEC_ui section 12.1 title list and step-table row 3.
- fb484ae a: "Open another file" in the item list beside "Go back" (model `list_open_another`, bridge `list-open-another`). RED: fold_a_open_another_file_from_list FAIL (no element "Open another file"). Spec SL-9.
- 56f4dea d: first row's "Open" takes the focus on show; Tab Open, Delete (each row), Open another file, Go back, wraps. RED: fold_d_list_default_and_tab_order FAIL (`left: Some("Go back") right: Some("Open")`). Keyboard row sits in save_load_behaviour.rs (its focus helpers), not tests/keyboard.rs. Spec SL-9. 593e62d fixed the first attempt (the tick did not reach the repeater's button; found by GREEN).
- 691038e G8: after a failed header Close, the question's "Close without saving" ends the item (model `end_item_without_saving`, since a retry clears `close_failed`), "Save" retries and on success ends the item (`After::EndItem` then `close_item`); the window's own close keeps closing the window. RED: g8_header_close_without_saving_ends_the_item, g8_header_close_save_retries_and_ends_the_item, g8_header_close_without_saving_after_a_failed_retry FAIL. Controls (pass before and after): g8_window_close_still_closes_the_window, g8_close_failure_asks_the_close_question (its end now also asserts the window stays and the file stays open). Spec SL-6, SL-9, SL-E36 (G8 correction appended to SL-E36, no new erratum number).
- f4dfb05 fmt. 3e24e92 test: g2_modal_keyboard_list_and_delete (gate rows 2 and 3 found it): its trap list gained "Open another file"; `focus_label` now runs the dump first and takes the control the ring hugs (a control under T22 fit in the ring).
- Overwrote logs/red.txt of the close-and-open builder (my RED run wrote there too); the combined RED is the file now.

## GREEN
- GREEN at the final head 3e24e92: workspace nextest 1146 passed, 20 skipped; `-p mr-gui --features sitting --all-targets` 378 passed, 19 skipped; fmt, clippy (ws, sitting, windows) and doc rc=0; code-docs rc=0 (logs/final2-*.txt). Goldens: none changed (no screenshot text moved; no REFUGIUM_UPDATE_GOLDENS).
- Saveload spec gate: `cites 92, trace rows 68, errata 38, tests-that-change 23, stops left 0, build-impact slugs 9: 0 failures`.

## Gate (gate.sh, logs/gate-summary-combined.txt, run at cf74eef)
Pins changed in gate.sh spec-gates (after the FAIL-line check passed): saveload line old `cites 88, trace rows 66, errata 35, tests-that-change 14 ... 0 failures` -> new `cites 92, trace rows 68, errata 38, tests-that-change 23 ... 0 failures`; s4 `failures 17` -> `failures 16`; the walk-texts gate (preset line) `failures 27` -> `failures 26`; the others unchanged (`failures 2`, `failures 0`).
Rows rc: 1 fmt 0; 2 nextest-ws 100 (1 failed: g2_modal_keyboard_list_and_delete, my change's test, fixed in 3e24e92, rerun rc=0 1146 passed); 3 nextest-sitting 100 (same test; rerun rc=0 378 passed); 4 doc 0; 5 clippy-ws 0; 6 clippy-sitting 0; 7 clippy-win 0; 8 deny 0; 9 codec 0; 10 codec-st 0; 11 sitting 0; 12 sitting-st 0; 13 unwrap 0; 14 unwrap-plant 0; 15 decision 0; 16 codedocs 0; 17 xvfb 0 (13 passed); 18 w38 0 (6 passed); 19 regtest31 0; 20 regtest26 0; 21 clippy-regtest 0; 22 no-regtest-graph 0; 23 no-regtest-dep 0; 24 spec-gates 0. Rows 1-7 and 16 rerun at 3e24e92 (logs/final2-summary.txt): all rc=0. Rows 8-15, 17-24 not rerun after 3e24e92 (a test-code change in one mr-gui test file).
Left to CI: Windows (only clippy-win ran).

## Points for the coordinator or Brian (nothing blocked; each built as the brief's words read)
1. Tab order: the brief says "rows' Opens, Open another file, Go back"; each deletable row's "Delete" stays between its Open and the next row (existing layout). The spec sentence says so.
2. After T22 (Delete's question) closes, focus returns to the list's "Go back" (unchanged); "on show" was the brief's scope.
3. The Restore legend `--keys` is the field Plates. (refugium-view mr_panel.rs:176, its tests, SPEC_ui 5596) still names the step "Plates"; not in the brief, not changed.
4. The new tests' names are mine (not TRACE rows); listed in the SL-17 "New tests, not TRACE rows" paragraph.
5. shell.slint:142 title "Open a setup from its plates" and route.rs:95 label still carry the old words (rename's stand-ins); not touched.

Counts: Critical 0, Important 0, STOPs 0; rows not rc=0 at first run 2 (3 counting row 3), both fixed.
