**⚠ 7 Important (I-1 to I-7), 0 Critical: P3's text pins, Close-without-saving clearing, new-item kind, the T8c input leg, the failed-Delete screen, the list row lines/button names and a hard-gate survivor each have a test gap; every fix text below was run.**

# Whole-diff review s2: save/load v0 P3 (tests-can-fail, mutation survivors) — Sonnet, HIGH

Target head 8e0286a (diff f9019619..8e0286a). Scratch copies: /scratch/cache/whole-diff-saveload-p3-s2/wt (view) and wt2 (gui), own target dirs. Baseline view suite in the copy: 609 passed, 1 skipped (own run, `cargo nextest run --locked -j 8 -p refugium-view`).

## Method
Planted each fault as a scratch edit (tools/mut.py: replace exactly one site, run, revert), ran the whole refugium-view `save_file` binary. 36 view faults + 3 text constants (V1..V36 below), then V39 and V44 (I-3, I-4), 13 mr-gui screen faults (G-table) and the gate's survivors. This is a first-round review: there is no earlier fix commit, so 0 of the C/I/M/N below come from a fold. With the five view kill tests (Appendix A) appended, `cargo nextest run --locked -j 8 -p refugium-view --test save_file` gives `108 tests run: 108 passed`.

## View-crate fault table (FAIL = some test fails, named)
- V1 wrong row deleted: FAIL sl3_delete_draft
- V2 failed Delete drops the row: FAIL sl3_delete_draft
- V3 T20 on Delete does not close the list: FAIL sl3_delete_draft
- V4 failed Delete shows no text: FAIL sl3_delete_draft
- V5 close_failed not cleared in start(): PASS (survivor; see M-1)
- V6 not cleared at item end: FAIL sl3_close_save_fails
- V7 not cleared in close() (Go back): PASS (unreachable, see M-1)
- V8 set after a successful Close: FAIL sl3_close_save_fails
- V9 set though T20 closed the file: PASS in the view suite (see I-2)
- V10 not cleared by finish_save: PASS (finish_save clears; start() clears too, redundant pair)
- V11/V12 T8 and T8c swapped: FAIL slp1_open_refusal_rules (an earlier changed test; no P3 row catches it by name, but the changed row does)
- V13 press_open: one-row list becomes no list: FAIL sl3_one_item_direct, slp3_empty_list_after_last_delete
- V14 Open dialog always lists / V15 never 1-row: FAIL (several)
- V16..V18 date offset dropped / taken at now / sign flipped: FAIL slp3_list_local_time (V17 only that one), slp3_name_made_at_list
- V19..V21 name date from now / nameless from now / UTC: FAIL slp3_name_follows_entry, slp3_name_made_at_list
- V22 kind-9 gate removed: P3 row slp3_unopenable_items_hidden PASSES (its k9 item holds no draft record); the earlier slp1_open_first_create_item FAILS, so the suite kills it (M-2)
- V23..V28 label texts "Last saved", "Step n: title", "Create draft", deletable false, name tier 2, Delete leaving other records: FAIL (sl3_list, slp3_list_local_time, sl3_delete_draft, slp3_item_names ...)
- V29..V31 Close not ending / ending on failure / Close-without-saving no-op: FAIL
- V32 delete while running: equivalent (start() takes the file, None while a job holds it)
- V33 T22 filled with wrong field: FAIL sl3_delete_draft
- V34 T28 gate ignoring file open: PASS, equivalent in P3 (only header_close calls it, and Close shows only with a file open)
- V35 leave_start keeps T20: FAIL sl3_delete_draft
- V36 open_item keeps list_message: PASS (see M-3)
- Text constants T22 ("cannot" -> "can not"), T28, T8c (one word each): ALL PASS, nothing pins them (I-1)

(Correction to the table above: my harness capped its printed output, so for V1-V36 an `EXIT 100` means "killed", the test names listed are the ones that showed; `EXIT 0` means a true survivor. Survivors in the P3 view tests: V5, V7, V9, V10, V32, V34, V36, the three text constants, and from a third batch V39 and V44, below.)

