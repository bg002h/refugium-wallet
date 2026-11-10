**⚠ STOP: three existing rows outside the plan lists were changed (see "STOP items" under P5); four sweep minors need a product decision (parked).**

# Build report: save/load v0 P4 + P5

(appended as I go; uncommitted)

## Baseline
- `static` at a436be7e: RESULT: 0 failure(s). No "spec fold before P4" DISP line present.

## P4
- RED b4988df (red P4 output in the commit), GREEN 154b45c (view crate), 8f63733 (mr-gui), c1393fd (sweep). `green-group P4`: RESULT: 0 failure(s) (rows 7 + 4 pass, 5 CHANGE tests pass, checker --after P4).
- SL-E14: SPEC_ui section 12.1 now says Restore "stores only the scan record ..., a Restore draft in the open save file when the holder saves ([SL-E14], SPEC_gui_save_load SL-10) and the remembered cookie files". The MANUAL SL-E14 P4 line is a bookkeeping line in the plan; this repo holds no mr-gui manual page naming it (not checked beyond grep of docs/).
- Visible judgement (plan STOP list item "an item's module, type or test name is not in Names"): the P4/P5 Names section has no entry for function signatures; I chose them. Names I chose that are not in Names:
  - texts: `T8B`, `T8C_RESTORE`, `T15_RESTORE`, `T16_RESTORE`
  - format: `KIND_CARD_TEXT`, `KIND_CARD_DIGEST`, `KIND_PLATE`, `KIND_SEAT_CHECK`, `KIND_STEP`
  - model: `SaveLine::OtherItem`; private `Shape`; `SaveSession::{item_on_restore, save_line_for, autosave_due_with, begin_save_with, begin_finish, press_open_with, open_item_with, press_close_with, finish_close_with, close_without_saving_with, is_due_with, save_failed}`; `SaveDialog::press_save_restore`; `OpenDialog::finish_with`; `close_question_with`
  - file/items: `OpenFile::convert`; `ITEM_KIND_RESTORE`, `ITEM_KIND_SETUP`; `restore_name_to_write`
  - restore: `RestoreModel::{to_draft, from_draft, from_setup, has_input, watching_set_id, clear}`
  - mr-gui: `RestoreHandle::{with_model_mut, watching_set_id, redraw}`, `CreateHandle::{attach_restore, route_changed}`, `save_load::attach_restore`
  - extra view tests `slp4_view_*` (three), named so the P4 view FILTER keeps 7 rows.
- Tentative decisions (the spec/plan does not say; each is reversible, listed for the architect):
  1. Both screens hold unsaved work at close: the Create form is asked (wording parked: saveload-spec-r1-m13).
  2. The header Save shows on Restore step 1 too.
  3. A Restore draft whose step is missing or outside 1..=6 refuses with T14.
  4. When both screens are due, Create saves first.
  5. A setup edit that clears all inputs still writes a (blank) Restore draft.
  6. A finished setup without a name record is listed as "Finished setup".
  7. Restore input with no item open counts as unsaved for the close question.
  8. Save on a screen whose item belongs to the other screen does nothing in the GUI (T8b shows).
