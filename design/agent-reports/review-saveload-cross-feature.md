**⚠ 2 Important (I-1: a save removes a holder's file at `<open file>.tmp`; I-2: an export's Replace onto the open save file, then close, drops the Create draft with no question). Both carry a STOP for an owner decision.**

# Review: save/load cross-feature (Opus 5.5, effort high)

Target: bg002h/refugium-wallet main at 311fbeda4ec56788f1bd0abadd3d79b29a05031a.
Worktree: /scratch/cache/review-saveload-xfeature/wt (detached). Not a re-review (first round on this question).

## Findings (appended as found)

### Working notes (inventory, before findings)

Writers that touch the file system at 311fbeda (grep of fs::write/File::create/OpenOptions/rename/remove_file over crates/*/src):
- save/load: `file.rs` (save file, `<f>.tmp`, `<f>.lock`), `last.rs` (`last-save-path`, `.tmp`), `model.rs` (`create_dir_all` of app-data).
- scan record: `restore/scan_record.rs` (`scan-records`, `scan-records.tmp`, `scan-records.lock`) in app-data.
- cookie list: `refugium-node/src/remembered.rs` (`cookie-paths`, `cookie-paths.tmp`) in app-data.
- exports, any holder-typed path, `path.exists()` then `std::fs::write` (truncate, follows links): Create card text `create/mod.rs:4139` (`CreateModel::save`), kit notes `create/mod.rs:4050` (`save_kit`), Send PSBT `send/mod.rs:760` (`SendModel::save`).
- shapes file: `create/run.rs:91` (`refugium-shapes-<pid>-<n>.txt` in the OS temp dir, create_new, removed after the call).
- screenshot mode: `mr-gui/src/screenshot.rs:74` (`<name>@<scale>x.png` in the `--screenshot` dir; dev mode).
No code enumerates or cleans a folder (no read_dir anywhere in crates/*/src).

### I-1 (Important). A save deletes any regular file at `<open file>.tmp`, but Open accepts `.tmp` names and Create's and Send's exports write any name: a holder's saved work or saved card text is removed with no message

**Where.** `crates/refugium-view/src/saveload/file.rs:308-319` (`write_tmp`: `Ok(true) => remove(tmp) ... create(tmp)`), called by `OpenFile::create` (file.rs:411-415) and `OpenFile::save` (file.rs:578-582). The ruling it implements is architect-saveload-whole-diff-r1.md Q1 / spec SL-E20 (SPEC_gui_save_load_v0.md:129), whose stated premise is: "T6b and SL-E9 already reserve `<name>.tmp` as Refugium's own name ... The lock guarantees that no other Refugium writer is using that name ... so a regular leftover is stale and removing it loses nothing." Across features that premise is false:
- T6b is checked only by the Save dialog (`model.rs:249`, `is_reserved`). `OpenDialog::press_open` (model.rs:407-450) has no name check, so `w.dat.tmp` opens as a working save file; its lock is `w.dat.tmp.lock`, not `w.dat.lock`, so `w.dat`'s lock does not cover it.
- Create's "Save as text file..." (`CreateModel::save`, create/mod.rs:4129-4150), the kit notes (`save_kit`, create/mod.rs:4039-4060) and Send's PSBT (`SendModel::save`, send/mod.rs:746-772) write any holder-typed path with `std::fs::write`, with no reserved-name check and no lock.

