# Whole-diff review: rw#95 save/load v0 P2 "Last file" (57f8425c..4cd3be6b)

Reviewer: Opus, effort high. Scope: brief whole-diff-saveload-p2.md (a)-(e).

Summary: no Critical or Important in the P2 diff. M-1: sl2_last_file misses two settled fall-backs (a
folder at the path, a non-UTF-8 settings file); RED rows run. N-1: event-loop read of the settings file.
Outside the diff, uncounted but data loss: O-1, a save file named `cookie-paths` in the app-data folder is
accepted and later replaced by the cookie store (seen in a run); routed to the controller.

## Findings (appended as found)

Method: scratch clone `git clone --shared` of the target at 4cd3be6 under
/scratch/cache/whole-diff-saveload-p2/wt (own CARGO_TARGET_DIRs there); every plant is an exact
old/new replacement (count asserted 1) run by `bin/plant.sh` there, one test, then `git checkout`
of the file. Baseline: `cargo nextest run --locked -j 8 -p refugium-view --test save_file` on the
unplanted clone: 86 passed, rc 0.

### (c) The r2s2 fixes: planted, each test fails (view rows)

| Fix | Plant (real code) | Test run | Result |
|---|---|---|---|
| m4 T10 typed path | model.rs `finish`: `&self.typed.display()` -> `&path.display()` | slp1_symlinked_file_texts | FAIL at save_file.rs:3357 "T10 names the typed path" (left names `usb/real.dat`) |
| n1 mints_minted | draft.rs:325 `m.mints_minted = self.mints_minted;` deleted | slp1_draft_load_drops_old_mint | FAIL at :3052 "a load keeps the Mint count", left 0 |
| m1 TmpInTheWay | file.rs `write_tmp` `Ok(false) => ... InTheWay(e)` -> `Write(e)` | slp1_tmp_symlink_refused | FAIL at :1236 |
| m3 step 0 | draft.rs `(1..=6)` -> `(0..=6)` | slp1_draft_schema_refusals | FAIL at :2164 (the `refused` helper) |
| m3 step 7 | draft.rs `(1..=6)` -> `(1..=7)` | slp1_draft_schema_refusals | FAIL at :2164 |

m5 (gui) below.

### (e) Tests-can-fail on the P2 rows (view rows)

| Plant | Row | Result |
|---|---|---|
| e2 `OpenDialog::new` path: `start_text(svc)` only | sl2_last_file | FAIL :3767 |
| e3 `read` skips the existence test (`Some(line)`) | sl2_last_file | FAIL :3776 (gone file shown) |
| e1 `read` drops `.filter(\|&yes\| yes)` (a non-regular file counts) | sl2_last_file | **PASS (survives)**, see M-1 |
| e9 `read` uses `String::from_utf8_lossy` | sl2_last_file | **PASS (survives)**, see M-1 |
| e4 `write` by `std::fs::write(&target)` (no tmp/rename) | slp2_last_file_written_atomic | FAIL :3811 (journal empty) |
| e5 `write` keeps the old line on failure (no remove) | slp2_last_file_written_atomic | FAIL :3832 |
| e6 `write` filter drops `'\n'` (a two-line path kept) | slp2_last_file_written_atomic | FAIL :3840 |
| e7 `SaveDialog::new` path from `last::read` | slp2_save_dialog_ignores_last | FAIL :3854 |

### M-1 (Minor) sl2_last_file does not pin two of the plan's settled fall-backs