- Follow-up sweep (saveload-p4 owner):
  - closed: p3-s2-m1, p3-s2-n2 (equivalents recorded), p3-s2-m2, p6p7-s2-m1/m2/m3 (already folded in c20392a, verified in the tree), p6p7-s2-m4, p6p7-s2-n1, architect-p6-cloudstorage-m1 (c1393fd); errata-fold gets a P4-part note.
  - parked with DISP lines (reason on each entry): p3-s1-m2, n1, n2, n3, n4; p3-s2-m3, m4, m5, n1; p6p7-s1-m1, m3 (A5b), n2; p6p7-s2-m5.
  - STOP items (product decision, parked to Brian): p3-s2-m6 (Delete variant of T20/T17b), p6p7-s1-m2 (stand-alone macOS OneDrive-<Org>), p6p7-s1-n1 (SL-13 "first 100 characters" wording). saveload-spec-r1-m13 stays parked on the wording review.
  - `saveload-draft-schema` was already closed by P1b (its Restore part is built by P4's GREEN; no change needed).

## P5
- RED 2224f6c; GREEN 038bd00 (view: Mint makes the finished setup, SL-11/D-17/D-18), 872b582 (GUI: T23/T24, no T28), 7f3d495 (STOP item below), 18a3883 (kill rows, SL-E11 wording, r3-m3/m4 closed), 5ebf5c5 (P4 kill rows).
- SL-E19 (ERRATA P5): the T28 branch of Close is gone: `close_card_question`, the `SlCloseCardQuestion` dialog, its props/callbacks and the `close_card` state are removed; the `T28` constant stays (the texts table row `slp1_texts_match_spec` still checks it). SL-E11 (SPEC_ui ~line 4918) now reads as SPEC_gui_save_load SL-11. The manual lines (MANUAL SL-E11 P5) have no verbatim check; "read by the phase review".
- Follow-up sweep (saveload-p5 owner): saveload-spec-r3-m3 and r3-m4 closed (038bd00, 872b582).
- Names I chose (Names has no signatures): `Shape::SetupCreate`; `Action::{FinishCreate, AddSetup}`; `First::Setup`; `SaveSession::{begin_minted, mint_warning, note_create, mint_question, mint_not_now}`; private `card_held`, `setup_work`; `SaveDialog::press_save_create`; `items::setup_records`; `KIND_KIT_NOTES = 0x0009` (in `KNOWN_KINDS`); texts `T23`, `T24`; Slint `SlMintQuestion` (ids `mint-save`, `mint-not-now`), bridge props `mint-warning`, `mint-question`, callbacks `mint-save`, `mint-not-now`; GUI `on_mint_save`, `on_mint_not_now`.
- Tentative decisions (spec/plan silent; each reversible):
  1. Card-text record 0x0004 joins the card strings with "\n".
  2. T23 shows whenever Mint is displayed with no file open (an amber line above the buttons).
  3. `on_mint_save` clears the offer before it opens the Save dialog.
  4. The setup key is the records' bytes plus the Mint count, so a later Mint of an identical card is a second finished setup (SL-11 "A later Mint makes a second finished setup"); the plan's two digest `assert_ne!` lines in `sl5_change_after_mint_new_item` are therefore not in the tests (a name change leaves the card, so the digests are equal; they were removed, not weakened).
  5. A Minted card held in the open file (kit notes included, no failed save) counts as saved for the close question; any other Minted card keeps CLOSE_QUESTION (file open) or T16 (no file / Restore item open).
- ⚠ STOP items (existing rows not in any "Earlier rows it changes" list, broken by P5 as the spec reads; each changed minimally, isolated in commits 7f3d495 and the `GREEN P5: STOP items` commit after it, revertable; the coordinator or architect rules, and the plan's change list wants these names added):
  1. `slp1_gui_export_refuses_open_file` (mr-gui save_load_behaviour): the file now holds the finished setup after the first save, so (a) it compares the file's bytes before/after the refused export instead of `file_draft` (7f3d495), and (b) its last assertion expected the close question (CLOSE_QUESTION) after request_close; with the card held in the file Close asks nothing and the window closes, so it now asserts `!is_visible()` and no close-question label.
  2. `walk1_n3_text_clear_of_buttons` and `round_screens_keyboard` (mr-gui round_screens, both via `tour`): with no file open, the tour's Mint now shows T24 (SL-11), which overlapped the page and put its Save/Not now in the save dialog's focus ring. `tour` now visits "Create, the Mint question dialog" (a dialog name, which both tests already skip or treat as over the page) and presses "Not now" before "Create step 4, Minted". The tour's other visits are unchanged.
- Parked product-decision items (sweep): p3-s2-m6, p6p7-s1-m2, p6p7-s1-n1, spec-r1-m13 (see the P4 section).

## Mutation gates
- P4 gate (head 05a3254, base a436be7, 176 mutants in pass 1, then pass 2 against the workspace): caught 172, MISSED 4, unviable 0. Missed: `is_due_with -> true`, `save_failed -> true`, `begin_finish` `||` to `&&` (model.rs:887), `close_question_with` delete `!` (model.rs:1424). Killed by three view rows in `GREEN P4` commit 5ebf5c5 (`mut_p4_due_and_failed_on_either_screen`, `mut_p4_saved_restore_item_is_not_unsaved_work`, `mut_p4_failed_finish_is_not_retried_at_once`). The `running` half of `begin_finish`'s `||` is equivalent (`start` returns None once the file is taken), the `tried` half is what the row pins.
- Combined P4+P5 gate on the final head (base a436be7, files: saveload/{model,items,file,format,texts}.rs, restore/{draft,mod}.rs): 226 mutants, caught 181, MISSED 0, timeout 0, unviable 45 (wall clock 22 min). So no equivalent mutant needs listing.
- `mut_p5_*` rows added in 18a3883: texts vs spec, mint_warning/note_create/mint_question/mint_not_now flows, D-17 and D-18, begin_minted guards, SL-7 retry, close question for a held and a changed card, press_save_create.

## Final gates (head 4a864f88014b6b08435c5bc889d8c1816509344e, main a436be7e, origin/main unmoved)
- static: RESULT: 0 failure(s)
- green-group P4: RESULT: 0 failure(s)
- green-group P5: RESULT: 0 failure(s)
- fmt ok; clippy workspace and mr-gui `--features sitting` (`-D warnings`) ok; nextest --workspace --all-targets 1028 passed; nextest mr-gui --features sitting 323 passed; doc tests ok; ci/code-docs-check.sh ok; check-unwrap-deny ok. Not run locally: the Windows-target clippy and nextest, the xvfb job. rustdoc (not a CI gate) lists errors (68 location lines) in files this branch does not touch (refugium-node reply.rs, app.rs, balance/mod.rs, ...); none in saveload, restore/draft or mr-gui.
- Clippy findings fixed on the way (my own): a duplicated `dead_code` allow on `mod watch_support` (P4 commit), an `as u16` cast in a P5 row.
- Papercuts logged in /scratch/code/papercuts.md (four rows).
- PR #102 (draft) body updated; nothing merged, tagged or undrafted.
- The gate script appended rows to reports/mutation-gate-runs.tsv in the coordinator repo (left uncommitted there).

Counts: 3 STOP (existing rows changed), 4 parked product items, 0 Critical, 0 Important; mutation 226 mutants 181 caught / 0 missed / 45 unviable.