## Findings

### I-1 (Important) T8c, T22 and T28 are in no text-pin test; a changed word passes every test
`crates/refugium-view/tests/save_file.rs:3395-3430` (`slp1_texts_match_spec`) lists T1..T21 and T29 only. Every P3 test compares against `texts::T8C`, `texts::T22`, `texts::T28` themselves (save_file.rs:2807, 4212; mr-gui tests via `texts::fill(texts::T22, ..)`, `has_label(&app, texts::T28)`), so the constant is compared with itself. Planted: `texts.rs` T22 "This cannot be undone." -> "This can not be undone."; T28 "saved anywhere." -> "kept anywhere."; T8c "beside Save." -> "next to Save." Each: full refugium-view suite EXIT 0, all green. Grep confirms the three strings occur in no other test. These are the three texts the user reads when told what to press (T8c is advice).
Fix: in `slp1_texts_match_spec` add after `("T29", T29),`:
```
        ("T8c", T8C),
        ("T22", T22),
        ("T28", T28),
```
RED/GREEN as run: with the three lines, `cargo nextest run --locked -p refugium-view --test save_file slp1_texts_match_spec` PASSes on the head; on each planted word it FAILs, e.g. `T22: code "Delete draft '<name>'? This can not be undone.", spec "Delete draft '<name>'? This cannot be undone."` (T28: `...not kept anywhere.` vs `...not saved anywhere.`; T8c: `...press Close next to Save.` vs `...beside Save.`).