crates/refugium-view/tests/save_file.rs:3773-3786 (sl2_last_file) tests "file gone", an empty settings
file and a folder in the settings file's place, but not two cases the plan's P2 settled text names
(design/PLAN_gui_save_load_v0.md:359 "an empty, unreadable or non-UTF-8 file, or a path that no longer
names a regular file, gives SL-3's start"; architect-saveload-p2-stops 4c): a folder now at the last
file's path, and a settings file that is not UTF-8. Planted in last.rs `read`, both survive the row
(e1: `there.ok().filter(|&yes| yes).map(..)` -> `there.ok().map(..)`; e9: `String::from_utf8(bytes).ok()?`
-> `String::from_utf8_lossy(&bytes).into_owned()`; each run: `1 test run: 1 passed`). The code is
right today; a regression would prefill "Open from" with a folder (or with a line of a corrupt
settings file) and Open would then refuse (T18/T20), so it fails closed. The mutation gate cannot
reach it (no mutant for a closure body). Minor: fails closed; needs a regression plus a folder made
at a save file's exact path, or a corrupt settings file whose first line names an existing file.

Fix (exact text): in sl2_last_file, after
`    fs::remove_file(&a).unwrap();\n    assert_eq!(OpenDialog::new(&svc).path(), start);` insert
```
    // A folder now at the path is not that file: the folder.
    fs::create_dir(&a).unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), start);
    fs::remove_dir(&a).unwrap();
    // A settings file that is not UTF-8: the folder, even when its first
    // line names a file that exists.
    fs::write(&last, [text_of(&b).as_bytes(), b"\n\xff"].concat()).unwrap();
    assert_eq!(OpenDialog::new(&svc).path(), start);
```
Run as printed (scratch clone, patch /scratch/cache/whole-diff-saveload-p2/t1.patch):
`cargo nextest run --locked -j 8 -p refugium-view --test save_file -E 'test(=sl2_last_file)'`:
unplanted `1 test run: 1 passed`; with e1 planted FAIL at save_file.rs:3779 (left `.../a.dat`, right
`.../cfg/refugium/`); with e9 planted FAIL at :3784 (left `.../b.dat`). Both RED rows seen to fail.

### (a) Open dialog start, case by case (code read + rows)

`OpenDialog::new` (model.rs:355) = `last::read(svc).unwrap_or_else(|| start_text(svc))`; it is the only
constructor and `SaveSession::press_open` (model.rs:661) is mr-gui's only route (save_load.rs:308, which
copies `dialog.path()` into `open-from` each press). `last::read` (last.rs:21-32):
- no app-data folder / no settings file / unreadable (a folder in its place): `?` -> SL-3 start (sl2 row).
- non-UTF-8: `from_utf8(..).ok()?` -> start (correct; not pinned, M-1).
- empty first line: `filter(!is_empty)?` -> start (sl2 row).
- last file gone: `resolve` Err -> start (sl2 row); a folder at the path: `is_regular_file` false -> start
  (correct; not pinned, M-1); a link to a regular file: `resolve` canonicalises -> shown (SL-E20).
- a path that cannot be one line, a failed write: `last::write` removes `last-save-path` (last.rs:43-54),
  so the next read is "missing" -> start (slp2_last_file_written_atomic, plants e5/e6 caught). The removal
  is best effort (architect 4d ruled it).
- an open ending in T14: written (OpenJob::run before finish), ratified 4g; not re-litigated.
- a failed open (T10/T11/T13/T18/T19/T20) or a failed first save: not written (`is_ok()` guards,
  model.rs:331, 509); the older line stays and is still "the last file this computer opened or created".
- "Go back" cannot race the job (save_dialog.slint:181 `enabled: !open-busy`).
Save dialog: `SaveDialog::new` (model.rs:175) uses `start_text` only; mr-gui's two `SaveDialog::new`
calls (save_load.rs:88, 261) take `path()` from it. slp2_save_dialog_ignores_last catches plant e7.
No finding beyond M-1.

### (b) Where and how it is written

`last::write` (last.rs:38-55): target `config_dir(ConfigOs::this(), env)/last-save-path`, the same
`config_dir` the scan record (scan_record.rs:638) and `cookie-paths` (child.rs:201) use; `.tmp` by
`write_tmp` (create_new, write, `sync_all`), `finish_rename` (rename, then best-effort folder flush);
on any failure `remove(target)` of that one name. Every path it touches is `<app>/last-save-path` or
`<app>/last-save-path.tmp`; `write_tmp`'s remove-and-retry touches only a regular file at the `.tmp`
name, a name SL-4's check 2 refuses for a save file (`.tmp` suffix, model.rs:130), and `last-save-path`
itself is refused in the app-data folder (model.rs:134-139), so no holder save file can sit at either
name through Refugium. Tests: ConfigEnv::default() (save_file.rs:224, config_dir None, so no write) or a
scratch env (save_file.rs:1359, save_load_behaviour.rs:152); only sl1_open_button uses production
services, and it saves nothing. slp1_residual_writes_named's set gains exactly `last-save-path`.
No finding.

### (d) SPEC_ui §10.3

design/SPEC_ui_refugium_wallet.md:5437-5450 "exactly seven kinds of file": (1) save files with
`.lock`/`.tmp`, (2-4) the three holder-picked text files, (5) `scan-records` (+`.lock`, `.tmp`),
(6) `cookie-paths` (+`.tmp`), (7) `last-save-path` (+`.tmp`) "in the same folder" (Refugium's config
folder; code: one `config_dir`). P2 adds exactly kind 7 and no other write (code.diff: `last::write`
is the only new writer). Matches. No finding.

