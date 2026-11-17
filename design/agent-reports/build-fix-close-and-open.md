**⚠ Read first: 3 points for Brian or the coordinator below (G8's meaning, the list's default focus, errata numbers). No STOP was reached; each is built as the brief's words read, and is a one-line change.**

Build of fix/close-and-open (close-and-open question + Word gaps G1, G2, G3, G8), stacked on #121 (base 6a641ee).
Author model: Claude Sonnet 5.5 (claude-sonnet-5-5). Reports read: architect-close-and-open.md, architect-word-gap-audit.md.

## Commits
- 9df2750 RED rows (tests only)
- ee19f77 GREEN (model, bridge, slint, spec SL-E35/SL-E36, tests that change)
- 664570d clippy and a T34 row (own lints found by gate row 5)
- 497b85f w38 xvfb rows dismiss T24 first (found by gate row 18)
- this report (last)

## RED (logs/red.txt)
- Run A: both files, new API absent: refugium-view `cargo nextest run --locked -j 8 -p refugium-view --test save_file co_` gave 16 compile errors (E0425 T32..T35, E0599 open_question, close_and_open, open_question_back); mr-gui gave 10.
- Run B (rows that compile on the old API, the others cfg'd out for that run only): `co_no_dead_end_refusal` FAIL (save_file.rs:7839, `left: Some("This window already has work open...") right: None`); mr-gui `co_save_then_open` (no element SlOpenQuestion oq-save), `g1_close_question_save` (no element CloseQuestion close-save), `g2_probe_close_request_modal_keyboard` (initial focus None), `g2_modal_keyboard_save_open_dialogs` (focus None), `g2_modal_keyboard_list_and_delete` (no focus in the list), `g2_modal_keyboard_t24_and_export` (focus None), `g2_modal_keyboard_t30` (Tab press 2 left the modal: focus on "Create a setup"). 7 of 7 failed, each for its reason.

## GREEN
- refugium-view save_file: 174 passed. mr-gui save_load_behaviour: 64 passed (all rows). Whole mr-gui + refugium-view run: the 9 failures found were tests that Tab through a page under T24 or press "Close"; changed (list below), then 128/128 of save_load_behaviour + round_screens and 101/101 of round_screens + create_round_behaviour.
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md SL_BASE_REV=9565dc06 bash scripts/spec-saveload-gate.sh design/SPEC_gui_save_load_v0.md`: `cites 91, trace rows 66, errata 37, tests-that-change 23, stops left 0, build-impact slugs 9: 0 failures` (base: 88, 66, 35, 14).
- `bash ci/code-docs-check.sh`: ok. `cargo fmt --all --check`: rc 0.

## Install
`OK: mr-gui 0.1.0-alpha.1 (497b85fa)`, sha 497b85fa23e8264dbb20dab3684a676cad0e16cd, in /scratch/cache/rw-close-open-build/installed.txt (binary mr-gui-next). Installed three times as the head moved (ee19f77, 664570d, 497b85f); the last two differ only in lints and test code.

## Gate (gate.sh, run on 664570d; rows 5-7, 1 and 18 re-run on 497b85f)
1 fmt 0; 2 nextest-ws 0 (1138 passed); 3 nextest-sitting 0 (372); 4 doc 0; 5 clippy-ws 0; 6 clippy-sitting 0; 7 clippy-win 0; 8 deny 0; 9 codec 0; 10 codec-st 0; 11 sitting 0; 12 sitting-st 0; 13 unwrap 0; 14 unwrap-plant 0; 15 decision 0; 16 codedocs 0; 17 xvfb 0 (13 passed); 18 w38 100 on 664570d (2 of 6: the wired Mint-page rows tabbed under T24; fixed in 497b85f, rerun 6/6 passed, rc 0); 19 regtest31 0; 20 regtest26 0; 21 clippy-regtest 0; 22 no-regtest-graph 0; 23 no-regtest-dep 0; 24 spec-gates rc 1.
- Row 24: gate.sh's expected line is the old count ("cites 88, trace rows 66, errata 35, tests-that-change 14 ... 0 failures"). The saveload gate now prints `cites 91, trace rows 66, errata 37, tests-that-change 23, ... 0 failures` (0 failures); the other three gates give the base counts (17, 2, 27 failures) as before, "3 failed: s4 s5 preset" as at base. So rc 1 is the stale expected line, not a failure; gate.sh is not mine to edit (outside the repo).
- Row 1 and rows 5-7 on 497b85f: rc 0 (logs final-*.txt). Rows 2-4 and 8-17, 19-23 were not re-run on 497b85f (the commit changes one xvfb test file).
- My own lints fixed on the way: clippy::manual_inspect (save_load.rs), an unused `mut` and an unused constant in tests.
- Left to CI: Windows (only clippy-win ran).

## What was built
- Model (refugium-view saveload): T32..T35 + Restore forms; `open_question`, `open_question_saved`, `open_question_back`, `close_and_open`; T8, T8c, T8c_RESTORE, `open_refusal` removed; `leave_start` keeps T20.
- GUI: SlOpenQuestionSaved/Unsaved (T32 | T33-T35, Save primary and default); the window's CloseQuestion has Save (default), Close without saving (amber), Go back and a message line; Save = the Save flow (Save dialog with no file; due save, end item, other screen's input saved as new item with a file) then close window / close and open; Go back from the Save dialog shows the question again; a failed save keeps the question with the failure text; nothing closes after a failed save. "Open saved work" first ends a running save and writes the due save. The question is out of the way while its Save runs, and the window close removes the open question.
- G8: a failed header Close shows the window's close question (failure in its message line); the inline button, `close-failed`, `close-without-saving` are gone.
- G2: `Modal` takes `cancel`, `focus-first`, `focus-last`; two sentinel FocusScopes hand Tab/Shift+Tab to the other end; every user (Save, Open, list, T22, T24, T30, close question, both open questions, the Create and Send export dialogs) focuses its default on show and maps Esc to its Go back / Not now. After T22 closes the list takes focus back.
- Spec: SL-4/5/6/9/10 text, TRACE rows renamed (`sl1_close_and_open`, `sl3_close_and_open_open_item`) and edited (`sl4_one_open_item`, `sl4_open_refused_restore_input`), SL-E35, SL-E36, SL-16, SL-17 (23 tests that change, the removed and the new tests listed), SL-18, SL-19.

## Tests that change / removed
Changed: save_file `slp1_open_refusal_rules`, `slp1_texts_match_spec`, `sl3_one_item_direct`, `s2_open_saved_work_with_input_and_no_item_is_t8c`, `slp4_view_one_open_item`, `slp4_view_open_refused_restore_input`; mr-gui `sl4_one_open_item`, `sl4_open_refused_restore_input`, `slp4_gui_failed_close_other_screen_save_again`, `create_close_question_unsaved`, `fold_r1_i2_close_question_on_every_route`, round_screens (`minted_example` and `refused_remint_on` press Not now; `round_screens_keyboard` takes a modal's own Tab cycle; `check_blocks` skips modal states), w38_xvfb `walk_to_minted`. Replaced: `sl1_open_refused_with_work` -> `sl1_close_and_open`, `sl3_t8c_with_open_item` -> `sl3_close_and_open_open_item`. Removed: `slp3_close_without_saving`, `s1_red_cws_not_during_autosave`, `s1_red_cws_button_stays_without_change` (the inline button they test is gone, G8).

## Points for the coordinator or Brian (no STOP: built as the words read)
1. G8, meaning: "when the header Close's save fails, G1's question asks". G1's question is the window's close question, so its "Save" ends with the window closing and its "Close without saving" closes the window, not just the item (the removed inline button ended only the item and kept the file open). Header Close failing therefore ends in a window close unless the holder presses Go back. If Brian wants "Close without saving" there to end only the item, that is a different button behaviour: say so.
2. The list (SlItemList) has no primary button: focus on show goes to its "Go back" (Esc target); Tab wraps Go back -> first row's Open. The brief gave no default for it. Change in save_dialog.slint if another is wanted.
3. Errata numbers: the architect called close-and-open SL-E34, but SL-E34 is the reopen fix's. Used SL-E35 (close-and-open) and SL-E36 (G1, G2, G3, G8).
4. The Save dialog's default is its Save button, which is disabled until a file is named (focus on a disabled button; Return does nothing then).
5. Not covered by a keyboard row: the Send PSBT export dialog (same Modal code as the Create export dialog, which is covered).
6. Model code kept but unused by the GUI: `SaveSession::close_without_saving_with` and `close_failed` (SL-E32's "save again" still uses `close_failed`); model tests still call the first.
7. The architect's report named "T28 / CLOSE_QUESTION": only the one CloseQuestion modal exists (T28 is unreachable since phase 5, SL-E19), so one row covers T15, T16 and the card-only text.

0 Critical, 3 Important (points 1-3, all decisions), 0 Minor tallied.
