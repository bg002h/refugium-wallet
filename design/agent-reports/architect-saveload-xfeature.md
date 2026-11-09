**⚠ Important stands: I-1 and I-2 (Brian-ruled) remain open until the RED/GREEN fold in Appendices A and B lands.**

# Architect: save/load cross-feature I-1, I-2 rulings (Opus 5.5)

Target: wt 238a24d (main 311fbeda + review report). Brief: coordinator/briefs/architect-saveload-xfeature.md.

## Working notes (appended as found)

- Scratch: detached worktree /scratch/cache/architect-saveload-xfeature/wt at 238a24d (removed at the end); target /scratch/cache/architect-saveload-xfeature/target.
- I-2 mechanism chosen (draft): the export probes the target's lock (`<resolved target>.lock`, existing regular file only, `try_lock` -> Held) — the T11 test the spec already relies on. flock/LockFileEx conflict across open handles in one process, so it catches this window and every other window with one call; no session wiring into Send, no new crate. Residual: names whose lock name differs (Windows trailing dot/space -> closed by trimming in `with_suffix`; hard links, 8.3 short names -> open question).
- T17 judged not enough for TmpInTheWay: "File exists (os error 17)" gives no step, and the natural step (delete) can destroy the holder's own file (case (a) card text, case (b) opened .tmp). New T17b says move or rename.
- RED (unmodified src, tests applied) and GREEN rows run; patches kept at /scratch/cache/architect-saveload-xfeature/{red-full.diff,green-full.diff} and reproduced verbatim in Appendices A and B below.
- Static gate on the untouched head 238a24d already FAILS: `deferred-minor with no disposition: saveload-whole-diff-p2-m1` and `...-p2-n1` (checked by running scripts/plan-saveload-check.py on HEAD copies of PLAN/SPEC/COV/FOLLOWUPS). The RED commit adds their two DISP lines (bookkeeping, park after v0) so the gate can pass.

## Rulings

### I-1 (Brian: fix (a), binding) — T17 is not enough; new T17b

Code: the reviewer's fix-I1.diff verbatim (`write_tmp` gains `remove_left_over: bool`; `OpenFile::create`
and `save` pass `false`, `last::write` passes `true`), plus `model.rs` showing T17b in place of T17 for both
`TmpInTheWay` arms (Appendix B).

T17 ruled not enough. A holder stuck after a cut-off save sees, at every save,
"Refugium could not write …/work.dat.tmp: File exists (os error 17)." It names no step, and the step a
holder guesses (delete the `.tmp`) is the one that loses the file I-1 protects (their card text, or a save
file `w.dat.tmp` they opened). New text, the smallest that names a safe step:

- **T17b** "Not saved: something is in the way at <path>. Move or rename it, then save again."
  `<path>` is the `.tmp`. Shown where §SL-7 shows every text: the Save dialog's message line on a first
  save, else the save line. One text for every entry at the `.tmp` (regular file, symbolic link, folder):
  the holder's step is the same for each. Pinned by `slp1_texts_match_spec` (it gains `("T17b", T17B)`).

### I-2 (Brian: option (b), binding) — exports refuse the open save file

