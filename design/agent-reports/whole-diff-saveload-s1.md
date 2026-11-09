**⚠ 3 Important (I-1 `.tmp` clobber/symlink write-through, I-2 reopen skips the path line call, I-3 symlinked save file: lock bypassed, saves diverge); 0 Critical.**

# Whole-diff review rw#86 save/load P1, slice 1 (Opus, medium)

Target: build/saveload-p1 head 8b9cf7c9, diff cabc794e..8b9cf7c9.

## Findings (appended as found)

### Checked clean (machine-checked)
- texts.rs T1..T21 (T6b) against SPEC_gui_save_load_v0.md byte for byte, whitespace-normalised for line wraps: 22/22 equal (python extractor over `T<n> "..."` in the spec).
- format.rs constants against SL-2: 4,194,336 / 32 / 1,048,576 / 48 x 65,536 / wrap 168 = 24+128+16 / body 1,048,368 / hidden body 65,328 / records max 1,048,364; AAD = name, 0x00, slot u16 LE, part, salt; KDF AD = name + 0x00, out 40, slot = 1 + (u64 LE mod 48); V0 = 262144/11/1 (passes 11 per the Settled bench, which the spec's "raises the passes" clause allows).
- RFC 9106 §5.3 Argon2id tag (rfc-editor raw text saved, line 802) equals the test's `0d640df5...e659`.
- Resolver 3 (Cargo.toml:2): mr-gui's `test-kdf` is a dev-dependency feature, not unified into the shipped binary.
- Open order: missing (T10) -> lock (T11/T19) -> size (T13) -> read -> KDF -> both wrap trials -> body; one failure for every non-authenticating outcome. Save: whole read, salt + size + body-nonce check (T20), unknown records kept in place, only slot 0's body rewritten, tmp/flush/rename/dir flush.

Suite (run once, target /scratch/cache/whole-diff-saveload/s1/target): `cargo nextest run --locked --workspace --all-targets --no-fail-fast` on 8b9cf7c9: "925 tests run: 925 passed (1 slow), 16 skipped", exit 0 (log /scratch/cache/whole-diff-saveload/s1/nextest.log).

RED probes ran in a scratch copy (/scratch/cache/whole-diff-saveload/s1/wt, rsync of the target without .git/target; probe file `crates/refugium-view/tests/s1_review.rs`), command for all three:
`cd /scratch/cache/whole-diff-saveload/s1/wt && PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/whole-diff-saveload/s1/target cargo nextest run --locked -p refugium-view --test s1_review --no-fail-fast`
-> "3 tests run: 0 passed, 3 failed" (log /scratch/cache/whole-diff-saveload/s1/probe1.log).

### I-1 A save writes through, then consumes, whatever already sits at `<name>.tmp` (a holder's file, or the target of a symbolic link)
- Where: crates/refugium-view/src/saveload/file.rs:97-99 (`StdOps::create` = `File::create`, which truncates an existing file and follows a symlink) reached from file.rs:283-292 `write_tmp`, used by `create` (file.rs:376-377) and every later save (file.rs:537-538); then file.rs:296-303 renames that entry over the save file. Neither the Save dialog's checks (model.rs:239-253) nor `create`'s two existence checks (file.rs:325-329, 380-390) look at `<name>.tmp`.
- Failure (observed, not inferred): a holder file `work.dat.tmp` beside a new save `work.dat` is gone after the first save (`s1_existing_tmp_file_survives_create`: `left: None, right: Some("holder notes")`). A symlink `work.dat.tmp -> victim.txt` gets `victim.txt` overwritten with 4,194,336 bytes of save file (`s1_tmp_symlink_not_followed`: `victim.txt was overwritten with 4194336 bytes`), and the save "succeeds" with T2. This is data loss of a file the holder never named, with one condition (a pre-existing `<name>.tmp`), and it does not fail closed. The SL-4 refusals T6/T6b protect the named file and the reserved names only. The brief's (a) asks for exactly this: no write may cost a holder a file, and symlinks.
- RED rows (as run, in s1_review.rs):
  ```rust
  #[test]
  fn s1_existing_tmp_file_survives_create() {
      let d = scratch("tmpfile");
      fs::write(d.join("work.dat.tmp"), b"holder notes").unwrap();
      let _f = OpenFile::create(&svc(), &d.join("work.dat"), Password::new("pw"), 1, rec()).unwrap();
      assert_eq!(fs::read(d.join("work.dat.tmp")).ok().as_deref(), Some(&b"holder notes"[..]),
          "the holder's work.dat.tmp was consumed by the save");
  }
  #[cfg(unix)]
  #[test]
  fn s1_tmp_symlink_not_followed() {
      let d = scratch("tmplink");
      fs::write(d.join("victim.txt"), b"other file").unwrap();
      std::os::unix::fs::symlink(d.join("victim.txt"), d.join("work.dat.tmp")).unwrap();
      let _f = OpenFile::create(&svc(), &d.join("work.dat"), Password::new("pw"), 1, rec()).unwrap();
      let v = fs::read(d.join("victim.txt")).unwrap();
      assert_eq!(v.len(), b"other file".len(), "victim.txt was overwritten with {} bytes (FILE_SIZE {FILE_SIZE})", v.len());
  }
  ```
  (`svc()` = StdOps, SystemClock, OsRandom, KdfParams::TEST, ConfigEnv::default(); `rec()` = one KIND_CREATE_DRAFT record `{}`.) With the fix the first row changes its `unwrap()` to an expected `Err(CreateError::Write(e))` with `e.kind() == AlreadyExists` and keeps the content assert.
- Fix wording: "file.rs `StdOps::create` opens the temporary file with `OpenOptions::new().write(true).create_new(true)` (O_EXCL: it never truncates an existing file and never follows a symbolic link), and `write_tmp` removes the `.tmp` on failure only when its own `create` succeeded (today file.rs:289 also deletes a pre-existing holder `.tmp` when `create` fails). An existing `<name>.tmp` then fails the save as a write failure (T17, the holder's file untouched). Spec erratum SL-2 'Writing': 'The `.tmp` is created new; an existing `<name>.tmp` is never written or removed: the save fails with T17.'" Undecided product point (STOP for the architect, not the implementer): whether a `.tmp` left by a crashed save of this same file (a regular file, under this window's lock) is removed and the save retried, or stays a T17 until the holder deletes it; and whether T17's `<path>` then names the `.tmp`. Note the same pattern in `restore/scan_record.rs:526-531` is outside this diff (its folder is Refugium's own).

### I-2 Reopening a draft saved on the seat step never runs step 3's path line call: the step shows "...once your node is synced (Node: Synced)." with the node Synced
- Where: crates/mr-gui/src/save_load.rs:360-364 (`jobs_ended`, the successful Open: `invoke_navigate(Route::CreateSetup)` then `refresh`). The path line call starts only from `on_open_step` (create_round.rs:384-395, when the seat step is opened by the holder) and from `node.on_change` (create_round.rs:540-552). An Open sets `current` by `from_draft` (draft.rs, `m.current = n; m.fall_back()`), so neither caller runs.
- Spec: SL-5 "What opens": "Create runs again the mr calls its inputs need, as after any input change", and "Reopening returns to the saved step, with every refusal and warning its inputs give shown again". Plan D-5 classes `path` as "not saved (mr call results and refusals)", i.e. "rebuilt by running the calls again" (PLAN:211).
- Failure (observed): a draft saved on preset step 3 with the path line shown (`path-state` 1 before the save) reopens in a new window on step 3 with `path-state` 0 and the text "The path for each seat's key shows once your node is synced (Node: Synced)." It stays there until the holder leaves and re-enters the step or the node state changes. The holder is told to wait for a sync that has already happened. No existing row covers this: `slp1_gui_open_flow` reopens on step 2.
- RED row (as run; appended to crates/mr-gui/tests/save_load_behaviour.rs in the scratch copy, using that file's helpers):
  ```rust
  #[test]
  fn s1_reopen_seat_step_runs_path_call() {
      let dir = root("s1_reopen_seat");
      let knobs = Arc::new(Knobs::default());
      let app = open_create(&script(), services(&dir, &knobs, true));
      fill_steps_1_and_2(&app);
      let b = app.global::<CreateBridge>();
      assert!(b.invoke_open_step(3));
      settle(&app);
      assert_eq!(b.get_path_state(), 1, "before save: {}", b.get_path_text());
      let path = dir.join("home").join("work.dat");
      first_save(&app, &path);
      request_close(&app);
      settle(&app);
      let app = app_with(&script(), Some(services(&dir, &knobs, true)));
      shell::start_up_connect(&app);
      settle(&app);
      press(&app, "Open saved work");
      field(&app, "Open from").set_accessible_value(path.display().to_string());
      field(&app, "Password, hidden").set_accessible_value(PW);
      press_id(&app, "SlOpenDialog::open-button");
      settle(&app);
      let b = app.global::<CreateBridge>();
      assert_eq!(b.get_step(), 3);
      assert_eq!(b.get_path_state(), 1, "after reopen the path line is: {:?}", b.get_path_text());
  }
  ```
  Command: `cd /scratch/cache/whole-diff-saveload/s1/wt && PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/whole-diff-saveload/s1/target cargo nextest run --locked -p mr-gui --test save_load_behaviour -E 'test(=s1_reopen_seat_step_runs_path_call)'`
  Observed: `assertion left == right failed: after reopen the path line is: "The path for each seat's key shows once your node is synced (Node: Synced)." left: 0 right: 1` (save_load_behaviour.rs:737; log /scratch/cache/whole-diff-saveload/s1/probe2.log).
- Fix wording: "create_round.rs gains `pub(crate) fn start_due_path_call(app, c)`, which starts `start_path_call` when `paths_running == 0` and `model.path_call_due(node)` is Some (the same test `node.on_change` uses). `save_load::jobs_ended` calls it right after `invoke_navigate(Route::CreateSetup)` for a successful Open. Add the row above to plan §P1c as `slp1_gui_reopen_runs_calls` (SL-5 'Create runs again the mr calls its inputs need')." GREEN result for this fix: see below.

GREEN for I-1 and I-2 (scratch copy, fixes applied as worded: `StdOps::create` with `create_new(true)`; `write_tmp` returns early on a failed `create` and removes the `.tmp` only after its own create; `start_due_path_call` after the Open's navigate; the I-1 rows changed to expect `Err(CreateError::Write(e))` with AlreadyExists, no save file, the holder file intact):
- `cargo nextest run --locked -p refugium-view --test s1_review --no-fail-fast`: both `.tmp` rows PASS (log probe1b.log; the other two failures there are I-3 and M-2).
- `cargo nextest run --locked -p mr-gui --test save_load_behaviour --no-fail-fast`: "12 tests run: 12 passed" with the new row (log probe2b.log).
- Full refugium-view + mr-gui run with all three fixes: see the I-3 GREEN line.

### I-3 A save file opened through a symbolic link: the lock does not cover the file, and every save turns the link into a separate local file
- Where: crates/refugium-view/src/saveload/file.rs:405-470 `open` keeps `path` as typed. `lock_path(path)` (file.rs:258) is `<link>.lock` beside the link, while a window that opens the target locks `<target>.lock`. `save` (file.rs:497, 537-539) reads through the link, then renames `<link>.tmp` over the link entry, replacing the link with a regular file.
- Failure (observed): with `usb/work.dat` saved and `work.dat -> usb/work.dat`, window A opens `work.dat` and window B opens `usb/work.dat`: both open (no T11, so SL-2 "The lock" is not met). After A's first autosave, `work.dat` is no longer a link and `usb/work.dat` is unchanged: "second window on the target opened: true; link still a link: false; target got the save: false". The holder sees T2 "Autosave is on: work.dat." while the copy they think they are saving to (a USB stick, a synced folder reached by a link) silently stops getting their work. One condition: the holder opens the file through a link. It does not fail closed.
- RED row (as run, s1_review.rs, same command as above; observed at s1_review.rs:86 with the text quoted):
  ```rust
  #[cfg(unix)]
  #[test]
  fn s1_symlinked_save_file() {
      let d = scratch("filelink");
      fs::create_dir_all(d.join("usb")).unwrap();
      let real = d.join("usb").join("work.dat");
      drop(OpenFile::create(&svc(), &real, Password::new("pw"), 1, rec()).unwrap());
      let link = d.join("work.dat");
      std::os::unix::fs::symlink(&real, &link).unwrap();
      let before = fs::read(&real).unwrap();
      let mut a = OpenFile::open(&svc(), &link, Password::new("pw")).unwrap();
      let second = OpenFile::open(&svc(), &real, Password::new("pw"));
      let second_opened = second.is_ok();
      drop(second);
      let id = a.body().items[0].id;
      a.save(id, &[Record { kind: KIND_CREATE_DRAFT, tier: 2, data: b"{\"new\":1}".to_vec() }]).unwrap();
      let link_is_link = fs::symlink_metadata(&link).unwrap().file_type().is_symlink();
      let real_changed = fs::read(&real).unwrap() != before;
      assert!(!second_opened && link_is_link && real_changed,
          "second window on the target opened: {second_opened}; link still a link: {link_is_link}; target got the save: {real_changed}");
  }
  ```
- Fix wording: "`OpenFile::open`, after the existence check, resolves the path once with `fs::canonicalize` (a failure is `OpenError::Read`, T18), and uses the resolved path for the lock, the read and the stored `path`, so every save's `.tmp` and rename are beside the real file. T2 and T20 keep the file name as typed: `SaveSession::install` takes the name from the dialog's typed path, not from `file.path()`. Spec SL-2 'The lock' gains: 'A path that is a symbolic link is resolved once when the file is opened; the lock, the `.tmp` and the rename are beside the file it names.' Add the row above as `slp1_symlinked_file_one_lock`." The display-name clause is a product point (typed name vs target name) for the architect if not accepted as worded.

- Note for I-3's fix: on Windows `fs::canonicalize` gives a `\\?\C:\...` verbatim path; T17/T18/T20 are filled from `file.path()` (model.rs:600, 609-616), so the texts are filled from the typed path (kept beside the resolved one) on every OS, not from the resolved path.

GREEN for I-3, and all three fixes together (scratch copy; `fs::canonicalize` in `open` before the lock, the I-1 and I-2 fixes still in place; the display-name clause NOT applied, so that clause has no GREEN): `cargo nextest run --locked -p refugium-view -p mr-gui --no-fail-fast` gave "850 tests run: 849 passed (1 slow), 1 failed, 16 skipped". The one failure is the unfixed M-2 probe `s1_fill_path_with_placeholder`. `s1_symlinked_save_file` and both I-1 rows pass, as do all existing save_file and save_load_behaviour rows (log /scratch/cache/whole-diff-saveload/s1/probe3.log). Not run on the fixes: clippy, fmt, the Windows job, xvfb, plan-saveload-gate. They belong to the fold's build gate.

## Minors and Nits
- M-1 shell.slint:298 save line (StartFlowHeader, `color: Theme.text-muted`; Theme.amber exists at theme.slint:40): every save-line state is muted grey, but SL-7 says a failure shown "as the save line (hint role, amber)". T17/T18/T20/T21 look the same as T2 "Autosave is on". The words are right; only the colour is not.
- M-2 texts.rs:54-60 `fill` replaces the placeholders one after another, so a path holding the literal `<error>` is corrupted. Observed with `s1_fill_path_with_placeholder`: "Refugium could not write /home/h/aPermission deniedb: Permission denied." Fix: fill in a single pass over the template.
- M-3 model.rs:532-537 `install` takes the first item of kind 1, but `OpenDialog::finish` (model.rs:444-452) loads the first kind-1 item that has a 0x0002 record. If a file from a later version or a crafted file has a kind-1 item with no draft record before the drafted one, saves go to a different item from the one loaded. No work is lost: the next open loads the first item. Fix: return the item id from the same `find_map`.
- M-4 round_timers.rs AUTOSAVE_DELAY = 1 s starts only while no save runs (save_load.rs:185). A change made just after a save starts is written at about 1 s plus two save times. SL-4's 2 s bound therefore fails for saves of 0.5 to 1 s; the >1 s escape clause does not cover that range.
- M-5 save_load.rs:218-225: when a later save's thread does not start, `session.close()` drops the open file with no text. The save line falls back to T1 and the holder is not told that autosave stopped. Rare (thread spawn failure).
- M-6 Closing while the first save's job runs shows T15 over "Saving…". "Close" ends the process mid-create and can leave `<name>.tmp`. With I-1's fix, that `.tmp` then blocks the name until it is removed (part of I-1's product point).
- M-7 (secret handling, never gates; file as a follow-up) file.rs:97-99 and the rename: the save file is created with the umask's default mode (0644 typically), and each save's rename replaces a holder's `chmod 600` with a fresh default-mode file. Reproduction: create, `chmod 600`, save once, `stat`.
- N-1 Opening a path that is not a save file (a photo, a folder typed without its separator) creates a permanent `<path>.lock` beside it (model.rs:412 probe, file.rs:417), for example `photo.jpg.lock`. This is spec-conformant ("created when missing, never deleted") but leaves clutter.
- N-2 model.rs:239 compares the two passwords before NFKD, so the same password typed in two normalisation forms gets T5. This is harmless: it asks again.

- N-3 (advice lens) Following T6 "That file exists: open it, or choose another name" literally from Create (which has input) runs into T8 at "Open saved work", then T8's "Close Refugium first", then T15 for the unsaved draft. Each text is correct, and the chain ends on a warned loss of the draft, not a wrong file. This is the walk's wording and not changed here. Recorded so the wording review (SL-19) sees the chain. The other advice texts were followed: T8, T11, T13 (unlimited retry, field cleared), T20 ("Save again" -> first-save dialog) and T5 each lead where they say.

## Re-review accounting
This is not a re-review: it is the first whole-diff review of rw#86, so no finding comes from a previous round's fix commit. All three Importants are in P1a's code (I-1, I-3) and P1c's code (I-2), not in the hardening commit 6aa8693.

## Scope notes
- (a) Format and crypto match SL-2 (see "Checked clean"). No accepted input decrypts to anything other than what was saved: AEAD with place-binding AAD, and one T13 failure. The one write path that can cost a holder a file is I-1; the one lock gap is I-3.
- (b) Model and draft: the SL-4/SL-5 refusals and their order were read against model.rs (T5, T6b, T6, T11, T6 again, T10, T11/T19, T13, T14 leaving the model unchanged, T8, T20 latch, T15/T16). The draft is schema 1 at Preset's Row with six required keys (`read_row`), per the architect ruling. The equivalences graded in the Settled list were not re-graded.
- (c) Executed: the full suite once, the 4 refugium-view probes and the GUI reopen probe as RED and then GREEN. All 22 texts match the spec.

C / I / M / N: 0 / 3 / 7 / 3