### Outside the diff (P1 / D24-E17; not counted; for the controller to route)

O-1. SL-4 check 2's reserved names (SPEC_gui_save_load_v0.md:213; `is_reserved`, model.rs:122-140)
protect `last-save-path` and `scan-records*` in the app-data folder, but not `cookie-paths`, which
lives in the same folder (child.rs:201, remembered.rs:10) and which `FileStore::save`
(remembered.rs:108-114) replaces by `rename` over whatever is at that name. The Save dialog starts in
that folder (SL-3). A holder who names a save file `cookie-paths` there (accepted today: the name is
not `.tmp`/`.lock`/`last-save-path`/`scan-records*`), and later remembers a cookie file on the Node
screen, loses that save file without a word. Not in 57f8425c..4cd3be6b (the list and the cookie store
are P1/D24); P2's §10.3 text lists `cookie-paths` beside `last-save-path` as Refugium's own files in
that folder, which is how it surfaced. Grade outside this brief (data loss, but one unusual name);
the fix is a spec point (add `cookie-paths` to SL-4 check 2's names, with its row
`sl1_reserved_name_refused` gaining `app.join("cookie-paths")`), so it is the architect's/Brian's,
not a reviewer's exact text. Not checked against FOLLOWUPS beyond `grep -n cookie-paths` (no entry).
Seen: in the scratch clone, `app.join("cookie-paths"),` added after `app.join("scan-records"),` in
sl1_reserved_name_refused, then `cargo nextest run --locked -j 8 -p refugium-view --test save_file -E
'test(=sl1_reserved_name_refused)'`: `1 test run: 0 passed, 1 failed`, panicked at save_file.rs:1744 naming
`.../cfg/refugium/cookie-paths` (the Save dialog gives a job, not T6b). Reverted.

### (c)/(e) gui rows, planted

Unplanted baseline (`nix develop .# -c env CARGO_TARGET_DIR=... cargo nextest run --locked -j 8 -p mr-gui
--test save_load_behaviour`, no ~/.cargo/bin first): `13 tests run: 13 passed`.

| Plant | Row | Result |
|---|---|---|
| m5: `start_save` runs `job.run()` on the event loop, then spawns a no-op | slp1_gui_save_off_ui_thread | FAIL :590 "the save ended first" (the save ran inside `mock_elapsed_time`, before the clock starts, so this plant is caught by the running check, not the bound) |
| m5b: `after_refresh` sleeps 600 ms while `saving` | slp1_gui_save_off_ui_thread | FAIL :585 "the field waited 613.27ms on the save": the 500 ms bound itself fails for a blocked event loop |
| e8: mr-gui `open_saved_work` sets `open-from` to "" instead of `dialog.path()` | slp2_gui_open_field | FAIL :763 left `Some("")` (a field set only in the model) |
| e2g: `OpenDialog::new` ignores the last file | slp2_gui_open_field | FAIL |

All four P2 rows and all five r2s2 rows fail for their fault (except the M-1 gaps); the tree was
restored after each plant (`git status --short` clean).

### N-1 (Nit) `last::read` reads the whole settings file on the event loop

last.rs:23 `svc.ops.read(&app.join(FILE))` (fs::read) runs in `OpenDialog::new` on the UI thread: a FIFO
or a very large file put at `<app-data>/last-save-path` stalls "Open saved work" (a FIFO forever). Needs
someone to plant a non-file in Refugium's own config folder. Possible later fix: read only when
`is_regular_file`, and at most a bounded prefix. Not a gate.

### Attribution

This is a whole-diff review, not a re-review. Of my findings, 0 come from the fold commit 8147668
(Haiku folder applying the architect's reference patch); M-1 is from 5b1d2e4 (RED P2, the sl2 row) and
N-1 from 2b549e1 (GREEN P2, `last::read`). O-1 predates the diff (uncounted).

### Not re-reported (bound or filed)
Architect 4d removal best-effort, 4e `create_dir_all` outside the seam, the two-window `.tmp` race, 4g T14
writes, the event-loop stat (architect "No finding"); r2s2-m3's T14-vs-SL-5 reading (filed, D-6 now states it).

C / I / M / N: 0 / 0 / 1 / 1