### I-2 (Important) P3's "Close without saving goes away at any later save" is not pinned at save start (V5), and the T20 case is not pinned (V9)
`model.rs:start()` (`self.close_failed = false;`, SaveSession::start) can be deleted and all P3 tests pass (V5, EXIT 0): `finish_save` clears it again, so only the in-flight window differs. In that window the button stays on screen while the save job holds the file; pressing it runs `end_item` (item None, Create fresh) and then `finish_save` sets `self.item = Some(id)` and `last_written = Some(old draft)`, i.e. the item silently reopens under a fresh Create. SL-E24: "any later save ... take it away". Separately V9 (`self.close_failed = true` where the Close's save found the file changed, so the file is closed and `close_without_saving` has nothing to keep open) also passes everywhere; the spec is silent on T20 for this button, the code chose "no button", and nothing pins that choice.
Kill tests (both appended as printed, run on the head GREEN, on each mutant RED), in `crates/refugium-view/tests/save_file.rs`: `s2_close_without_saving_goes_when_a_save_starts` (V5: `assertion failed: "the button is still shown while the later save runs"`) and `s2_close_whose_save_finds_the_file_changed_shows_no_button` (V9: `"a button for a file that is gone"`). Full text of all four kill tests is in the appendix of this report.

### I-3 (Important) New item after Close is written with a wrong item kind and nothing notices (V39)
`model.rs` SaveJob::run `Action::Add => file.add_item(ITEM_KIND_CREATE, ...)`. Changing the kind to 2 passes the whole view suite (EXIT 0) and the P3 gui rows: `slp3_begin_save_gates` and `sl3_close_new_item` only count items (`len() == 2`). An item of the wrong kind is neither listed nor opened by `items::rows` (kind filter), so the holder's second piece of work vanishes from the file's list and a file of such items gives T14.
Kill test `s2_new_item_after_close_is_a_create_draft_item` (appendix): RED on V39 (`a Create draft item is kind 1`), GREEN on head.

### I-4 (Important) `press_open`'s "Create has input" leg of T8c is untested (V44)
`model.rs` SaveSession::press_open `if self.item.is_some() || create.has_input() { T8C }` (the plan, P3 press_open bullet, names the leg). With `|| create.has_input()` removed the whole view suite passes (EXIT 0). The case is real: after Close, Create gets input while the file has no open item until the first autosave lands (2 s) or for as long as every write fails (read-only folder). Without the leg, "Open saved work" shows the list over Create's unsaved input and an Open on a row replaces it (`open_item` -> `create.from_draft`): unsaved work lost.
Kill test `s2_open_saved_work_with_input_and_no_item_is_t8c` (appendix): RED on the mutant (`a list over Create's unsaved input`), GREEN on head. (The mr-gui row `sl3_t8c_with_open_item` does not reach it either: its "file and no item" case has an empty Create.)

### I-5 (Important) mr-gui: a failed Delete's text above the list, and T20 after Delete, are never checked on the screen
`crates/mr-gui/tests/save_load_behaviour.rs` has no test with a failing Delete (`grep -n "list_message\|list-message\|fail_write" ` shows `fail_write` used only by `slp3_close_without_saving`, and nothing reads `get_list_message`). Plant G1: delete the Slint line `if SaveLoadBridge.list-message != "": Text {...}` (`crates/mr-gui/ui/round/save_dialog.slint:223`) -> `cargo nextest run -p mr-gui --test save_load_behaviour` EXIT 0, 23 passed. SL-9 / SL-E24a (Brian 2026-11-09): "the failure's text shows above the list's rows" and, for T20, "the list closes, with T20 on the start screen" are two screen behaviours whose only tests are on the model (`sl3_delete_draft`). G4 (see the table below) plants the T20 half.
Fix: add to `save_load_behaviour.rs` a test `slp3_gui_failed_delete` (RED row to be added to the plan table P3 as a gui row and to the coverage TSV beside `sl3_delete_draft`): open `two.dat`, `knobs.fail_write.store(true, ..)`, press the first row's Delete and `SlDeleteQuestion::delete-confirm`, `settle`; assert `list_rows == 2`, `has_label(&app, &T17-filled text)` (text starts with "Refugium could not write ") and `get_list_message()` non-empty; then change the file under it (flip a byte of the file as `sl3_delete_draft` does), Delete again, `settle`, assert `!get_list_open()`, `has_label(&app, T20 filled with "two.dat")` on the start screen.
Run as printed (full test text in Appendix B, named `slp3_gui_failed_delete`; command `nix develop .# -c cargo nextest run --locked -j 8 -p mr-gui --test save_load_behaviour slp3_gui_failed_delete`): GREEN on the head (1 passed); RED on G1 (list-message line removed: `FAIL slp3_gui_failed_delete`, EXIT 100) and RED on G4 (T20 not shown on the start screen: `FAIL`, EXIT 100).

### I-6 (Important) mr-gui: the list row's kind, step and "Last saved" lines, and the names of the list's and Close-without-saving's buttons, are never checked on the screen
`slp3_gui_list_screen` (`crates/mr-gui/tests/save_load_behaviour.rs:953`) checks each row's name only (`has_label(&app, name)`); the buttons are found by id (`SlItemList::item-open`, `item-delete`, `StartFlowHeader::close-without-saving`), never by label. SL-9 says a row shows "its name, its kind (...), for a draft the saved step ("Step <n>: <title>"), and "Last saved <date> <time>"" and names the buttons "Open", "Delete", "Go back"; SL-E24 names "Close without saving". The model side is pinned (`sl3_list`, `slp3_list_local_time`); the Slint side is not. Planted in the real `.slint` (each: whole `save_load_behaviour` binary, EXIT 0, all 23 pass):
- G11 `save_dialog.slint:227` `Text { text: row.kind; ... }` deleted.
- G12 the `if row.step != "": Text { text: row.step; ...}` line deleted.
- G13 the `Text { text: row.last-saved; ...}` line deleted.
- G8 the row's `item-delete` button `label: "Delete"` -> `"Remove"`.
- G2 `shell.slint` `label: "Close without saving"` -> `"Discard"`.
Why it matters beyond wording: two items made the same day carry the same made name ("Build my own, started 2026-11-07"), so the step and "Last saved" lines are the only thing that tells one row from another; a build that drew only the name would pass every test and show the holder two identical rows. A button relabelled "Remove" or "Discard" is an unannounced rename of a destructive control.
Fix (both run as printed; full text of the new test in Appendix C): append `slp3_gui_list_row_lines` to `save_load_behaviour.rs`, and in `slp3_close_without_saving`, after `assert_eq!(button(&app), 1, "no Close without saving");` add
```
    assert!(
        has_label(&app, "Close without saving"),
        "the button is not named as SL-E24 names it"
    );
```
Run: `nix develop .# -c cargo nextest run --locked -j 8 -p mr-gui --test save_load_behaviour slp3_gui_list_row_lines slp3_close_without_saving`.
Observed: GREEN on the head (`1 test run: 1 passed` for `slp3_gui_list_row_lines`); RED on G11 (`FAIL slp3_gui_list_row_lines`, EXIT 100), RED on G12 (EXIT 100), RED on G13 (EXIT 100), RED on G8 (`FAIL slp3_gui_list_row_lines`, EXIT 100). G2: see the table below for `slp3_close_without_saving`.
Plan/TSV: add `slp3_gui_list_row_lines` to the P3 GUI rows and to the SL-9 "The list" TSV row, and `slp3_gui_failed_delete` to the "Delete" row and the SL-E24a row.

### I-7 (Important) Hard-gate survivor: `write_tmp`'s `remove_left_over` for app-data's `last-save-path.tmp` (`file.rs:348:25`) has no test; the SL-E22 rule it implements can be deleted
Gate (retry-p2 of the hard gate, `retry-p2/mutants.out/missed.txt`): `crates/refugium-view/src/saveload/file.rs:348:25: replace match guard remove_left_over with false in write_tmp` MISSED (its partner `with true` is caught). The retry ran the workspace tests (`--test-workspace=true`), so no test in the workspace kills it. Hand-applied as `Ok(true) if remove_left_over => svc` -> `Ok(true) if false => svc` below. SL-E22 (spec errata, architect cross-feature I-1): "only app-data's `last-save-path` still removes a `.tmp` it left." Only `last::write` passes `true` (`last.rs:49`); `slp2_last_file_written_atomic` and `sl2_last_file` never leave a `last-save-path.tmp` behind, and `slp1_tmp_left_over_refused` covers the save-file side (`false`). With the rule gone, one crash between the tmp's create and rename leaves a stale `last-save-path.tmp` that every later last-file write finds "in the way": `write` then treats the record as not kept, removes the old `last-save-path` line (the `!kept` branch), and the Open dialog never starts at the last file again (SL-8) until the holder deletes a hidden file in the app-data folder. The failure is quiet (no text), which is why a test is the only guard.
Kill test (full text in Appendix A): `s2_stale_last_save_path_tmp_is_removed_and_the_record_written`. Run as printed: `cargo nextest run --locked -j 8 -p refugium-view --test save_file s2_stale_last_save_path_tmp`. Observed: on the head `PASS ... 1 test run: 1 passed`; on the mutant `FAIL ... s2_stale_last_save_path_tmp_is_removed_and_the_record_written`, `1 test run: 0 passed, 1 failed`, EXIT 100 (`a stale .tmp stopped the last-file record`).

### mr-gui screen faults (hand-planted in the real `.slint` / `save_load.rs`; whole `save_load_behaviour` binary on the head's tests, 23 pass on the head; EXIT 100 = killed, EXIT 0 = survived)
| id | fault | head's tests | with the new tests |
|---|---|---|---|
| G1 | `list-message` Text line deleted (`save_dialog.slint:223`) | survived | killed by `slp3_gui_failed_delete` (I-5) |
| G4 | T20 after Delete not bridged to the start screen (`save_load.rs` `after_refresh`) | survived | killed by `slp3_gui_failed_delete` (I-5) |
| G8 | list `item-delete` label "Delete" -> "Remove" | survived | killed by `slp3_gui_list_row_lines` (I-6) |
| G11 | row kind Text deleted | survived | killed by `slp3_gui_list_row_lines` (I-6) |
| G12 | row step Text deleted | survived | killed by `slp3_gui_list_row_lines` (I-6) |
| G13 | row "Last saved" Text deleted | survived | killed by `slp3_gui_list_row_lines` (I-6) |
| G2 | `close-without-saving` label -> "Discard" | survived | killed by the added assert in `slp3_close_without_saving` (I-6): `1 test run: 0 passed, 1 failed`, EXIT 100 |
| G14 | T22 emphasis swapped (Delete primary, Go back amber) | survived | not killable through the accessibility tree; see M-5 |
| G3 | `close-without-saving-shown: true` | killed (`slp3_close_without_saving`) | |
| G6 | header Close shown with no file (`close-shown: true`) | killed | |
| G16 | `header_close` skips the T28 question | killed | |
| G17 | `close_without_saving` stays on the screen | killed | |
| GM1-GM4 | pass-1 misses `close_card_question -> None` / `&& -> \|\|` / `Some("")` / `Some("xyzzy")` | killed by mr-gui (EXIT 100 each) | |

### Mutation gate (hard gate, out dir /scratch/cache/mutation-gate/wt-f675022b, gate worktree f675022; summary.txt present)
`summary.txt`: `caught 134, MISSED 2, timeout 0, unviable 0 (pass 1 exit 3)`; `SIGKILL retry: 24 mutants were killed during the build and re-run once; still killed afterwards: 0`; wall clock 118 min. (Pass 1 alone had 96 caught, 21 timeout, 14 unviable, 5 missed; pass 2 and the SIGKILL retry settled them.) The gate's command line has `--exclude crates/mr-gui/**`, so no `mr-gui` mutant is in it; my G-series above covers that side by hand. The 2 missed (`mutants.out/missed.txt`):
- `file.rs:23:9 Clock::utc_offset_secs -> i32 with 0`: **equivalent**. The trait's default body is `let _ = at_secs; 0` (`file.rs:22-25`), so the mutant is the same function; the `1` and `-1` variants and the `SystemClock` override mutant are caught.
- `file.rs:348:25 match guard remove_left_over -> false in write_tmp`: **not equivalent**, graded I-7 above with its kill test and the RED row run on the mutant.
Pass 1's five view-only misses of `model.rs:885` `close_card_question` (`-> None`, `Some("")`, `Some("xyzzy")`, `&& -> ||`) were killed in pass 2 by the workspace (mr-gui) tests; hand-applied by me as GM1 to GM4: all four EXIT 100 on the head's tests (`save_load_behaviour`).

## Minors and Nits
- M-1 V5 is I-2; V7 (`close()` clearing `close_failed`) and V10 (`finish_save` clearing it) are redundant with the clears in `end_item` and `start()`, so no test can see them alone: equivalent pairs, no action.
- M-2 `slp3_unopenable_items_hidden` does not kill removal of the item-kind gate (V22): its kind-9 item holds no draft record, so `loaded_draft` would drop it anyway; only the earlier `slp1_open_first_create_item` kills it. Give the kind-9 item a Create draft record so the P3 row names its own behaviour.
- M-3 V36 (`open_item` keeping `list_message`) passes in the view crate; through mr-gui it is invisible because `on_left_start` calls `leave_start`, which clears it once the list is gone. Model-level, unpinned, no user effect today.
- M-4 Coverage TSV: the SL-16 SL-E24a row (`PLAN_gui_save_load_v0-coverage.tsv:124`) lists `slp3_close_without_saving,sl3_t8c_with_open_item,sl3_delete_draft`; the one-row-list-from-"Open saved work" sentence has `sl3_one_item_direct` only on the SL-9 "The list" row, and the failed-Delete-on-screen halves (row stays, text above the list, T20 on the start screen) have no mr-gui unit until `slp3_gui_failed_delete` (I-5) exists. SL-9 itself has a row for each of its five paragraphs (lines 67-71) and SL-E24 has `slp3_close_without_saving`; the screen halves are covered once the I-5 and I-6 tests are added to those rows.
- M-5 The T22 button emphasis ("Delete" amber, "Go back" default) is not reachable through the accessibility tree; G14 (emphasis swapped) passes. Pin with a Slint property read if a hook exists, else leave to the manual walk.
- M-6 Advice lens: after a failed Delete, T20 ("... Save again to save your work in a new file.") is shown on the start screen with the list closed, and T17b ("... then save again.") above the list; neither screen has a Save control or open work, so the instruction cannot be followed literally. The spec binds the §SL-7 texts (SL-E24a), the path fails closed (nothing is written or lost), and it needs two unusual conditions (a Delete whose save finds the file changed or `.tmp` taken, and a holder who follows "save again" literally). Spec decision: either a Delete variant of T20/T17b or a one-line note in SL-E24a.
- N-1 My kill tests carry an `s2_` prefix; rename to the plan's `slp3_` names when folding and add their names to the P3 RED table.
- N-2 V32 (delete while a job runs) and V34 (T28 gate ignoring file open) are equivalent in P3: `start()` takes the file, and only `header_close` calls `close_card_question`, which the shell shows only with a file open.

## Appendix A: view kill tests (append to crates/refugium-view/tests/save_file.rs; each run GREEN on the head and RED on the named mutant)
```rust

#[test]
fn s2_close_without_saving_goes_when_a_save_starts() {
    // SL-E24: any later save takes the button away at once (not only when it ends).
    let dir = scratch("s2-cws-start");
    let ops = TestOps::new();
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
    let path = dir.join("cws.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    ops.fail_at(Some(Fail::Write));
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("a save is due");
    };
    assert!(!session.finish_close(job.run(), &mut create));
    assert!(session.close_failed());
    let job = session.begin_save(create.to_draft()).unwrap();
    assert!(
        !session.close_failed(),
        "the button is still shown while the later save runs"
    );
    session.finish_save(job.run());
    session.close();
}

#[test]
fn s2_close_whose_save_finds_the_file_changed_shows_no_button() {
    // The T20 file is closed: nothing is left for "Close without saving" to keep open.
    let dir = scratch("s2-cws-t20");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("t20.dat");
    let mut create = owner_heir();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    create.set_sibling_tick(false);
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] ^= 0xff;
    fs::write(&path, &bytes).unwrap();
    let Closing::Save(job) = session.press_close(&mut create) else {
        panic!("a save is due");
    };
    assert!(!session.finish_close(job.run(), &mut create));
    assert!(!session.is_open());
    assert!(!session.close_failed(), "a button for a file that is gone");
    let t20 = texts::fill(texts::T20, &[("file name", "t20.dat")]);
    assert_eq!(session.save_line(true), SaveLine::Changed(t20));
}

#[test]
fn s2_new_item_after_close_is_a_create_draft_item() {
    // SL-9: Create after Close is a new item of the open file; it must be one this build lists.
    let dir = scratch("s2-new-kind");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("newkind.dat");
    file_of(&svc, &path, vec![c_item(1, 5, &owner_heir(), None)]);
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert!(matches!(session.press_close(&mut create), Closing::Ended));
    assert!(create.choose_build_my_own());
    let add = session.begin_save(create.to_draft()).expect("a change adds");
    session.finish_save(add.run());
    session.close();
    assert_eq!(peek(&svc, &path)[1].kind, 1, "a Create draft item is kind 1");
    assert_eq!(list_of(&svc, &path).len(), 2, "the new item is listed");
}

#[test]
fn s2_open_saved_work_with_input_and_no_item_is_t8c() {
    // SL-9 / plan P3: a file open, no item open, but Create holds input (a new item not yet
    // saved, e.g. while writes fail): the list must not open over that input.
    let dir = scratch("s2-t8c-input");
    let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), Arc::new(StdOps));
    let path = dir.join("t8c.dat");
    file_of(
        &svc,
        &path,
        vec![c_item(1, 5, &owner_heir(), None), c_item(2, 6, &example(), None)],
    );
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "{:?}", d.message());
    // The list shows; open one row and close it, so a file is open with no item.
    assert!(session.open_item(0, &mut create));
    assert!(matches!(session.press_close(&mut create), Closing::Ended));
    assert!(create.choose_build_my_own());
    assert!(create.has_input());
    assert!(!session.item_open());
    assert!(session.press_open(&svc, &create).is_none());
    assert_eq!(session.open_refusal(), Some(texts::T8C));
    assert_eq!(session.list(), None, "a list over Create's unsaved input");
    session.close();
}
```

### Appendix A, test 5 (for I-7)
```rust
#[test]
fn s2_stale_last_save_path_tmp_is_removed_and_the_record_written() {
    // SL-E22: only app-data's last-save-path removes a .tmp it left (a crash between create and rename).
    let dir = scratch("s2-last-tmp");
    let svc = p1b_services(&dir, Journal::new());
    let last = app_dir(&svc).join("last-save-path");
    let tmp = app_dir(&svc).join("last-save-path.tmp");
    fs::create_dir_all(app_dir(&svc)).unwrap();
    fs::write(&tmp, b"left by a crash").unwrap();
    let a = dir.join("a.dat");
    save_closed(&svc, &a);
    assert_eq!(
        fs::read_to_string(&last).unwrap(),
        format!("{}\n", text_of(&a)),
        "a stale .tmp stopped the last-file record"
    );
    assert!(!tmp.exists(), "the stale .tmp was left");
}
```

## Appendix B: mr-gui test for I-5 (append to crates/mr-gui/tests/save_load_behaviour.rs; GREEN on the head, RED on G1 and G4)
```rust

#[test]
fn slp3_gui_failed_delete() {
    // SL-9 / SL-E24a: a failed Delete keeps its row and shows its text above the list; when
    // the file changed underneath, the list closes and T20 shows on the start screen.
    let dir = root("p3_failed_delete");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    let b = app.global::<SaveLoadBridge>();
    knobs.fail_write.store(true, Ordering::SeqCst);
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    settle(&app);
    assert!(b.get_list_open());
    assert_eq!(list_rows(&app), 2, "the row stays");
    let shown = b.get_list_message().to_string();
    assert!(shown.starts_with("Refugium could not write "), "{shown:?}");
    assert!(has_label(&app, &shown), "the failure is not shown above the list");
    knobs.fail_write.store(false, Ordering::SeqCst);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[0] ^= 0xff;
    std::fs::write(&path, &bytes).unwrap();
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    settle(&app);
    assert!(!b.get_list_open(), "the list stayed over a changed file");
    let t20 = texts::fill(texts::T20, &[("file name", "two.dat")]);
    assert!(has_label(&app, &t20), "no T20 on the start screen");
    assert!(!lock_held(&dir, &path), "the lock is held");
}
```

## Appendix C: mr-gui test for I-6 (append to crates/mr-gui/tests/save_load_behaviour.rs; GREEN on the head, RED on G8, G11, G12, G13)
```rust

#[test]
fn slp3_gui_list_row_lines() {
    // SL-9: each row shows its name, kind, saved step and "Last saved <date> <time>" on the screen.
    use slint::Model;
    let dir = root("p3_list_lines");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    let b = app.global::<SaveLoadBridge>();
    assert!(b.get_list_open(), "no list");
    let rows = b.get_list_rows();
    assert_eq!(rows.row_count(), 2);
    for i in 0..rows.row_count() {
        let row = rows.row_data(i).unwrap();
        assert!(row.step.starts_with("Step "), "{:?}", row.step);
        assert!(has_label(&app, row.kind.as_str()), "no kind line {:?}", row.kind);
        assert!(has_label(&app, row.step.as_str()), "no step line {:?}", row.step);
        assert!(has_label(&app, row.last_saved.as_str()), "no time line {:?}", row.last_saved);
    }
    // The test clock reads 1000 s past the epoch, and the services' offset is 0.
    assert!(has_label(&app, "Create draft"));
    assert!(has_label(&app, "Last saved 1970-01-01 00:16"));
    // The buttons are named as the spec names them (SL-9).
    for label in ["Open", "Delete", "Go back"] {
        assert!(has_label(&app, label), "no {label:?} button");
    }
}
```

0 / 7 / 6 / 2   (C / I / M / N)