- **T29** "This is the open save file. Choose another name." (Brian's example, kept as written.)
- **Where:** the export dialog's message line, through the existing `SaveResult::Failed` arm: the dialog stays
  open with the path, no Replace question, nothing written. Checked when Save is pressed and again on Replace.
  Applies to all three exports (Create "Save as text file…", kit-notes Save in create_round.rs `save`; Send's
  PSBT Save in balance_round.rs `save`). These are every holder-path write outside saveload (grep of
  `fs::write|File::create(` over mr-gui/src, refugium-view/src, refugium-node/src: create/mod.rs:4050,4139,
  send/mod.rs:760, plus the developer-only screenshot.rs:74, N-1).
- **Path comparison: by the OS lock, not by a path or file-ID compare.** New `file::is_open_save_file(ops, path)`:
  resolve a final-component symbolic link as Open does (`FileOps::resolve`), and the path is refused when its
  `<name>.lock` is an existing regular file whose `try_lock` reports Held. That is Open's own T11 test, so it
  answers exactly "a window has this open". It never creates a lock file (checked first) and releases a free
  lock at once. Through it: the same path; `..` segments and symbolically linked folders (the OS opens the same
  lock inode); a final-component link (resolved); different case on a case-insensitive file system (same lock
  file); Windows trailing dots and spaces (closed by dropping them in `with_suffix` on every OS, SL-E23; this
  also closes the review's M-2). Rejected: canonical-path compare (misses other windows, needs the open path
  wired into Send); file-identity compare (needs a new crate or unstable Windows API, and also misses other
  windows).
- **Another window:** refused too, by the same call. A per-window check is not enough: the loss is the same
  (the other window's next save gives T20, and a Close with no due save loses its work), and the lock probe
  costs nothing extra (std `try_lock` conflicts across separate handles in one process, flock / LockFileEx).
- **`.lock` / `.tmp` names: not refused.** Export to `<open>.tmp`: since I-1 the next save fails closed with
  T17b and keeps the export; export to `<open>.lock`: harmless on Unix (the lock is on the inode), a write
  error on Windows (byte-range lock). One timing residual: see open question Q2.
- **No save file open:** unchanged (no held lock anywhere, so no refusal; send_screen_builds_and_saves and every
  existing export test pass unchanged after its new block).
- Dropping trailing dots/spaces on every OS (not only Windows) is chosen so one code path is tested on Linux
  CI. Cost: on Linux `w.dat` and `w.dat.` share one lock, so opening both at once gives T11 and exporting to
  one while the other is open gives T29. Both fail closed and need a name differing only by a trailing dot.

### Must-decides not in SL-* (rule 3)

1. T17b wording and its use for every `TmpInTheWay` (above).
2. T29 shown on Replace too (a file made between Save and Replace is still caught).
3. A free lock found by the probe is taken and released at once (no window is blocked for longer than a call).
4. Send uses `StdOps` directly (it has no `SaveServices`); Create uses the window's `ops`, so its tests' fakes
   apply. No Send-to-Create wiring is added.
5. The gui test `slp1_gui_export_refuses_open_file` includes `work.dat.` and `WORK.DAT` only on Windows (on
   Linux they name other files and are written, correctly); the Linux check of the trimming is the view row
   `slp1_lock_name_drops_trailing_dots`.

### Open questions for Brian (not decided)

- **Q1 Aliases outside Refugium.** A hard link to the open save file, or a Windows 8.3 short name
  (`WORKDA~1.DAT`), has another lock name, so an export with Replace to it is not refused and `fs::write`
  truncates the shared file. That is the I-2 loss, so the likelihood test cannot grade it Minor (a lost file
  never fails closed). Conditions: the holder made the alias outside Refugium; typed it as the export name;
  pressed Replace; closed with no due save. FOLLOWUPS saveload-whole-diff-r2s1-n1 already parks hard links
  "after v0". Closing it needs a file-identity check against this window's open file (Unix dev/ino; Windows
  file index, unstable in std) and still misses other windows. Brian rules scope: outside-Refugium aliases in
  or out of v0.
- **Q2 Export Replace onto an in-flight `.tmp`.** Export to `<open>.tmp` asks Replace only if the `.tmp` exists
  at the press, i.e. a save is running; Replace then truncates it while the save's handle keeps writing, and the
  rename puts a corrupt file in place. Conditions: the `.tmp` name typed; Save pressed during a save; Replace
  pressed during a later save; Close before another save (T20 would catch it). Timing-only like M-5, which
  Brian kept Minor; by the letter of the test (lost file) it is not Minor. Fix if wanted: `is_open_save_file`
  also probes the name with a trailing `.tmp`/`.lock` removed (about 4 lines; T29's wording then slightly off).
  Recommend: Minor by M-5's precedent; filed only if Brian agrees.

## Grades (rule 2; likelihood test)

| Id | Grade | Reason |
|---|---|---|
| M-1 | Minor | Fails closed: the outcome is a missing or stale Open-dialog prefill, no file written wrong. Conditions: two windows; first saves within ms. No command printed. |
| M-2 | closed by GREEN | `with_suffix` drops trailing dots/spaces (SL-E23); row slp1_lock_name_drops_trailing_dots. No FOLLOWUPS line of its own (named in saveload-xfeature-i2). |
| M-3 | Minor | Fails closed with T13; an empty lock file is the only effect (lock opens with `truncate(false)`, file.rs:133-137). Conditions: a non-save path typed into Open; a writable folder (Core case: also a `..`-ending path). |
| M-4 | Minor | Fails closed (untrue T11 or, since SL-E23, T29; nothing written). Conditions: the app-data `scan-records` path typed; a scan running. |
| M-5 | Minor | Brian's ruling. |
| M-6 | Minor | No loss: each window saves the file it resolved, T20 catches a changed file. Conditions: symlinked save path; link re-pointed while open; a second window. |
| N-1 | Nit | Developer-only `--screenshot` mode. |

FOLLOWUPS lines: saveload-xfeature-m1, -m3, -m4, -m5, -m6, -n1 (deferred-minor, with DISP park lines), texts in
Appendix B.

## Track

Small-fix track: one FIX document (this report's Appendix A and B are its texts), one Opus review round.
It changes a few spec sentences (SL-2 Writing x2, a new SL-6 paragraph, a new SL-7 bullet, errata SL-E22 and
SL-E23, SL-16/17/18/19 bookkeeping), adds two holder texts and one public fn (`file::is_open_save_file`), no
flag, type or command, one repo, no manual lockstep (no `mr`/`md-cli` text). Note for review-class: the diff
touches balance_round.rs's Send PSBT Save (a refusal added before the write).

## Commit shape

1. Report commit (this file).
2. RED: Appendix A (`git apply`): tests, FOLLOWUPS saveload-xfeature-i1/-i2 `owed-to-build`, plan CLOSE lines,
   and the two missing DISP lines for saveload-whole-diff-p2-m1/-n1. Gate `FOLLOWUPS=design/FOLLOWUPS.md bash
   scripts/plan-saveload-gate.sh static` rc 0 (run). RED rows below fail as printed.
3. GREEN: Appendix B (`git apply` on top of RED): src, `slp1_texts_match_spec` entries, spec, plan, coverage
   TSV, FOLLOWUPS i1/i2 `closed (GREEN xfeature)` and the Minor entries.

## RED rows as run (RED commit state: Appendix A on 238a24d; CARGO_TARGET_DIR=/scratch/cache/architect-saveload-xfeature/target)

```
cargo nextest run --locked -j 8 --no-fail-fast -p refugium-view --test save_file --test create_round -E 'test(=slp1_tmp_left_over_refused) | test(=slp1_opened_tmp_file_survives_other_save) | test(=slp1_tmp_in_the_way_t17_names_it) | test(=slp1_lock_name_drops_trailing_dots) | test(=xf_card_text_at_save_tmp_survives_autosave)'
```
rc 100, `5 tests run: 0 passed, 5 failed, 207 skipped`:
```
    thread 'slp1_lock_name_drops_trailing_dots' panicked at crates/refugium-view/tests/save_file.rs:3910:9:
    assertion `left == right` failed: "w.dat."
    thread 'slp1_tmp_in_the_way_t17_names_it' panicked at crates/refugium-view/tests/save_file.rs:3311:5:
    Some("Refugium could not write /scratch/cache/architect-saveload-xfeature/target/tmp/save-file/p1b-tmp-in-the-way/work.dat.tmp: File exists (os error 17).")
    thread 'slp1_tmp_left_over_refused' panicked at crates/refugium-view/tests/save_file.rs:1215:5:
    assertion failed: matches!(r, Err(CreateError::TmpInTheWay(_)))
    thread 'slp1_opened_tmp_file_survives_other_save' panicked at crates/refugium-view/tests/save_file.rs:3896:5:
    w.dat.tmp, holding saved work, was removed by w.dat's save
    thread 'xf_card_text_at_save_tmp_survives_autosave' panicked at crates/refugium-view/tests/create_round.rs:6498:5:
    the card text the holder saved at /scratch/cache/architect-saveload-xfeature/target/tmp/create_round/xf-tmp/work.dat.tmp was removed by the save file's save
```
```
cargo nextest run --locked -j 8 --no-fail-fast -p mr-gui --test save_load_behaviour --test send_behaviour -E 'test(=slp1_gui_export_refuses_open_file) | test(=send_screen_builds_and_saves)'
```
rc 100, `2 tests run: 0 passed, 2 failed, 13 skipped`:
```
    thread 'slp1_gui_export_refuses_open_file' panicked at crates/mr-gui/tests/save_load_behaviour.rs:808:9:
    /scratch/cache/architect-saveload-xfeature/target/tmp/save_load_behaviour/export_open_file/home/work.dat: the Replace question was asked for an open save file
    thread 'send_screen_builds_and_saves' panicked at crates/mr-gui/tests/send_behaviour.rs:322:5:
    the open save file was not refused
```
(`xf_card_text_at_save_tmp_survives_autosave` is the reviewer's cross-feature row in tests/create_round.rs, kept
unindexed as the reviewer wrote it; the paths are under the runner's CARGO_TARGET_DIR.)

## GREEN as run (Appendix A then B)

- The same two commands, plus `test(=slp1_texts_match_spec)` in the first: rc 0, `6 tests run: 6 passed, 206 skipped`; `2 tests run: 2 passed, 13 skipped`.
- `cargo nextest run --locked -j 8 --no-fail-fast -p refugium-view -p mr-gui`: rc 0, `864 tests run: 864 passed (1 slow), 16 skipped`.
- `cargo fmt --all --check` rc 0; `cargo clippy --locked -p refugium-view -p mr-gui --all-targets -- -D warnings` rc 0.
- `cargo clippy --target x86_64-pc-windows-gnu ...`: NOT run to a verdict here (rc 101: secp256k1-sys needs `x86_64-w64-mingw32-gcc`, absent on this host). The `#[cfg(windows)]` lines (one `names.extend` in the gui row) are owed to the Windows CI job.
- `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`: rc 0 at RED and at GREEN (`FOLLOWUPS: 66 entries dispositioned, 12 closing lines`; `ERRATA: 23 errata`; spec gate `errata 23, tests-that-change 9 ... 0 failures`).
- Sequence check: on a clean 238a24d, `git apply` A then B gives exactly the GREEN tree run above (diffed).
- Not run: the mutation gate (controller's step), cargo-mutants (forbidden), the full CI list of other crates.

## Fold instructions (for a Haiku folder)

Apply each appendix with `git apply` (extract the fenced block between its `diff` fences to a file; paths use
mnemonic prefixes, `-p1` works). Commit A as RED, B as GREEN, each with the gate output in its message. The
appendices ARE the exact texts: spec (SL-2 Writing x2, SL-6 "Exports and the open file", SL-7 "In the way",
SL-E22, SL-E23, SL-16 rows, SL-17 row, SL-18 item 2, SL-19 list), plan (index rows, FILTER P1a/P1c, row
descriptions, CHANGE, ERRATA SL-E22 P1a,P1b and SL-E23 P1a,P1c, CLOSE, DISP), coverage TSV, FOLLOWUPS, code
and tests. Errata cites are at SL_BASE_REV 9565dc06 (the gate's default), L129 and L288.

## Appendix A: RED (tests; FOLLOWUPS i1/i2 owed-to-build; plan CLOSE and two missing DISP lines)

```diff
diff --git i/crates/mr-gui/tests/save_load_behaviour.rs w/crates/mr-gui/tests/save_load_behaviour.rs
index 1b1cbe9..31cd7e1 100644
--- i/crates/mr-gui/tests/save_load_behaviour.rs
+++ w/crates/mr-gui/tests/save_load_behaviour.rs
@@ -765,3 +765,83 @@ fn slp2_gui_open_field() {
         Some(path.display().to_string().as_str())
     );
 }
+
+#[test]
+fn slp1_gui_export_refuses_open_file() {
+    // SL-6 "Exports" (SL-E23): "Save as text file…" at a save file a window has open, under any
+    // spelling that names it, is refused before the Replace question; the file and the close
+    // question are as they were.
+    const REFUSED: &str = "This is the open save file. Choose another name.";
+    let dir = root("export_open_file");
+    let knobs = Arc::new(Knobs::default());
+    let app = open_create(&script(), services(&dir, &knobs, true));
+    minted(&app);
+    let home = dir.join("home");
+    let path = home.join("work.dat");
+    first_save(&app, &path);
+    let draft = file_draft(&dir, &path);
+    // Another window's open file: its lock held.
+    let other = home.join("other.dat");
+    std::fs::write(&other, b"another window's save file").unwrap();
+    let held = std::fs::File::create(home.join("other.dat.lock")).unwrap();
+    held.try_lock().unwrap();
+    let mut names = vec![
+        path.clone(),
+        home.join("..").join("home").join("work.dat"),
+        other.clone(),
+    ];
+    // Windows drops a trailing dot and compares names without case: both name the open file there.
+    #[cfg(windows)]
+    names.extend([home.join("work.dat."), home.join("WORK.DAT")]);
+    #[cfg(unix)]
+    {
+        std::os::unix::fs::symlink(&path, home.join("link.dat")).unwrap();
+        names.push(home.join("link.dat"));
+    }
+    let b = app.global::<CreateBridge>();
+    press(&app, "Save as text file…");
+    assert!(b.get_save_open(), "the dialog did not open");
+    for name in &names {
+        let shown = name.display().to_string();
+        b.set_save_path(shown.as_str().into());
+        b.invoke_save();
+        assert!(
+            !b.get_save_ask_replace(),
+            "{shown}: the Replace question was asked for an open save file"
+        );
+        assert!(b.get_save_open(), "{shown}: the dialog closed");
+        assert_eq!(b.get_save_message(), REFUSED, "{shown}");
+        b.invoke_replace();
+        assert_eq!(b.get_save_message(), REFUSED, "{shown}: Replace");
+    }
+    settle(&app);
+    assert_eq!(std::fs::metadata(&path).unwrap().len(), 4_194_336);
+    assert_eq!(
+        file_draft(&dir, &path),
+        draft,
+        "the open save file was written"
+    );
+    assert_eq!(
+        std::fs::read(&other).unwrap(),
+        b"another window's save file"
+    );
+    assert!(
+        !home.join("work.dat..lock").exists(),
+        "a lock file was made"
+    );
+    drop(held);
+    // With the other window closed, the export asks as before.
+    b.set_save_path(other.display().to_string().into());
+    b.invoke_save();
+    assert!(b.get_save_ask_replace(), "a closed save file is not open");
+    press(&app, "Go back");
+    request_close(&app);
+    settle(&app);
+    assert!(
+        app.window().is_visible()
+            && has_label(&app, create::CLOSE_QUESTION)
+            && !has_label(&app, texts::T15)
+            && !has_label(&app, texts::T16),
+        "the close question changed"
+    );
+}
diff --git i/crates/mr-gui/tests/send_behaviour.rs w/crates/mr-gui/tests/send_behaviour.rs
index 43397db..d2b8494 100644
--- i/crates/mr-gui/tests/send_behaviour.rs
+++ w/crates/mr-gui/tests/send_behaviour.rs
@@ -311,6 +311,24 @@ fn send_screen_builds_and_saves() {
         .join(std::process::id().to_string());
     let _ = std::fs::remove_dir_all(&dir);
     std::fs::create_dir_all(&dir).unwrap();
+    // SL-6 "Exports" (SL-E23): a save file a window has open (its lock held) is refused before the
+    // Replace question, and left as it is.
+    let open = dir.join("work.dat");
+    std::fs::write(&open, b"a save file").unwrap();
+    let held = std::fs::File::create(dir.join("work.dat.lock")).unwrap();
+    held.try_lock().unwrap();
+    s.set_save_path(open.display().to_string().into());
+    press(&app, "Save");
+    assert!(
+        s.get_save_open() && !s.get_save_ask_replace(),
+        "the open save file was not refused"
+    );
+    assert_eq!(
+        s.get_save_message(),
+        "This is the open save file. Choose another name."
+    );
+    assert_eq!(std::fs::read(&open).unwrap(), b"a save file");
+    drop(held);
     let path = dir.join("unsigned.psbt");
     s.set_save_path(path.display().to_string().into());
     press(&app, "Save");
diff --git i/crates/refugium-view/tests/create_round.rs w/crates/refugium-view/tests/create_round.rs
index ca6ac01..ec0dacb 100644
--- i/crates/refugium-view/tests/create_round.rs
+++ w/crates/refugium-view/tests/create_round.rs
@@ -6458,3 +6458,46 @@ fn pm_s2_review_ordering() {
     assert!(n.sets[0].notices[1].starts_with("An heir cannot keep seeds that spend at any time"));
     assert!(n.sets[1].notices.is_empty());
 }
+
+// Cross-feature review (save/load x Create export): a card text saved at
+// `<open save file>.tmp` must survive the save file's next save.
+#[test]
+fn xf_card_text_at_save_tmp_survives_autosave() {
+    use refugium_view::restore::scan_record::ConfigEnv;
+    use refugium_view::saveload::file::{OsRandom, SaveServices, StdOps, SystemClock};
+    use refugium_view::saveload::format::KdfParams;
+    use refugium_view::saveload::model::{SaveDialog, SaveSession};
+    use std::sync::Arc;
+    let home = scratch("xf-tmp");
+    let svc = SaveServices {
+        clock: Arc::new(SystemClock),
+        ops: Arc::new(StdOps),
+        kdf: KdfParams::TEST,
+        random: Arc::new(OsRandom),
+        env: ConfigEnv::default(),
+    };
+    let (mut node, sc) = connected(100);
+    let api = Recorder::default();
+    let mut m = example();
+    // The first save, through the Save dialog: work.dat is the open file.
+    let save = home.join("work.dat");
+    let mut session = SaveSession::new();
+    let mut d = SaveDialog::new(&svc);
+    d.set_path(save.to_str().unwrap());
+    let job = d.press_save(&svc, m.to_draft()).expect("a create job");
+    assert!(d.finish(job.run(), &mut session));
+    assert!(session.is_open());
+    // Mint, then "Save as text file..." at work.dat.tmp: nothing is there, so no question.
+    mint(&mut m, &mut node, &sc, &api);
+    let card = home.join("work.dat.tmp");
+    assert_eq!(m.save(&card, false), SaveResult::Saved);
+    assert!(!m.needs_close_question(), "the card counts as saved");
+    // The next save of the open file (autosave or header Save).
+    let job = session.begin_save(m.to_draft()).expect("a save job");
+    session.finish_save(job.run());
+    assert!(
+        card.exists(),
+        "the card text the holder saved at {} was removed by the save file's save",
+        card.display()
+    );
+}
diff --git i/crates/refugium-view/tests/save_file.rs w/crates/refugium-view/tests/save_file.rs
index 84e6f76..2e9fa7e 100644
--- i/crates/refugium-view/tests/save_file.rs
+++ w/crates/refugium-view/tests/save_file.rs
@@ -1204,24 +1204,28 @@ fn slp1_folder_flush_error_ignored() {
 }
 
 #[test]
-fn slp1_tmp_left_over_replaced() {
+fn slp1_tmp_left_over_refused() {
+    // Cross-feature review I-1 fold: a regular file at a save file's `.tmp` is never removed (the
+    // Open dialog and the exports can put a holder's file there); the save fails with T17 naming it.
     let d = scratch("tmp-left-over");
     let svc = std_services();
     let path = d.join("work.dat");
     fs::write(tmp_path(&path), b"cut off by a crash").unwrap();
+    let r = OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]);
+    assert!(matches!(r, Err(CreateError::TmpInTheWay(_))));
+    drop(r);
+    assert_eq!(fs::read(tmp_path(&path)).unwrap(), b"cut off by a crash");
+    assert!(!path.exists() && lock_is_free(&path));
+    fs::remove_file(tmp_path(&path)).unwrap();
     let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
-    assert_eq!(fs::metadata(&path).unwrap().len(), FILE_SIZE as u64);
-    assert!(!tmp_path(&path).exists(), "the leftover .tmp is gone");
     fs::write(d.join("victim.txt"), b"other file").unwrap();
     fs::hard_link(d.join("victim.txt"), tmp_path(&path)).unwrap();
     let id = item_id(&f);
-    f.save(id, &[draft(2, 10)]).unwrap();
-    assert_eq!(
-        fs::read(d.join("victim.txt")).unwrap().len(),
-        10,
-        "the .tmp's other name was written through"
-    );
-    assert!(!tmp_path(&path).exists());
+    assert!(matches!(
+        f.save(id, &[draft(2, 10)]),
+        Err(SaveError::TmpInTheWay(_))
+    ));
+    assert_eq!(fs::read(d.join("victim.txt")).unwrap(), b"other file");
 }
 
 #[cfg(unix)]
@@ -3296,12 +3300,16 @@ fn slp1_tmp_in_the_way_t17_names_it() {
     let path = dir.join("work.dat");
     let tmp = tmp_path(&path);
     let m = example();
-    let head = format!("Refugium could not write {}: ", shown(&tmp));
+    // T17b (SL-E22), whole: the `.tmp` named, the step to take, no OS error text.
+    let head = format!(
+        "Not saved: something is in the way at {}. Move or rename it, then save again.",
+        shown(&tmp)
+    );
     fs::create_dir_all(&tmp).unwrap();
     let mut session = SaveSession::new();
     let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
     assert!(
-        !ok && d.message().is_some_and(|t| t.starts_with(&head)),
+        !ok && d.message() == Some(head.as_str()),
         "{:?}",
         d.message()
     );
@@ -3313,10 +3321,7 @@ fn slp1_tmp_in_the_way_t17_names_it() {
     let job = session.begin_save(m.to_draft()).unwrap();
     session.finish_save(job.run());
     let line = session.save_line(true).text().map(str::to_owned);
-    assert!(
-        line.as_deref().is_some_and(|t| t.starts_with(&head)),
-        "{line:?}"
-    );
+    assert!(line.as_deref() == Some(head.as_str()), "{line:?}");
     assert!(session.is_open() && tmp.is_dir());
     fs::remove_dir(&tmp).unwrap();
     let job = session.begin_save(m.to_draft()).unwrap();
@@ -3857,3 +3862,65 @@ fn slp2_save_dialog_ignores_last() {
     // ... the Save dialog starts as SL-3 says.
     assert_eq!(SaveDialog::new(&svc).path(), start);
 }
+
+// Cross-feature review I-1 (SL-E22): the Open dialog accepts a `.tmp` name; work saved in
+// that file must survive a later save of the file it is named after.
+#[test]
+fn slp1_opened_tmp_file_survives_other_save() {
+    use refugium_view::saveload::model::OpenDialog;
+    let dir = scratch("xf-opened-tmp");
+    let svc = std_services();
+    let w = dir.join("w.dat");
+    let tmp = dir.join("w.dat.tmp");
+    let mut a = create_file(&svc, &w, "pw", vec![draft(1, 10)]);
+    a.close();
+    drop(a);
+    // What a save of w.dat cut off after its flush leaves: a whole file at w.dat.tmp.
+    fs::copy(&w, &tmp).unwrap();
+    // The Open dialog takes the name (no T6b on Open).
+    let mut dlg = OpenDialog::new(&svc);
+    dlg.set_path(tmp.to_str().unwrap());
+    dlg.set_password("pw");
+    assert!(dlg.press_open(&svc).is_some(), "Open accepts a .tmp name");
+    // The holder works in w.dat.tmp: a save succeeds there.
+    let mut b = OpenFile::open(&svc, &tmp, pw("pw")).unwrap();
+    let id = item_id(&b);
+    b.save(id, &[draft(2, 10)]).unwrap();
+    b.close();
+    drop(b);
+    // Later w.dat is opened and saved.
+    let mut a = OpenFile::open(&svc, &w, pw("pw")).unwrap();
+    let id = item_id(&a);
+    let _ = a.save(id, &[draft(3, 10)]);
+    drop(a);
+    assert!(
+        tmp.exists(),
+        "w.dat.tmp, holding saved work, was removed by w.dat's save"
+    );
+    let b = OpenFile::open(&svc, &tmp, pw("pw")).unwrap();
+    assert_eq!(b.body().items[0].records, vec![draft(2, 10)]);
+}
+
+// SL-E23: a name's trailing dots and spaces are not part of its `.lock` and `.tmp` names (Windows
+// drops them, so `w.dat.` and `w.dat` are one file there and must share one lock).
+#[test]
+fn slp1_lock_name_drops_trailing_dots() {
+    let dir = Path::new("d");
+    for typed in ["w.dat", "w.dat.", "w.dat ", "w.dat. ."] {
+        assert_eq!(
+            lock_path(&dir.join(typed)),
+            dir.join("w.dat.lock"),
+            "{typed:?}"
+        );
+        assert_eq!(
+            tmp_path(&dir.join(typed)),
+            dir.join("w.dat.tmp"),
+            "{typed:?}"
+        );
+    }
+    assert_eq!(
+        lock_path(&dir.join("...")),
+        dir.join("....lock"),
+        "a name of dots only is kept"
+    );
+}
diff --git i/design/FOLLOWUPS.md w/design/FOLLOWUPS.md
index 9e162b5..a3db13e 100644
--- i/design/FOLLOWUPS.md
+++ w/design/FOLLOWUPS.md
@@ -4300,6 +4300,22 @@ line reads "pending" until the owning thread files the primary entry.
 - Source: design/agent-reports/whole-diff-saveload-p2.md (O-1); design/agent-reports/architect-saveload-o1-cookie-paths.md
 - Owed: SL-4 check 2 reserves `last-save-path` and `scan-records*` but not `cookie-paths`, which the remembered cookie files' store (refugium-node remembered.rs `FileStore::save`) renames over in the same app-data folder, so a save file named `cookie-paths` there is accepted and later replaced without a word when a Connect remembers a cookie file. Add `cookie-paths` to check 2's names (SL-E21), to `is_reserved`, and to sl1_reserved_name_refused.
 
+## saveload-xfeature-i1
+
+- Tier: save/load v0 (cross-feature review, Important; Brian 2026-11-09)
+- Status: owed-to-build
+- Owning phase: save/load v0 build, P1a fold
+- Source: design/agent-reports/review-saveload-cross-feature.md (I-1); design/agent-reports/architect-saveload-xfeature.md
+- Owed: a save removed a regular file at `<save>.tmp` (SL-E20) and created its own, so the holder's own file of that name (a card text, a save file `w.dat.tmp` open in another window) was lost at the next autosave. A save never removes an entry at its `.tmp`; it fails with the new T17b naming the `.tmp` (SL-E22); only app-data's `last-save-path.tmp` is still removed. Rows slp1_tmp_left_over_refused, slp1_opened_tmp_file_survives_other_save, slp1_tmp_in_the_way_t17_names_it.
+
+## saveload-xfeature-i2
+
+- Tier: save/load v0 (cross-feature review, Important; Brian 2026-11-09)
+- Status: owed-to-build
+- Owning phase: save/load v0 build, P1c fold
+- Source: design/agent-reports/review-saveload-cross-feature.md (I-2); design/agent-reports/architect-saveload-xfeature.md
+- Owed: an export (Create's "Save as text file…", kit notes, Send's PSBT) with Replace wrote over the open save file, and a Close with no due save then lost the work. Every export refuses a path whose `.lock` is held by any window, before the Replace question, with the new T29 (SL-E23); the `.tmp` and `.lock` names drop a file name's trailing dots and spaces (closes the review's M-2). Rows slp1_gui_export_refuses_open_file, slp1_lock_name_drops_trailing_dots; existing send_screen_builds_and_saves.
+
 ## s6-no-card-line-executor-kit
 
 - Tier: S6 (mr-gui Create step 6)
diff --git i/design/PLAN_gui_save_load_v0.md w/design/PLAN_gui_save_load_v0.md
index 50a86a9..38afaf7 100644
--- i/design/PLAN_gui_save_load_v0.md
+++ w/design/PLAN_gui_save_load_v0.md
@@ -841,6 +841,8 @@ CLOSE saveload-residual-writes P1d
 CLOSE saveload-plan-r3-i1 P1b
 CLOSE saveload-plan-r3-i2 P1a
 CLOSE saveload-whole-diff-p2-o1 P2
+CLOSE saveload-xfeature-i1 P1a
+CLOSE saveload-xfeature-i2 P1c
 
 `saveload-errata-fold` is closed by P1d's GREEN for the clauses it owns; the clauses of SL-E9 (P2), SL-E14
 (P4) and SL-E11 (P5) are each closed by that group's GREEN (the ERRATA lines name the groups, and the gate
@@ -908,6 +910,8 @@ DISP saveload-whole-diff-r2s2-m4 apply P2 the fix of whole-diff-saveload-r2-s2 M
 DISP saveload-whole-diff-r2s2-m5 apply P2 the fix of whole-diff-saveload-r2-s2 M-5 (row slp1_gui_save_off_ui_thread bound against the 1000 ms delay knob; FOLLOWUPS saveload-whole-diff-r2s2-m5)
 DISP saveload-whole-diff-r2s2-n1 apply P2 the fix of whole-diff-saveload-r2-s2 N-1 (a row for mints_minted carried on load: slp1_draft_load_drops_old_mint gains it; FOLLOWUPS saveload-whole-diff-r2s2-n1)
 DISP saveload-whole-diff-r2s2-n2 park after v0 (the r1 fold report's gh rerun line lacks -R; a report text, nothing to build; FOLLOWUPS saveload-whole-diff-r2s2-n2)
+DISP saveload-whole-diff-p2-m1 park after v0 (sl2_last_file pins neither a folder at the last path nor a non-UTF-8 settings file; FOLLOWUPS saveload-whole-diff-p2-m1)
+DISP saveload-whole-diff-p2-n1 park after v0 (last::read reads a FIFO or huge settings file on the UI thread; FOLLOWUPS saveload-whole-diff-p2-n1)
 DISP saveload-add-to-existing-file park Brian (a convenience step after phase 7)
 DISP saveload-secret-hardening park A5b (plan A5b: password widget, K1 arena, backup exclusion)
 DISP saveload-p1a-secret-review park A5b (plaintext zeroize on drop, 0o600 temp and lock files; secret handling never gates)
```

## Appendix B: GREEN (on top of A)

```diff
diff --git c/crates/mr-gui/src/balance_round.rs w/crates/mr-gui/src/balance_round.rs
index 9c761c8..a8c649d 100644
--- c/crates/mr-gui/src/balance_round.rs
+++ w/crates/mr-gui/src/balance_round.rs
@@ -28,6 +28,8 @@ use refugium_view::balance::{
 };
 use refugium_view::create::{self, SaveResult};
 use refugium_view::mr_panel::{LegendContext, Panel};
+use refugium_view::saveload::file::{self, StdOps};
+use refugium_view::saveload::texts;
 use refugium_view::send::{self as send_model, BuildCall, BuildDone, SendModel, SendView};
 use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
 
@@ -364,9 +366,14 @@ fn save(app: &AppWindow, c: &Shared, replace: bool) {
         let mut guard = c.borrow_mut();
         let ctl = &mut *guard;
         let (model, send, node) = (&ctl.model, &mut ctl.send, &ctl.node);
-        let result = ctl
-            .restore
-            .with_model(|r| node.with_ref(|n| send.save(model, r, n, Path::new(&path), replace)));
+        // SL-6 "Exports and the open file": refused before the Replace question.
+        let result = if file::is_open_save_file(&StdOps, Path::new(&path)) {
+            SaveResult::Failed(texts::T29.to_owned())
+        } else {
+            ctl.restore.with_model(|r| {
+                node.with_ref(|n| send.save(model, r, n, Path::new(&path), replace))
+            })
+        };
         match result {
             SaveResult::Saved | SaveResult::NothingToSave | SaveResult::Waits => {
                 ctl.save_open = false;
diff --git c/crates/mr-gui/src/create_round.rs w/crates/mr-gui/src/create_round.rs
index 79e60e2..4894776 100644
--- c/crates/mr-gui/src/create_round.rs
+++ w/crates/mr-gui/src/create_round.rs
@@ -719,9 +719,14 @@ fn save(app: &AppWindow, c: &Shared, replace: bool) {
     let path = app.global::<CreateBridge>().get_save_path().to_string();
     {
         let mut ctl = c.borrow_mut();
-        let result = match ctl.save_target {
-            SaveTarget::Whole => ctl.model.save(Path::new(&path), replace),
-            SaveTarget::Kit(card) => ctl.model.save_kit(card, Path::new(&path), replace),
+        // SL-6 "Exports and the open file": refused before the Replace question.
+        let result = if ctl.save.export_refused(Path::new(&path)) {
+            SaveResult::Failed(refugium_view::saveload::texts::T29.to_owned())
+        } else {
+            match ctl.save_target {
+                SaveTarget::Whole => ctl.model.save(Path::new(&path), replace),
+                SaveTarget::Kit(card) => ctl.model.save_kit(card, Path::new(&path), replace),
+            }
         };
         match result {
             SaveResult::Saved | SaveResult::NothingToSave => {
diff --git c/crates/mr-gui/src/save_load.rs w/crates/mr-gui/src/save_load.rs
index f7b4a07..446bc80 100644
--- c/crates/mr-gui/src/save_load.rs
+++ w/crates/mr-gui/src/save_load.rs
@@ -14,7 +14,7 @@ use std::cell::RefCell;
 use std::rc::{Rc, Weak};
 use std::sync::mpsc::{Receiver, Sender, channel};
 
-use refugium_view::saveload::file::{CreateError, OpenError, OpenFile, SaveServices};
+use refugium_view::saveload::file::{self, CreateError, OpenError, OpenFile, SaveServices};
 use refugium_view::saveload::model::{
     OpenDialog, SaveDialog, SaveDone, SaveLine, SaveSession, close_question,
 };
@@ -70,6 +70,12 @@ impl SaveState {
         }
     }
 
+    /// Whether an export's `path` is a save file a window has open (SL-6 "Exports and the open
+    /// file"): refused with T29.
+    pub(crate) fn export_refused(&self, path: &std::path::Path) -> bool {
+        file::is_open_save_file(&*self.svc.borrow().ops, path)
+    }
+
     /// Replace the services (tests give their own).
     pub(crate) fn set_services(&self, services: SaveServices) {
         *self.svc.borrow_mut() = services;
diff --git c/crates/refugium-view/src/saveload/file.rs w/crates/refugium-view/src/saveload/file.rs
index d8902a5..ed3903c 100644
--- c/crates/refugium-view/src/saveload/file.rs
+++ w/crates/refugium-view/src/saveload/file.rs
@@ -265,13 +265,30 @@ impl Drop for OpenFile {
     }
 }
 
-/// The whole file name with `suffix` appended.
+/// The whole file name, its trailing dots and spaces dropped, with `suffix` appended: Windows
+/// drops them, so `w.dat.` and `w.dat` are one file there and get one lock and one `.tmp` (SL-E23).
 fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
-    let mut name = path.file_name().unwrap_or_default().to_os_string();
+    let whole = path.file_name().unwrap_or_default();
+    let mut name = match whole.to_str().map(|n| n.trim_end_matches(['.', ' '])) {
+        Some(n) if !n.is_empty() => n.into(),
+        _ => whole.to_os_string(),
+    };
     name.push(suffix);
     path.with_file_name(name)
 }
 
+/// Whether `path` names a save file a window has open, this window or another: its lock file is
+/// there and held, the test of Open's T11 (SL-6 "Exports and the open file", SL-E23). A free lock
+/// is taken and released at once; a lock file that is not there is not created.
+pub fn is_open_save_file(ops: &dyn FileOps, path: &Path) -> bool {
+    let Ok(file) = ops.resolve(path) else {
+        return false;
+    };
+    let lock = lock_path(&file);
+    matches!(ops.is_regular_file(&lock), Ok(true))
+        && matches!(ops.lock(&lock), Err(LockError::Held))
+}
+
 /// The lock file's path: the whole file name with `.lock` appended.
 pub fn lock_path(path: &Path) -> PathBuf {
     with_suffix(path, ".lock")
@@ -302,19 +319,26 @@ pub(super) enum TmpError {
 }
 
 /// Write `bytes` to the temporary file, created new: an entry already at its name is never written
-/// through. A regular file there (a save cut off by a crash; this window holds the lock) is removed and
-/// the create tried once more; anything else, or a failure of that removal or second create, is
-/// `InTheWay` (SL-2 "Writing", SL-E20). A failure after this call's own create removes the file.
-pub(super) fn write_tmp(svc: &SaveServices, tmp: &Path, bytes: &[u8]) -> Result<(), TmpError> {
+/// through. With `remove_left_over` (Refugium's own settings file in the app-data folder) a regular
+/// file there is removed and the create tried once more; any other entry, a regular file beside a save
+/// file (the Open dialog and Create's and Send's exports can put a holder's file at that name), or a
+/// failure of that removal or second create, is `InTheWay` (SL-2 "Writing", SL-E20). A failure after
+/// this call's own create removes the file.
+pub(super) fn write_tmp(
+    svc: &SaveServices,
+    tmp: &Path,
+    bytes: &[u8],
+    remove_left_over: bool,
+) -> Result<(), TmpError> {
     let mut w = match svc.ops.create(tmp) {
         Ok(w) => w,
         Err(e) => match svc.ops.is_regular_file(tmp) {
-            Ok(true) => svc
+            Ok(true) if remove_left_over => svc
                 .ops
                 .remove(tmp)
                 .and_then(|()| svc.ops.create(tmp))
                 .map_err(TmpError::InTheWay)?,
-            Ok(false) => return Err(TmpError::InTheWay(e)),
+            Ok(_) => return Err(TmpError::InTheWay(e)),
             Err(_) => return Err(TmpError::Write(e)),
         },
     };
@@ -409,7 +433,7 @@ impl OpenFile {
         body_nonce.copy_from_slice(&body_block[..NONCE_LEN]);
 
         let tmp = tmp_path(path);
-        write_tmp(svc, &tmp, &file).map_err(|e| match e {
+        write_tmp(svc, &tmp, &file, false).map_err(|e| match e {
             TmpError::Write(e) => CreateError::Write(e),
             TmpError::InTheWay(e) => CreateError::TmpInTheWay(e),
         })?;
@@ -576,7 +600,7 @@ impl OpenFile {
         drop(plain);
         bytes[BODY0_OFFSET..SLOT0_OFFSET + SLOT0_LEN].copy_from_slice(&block);
         let tmp = tmp_path(&self.path);
-        write_tmp(&self.svc, &tmp, &bytes).map_err(|e| match e {
+        write_tmp(&self.svc, &tmp, &bytes, false).map_err(|e| match e {
             TmpError::Write(e) => SaveError::Write(e),
             TmpError::InTheWay(e) => SaveError::TmpInTheWay(e),
         })?;
diff --git c/crates/refugium-view/src/saveload/last.rs w/crates/refugium-view/src/saveload/last.rs
index f07d9f8..cc3f6dc 100644
--- c/crates/refugium-view/src/saveload/last.rs
+++ w/crates/refugium-view/src/saveload/last.rs
@@ -46,7 +46,7 @@ pub(super) fn write(svc: &SaveServices, path: &Path) {
         .filter(|t| !t.contains(['\n', '\r']))
         .is_some_and(|text| {
             std::fs::create_dir_all(&app).is_ok()
-                && write_tmp(svc, &tmp, format!("{text}\n").as_bytes()).is_ok()
+                && write_tmp(svc, &tmp, format!("{text}\n").as_bytes(), true).is_ok()
                 && finish_rename(svc, &tmp, &target).is_ok()
         });
     if !kept {
diff --git c/crates/refugium-view/src/saveload/model.rs w/crates/refugium-view/src/saveload/model.rs
index 866e584..3756976 100644
--- c/crates/refugium-view/src/saveload/model.rs
+++ w/crates/refugium-view/src/saveload/model.rs
@@ -11,8 +11,8 @@ use super::file::{
 use super::format::{KIND_CREATE_DRAFT, Password, Record};
 use super::last;
 use super::texts::{
-    T1, T2, T4, T5, T6, T6B, T7, T8, T9, T10, T11, T12, T13, T14, T15, T16, T17, T18, T19, T20,
-    T21, fill,
+    T1, T2, T4, T5, T6, T6B, T7, T8, T9, T10, T11, T12, T13, T14, T15, T16, T17, T17B, T18, T19,
+    T20, T21, fill,
 };
 use crate::create::{CLOSE_QUESTION, CreateModel};
 use crate::restore::scan_record::{ConfigOs, config_dir};
@@ -147,6 +147,11 @@ fn file_name_of(path: &Path) -> String {
         .unwrap_or_default()
 }
 
+/// T17b naming the `.tmp` of the save file `path` (SL-E22).
+fn in_the_way(path: &Path) -> String {
+    fill(T17B, &[("path", &tmp_path(path).display().to_string())])
+}
+
 fn with_error(text: &str, path: &Path, e: &io::Error) -> String {
     fill(
         text,
@@ -292,7 +297,7 @@ impl SaveDialog {
             Err(CreateError::LockFailed(e)) => with_error(T19, &path, &e),
             Err(CreateError::Full) => T21.to_owned(),
             Err(CreateError::Write(e)) => with_error(T17, &path, &e),
-            Err(CreateError::TmpInTheWay(e)) => with_error(T17, &tmp_path(&path), &e),
+            Err(CreateError::TmpInTheWay(_)) => in_the_way(&path),
         };
         self.message = Some(text);
         false
@@ -636,9 +641,7 @@ impl SaveSession {
             Err(SaveError::Full) => self.last_error = Some(T21.to_owned()),
             Err(SaveError::Read(e)) => self.last_error = Some(with_error(T18, &path, &e)),
             Err(SaveError::Write(e)) => self.last_error = Some(with_error(T17, &path, &e)),
-            Err(SaveError::TmpInTheWay(e)) => {
-                self.last_error = Some(with_error(T17, &tmp_path(&path), &e))
-            }
+            Err(SaveError::TmpInTheWay(_)) => self.last_error = Some(in_the_way(&path)),
         }
         self.file = Some(file);
     }
diff --git c/crates/refugium-view/src/saveload/texts.rs w/crates/refugium-view/src/saveload/texts.rs
index ff58e59..5299465 100644
--- c/crates/refugium-view/src/saveload/texts.rs
+++ w/crates/refugium-view/src/saveload/texts.rs
@@ -1,6 +1,6 @@
 //! The spec's texts (SL-4 to SL-7), in the spec's words, as constants named
-//! `T<n>`. A text with a `<placeholder>` is filled by [`fill`]. T1 to T21 are
-//! here (T3 is shown by the dialog's view).
+//! `T<n>`. A text with a `<placeholder>` is filled by [`fill`]. T1 to T21, T17b
+//! and T29 are here (T3 is shown by the dialog's view).
 
 /// T1: no open file and Create has input.
 pub const T1: &str = "Not saved yet. Save once to turn on autosave.";
@@ -41,6 +41,9 @@ pub const T11: &str = "This file is already open in another mr-gui window. Close
 pub const T13: &str = "Wrong password, or this is not a readable mr-gui save file.";
 /// T17: a write failed.
 pub const T17: &str = "Refugium could not write <path>: <error>.";
+/// T17b: a save's `.tmp` name is taken by an entry Refugium did not leave (SL-E22).
+pub const T17B: &str =
+    "Not saved: something is in the way at <path>. Move or rename it, then save again.";
 /// T18: a read failed.
 pub const T18: &str = "Refugium could not read <path>: <error>.";
 /// T19: the lock failed for a reason other than another window.
@@ -49,6 +52,8 @@ pub const T19: &str = "Refugium could not lock <path>: <error>.";
 pub const T20: &str = "Not saved: <file name> changed or moved since it was opened. Save again to save your work in a new file.";
 /// T21: the work is too large for a save file.
 pub const T21: &str = "Not saved: this work is too large for a save file.";
+/// T29: an export's path is a save file a window has open (SL-E23).
+pub const T29: &str = "This is the open save file. Choose another name.";
 
 /// `text` with each `<name>` of `pairs` replaced by its value.
 pub fn fill(text: &str, pairs: &[(&str, &str)]) -> String {
diff --git c/crates/refugium-view/tests/save_file.rs w/crates/refugium-view/tests/save_file.rs
index 2e9fa7e..27c6f56 100644
--- c/crates/refugium-view/tests/save_file.rs
+++ w/crates/refugium-view/tests/save_file.rs
@@ -3398,10 +3398,12 @@ fn slp1_texts_match_spec() {
         ("T15", T15),
         ("T16", T16),
         ("T17", T17),
+        ("T17b", T17B),
         ("T18", T18),
         ("T19", T19),
         ("T20", T20),
         ("T21", T21),
+        ("T29", T29),
     ];
     for (id, code) in all {
         let key = format!("{id} \"");
diff --git c/design/FOLLOWUPS.md w/design/FOLLOWUPS.md
index a3db13e..40cf173 100644
--- c/design/FOLLOWUPS.md
+++ w/design/FOLLOWUPS.md
@@ -4303,7 +4303,7 @@ line reads "pending" until the owning thread files the primary entry.
 ## saveload-xfeature-i1
 
 - Tier: save/load v0 (cross-feature review, Important; Brian 2026-11-09)
-- Status: owed-to-build
+- Status: closed (GREEN xfeature)
 - Owning phase: save/load v0 build, P1a fold
 - Source: design/agent-reports/review-saveload-cross-feature.md (I-1); design/agent-reports/architect-saveload-xfeature.md
 - Owed: a save removed a regular file at `<save>.tmp` (SL-E20) and created its own, so the holder's own file of that name (a card text, a save file `w.dat.tmp` open in another window) was lost at the next autosave. A save never removes an entry at its `.tmp`; it fails with the new T17b naming the `.tmp` (SL-E22); only app-data's `last-save-path.tmp` is still removed. Rows slp1_tmp_left_over_refused, slp1_opened_tmp_file_survives_other_save, slp1_tmp_in_the_way_t17_names_it.
@@ -4311,11 +4311,59 @@ line reads "pending" until the owning thread files the primary entry.
 ## saveload-xfeature-i2
 
 - Tier: save/load v0 (cross-feature review, Important; Brian 2026-11-09)
-- Status: owed-to-build
+- Status: closed (GREEN xfeature)
 - Owning phase: save/load v0 build, P1c fold
 - Source: design/agent-reports/review-saveload-cross-feature.md (I-2); design/agent-reports/architect-saveload-xfeature.md
 - Owed: an export (Create's "Save as text file…", kit notes, Send's PSBT) with Replace wrote over the open save file, and a Close with no due save then lost the work. Every export refuses a path whose `.lock` is held by any window, before the Replace question, with the new T29 (SL-E23); the `.tmp` and `.lock` names drop a file name's trailing dots and spaces (closes the review's M-2). Rows slp1_gui_export_refuses_open_file, slp1_lock_name_drops_trailing_dots; existing send_screen_builds_and_saves.
 
+## saveload-xfeature-m1
+
+- Tier: save/load v0 (cross-feature review, Minor)
+- Status: deferred-minor
+- Owning phase: save/load v0 build, after P1
+- Source: design/agent-reports/review-saveload-cross-feature.md (M-1); design/agent-reports/architect-saveload-xfeature.md
+- Owed: two mr-gui processes whose first saves or opens fall within the same few ms share app-data's `last-save-path.tmp`; one's write removes the other's in-flight `.tmp`, so `last-save-path` ends removed or stale (never a wrong file written: SL-8 only fills the Open dialog's field). Conditions: two windows; their first saves within milliseconds. Fix direction: a per-process `.tmp` name for last.rs.
+
+## saveload-xfeature-m3
+
+- Tier: save/load v0 (cross-feature review, Minor)
+- Status: deferred-minor
+- Owning phase: save/load v0 build, after P1
+- Source: design/agent-reports/review-saveload-cross-feature.md (M-3); design/agent-reports/architect-saveload-xfeature.md
+- Owed: Open's lock probe creates an empty `<name>.lock` beside any path typed into Open that is not a save file (another feature's file, another app's folder; `<dir>/../.lock` for a `..`-ending path, e.g. `~/.bitcoin/.lock`). Open then fails closed with T13; nothing existing changes (the lock opens without truncating). Conditions: a non-save path typed into Open; its folder writable (for the Core case, a `..`-ending path into a datadir). Fix direction: check the 4,194,336-byte size before taking the lock.
+
+## saveload-xfeature-m4
+
+- Tier: save/load v0 (cross-feature review, Minor)
+- Status: deferred-minor
+- Owning phase: save/load v0 build, after P1
+- Source: design/agent-reports/review-saveload-cross-feature.md (M-4); design/agent-reports/architect-saveload-xfeature.md
+- Owed: Open (and, since SL-E23, an export) of app-data's `scan-records` shares `scan-records.lock` with Restore's writer, so while a scan runs Open shows T11 and an export shows T29, each untrue; otherwise Open shows T13. Fails closed. Conditions: the holder types the app-data `scan-records` path; a scan is running.
+
+## saveload-xfeature-m5
+
+- Tier: save/load v0 (cross-feature review, Minor; Brian 2026-11-09)
+- Status: deferred-minor
+- Owning phase: save/load v0 build, after P1
+- Source: design/agent-reports/review-saveload-cross-feature.md (M-5); design/agent-reports/architect-saveload-xfeature.md
+- Owed: `OpenFile::create` re-checks that no file exists and then renames: an export (which takes no lock) landing in that gap is replaced. Conditions: two windows; the same new name typed in both; the export's click timed into one stat-to-rename gap. Fix direction: `renameat2(RENAME_NOREPLACE)` (fallback where unsupported), `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`; the spec sentence then says "against other Refugium saves".
+
+## saveload-xfeature-m6
+
+- Tier: save/load v0 (cross-feature review, Minor)
+- Status: deferred-minor
+- Owning phase: save/load v0 build, after P1
+- Source: design/agent-reports/review-saveload-cross-feature.md (M-6); design/agent-reports/architect-saveload-xfeature.md
+- Owed: a symbolic link at an open save file's path, re-pointed to a copy while the file is open, lets a second window open the copy under its own lock; each window saves its own resolved file, and T20 fires on a changed file, so nothing is lost. Conditions: a symlinked save path; the link re-pointed while open; a second window opening it.
+
+## saveload-xfeature-n1
+
+- Tier: save/load v0 (cross-feature review, Nit)
+- Status: deferred-minor
+- Owning phase: save/load v0 build, after P1
+- Source: design/agent-reports/review-saveload-cross-feature.md (N-1); design/agent-reports/architect-saveload-xfeature.md
+- Owed: the developer-only `--screenshot` mode (crates/mr-gui/src/screenshot.rs:74 `File::create`) truncates a same-named file in its output folder, a save file included. Developer mode only; no holder path.
+
 ## s6-no-card-line-executor-kit
 
 - Tier: S6 (mr-gui Create step 6)
diff --git c/design/PLAN_gui_save_load_v0-coverage.tsv w/design/PLAN_gui_save_load_v0-coverage.tsv
index 0aefe97..2fcd45c 100644
--- c/design/PLAN_gui_save_load_v0-coverage.tsv
+++ w/design/PLAN_gui_save_load_v0-coverage.tsv
@@ -12,7 +12,7 @@ SL-2	**Body.** The body plaintext is a little-e	slp1_body_parse_outcomes,sl1_unk
 SL-2	0x0001 | item | 1 | item id (16 bytes from	slp1_saved_at_rewritten,slp1_draft_roundtrip
 SL-2	0x0002 | Create draft | 2 | the draft (§SL	slp1_draft_roundtrip
 SL-2	The Create draft's home tier is 2 because	slp1_draft_roundtrip
-SL-2	**Writing.** A save reads the whole open f	sl1_atomic_write,sl1_save_keeps_other_bytes,slp1_tmp_removed_on_failure,sl1_file_changed,slp1_t20_missing_or_size,slp1_folder_flush_error_ignored,slp1_tmp_left_over_replaced,slp1_tmp_symlink_refused,slp1_tmp_in_the_way_t17_names_it
+SL-2	**Writing.** A save reads the whole open f	sl1_atomic_write,sl1_save_keeps_other_bytes,slp1_tmp_removed_on_failure,sl1_file_changed,slp1_t20_missing_or_size,slp1_folder_flush_error_ignored,slp1_tmp_left_over_refused,slp1_tmp_symlink_refused,slp1_tmp_in_the_way_t17_names_it,slp1_opened_tmp_file_survives_other_save,slp1_lock_name_drops_trailing_dots,SL-E22,SL-E23
 SL-2	**Creating.** A new save file's 4,194,336	sl1_file_size_fixed,sl1_existing_name_refused,sl1_atomic_write,slp1_create_stat_error_fails_closed,slp1_create_rechecks_before_rename
 SL-2	**The lock.** While a window has a save fi	sl1_lock_second_window,sl1_lock_released_on_exit,slp1_lock_file_empty_never_deleted,slp1_close_releases_lock,slp1_symlinked_file_one_lock,slp1_symlinked_file_texts
 SL-2	**Secrets in memory (warned, proceeding).*	slp1_secrets_zeroize_on_drop
@@ -54,9 +54,11 @@ SL-6	Create has input and no file is open, or t	slp1_close_question_rules,sl1_cl
 SL-6	A Minted card is not saved as a text file	slp1_close_question_rules,sl1_close_question
 SL-6	Both: T16 "Close Refugium? Your work in Cr	slp1_close_question_rules,sl1_close_question,slp1_texts_match_spec
 SL-6	The buttons are today's "Close" and "Go ba	sl1_close_question,sl4_other_screen_unsaved
+SL-6	**Exports and the open file.** Every export	slp1_gui_export_refuses_open_file,existing:send_screen_builds_and_saves,slp1_texts_match_spec,SL-E23
 SL-6	**Lock and key at close.** Closing the win	slp1_close_releases_lock
 SL-7	Each text is shown where the action was ta	slp1_t18_read_failed,sl1_write_failed
 SL-7	**Write failed** (no space, permission, a	sl1_write_failed,slp1_texts_match_spec,slp1_tmp_in_the_way_t17_names_it
+SL-7	**In the way.** An entry is already at the	slp1_tmp_in_the_way_t17_names_it,slp1_tmp_left_over_refused,slp1_opened_tmp_file_survives_other_save,slp1_texts_match_spec,SL-E22
 SL-7	**Read failed** (Open, or a save's read):	slp1_t18_read_failed,slp1_texts_match_spec
 SL-7	**Lock failed** for a reason other than an	slp1_t19_lock_failed,slp1_texts_match_spec
 SL-7	**Changed.** A save finds the open file mi	slp1_t20_missing_or_size,sl1_file_changed,slp1_save_unknown_item_changed,slp1_texts_match_spec
@@ -113,9 +115,11 @@ SL-16	Architect plan STOP 2 and STOP 3, D-15 to D-18 | No spec text affected |	s
 SL-16	Architect plan r1 I-5, four parked minors | Yes: SL-E18 |	SL-E18,slp1_save_dialog_check_order,sl1_autosave,sl1_reserved_name_refused,sl1_file_changed
 SL-16	Architect plan r1 I-5, r1-m2, r1-m3, r2-m4, r2-m5 | No spec text affected |	NOT:parked or closed by the DISP lines, no spec text
 SL-16	Architect plan r1 I-6, close question from phase 5 | Yes: SL-E19 |	SL-E19,sl1_close_question,sl3_close_card_question
-SL-16	Architect whole-diff r1 Q1 and Q2, .tmp and linked files | Yes: SL-E20 |	SL-E20,slp1_tmp_left_over_replaced,slp1_tmp_symlink_refused,slp1_tmp_in_the_way_t17_names_it,slp1_symlinked_file_one_lock,slp1_symlinked_file_texts
+SL-16	Architect whole-diff r1 Q1 and Q2, .tmp and linked files | Yes: SL-E20 |	SL-E20,slp1_tmp_left_over_refused,slp1_tmp_symlink_refused,slp1_tmp_in_the_way_t17_names_it,slp1_symlinked_file_one_lock,slp1_symlinked_file_texts
 SL-16	Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |	NOT:tests and the plan gate only, no spec text
 SL-16	Architect whole-diff P2 O-1, cookie-paths reserved | Yes: SL-E21 |	SL-E21,sl1_reserved_name_refused
+SL-16	Architect cross-feature I-1, a save never removes its `.tmp` | Yes: SL-E22 |	SL-E22,slp1_tmp_left_over_refused,slp1_opened_tmp_file_survives_other_save,slp1_tmp_in_the_way_t17_names_it
+SL-16	Architect cross-feature I-2, exports refuse the open save file | Yes: SL-E23 |	SL-E23,slp1_gui_export_refuses_open_file,slp1_lock_name_drops_trailing_dots
 SL-17	start_screen_lists_every_profile	existing:start_screen_lists_every_profile
 SL-17	keyboard_only_from_start_to_a_screen	existing:keyboard_only_from_start_to_a_screen
 SL-17	round_entry_points	existing:round_entry_points
@@ -124,6 +128,7 @@ SL-17	create_print_button	existing:create_print_button,slp1_gui_save_label_disam
 SL-17	fold_r1_i2_close_question_on_every_route	existing:fold_r1_i2_close_question_on_every_route
 SL-17	create_minted_save_on_screen	existing:create_minted_save_on_screen
 SL-17	walk1_i1_save_by_tab_from_copy_all	existing:walk1_i1_save_by_tab_from_copy_all
+SL-17	send_screen_builds_and_saves	existing:send_screen_builds_and_saves
 SL-17	one per TRACE row	NOT:the Row index table (every TRACE row is an index row)
 SL-17	Each is RED before its build step	NOT:Implementer protocol (RED commit, then GREEN)
 SL-17	The plan adds the parser	ITEM:saveload-fuzz-target
diff --git c/design/PLAN_gui_save_load_v0.md w/design/PLAN_gui_save_load_v0.md
index 38afaf7..dc7ee13 100644
--- c/design/PLAN_gui_save_load_v0.md
+++ w/design/PLAN_gui_save_load_v0.md
@@ -426,10 +426,12 @@ Every TRACE row of the spec (52, `sl<phase>_...`) and the plan's own rows (`slp<
 | `slp1_create_stat_error_fails_closed` | view | save_file | P1a |
 | `slp1_kdf_error_fails_closed` | view | save_file | P1a |
 | `slp1_folder_flush_error_ignored` | view | save_file | P1a |
-| `slp1_tmp_left_over_replaced` | view | save_file | P1a |
+| `slp1_tmp_left_over_refused` | view | save_file | P1a |
 | `slp1_tmp_symlink_refused` | view | save_file | P1a |
 | `slp1_symlinked_file_one_lock` | view | save_file | P1a |
 | `slp1_create_rechecks_before_rename` | view | save_file | P1a |
+| `slp1_opened_tmp_file_survives_other_save` | view | save_file | P1a |
+| `slp1_lock_name_drops_trailing_dots` | view | save_file | P1a |
 | `sl1_save_any_step` | view | save_file | P1b |
 | `sl1_first_save_dialog` | view | save_file | P1b |
 | `sl1_password_mismatch` | view | save_file | P1b |
@@ -478,6 +480,7 @@ Every TRACE row of the spec (52, `sl<phase>_...`) and the plan's own rows (`slp<
 | `slp1_gui_save_label_disambiguated` | gui | save_load_behaviour | P1c |
 | `slp1_residual_writes_named` | gui | save_load_behaviour | P1c |
 | `slp1_gui_reopen_runs_calls` | gui | save_load_behaviour | P1c |
+| `slp1_gui_export_refuses_open_file` | gui | save_load_behaviour | P1c |
 | `slp1_kdf_frozen_values` | view | save_file | P1d |
 | `sl2_last_file` | view | save_file | P2 |
 | `slp2_last_file_written_atomic` | view | save_file | P2 |
@@ -530,9 +533,9 @@ Every TRACE row of the spec (52, `sl<phase>_...`) and the plan's own rows (`slp<
 
 ## Filters (machine-read; the gate runs and counts them)
 
-FILTER P1a view save_file sl1_file_size_fixed sl1_kdf_params sl1_wrap_k1 sl1_open_constant_work sl1_unknown_kinds_kept sl1_save_keeps_other_bytes sl1_atomic_write sl1_lock_second_window sl1_lock_released_on_exit sl1_password_nfkd sl1_empty_password sl1_wrong_password slp1_argon2id_rfc9106_vector slp1_xchacha_vector slp1_slot_index_arithmetic slp1_wrap_plaintext_layout slp1_seal_aad_binds_place slp1_open_size_check_first slp1_body_parse_outcomes slp1_full_t21 slp1_tmp_removed_on_failure slp1_saved_at_rewritten slp1_secrets_zeroize_on_drop slp1_lock_file_empty_never_deleted slp1_body_parser_never_panics slp1_save_unknown_item_changed slp1_create_stat_error_fails_closed slp1_kdf_error_fails_closed slp1_folder_flush_error_ignored slp1_tmp_left_over_replaced slp1_tmp_symlink_refused slp1_symlinked_file_one_lock slp1_create_rechecks_before_rename
+FILTER P1a view save_file sl1_file_size_fixed sl1_kdf_params sl1_wrap_k1 sl1_open_constant_work sl1_unknown_kinds_kept sl1_save_keeps_other_bytes sl1_atomic_write sl1_lock_second_window sl1_lock_released_on_exit sl1_password_nfkd sl1_empty_password sl1_wrong_password slp1_argon2id_rfc9106_vector slp1_xchacha_vector slp1_slot_index_arithmetic slp1_wrap_plaintext_layout slp1_seal_aad_binds_place slp1_open_size_check_first slp1_body_parse_outcomes slp1_full_t21 slp1_tmp_removed_on_failure slp1_saved_at_rewritten slp1_secrets_zeroize_on_drop slp1_lock_file_empty_never_deleted slp1_body_parser_never_panics slp1_save_unknown_item_changed slp1_create_stat_error_fails_closed slp1_kdf_error_fails_closed slp1_folder_flush_error_ignored slp1_tmp_left_over_refused slp1_tmp_symlink_refused slp1_symlinked_file_one_lock slp1_create_rechecks_before_rename slp1_opened_tmp_file_survives_other_save slp1_lock_name_drops_trailing_dots
 FILTER P1b view save_file sl1_save_any_step sl1_first_save_dialog sl1_password_mismatch sl1_existing_name_refused sl1_reserved_name_refused sl1_cancel_keeps_warning sl1_not_saved_note sl1_reopen_step sl1_file_changed sl1_write_failed slp1_draft_roundtrip slp1_draft_fields_accounted slp1_draft_no_results slp1_draft_schema_refusals slp1_save_dialog_gating slp1_save_dialog_check_order slp1_open_dialog_gating slp1_t11_before_kdf slp1_t14_no_create_draft slp1_open_first_create_item slp1_open_saves_to_opened_item slp1_t18_read_failed slp1_t19_lock_failed slp1_t20_missing_or_size slp1_folder_creation slp1_start_path slp1_name_as_typed slp1_autosave_due_rules slp1_open_refusal_rules slp1_save_line_states slp1_close_question_rules slp1_close_releases_lock slp1_highest_step_below slp1_tmp_in_the_way_t17_names_it slp1_symlinked_file_texts slp1_texts_match_spec slp1_draft_inputs_survive
-FILTER P1c gui save_load_behaviour sl1_open_button sl1_open_refused_with_work sl1_autosave sl1_close_due_save sl1_close_question slp1_gui_save_flow slp1_gui_open_flow slp1_gui_save_off_ui_thread slp1_gui_save_label_disambiguated slp1_residual_writes_named slp1_gui_reopen_runs_calls
+FILTER P1c gui save_load_behaviour sl1_open_button sl1_open_refused_with_work sl1_autosave sl1_close_due_save sl1_close_question slp1_gui_save_flow slp1_gui_open_flow slp1_gui_save_off_ui_thread slp1_gui_save_label_disambiguated slp1_residual_writes_named slp1_gui_reopen_runs_calls slp1_gui_export_refuses_open_file
 FILTER P1d view save_file slp1_kdf_frozen_values
 FILTER P2 view save_file sl2_last_file slp2_last_file_written_atomic slp2_save_dialog_ignores_last
 FILTER P2 gui save_load_behaviour slp2_gui_open_field
@@ -584,9 +587,11 @@ A TRACE row's expected output is its SL-14 row (the spec gate pins the sentence)
 | `slp1_create_stat_error_fails_closed` | (a) With a failing existence check (`Fail::Stat`), `create` returns `Err(CreateError::Write(e))` with `e.kind()` PermissionDenied, the log holds no `create` entry, and there is no file, no `.tmp` and the lock is free; (b) with the check failing only after the `.tmp` is written (`Fail::StatAfterTmp`), the same `Err(CreateError::Write(e))`, PermissionDenied, no file at the path, no `.tmp`, lock free | a failed existence check read as "no file" (a rename over a file that may exist) |
 | `slp1_kdf_error_fails_closed` | With services whose `kdf` is `KdfParams { m_kib: 1, passes: 1, lanes: 1 }`, `create` returns `Err(CreateError::Write(_))`, the log holds no `create` entry, there is no file and the lock is free; `open` of a file made with `KdfParams::TEST`, through such services, returns `Err(OpenError::Read(_))` (not `Unreadable`) and the lock is free | a KDF failure shown as T13, or a write after a failed derivation |
 | `slp1_folder_flush_error_ignored` | With a failing folder flush (`Fail::SyncDir`), `create` returns Ok and `save` returns Ok twice in a row (the second not `Changed`), the log holds `sync_dir` after each `rename`; with the fault cleared, a reopen under the password shows the second save's records | a folder flush failure reported as a failed save, or one that leaves the window's nonce stale (a false T20 next) |
-| `slp1_tmp_left_over_replaced` | A `<name>.tmp` left by a cut-off save is replaced: `create` makes the file (4,194,336 bytes) and no `.tmp` remains; a `.tmp` that is a second name of another file (hard link) is unlinked and created new by `save`, and that file keeps its 10 bytes | a save that writes through the `.tmp`'s existing file ("the .tmp's other name was written through") |
+| `slp1_tmp_left_over_refused` | A regular file at `<name>.tmp` (left by a cut-off save, or the holder's own) is never removed (SL-E22): `create` gives `TmpInTheWay`, no save file exists, the `.tmp` keeps its bytes; `save` over a `.tmp` that is a second name of another file (hard link) gives `TmpInTheWay` and that file keeps its 10 bytes | a save that removes or writes through the entry at its `.tmp` |
 | `slp1_tmp_symlink_refused` | A symbolic link at `<name>.tmp` fails `create`; the link's target keeps its 10 bytes, the link stays a link, no save file exists and the lock is free | a save through the link ("the save went through the link") |
 | `slp1_symlinked_file_one_lock` | A save file opened through a symbolic link: a second window opening the target is refused, the link stays a link and the target gets the save | two windows holding one file under two locks, or a link turned into a separate local file ("second window on the target opened", "link still a link", "target got the save") |
+| `slp1_opened_tmp_file_survives_other_save` | A save file `w.dat.tmp` opened in one window survives the autosave of `w.dat` in another: that save fails with T17b and `w.dat.tmp` still opens with its work (SL-E22) | a save that removes the `.tmp` ("holding saved work, was removed") |
+| `slp1_lock_name_drops_trailing_dots` | `w.dat`, `w.dat.`, `w.dat ` and `w.dat. .` all give the lock `w.dat.lock` and the `.tmp` `w.dat.tmp`; a name of dots only keeps its dots (SL-E23) | a lock name that keeps the trailing dot (Windows: two locks for one file) |
 | `slp1_create_rechecks_before_rename` | A file that appears while the key is derived (the first existence check says NotFound) gives `Exists` at the last check; that file is unchanged, no `.tmp` remains and the lock is free | a create that renames over a file that appeared meanwhile ("the file that appeared was replaced") |
 
 **P1b**
@@ -626,7 +631,7 @@ A TRACE row's expected output is its SL-14 row (the spec gate pins the sentence)
 | `slp1_close_question_rules` | The close question is none, T15, today's text or T16 by the five cases of SL-6 (D-9) | a card question lost when Create also has input |
 | `slp1_close_releases_lock` | Closing the window releases the lock and zeroizes K1 | a lock held after close |
 | `slp1_highest_step_below` | A draft saved on a step its inputs cannot open reopens on the highest openable step below it | a reopen on a step with missing inputs |
-| `slp1_tmp_in_the_way_t17_names_it` | A folder at `<name>.tmp` gives T17 naming the `.tmp`, in the dialog (first save) and in the save line (autosave); the folder stays, the first save makes no save file and the lock is free; with the folder removed the next save works and the line reads T2 | a T17 naming the save file, or a save that removes the entry |
+| `slp1_tmp_in_the_way_t17_names_it` | A folder at `<name>.tmp` gives T17b (SL-E22) naming the `.tmp`, in the dialog (first save) and in the save line (autosave); the folder stays, the first save makes no save file and the lock is free; with the folder removed the next save works and the line reads T2 | a T17 naming the save file, or a save that removes the entry |
 | `slp1_symlinked_file_texts` | A file opened through a symbolic link names the file it names in T2 ("Autosave is on: real.dat.") and no `.lock` is made beside the link | a text naming the link, or a lock file beside the link ("a lock file beside the link") |
 | `slp1_texts_match_spec` | Each of the 22 texts T1 to T21 (with T6b) in `texts` equals the text quoted for it in the spec, with white space folded | a text changed in the code or in the spec alone |
 | `slp1_draft_inputs_survive` | For four fixtures every input the draft writes reads back equal through the model's own accessors, and the same edits made after the load keep the key fields and give the same ids | a writer that emits a constant for any input ("an input read back changed"), or a next id lost after a removal ("kept keys or next ids differ after the load") |
@@ -645,6 +650,7 @@ A TRACE row's expected output is its SL-14 row (the spec gate pins the sentence)
 | `slp1_gui_save_off_ui_thread` | With a 1 s write delay injected, a key typed during the save reaches the field within 500 ms | a save run on the event loop |
 | `slp1_gui_save_label_disambiguated` | create_print_button's press reaches the kit-notes Save and not the header Save (r1-m10) | a test that takes the first Save by label |
 | `slp1_residual_writes_named` | A test root under CARGO_TARGET_TMPDIR holds the home, XDG and APPDATA config folders of the services' ConfigEnv; after a save into its home and an open, the files (not folders) under the root are exactly the save file and its .lock; no .tmp; from P2 also `last-save-path` in the app-data folder | a stray .tmp or log file |
+| `slp1_gui_export_refuses_open_file` | With `work.dat` open (and `other.dat` held by another lock), "Save as text file…" to its path, `home/../home/work.dat`, `other.dat`, a symbolic link to `work.dat` (Unix) and `work.dat.` and `WORK.DAT` (Windows) each show T29 in the dialog, ask no Replace question, and Replace shows T29 again; both files keep their bytes; with `other.dat`'s lock free its export asks Replace; Go back, then Close asks the close question, not T15 or T16 (SL-E23) | an export that writes over the open save file ("the Replace question was asked for an open save file") |
 | `slp1_gui_reopen_runs_calls` | A draft saved on the seat step with the path line shown reopens on step 3 with the path line call run again (`path-state` 1) | a reopen that says the path shows once the node is synced with the node Synced ("after reopen the path line is") |
 
 **P1d**
@@ -745,6 +751,7 @@ CHANGE gui create_round_behaviour create_print_button P1c
 CHANGE gui create_round_behaviour fold_r1_i2_close_question_on_every_route P1c
 CHANGE gui round_screens create_minted_save_on_screen P1c
 CHANGE gui round_screens walk1_i1_save_by_tab_from_copy_all P1c
+CHANGE gui send_behaviour send_screen_builds_and_saves P1c
 
 Also changing (r3-m7, not in SL-17's table; checked as constants and files):
 
@@ -828,6 +835,8 @@ ERRATA SL-E18 P1b
 ERRATA SL-E19 P5
 ERRATA SL-E20 P1a,P1b
 ERRATA SL-E21 P2
+ERRATA SL-E22 P1a,P1b
+ERRATA SL-E23 P1a,P1c
 
 ## Dispositions (machine-read; every `saveload-*` FOLLOWUPS entry that is deferred-minor, owed-to-build or open)
 
@@ -912,6 +921,12 @@ DISP saveload-whole-diff-r2s2-n1 apply P2 the fix of whole-diff-saveload-r2-s2 N
 DISP saveload-whole-diff-r2s2-n2 park after v0 (the r1 fold report's gh rerun line lacks -R; a report text, nothing to build; FOLLOWUPS saveload-whole-diff-r2s2-n2)
 DISP saveload-whole-diff-p2-m1 park after v0 (sl2_last_file pins neither a folder at the last path nor a non-UTF-8 settings file; FOLLOWUPS saveload-whole-diff-p2-m1)
 DISP saveload-whole-diff-p2-n1 park after v0 (last::read reads a FIFO or huge settings file on the UI thread; FOLLOWUPS saveload-whole-diff-p2-n1)
+DISP saveload-xfeature-m1 park after v0 (two processes share last-save-path.tmp; FOLLOWUPS saveload-xfeature-m1)
+DISP saveload-xfeature-m3 park after v0 (Open's lock probe leaves an empty .lock; FOLLOWUPS saveload-xfeature-m3)
+DISP saveload-xfeature-m4 park after v0 (scan-records shares its lock; untrue T11 or T29 during a scan; FOLLOWUPS saveload-xfeature-m4)
+DISP saveload-xfeature-m5 park after v0 (create's re-check to rename gap against an export; FOLLOWUPS saveload-xfeature-m5)
+DISP saveload-xfeature-m6 park after v0 (a symbolic link re-pointed while open; FOLLOWUPS saveload-xfeature-m6)
+DISP saveload-xfeature-n1 park after v0 (the --screenshot mode truncates a same-named file; FOLLOWUPS saveload-xfeature-n1)
 DISP saveload-add-to-existing-file park Brian (a convenience step after phase 7)
 DISP saveload-secret-hardening park A5b (plan A5b: password widget, K1 arena, backup exclusion)
 DISP saveload-p1a-secret-review park A5b (plaintext zeroize on drop, 0o600 temp and lock files; secret handling never gates)
diff --git c/design/SPEC_gui_save_load_v0.md w/design/SPEC_gui_save_load_v0.md
index d506076..99e961d 100644
--- c/design/SPEC_gui_save_load_v0.md
+++ w/design/SPEC_gui_save_load_v0.md
@@ -124,9 +124,9 @@ its salt is the salt it was opened with (§SL-7 "Changed"), seals slot 0's body
 fresh nonce, leaves every other byte as it read it, writes the result to `<file name>.tmp`
 beside it, flushes it, renames it over the file, and flushes the folder (Unix), in the order the scan
 record does (at crates/refugium-view/src/restore/scan_record.rs:L526-L545 "File::create(&tmp)").
-The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension).
+The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension), once the name's trailing dots and spaces are dropped (Windows drops them itself, so `w.dat.` and `w.dat` are one file there); the `.lock` name below is made the same way.
 A save never writes bytes outside [32, 1,048,608) differently from the bytes it read.
-The `.tmp` is created new, so an entry already at its name is never written through: a regular file there (what a save cut off by a crash leaves; the window holds the lock) is removed and the `.tmp` created once more; anything else (a symbolic link, a folder), or a failure of that removal or second creation, fails the save with T17 whose `<path>` is the `.tmp`, and leaves the entry as it is.
+The `.tmp` is created new, so an entry already at its name is never written through and never removed: any entry there (a regular file, which may be the holder's own, a symbolic link, a folder) fails the save with T17b (§SL-7 "In the way") and is left as it is. Only `last-save-path` (§SL-8), in the app-data folder, removes a regular file left at its `.tmp` and creates the `.tmp` once more.
 
 **Creating.** A new save file's 4,194,336 bytes come from the OS CSPRNG; then the salt is
 kept, K1 is made, slot 0's wrap and body are sealed, and the file is written as above
@@ -297,6 +297,8 @@ The buttons are today's "Close" and "Go back" (*default*). With an open file who
 succeed, closing writes any due save and asks nothing about the draft; from phase 4, input on
 the screen that is not the open item still asks (§SL-10).
 
+**Exports and the open file.** Every export (Create's "Save as text file…" and kit-notes Save, Send's PSBT Save) checks its path before the Replace question, on Save and again on Replace: when the path names a save file a window has open, this window or another (its `.lock` is there and held, Open's test for T11), the export writes nothing, asks no Replace question, and its dialog stays open with the path and shows T29 "This is the open save file. Choose another name." in its message line. With no save file open anywhere, exports are unchanged.
+
 **Lock and key at close.** Closing the window releases the lock and zeroizes K1.
 
 ## SL-7 Failures (phase 1)
@@ -307,6 +309,7 @@ dialog is open, else as the save line (hint role, amber).
   "Refugium could not write <path>: <error>." (at crates/refugium-view/src/create/texts.rs:L254 "Refugium could not write {path}: {error}.").
   With an open file, autosave tries again at the next change and at the next Save; the
   close question counts the work as not saved until a save succeeds.
+- **In the way.** An entry is already at the save's `.tmp` name (§SL-2 "Writing"): T17b "Not saved: something is in the way at <path>. Move or rename it, then save again." whose `<path>` is the `.tmp`. Nothing is written or removed; with an open file, autosave tries again as after a write failure.
 - **Read failed** (Open, or a save's read): T18 "Refugium could not read <path>: <error>."
 - **Lock failed** for a reason other than another window (a folder that refuses locks):
   T19 "Refugium could not lock <path>: <error>." Nothing is opened or created.
@@ -544,6 +547,8 @@ One line each: the old text (as at origin/main), what it becomes, and why.
 - **SL-E19 (architect, plan r1 I-6).** §SL-9's T28 (at design/SPEC_gui_save_load_v0.md@origin/main:L360 "When Close would end Create while") and §SL-6's card-only close question apply with a file open in phases 1 to 4 only; from phase 5 the Mint-time save holds the card in the file, so neither can be asked, and phase 5 removes Close's T28 branch. Why: §SL-11 "The card's close question" makes the card saved; a question no route reaches cannot be tested.
 - **SL-E20 (architect, whole-diff r1 Q1, Q2).** §SL-2 "Writing" (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension).") and "The lock" (at design/SPEC_gui_save_load_v0.md@origin/main:L140-L141 "The lock is on a separate file because each save renames a new file into place.") gain: the `.tmp` created new, a regular file left at its name removed first, any other entry a T17 naming the `.tmp`; and a save file opened through a symbolic link resolved once, its lock, `.tmp`, rename and texts beside and naming the file it names. Why: each closes a case where a save wrote through a file or link the holder never named, or two windows held one file under two locks (whole-diff s1 I-1, I-3), using texts the spec already has.
 - **SL-E21 (architect, whole-diff P2 O-1).** §SL-4's check 2 (at design/SPEC_gui_save_load_v0.md@origin/main:L213 "begins `scan-records.`") gains `cookie-paths`, the remembered cookie files' list (SPEC_ui §4.2.1 "Remembered cookie files"), which Refugium writes in the app-data folder by renaming `cookie-paths.tmp` over that name. Why: a save file named `cookie-paths` there was accepted and later replaced, without a word, when a Connect remembered a cookie file (whole-diff-saveload-p2 O-1, FOLLOWUPS saveload-whole-diff-p2-o1); `cookie-paths.tmp` is already refused by the `.tmp` rule, and T6b's text is unchanged.
+- **SL-E22 (architect, cross-feature I-1; Brian 2026-11-09).** §SL-2 "Writing" (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension)."), as SL-E20 amended it, is partly reversed: a save never removes an entry at its `.tmp` name, a regular file included, and fails with the new T17b (§SL-7 "In the way") naming the `.tmp`; only app-data's `last-save-path` still removes a `.tmp` it left. Why: the holder's own file (a card text, a file opened through Open) at `<save>.tmp` was removed without a word by the next autosave (review-saveload-cross-feature I-1); T17's OS error gave the holder no step, and the step it suggests (delete) can lose that same file.
+- **SL-E23 (architect, cross-feature I-2; Brian 2026-11-09).** §SL-6 (at design/SPEC_gui_save_load_v0.md@origin/main:L288 "Closing Refugium asks the close question when work would be lost") gains "Exports and the open file": every export refuses, with the new T29, a path whose `.lock` is held by any window, before the Replace question; and §SL-2's `.tmp` and `.lock` names drop the file name's trailing dots and spaces (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension)."). Why: an export with Replace wrote a text file over the open save file, which the next save then refused with T20 and the close question did not count, so the work was lost (review-saveload-cross-feature I-2); on Windows `w.dat.` named the same file under another lock.
 
 No spec text affected by: walk step 4 (the T1 note is new text; no spec line says unsaved input survives a crash), walk step 7 (no spec line on windows or locks of a profile file), architect §4 (no spec line lists the file's record kinds), architect §5 (the write rule matches §10.3's "atomic writes" in plan A5) and architect §7 (hazards, all honoured above).
 
@@ -592,6 +597,8 @@ One line per ruling: does it contradict existing spec or plan text?
 | Architect whole-diff r1 Q1 and Q2, .tmp and linked files | Yes: SL-E20 |
 | Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |
 | Architect whole-diff P2 O-1, cookie-paths reserved | Yes: SL-E21 |
+| Architect cross-feature I-1, a save never removes its `.tmp` | Yes: SL-E22 |
+| Architect cross-feature I-2, exports refuse the open save file | Yes: SL-E23 |
 
 ## SL-17 Tests
 
@@ -607,6 +614,7 @@ One line per ruling: does it contradict existing spec or plan text?
 | mr-gui create_round_behaviour::fold_r1_i2_close_question_on_every_route | §SL-6: the question's text is T16 |
 | mr-gui round_screens::create_minted_save_on_screen | §SL-4: the header Save is a second button labelled "Save"; the kit-notes Save is pressed by its id |
 | mr-gui round_screens::walk1_i1_save_by_tab_from_copy_all | §SL-4: the header Save is a Tab stop in the header, always in view like "Back to start" |
+| mr-gui send_behaviour::send_screen_builds_and_saves | §SL-6 "Exports and the open file": the PSBT Save refuses an open save file's path with T29 |
 
 **New tests**: one per TRACE row (§SL-14), named by its rule id. Rows of phase 1 that test
 the format live in a new refugium-view `tests/save_file.rs`; the screen rows in a new mr-gui
@@ -616,7 +624,7 @@ fuzz target (plan A5a) and the KDF benchmark, which are not TRACE rows.
 ## SL-18 Build impact (each a FOLLOWUPS entry, `owed-to-build` unless marked deferred)
 
 1. `saveload-spec-ui-pointer`: SPEC_ui §10.3 gets "Save files (v0) are specified in design/SPEC_gui_save_load_v0.md." when phase 1 lands.
-2. `saveload-errata-fold`: the errata SL-E1 to SL-E21 are folded into the plan and SPEC_ui in the phase that makes each true (SL-E1 to SL-E13, SL-E15, SL-E16, SL-E18 and SL-E20 with phase 1, SL-E21 with phase 2, SL-E14 with phase 4, SL-E17 with phase 3, SL-E19 with phase 5; SL-E17 to SL-E21 edit only this spec).
+2. `saveload-errata-fold`: the errata SL-E1 to SL-E23 are folded into the plan and SPEC_ui in the phase that makes each true (SL-E1 to SL-E13, SL-E15, SL-E16, SL-E18, SL-E20, SL-E22 and SL-E23 with phase 1, SL-E21 with phase 2, SL-E14 with phase 4, SL-E17 with phase 3, SL-E19 with phase 5; SL-E17 to SL-E23 edit only this spec).
 3. `saveload-crates`: phase 1 adds `argon2`, `chacha20poly1305` (XChaCha20-Poly1305), a CSPRNG source and `unicode-normalization` (already in Cargo.lock through `bip39` and `mr-codec`) to the workspace, each passing `cargo deny`; phase 7 adds `zxcvbn`.
 4. `saveload-kdf-benchmark`: phase 1 measures one unlock of the release build on the reference machine (§SL-2), raises the passes until it takes at least 1 s there, and freezes v0's values.
 5. `saveload-fuzz-target`: a fuzz target for the body parser (records, lengths, unknown kinds).
@@ -631,8 +639,8 @@ Every point neither source decided is ruled (`design/agent-reports/architect-sav
 The texts and words below are in neither source: they stand as written, auto-approved by
 Brian's ruling of 2026-10-14 (wordings deferred), and go on the wording-review master list
 (§SL-18 item 9):
-- the texts T2, T3, T4, T5, T6b, T7, T8, T8b, T8c, T9, T10, T12, T14, T15, T16, T18, T19, T20, T21,
-  T23, T25, T26, T27 and T28, T15's and T16's "Restore" forms (§SL-10) and T8c's (§SL-9);
+- the texts T2, T3, T4, T5, T6b, T7, T8, T8b, T8c, T9, T10, T12, T14, T15, T16, T17b, T18, T19, T20, T21,
+  T23, T25, T26, T27, T28 and T29, T15's and T16's "Restore" forms (§SL-10) and T8c's (§SL-9);
 - the field labels "Save to", "Password", "Password again" and "Open from", the spoken
   ", hidden", "Saving…" and "Opening…", the header button "Close" (§SL-9), and the order
   of the Save and Open checks;
```

## Essential files (GREEN tree line numbers)

- crates/refugium-view/src/saveload/file.rs:266-290 (`with_suffix`, `is_open_save_file`), :327-350 (`write_tmp`, from fix-I1.diff)
- crates/refugium-view/src/saveload/model.rs:150-153, :300, :644 (T17b)
- crates/refugium-view/src/saveload/texts.rs:1-4, :43-56 (T17b, T29)
- crates/mr-gui/src/save_load.rs:73-78; crates/mr-gui/src/create_round.rs:720-731; crates/mr-gui/src/balance_round.rs:366-376
- crates/mr-gui/tests/save_load_behaviour.rs:770-850; crates/mr-gui/tests/send_behaviour.rs:305-330
- design/SPEC_gui_save_load_v0.md:122-130, :300, :312, :550-551
- this report, Appendices A and B

Counts: Critical 0, Important 2 (I-1, I-2; stand until the RED/GREEN fold lands), Minor 6 (M-1, M-3, M-4, M-5, M-6 kept; M-2 closed by GREEN), Nit 1 (N-1); open questions for Brian 2 (Q1, Q2).