**What the holder has / does / gets.**
(a) Card text: a save file `work.dat` open (autosave on). After Mint they "Save as text file..." and type `work.dat.tmp` (no file there, so no Replace question; "Saved to ..."; the close question for the card is disarmed). The next autosave of `work.dat` removes `work.dat.tmp`. The card text is gone, nothing is shown, and closing asks nothing about the card.
(b) Crash recovery: a save of `w.dat` cut off after its flush leaves a whole `w.dat.tmp` (newer than `w.dat`). The holder opens `w.dat.tmp` (Open accepts it), works, autosave writes there. Later (same session in another window, or any later session) `w.dat` is opened or saved: its save removes `w.dat.tmp` and the work saved in it. With two windows, window B is also told "Autosave is on: w.dat.tmp" until its next save hits T20; if B makes no further change, its close asks nothing.
Unusual conditions: (a) one (a `.tmp` export name equal to the open file's name plus `.tmp`); (b) a crash mid-save plus opening the leftover. Data loss, so it stays Important however rare (brief rule).

**RED (run on 311fbeda; tests added in a scratch worktree /scratch/cache/review-saveload-xfeature/wt-red, patch /scratch/cache/review-saveload-xfeature/red-tests-I1.diff).**
Command: `PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/review-saveload-xfeature/target-red cargo nextest run --locked -p refugium-view --test save_file --test create_round -E 'test(/^xf_/)'`
```
        FAIL [   0.918s] (1/2) refugium-view::save_file xf_opened_tmp_file_survives_other_save
    thread 'xf_opened_tmp_file_survives_other_save' (3672975) panicked at crates/refugium-view/tests/save_file.rs:3895:5:
    w.dat.tmp, holding saved work, was removed by w.dat's save
        FAIL [   1.039s] (2/2) refugium-view::create_round xf_card_text_at_save_tmp_survives_autosave
    thread 'xf_card_text_at_save_tmp_survives_autosave' (3672976) panicked at crates/refugium-view/tests/create_round.rs:6498:5:
    the card text the holder saved at /scratch/cache/review-saveload-xfeature/target-red/tmp/create_round/xf-tmp/work.dat.tmp was removed by the save file's save
     Summary [   1.039s] 2 tests run: 0 passed, 2 failed, 209 skipped
```
Test (a), appended to crates/refugium-view/tests/create_round.rs: Save dialog `press_save` -> `CreateJob::run` -> `SaveDialog::finish` (work.dat open); `mint`; `m.save(home/work.dat.tmp, false) == Saved`; `session.begin_save(m.to_draft())` -> `run` -> `finish_save`; `assert!(card.exists())`.
Test (b), appended to crates/refugium-view/tests/save_file.rs: `create_file(w.dat)`; `fs::copy(w.dat, w.dat.tmp)` (what a cut-off save leaves); `OpenDialog::press_open(w.dat.tmp).is_some()`; `OpenFile::open(w.dat.tmp)` + `save(draft 2)`; `OpenFile::open(w.dat)` + `save(draft 3)`; assert `w.dat.tmp` exists and opens with draft 2.

**Fix (run).** /scratch/cache/review-saveload-xfeature/fix-I1.diff: `write_tmp` gains `remove_left_over: bool`; `Ok(true) if remove_left_over =>` remove and create again; `Ok(_) => return Err(TmpError::InTheWay(e))`. `OpenFile::create` and `OpenFile::save` pass `false` (a regular file beside a save file is left as it is and the save fails with the existing T17 naming the `.tmp`, the existing `TmpInTheWay` arms in model.rs:295 and :640); `last::write` passes `true` (app-data's own `last-save-path.tmp` keeps SL-E20's clean-up, so a crash there does not silently stop SL-8). The row `slp1_tmp_left_over_replaced` is rewritten to the new behaviour (leftover refused with `TmpInTheWay`, its bytes unchanged, no file at the path, lock free; the hard-link victim untouched) — same diff, tests part.
GREEN: same command plus `test(slp1_tmp_left_over_replaced)`: `3 tests run: 3 passed, 208 skipped`; whole refugium-view suite with the fix: `593 tests run: 591 passed, 2 failed` before the row rewrite (the two being the old `slp1_tmp_left_over_replaced` and test (b)'s `unwrap` of the now-refused save, both since corrected). Rerun after the rewrite, in wt-red: `cargo fmt --all -- --check` rc=0; `cargo nextest run --locked -p refugium-view --no-fail-fast`: `Summary [  36.843s] 593 tests run: 593 passed, 1 skipped`; `cargo clippy --locked -p refugium-view --all-targets -- -D warnings` rc=0. mr-gui with the I-1 fix (`--test save_load_behaviour --test create_round_behaviour --test send_behaviour`): `51 tests run: 50 passed, 1 failed`, the failure being I-2's RED row (unrelated to I-1); the whole mr-gui suite with both fixes is under I-2.
Advice lens on the fixed behaviour: T17 reads "Refugium could not write <dir>/work.dat.tmp: File exists (os error 17)." in the save line; the holder who follows it moves or removes that file, autosave writes at the next change, and the close question counts the work unsaved meanwhile (`last_error` set, model.rs:704). It never names the save file, so it cannot lead the holder to delete their save file.

**STOP (undecided product point).** This reverses part of a spec ruling (SL-E20, "a regular file left at its name removed first"): after a crash, autosave stays on T17 until the holder moves `<file>.tmp`, which the architect rejected as "more holder steps for no safety" on the premise above. Alternatives for the owner: (1) the run fix (never remove beside a save file); (2) keep removal but also refuse `.tmp`/`.lock` names in the Open dialog (T6b) AND in the three export dialogs (a new SPEC_ui text) — closes (a) and (b) for new files but needs export-spec text; (3) remove only an entry whose first 32 bytes equal the open file's salt — closes (a), not (b). Needs an erratum (SL-E22) to SL-2 "Writing" either way.


### I-2 (Important). An export's Replace onto the open save file, then close, drops the Create draft with no question

**Where.** `crates/mr-gui/src/save_load.rs:409-410` (`close_requested`: `let due = ctl.save.session.is_due(&ctl.model.to_draft()); let wait = ctl.save.saving || due;`) with `crates/refugium-view/src/saveload/model.rs:715-724` (`close_question`: `work = has_input && (!is_open || last_error.is_some())`). The other side of the boundary: Create's "Save as text file…" (`CreateModel::save`, create/mod.rs:4129-4150), the kit notes (`save_kit`, create/mod.rs:4040) and Send's PSBT (`SendModel::save`, send/mod.rs:746-772) all end in `std::fs::write(path, ..)` after the holder's Replace, with no check that `path` is the open save file and no lock.

**What the holder has / does / gets.** A save file `work.dat` open, autosave on, the line reading "Autosave is on: work.dat" (T2). They export (card text, kit notes, or a PSBT) and type the save file's own name; Refugium asks "A file already exists at …/work.dat. Replace it?" (it does not say that this is the open save file) and they press Replace. `work.dat` is now the export. The save line still reads T2, which is false. If they make no further Create change and close, nothing is due, `close_question` returns `None` and the window closes: the Create draft, now in no file, is gone, against SL-6 "Closing Refugium asks the close question when work would be lost" (SPEC L287) and SL-4 "with the failure's text in the save line" (L238-240). (With a further change, the next autosave finds the file changed and T20/T15 work as specified; the gap is close-before-change only.) After Mint the draft still matters: the spec counts the card saved and the draft not (create_round_behaviour.rs:239 "The card is saved but the draft is not: closing asks T15 (SL-6)").
Likelihood test: not Minor, condition (1) fails: the tool does not fail closed; it closes silently and loses the draft. Conditions: the save file's name typed in an export dialog; Replace confirmed; close with no change in between.

**RED (run on 311fbeda source; test appended to crates/mr-gui/tests/save_load_behaviour.rs in wt-red; the I-1 source fix stashed for this run).**
Command: `PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/review-saveload-xfeature/target-red cargo nextest run --locked -p mr-gui --test save_load_behaviour -E 'test(xf_export_replace_of_open_file_close_asks)'`
```
        FAIL [   0.146s] (1/1) mr-gui::save_load_behaviour xf_export_replace_of_open_file_close_asks
    thread 'xf_export_replace_of_open_file_close_asks' (4052830) panicked at crates/mr-gui/tests/save_load_behaviour.rs:795:5:
    the Create draft, now in no file, was dropped at close with no question
     Summary [   0.149s] 1 test run: 0 passed, 1 failed, 13 skipped
```
Test, through the window: `open_create`; `minted`; `first_save(home/work.dat)`; press "Save as text file…"; `CreateBridge.set_save_path(work.dat)`; `invoke_save()`; assert `get_save_ask_replace()`; `invoke_replace()`; `settle`; assert the dialog closed and `work.dat` is shorter than 4,194,336 bytes; `request_close`; `settle`; assert the window is visible and shows T15.

**Fix (run).** /scratch/cache/review-saveload-xfeature/fix-I2.diff. `crates/mr-gui/src/save_load.rs` `close_requested`: replace `let due = ctl.save.session.is_due(&ctl.model.to_draft());` with
```rust
        // With a file open, close always saves: a save finds a file that an
        // export (or anything else) replaced since the last save (T20), so the
        // close question asks T15 rather than dropping the draft.
        let due = ctl.save.session.is_open();
```
The close then runs one save; `OpenFile::save` finds the size/salt/nonce changed, `finish_save` sets the T20 latch and closes the file, and `close_question` asks T15 (`!is_open`). A healthy file is rewritten with the same draft (one 4 MB write, off the UI thread) and the window closes when it ends. Five rows that asserted an immediate close or question, or opened the file again straight after a close, change only in waiting for that save: `slp1_gui_open_flow`, `slp1_residual_writes_named`, `slp2_gui_open_field` (`pump_until(&first, "the window did not close", |a| { !a.window().is_visible() });` after `request_close(&first)`), `slp1_gui_password_fields_cleared` (the same on `&app` after its first `request_close`; without it the second window's Open races the first window's close-time save and gets T11), and `sl1_close_question` (`settle(&app);` after `request_close` in its "Today's text" and "None" parts). Exact diff in fix-I2.diff.
GREEN: in wt-red with both fixes: `cargo fmt --all -- --check` rc=0; `cargo nextest run --locked -p mr-gui --no-fail-fast`: `Summary [  75.763s] 271 tests run: 270 passed (1 slow), 1 failed, 15 skipped`, the one failure being a scratch row run to measure the cost below and removed afterwards (so 270 of 270 fix rows pass, `xf_export_replace_of_open_file_close_asks` among them); `cargo clippy --locked -p mr-gui -p refugium-view --all-targets -- -D warnings` rc=0. The refugium-view suite with the I-1 fix is recorded under I-1 (593/593).
Advice lens on the fixed behaviour: T15 "Close Refugium? Your work in Create is not saved." is true; the save line reads T20 "Not saved: work.dat changed or moved since it was opened. Save again to save your work in a new file." Following it literally: "Go back", header Save, the Save dialog (pre-filled with last-save-path = work.dat, now the export) gives T6 "That file exists: open it, or choose another name"; "open it" leads to T13 for the export (honest); another name saves. No step leads the holder to overwrite the export or lose the draft.

**STOP (undecided product point).** The run fix changes SL-4's "Closing with an open file first finishes any running save and writes any due save" to "… writes a save" (every close with a file open costs one save; a holder on a slow USB stick waits up to that save's time). Alternatives for the owner: (1) the run fix plus that spec sentence; (2) the exports refuse the open save file's path (a new SPEC_ui text in three dialogs; also closes the wrong T2 line at once, which (1) leaves until close or the next change); (3) a verify-only close job (reads size, salt and nonce, writes nothing; new code, same effect as (1) without the write). (2) and (1) together close both the false T2 line and the loss. A cost of (1) that the owner should weigh: with no change since the last good save and the medium gone (USB stick pulled), the close-time save fails with T18, and T15 "Your work in Create is not saved" is then asked although the last save holds the draft; pressing Close loses nothing, so it fails safe, but the text is not true there. Measured with a scratch row (saved_window, no change, `knobs.fail_write` set, `request_close`, `settle`): `panicked at crates/mr-gui/tests/save_load_behaviour.rs:822:5: T15 asked although the last save holds the draft` under fix (1); on 311fbeda that close asks nothing. (3) avoids that by turning only a changed file (size, salt or nonce) into T20 and treating a read failure as nothing to report.

### Minors (one line each; conditions listed; M-5 is graded Minor on reachability, see its line)

- M-1 `crates/refugium-view/src/saveload/last.rs` (via `file.rs:308-319` `write_tmp`): two mr-gui processes saving at once share app-data's `last-save-path.tmp`; one's `write_tmp` removes the other's in-flight tmp, so last-save-path ends removed or stale (never a wrong path: SL-8 only pre-fills the dialog). The `write_tmp` doc claim "this window holds the lock" is false for last.rs, which takes no lock. Conditions: two windows; first saves of both within the same few ms.
- M-2 `file.rs` `lock_path`/`with_suffix` (Windows only): Win32 strips a trailing dot or space, so `wallet ` and `wallet` are one file with two lock names (`wallet .lock`, `wallet.lock`); T11 is defeated, while T20 still catches a change unless two saves overlap. Not testable on Linux. Conditions: Windows; a trailing space/dot typed; the same file opened in two windows under both spellings; overlapping saves.
- M-3 `model.rs:407-450` `OpenDialog::press_open` -> `OpenFile::open` lock probe: Open creates a stray empty `<name>.lock` beside any entry the holder names (another feature's file, another app's folder, a folder typed without a trailing slash); a path ending `..` gives `<dir>/../.lock`, e.g. `~/.bitcoin/.lock` for `~/.bitcoin/signet/..` (flock only, momentary, independent of Core's fcntl lock on Linux). Fails closed with T13; litter only. Conditions: a non-save path typed into Open; for the Core case, a `..`-ending path.
- M-4 Open of app-data's `scan-records` (no reserved-name check on Open): it shares `scan-records.lock` with Restore's writer, so while a scan runs Open can show T11 "already open in another mr-gui window", which is false; otherwise T13. Conditions: the holder types the app-data `scan-records` path into Open; a scan running.
- M-5 `file.rs` `OpenFile::create` (len re-check after the `.tmp` write, then `finish_rename`): the spec's "Creation never replaces an existing file" (SPEC L132) holds against other windows' saves (lock) but not against the exports, which take no lock; a file an export lands between the re-check and the rename is overwritten. Graded Minor, not by rarity alone: the gap is one stat-to-rename syscall pair after the 4 MB write, and every export is a holder's click in another window, which lands inside it only by chance at microsecond resolution while the holder also typed the very name being created (conditions: two windows; the same new name typed in both; the click timed into the gap). This is a grader's call against the "however rare" rule; I grade it Minor because no sequence of holder steps (as opposed to timing) reaches it. A writer outside Refugium is out of this review's scope. Fix direction if wanted: `renameat2(RENAME_NOREPLACE)` with a fallback where unsupported (FAT/exFAT), `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING` on Windows; the spec sentence should then say "against other Refugium saves".
- M-6 `file.rs` `OpenFile::open` (resolves a final-component symlink once): a symlink at the opened path re-pointed to a copy while the file is open leaves the lock on the old target while saves follow the resolved path; T20 still fires on the first save after a content change, but two windows can each hold "their" file. Conditions: a symlinked save path; the link re-pointed while open; a second window.

### Nits

- N-1 `crates/mr-gui/src/screenshot.rs:74` `File::create` truncates any same-named file in the `--screenshot` directory (developer-only mode; no save/load interaction beyond a shared folder).

### Checked, no finding

- Default export names (`unsigned.psbt`, `kit-notes-<id>.txt`) cannot equal `<save file>.tmp` or `.lock` unless typed (I-1 covers the typed case).
- Case-insensitive file systems: `Work.dat` and `work.dat` share one lock file there, so T11 holds.
- Open of another feature's file (card text, kit notes, PSBT, scan-records, cookie-paths, a truncated save file): T13, which is true; nothing is written beyond M-3's lock litter.
- Open cannot wipe a Minted card or Create input: `press_open` refuses with T8 while Create has input (`has_input` does not go false after Mint).
- No code enumerates or cleans a folder; the shapes file in the OS temp dir is `create_new` with a pid-and-counter name and cannot meet a save file.
- Secret-handling: nothing new found across the boundary (no follow-up filed).

STOP items for the owner: I-1 (SL-E20 reversal or its alternatives, erratum SL-E22) and I-2 (close-time save vs export refusal vs verify-only job; SL-4 sentence).

C / I / M / N: 0 / 2 / 6 / 1
