architect saveload-whole-diff-r1: 4 answered; 0 prior rulings changed

Brief: coordinator/briefs/architect-saveload-whole-diff-r1.md. Worktree read at b03dc24 (crates/ equal to 8b9cf7c9: `git diff --stat 8b9cf7c9 HEAD -- crates/` is empty). I built nothing, as the brief requires. Every RED expectation below comes from the reviewers' probe logs (/scratch/cache/whole-diff-saveload/s1/probe*.log, s2/try.out) or is derived from the code at the cited lines. The fold's RED run is the gate. Code blocks are compact: the fold runs `cargo fmt` on them. The report is longer than the ~150-line format because the Fold list carries the exact test text the brief asks for (prose is within it). Any fold change beyond fmt, or a compile fix that alters an assertion, is a STOP back to the architect.

## Q1 (s1 I-1, the STOP): `.tmp` in the way
**Answer.** The `.tmp` is opened `create_new`. When that create fails, look at the name without following links (`symlink_metadata`):
- **Regular file** (what a save cut off by a crash leaves; this window holds the lock): remove it and create once more.
- **Anything else** (a symbolic link, a folder, any other object), or a failure of that removal or of the second create: the save fails with a new error, `TmpInTheWay`. T17's `<path>` is the `.tmp`, and the entry is left as it is.
- **Nothing at the name**: a plain T17 naming the save file, as today.

**Why.** T6b and SL-E9 already reserve `<name>.tmp` as Refugium's own name (spec L211-213). The lock guarantees that no other Refugium writer is using that name (file.rs:321 takes it before anything), so a regular leftover is stale and removing it loses nothing.
- Option (b) would stall every autosave after a crash until the holder deletes a file they never made. That is more holder steps for no safety.
- Unlink-then-create-new never writes through an existing inode, so hard links (probe1: "victim.txt was overwritten with 4194336 bytes") and symlinks are both safe.
- T17 naming the save file with "File exists" invites the holder to delete the save file. Naming the `.tmp` points at the entry that must move.
- Checked in std source (nightly-2026-04-27, fs.rs ~1785): create_new means "No file is allowed to exist at the target location, also no (dangling) symlink". Measured on Linux: O_EXCL gives EEXIST on a directory and on a dangling link. The type check after the failure is OS-neutral, so it also covers Windows, where create_new on a folder may give a different error.

s1's row `s1_existing_tmp_file_survives_create` contradicts this ruling and is dropped.

**Changes.**
- file.rs: `StdOps::create`, `write_tmp`, a new provided `FileOps::is_regular_file`, the `TmpInTheWay` variants, and the map_err calls at :377 and :538.
- model.rs: two new arms.
- Spec: SL-E20 (Q4). RED rows R1-R3.
- Fold needed: yes (rows F1, F2).

## Q2 (s1 I-3 display): resolved path, only when the path itself is a link
**Answer.** A provided `FileOps::resolve` follows a path only when it is itself a symbolic link (`fs::canonicalize`); any other path is returned unchanged. It is called in two places:
- In `OpenFile::open`, after the existence check (NotFound stays T10, other errors T18) and before the lock. The resolved path is stored, so T2, T17, T18 and T20 (all taken from `file.path()`: model.rs:532-545, 600, 610, 615-616) name the file actually written.
- In `OpenDialog::press_open`, before its lock probe (model.rs:412). Otherwise the probe leaves a stray `<link>.lock`, and `self.resolved` would name the link.

T10 keeps the typed path.

**Why.** Resolving every path would change the display on macOS (/tmp -> /private/tmp), and on Windows it would give the `\\?\` verbatim form for every file. Resolving only a link changes no display for any non-link path on any OS. A folder link needs no resolving: the lock file reached through it is the same inode, so the lock is shared.
- The verbatim form then appears only for a Windows file symlink, which is rare and needs privilege. It is still a correct path that names the real file. Accepted, no new dependency.
- Rejected: the typed path. It needs two paths per open file and a mixed rule for which one the `.tmp` texts name.

**Changes.** file.rs `open`, model.rs `press_open`, spec SL-E20, rows R4 and R5. Fold needed: yes (F3).

## Q3: each remaining C/I
- **s1 I-1 mechanics: needs this ruling.** The reviewer's `create_new` and the "remove only after its own create" rule are kept. Added: the regular-file retry, `TmpInTheWay`, and T17 naming the `.tmp`. Text in F1 and F2.
- **s1 I-2: transcription.** The reviewer's scratch diff (s1 wt: create_round.rs `start_due_path_call`, and the save_load.rs call after `invoke_navigate(Route::CreateSetup)`) is exact and correct. One correction: s1's cite save_load.rs:360-364 is stale; the call goes at save_load.rs:386-388 (inside `if opened {`). Only `path_call_due` (create/mod.rs:3220) needs a re-run: Mint takes no inputs, so the fix is complete. The row is `slp1_gui_reopen_runs_calls` (P1c). Its RED is confirmed: probe2.log. Text in F4.
- **s1 I-3 mechanics: needs this ruling.** The reviewer resolved every path, only in `open`, and kept the typed name for display. This ruling instead resolves only a link, also in `press_open`, and displays the resolved name. Text in F3.
- **s2 I-1: needs a ruling.** The ruling: read the spec instead of s2's hard-coded table. A table is a second copy of the words, so an erratum that changes a text in the spec alone still passes. Reading the spec pins code and spec to each other, with crates/refugium-view/tests/wizard_texts.rs as the precedent. I simulated the parser in Python on head: 22 constants found, 0 differ (T7 and T12 use `\u{2026}`). Text in F5.
- **s2 I-2: needs a ruling.** s2's names-only test is folded into one test that reads back every leaf the writer emits, through the model's own accessors, compared with the model that was saved (never with re-encoded bytes). Across the four fixtures every field takes at least two values, so a writer that emits any constant fails. The fields read back (draft.rs line: accessor):
  - Top level: step 279 `current_step`, entry 280, level 281, preset 282, slot 283 `slot_table`, seats 286 `seat_letter`, sibling 287 `sibling_tick`, first_words 288 `first_word_checks`, letters.held 222 `seed_letter` over `build_seeds`, keys 292 `keys_values`. Schema and network are already checked by the reader.
  - Rows (121-129): id, ticks `roles`, numbers `token`, name `name`, sets `kit_letters` per `Role::ALL`, heir_card `heir_card`.
  - People (142-146): id, name `person_name`, ticks `person_roles`, numbers `person_title`, heir_card `person_heir_card`.
  - Refuges (198-202): id, band, name, classic, and the paths list.
  - Paths (174-185): id, kind, people, keys, keys_after, unit, decay `field_text(DecayWait)`, wait_on, wait `field_text(Wait)`, nb_on, nb_mode, nb `field_text(NotBefore)`.
  - key_ids 293: after the load, the same plane edit on both models must keep the same key fields (mod.rs:800-814 clears a field whose key_id differs).
  - The three next_ids (154, 214, 285) and next_path 215: after the load, the same adds on both models must give the same ids.

  New fixtures: `bmo_every_field` (a Classic slot table, a third eligible person Dan, a Decaying path 3-of-3 then 2 in days with a decay wait, a wait, and a Date not-before) and `example_open` (Ben's card Open). Text in F6.
- **s2 I-3: fix correct, test text owed.** Exact text in F7. It uses a new `Fail::MissingBeforeTmp` in the existing TestOps instead of a new wrapper type.
- **s2 I-4: transcription.** Replace only the `c=$(...)` command on scripts/plan-saveload-gate.sh:62; `d=` on the same line stays. I ran the awk read-only at head and it prints `saveload-errata-fold`, rc 0. s2's caveat stands: after P7 there is no owed-to-build entry, `c` is empty, and the proof fails closed with "did not fail as expected". Text in F8.

## Q4: errata
**One erratum, SL-E20.** It is needed (memory `ruling-needs-erratum`): Q1 and Q2 add behaviour that the frozen SL-2 "Writing" (head L122-129) and "The lock" (head L134-141) do not state. It does not contradict SL-4 step 4's "a partly written `.tmp` is removed" (L219): the entry left in place is not one this save wrote.
- `spec-preamble-frozen` is about the mr spec, but I apply its rule here too: this spec's preamble is not touched. The history goes in the SL-15 bullet and the SL-16 row.
- No erratum for s1 I-2: it makes L274 "Create runs again the mr calls its inputs need" true.
- No erratum for s2 I-1..I-4: tests and the gate only. Their SL-16 row says "No spec text affected".
- The SL-E20 cites are base-rev line numbers (SL_BASE_REV 9565dc06): L129, and L140-L141. Both match base text, checked with `git show 9565dc06…:design/SPEC_gui_save_load_v0.md | sed -n '129p;140,141p'`.
- SL-18 item 2 (head L612) counts errata "SL-E1 to SL-E19", so it changes too (F9).

## Fold list
Every row's view RED command is `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file <row>`; for the gui row, `-p mr-gui --test save_load_behaviour`. "RED" means the stated output on b03dc24 with only the tests added; GREEN means `1 passed` after the code rows.

**F1 file.rs (s1 I-1, Q1).**
- In the `FileOps` trait (after `lock`, :65), add provided methods:
  `/// Whether a regular file (not a link, not a folder) is at `path` (SL-E20).` `fn is_regular_file(&self, path: &Path) -> io::Result<bool> { fs::symlink_metadata(path).map(|m| m.file_type().is_file()) }`
  `/// The file `path` names: a path that is itself a symbolic link resolved, any other as it is (SL-E20).` `fn resolve(&self, path: &Path) -> io::Result<PathBuf> { if fs::symlink_metadata(path)?.file_type().is_symlink() { fs::canonicalize(path) } else { Ok(path.to_path_buf()) } }`
- The :55 doc "Create (or truncate) the file at `path` for writing." becomes "Create the file at `path` new for writing; any entry already there is an error."
- :98 becomes `Ok(Box::new(DiskFile(OpenOptions::new().write(true).create_new(true).open(path)?)))`.
- `CreateError` (after `Write`, :215) and `SaveError` (after `Write`, :230) each gain `/// Something other than a regular file is at the `.tmp` name, or it could not be replaced (T17 naming the `.tmp`, SL-E20).` `TmpInTheWay(io::Error),`
- `write_tmp` (:281-292) becomes:
```rust
enum TmpError { Write(io::Error), InTheWay(io::Error) }
/// Write `bytes` to the temporary file, created new: an entry already at its name is never written
/// through. A regular file there (a save cut off by a crash; this window holds the lock) is removed and
/// the create tried once more; anything else, or a failure of that removal or second create, is
/// `InTheWay` (SL-2 "Writing", SL-E20). A failure after this call's own create removes the file.
fn write_tmp(svc: &SaveServices, tmp: &Path, bytes: &[u8]) -> Result<(), TmpError> {
    let mut w = match svc.ops.create(tmp) {
        Ok(w) => w,
        Err(e) => match svc.ops.is_regular_file(tmp) {
            Ok(true) => svc.ops.remove(tmp).and_then(|()| svc.ops.create(tmp)).map_err(TmpError::InTheWay)?,
            Ok(false) => return Err(TmpError::InTheWay(e)),
            Err(_) => return Err(TmpError::Write(e)),
        },
    };
    let written = w.write_all(bytes).and_then(|()| w.flush());
    drop(w);
    if written.is_err() { let _ = svc.ops.remove(tmp); }
    written.map_err(TmpError::Write)
}
```
- :377 becomes `write_tmp(svc, &tmp, &file).map_err(|e| match e { TmpError::Write(e) => CreateError::Write(e), TmpError::InTheWay(e) => CreateError::TmpInTheWay(e) })?;` and :538 the same with `SaveError`.
- model.rs: after :290 add `Err(CreateError::TmpInTheWay(e)) => with_error(T17, &tmp_path(&path), &e),`. After :616 add `Err(SaveError::TmpInTheWay(e)) => self.last_error = Some(with_error(T17, &tmp_path(&path), &e)),` model.rs:8-10's `use super::file::{…}` gains `tmp_path`.
- Spec, at the end of the "Writing" paragraph (new line after head L129): "The `.tmp` is created new, so an entry already at its name is never written through: a regular file there (what a save cut off by a crash leaves; the window holds the lock) is removed and the `.tmp` created once more; anything else (a symbolic link, a folder), or a failure of that removal or second creation, fails the save with T17 whose `<path>` is the `.tmp`, and leaves the entry as it is."

**F2 RED rows R1-R3 (Q1).** Plan rows: R1 and R2 in P1a, R3 in P1b. Coverage: TSV line 15 (Writing) gains all three; line 59 (Write failed) gains R3.
```rust
#[test]
fn slp1_tmp_left_over_replaced() {
    let d = scratch("tmp-left-over"); let svc = std_services(); let path = d.join("work.dat");
    fs::write(tmp_path(&path), b"cut off by a crash").unwrap();
    let mut f = create_file(&svc, &path, "pw", vec![draft(1, 10)]);
    assert_eq!(fs::metadata(&path).unwrap().len(), FILE_SIZE as u64);
    assert!(!tmp_path(&path).exists(), "the leftover .tmp is gone");
    fs::write(d.join("victim.txt"), b"other file").unwrap();
    fs::hard_link(d.join("victim.txt"), tmp_path(&path)).unwrap();
    let id = item_id(&f);
    f.save(id, &[draft(2, 10)]).unwrap();
    assert_eq!(fs::read(d.join("victim.txt")).unwrap().len(), 10, "the .tmp's other name was written through");
    assert!(!tmp_path(&path).exists());
}
#[cfg(unix)]
#[test]
fn slp1_tmp_symlink_refused() {
    let d = scratch("tmp-symlink"); let svc = std_services(); let path = d.join("work.dat");
    fs::write(d.join("victim.txt"), b"other file").unwrap();
    std::os::unix::fs::symlink(d.join("victim.txt"), tmp_path(&path)).unwrap();
    let r = OpenFile::create(&svc, &path, pw("pw"), 1, vec![draft(1, 10)]);
    assert!(r.is_err(), "the save went through the link");
    drop(r);
    assert_eq!(fs::read(d.join("victim.txt")).unwrap().len(), 10);
    assert!(fs::symlink_metadata(tmp_path(&path)).unwrap().file_type().is_symlink());
    assert!(!path.exists() && lock_is_free(&path));
}
#[test]
fn slp1_tmp_in_the_way_t17_names_it() {
    let dir = scratch("p1b-tmp-in-the-way"); let svc = std_p1b(&dir);
    let path = dir.join("work.dat"); let tmp = tmp_path(&path); let m = example();
    let head = format!("Refugium could not write {}: ", shown(&tmp));
    fs::create_dir_all(&tmp).unwrap();
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(!ok && d.message().is_some_and(|t| t.starts_with(&head)), "{:?}", d.message());
    assert!(tmp.is_dir() && !path.exists() && lock_is_free(&path));
    fs::remove_dir(&tmp).unwrap();
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    fs::create_dir_all(&tmp).unwrap();
    let job = session.begin_save(m.to_draft()).unwrap(); session.finish_save(job.run());
    let line = session.save_line(true).text().map(str::to_owned);
    assert!(line.as_deref().is_some_and(|t| t.starts_with(&head)), "{line:?}");
    assert!(session.is_open() && tmp.is_dir());
    fs::remove_dir(&tmp).unwrap();
    let job = session.begin_save(m.to_draft()).unwrap(); session.finish_save(job.run());
    assert_eq!(session.save_line(true).text(), Some("Autosave is on: work.dat."));
}
```
Expected RED output:
- R1: `left: 4194336` / `right: 10` "the .tmp's other name was written through" (as probe1's victim).
- R2: `the save went through the link`.
- R3: the first assert, with `Some("Refugium could not write <dir>/work.dat: Is a directory (os error 21).")`.

**F3 Q2 / s1 I-3.**
- file.rs `open`: after the len check (:410-416), insert `// One file, one lock: a path that is a symbolic link is followed once, here (SL-E20).` `let real = svc.ops.resolve(path).map_err(OpenError::Read)?;` `let path = real.as_path();`
- model.rs `press_open`: after the len match (:398-408), insert `let path = match svc.ops.resolve(&path) { Ok(p) => p, Err(e) => { self.message = Some(with_error(T18, &path, &e)); return None; } };`
- Spec, at the end of "The lock" (new line after head L141): "A path that is itself a symbolic link is resolved once, when the file is opened: the lock, every read, the `.tmp` and the rename are beside the file it names, and every text that names the open file names that file."
- Rows:
  - R4 `slp1_symlinked_file_one_lock` (P1a, unix): s1's `s1_symlinked_save_file` body verbatim (s1 report L98-116), with `svc()` replaced by `std_services()`, `Password::new("pw")` by `pw("pw")`, and `rec()` by `vec![draft(1, 10)]`. RED: "second window on the target opened: true; link still a link: false; target got the save: false" (probe1b).
  - R5 `slp1_symlinked_file_texts` (P1b, unix). Expected RED: `left: Some("Autosave is on: work.dat.")` / `right: Some("Autosave is on: real.dat.")`. The second assert fails with the reviewer's open-only fix.
  - Both go on TSV line 17 (The lock).
```rust
#[cfg(unix)]
#[test]
fn slp1_symlinked_file_texts() {
    let dir = scratch("p1b-symlinked-texts"); let svc = std_p1b(&dir);
    fs::create_dir_all(dir.join("usb")).unwrap();
    let real = dir.join("usb").join("real.dat"); let link = dir.join("work.dat");
    let mut session = SaveSession::new();
    let (d, ok) = first_save(&svc, &mut session, example().to_draft(), &real, "pw");
    assert!(ok, "{:?}", d.message());
    drop(session);
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
    let (d, ok) = open_saved(&svc, &mut session, &mut create, &link, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(session.save_line(true).text(), Some("Autosave is on: real.dat."));
    assert!(!lock_path(&link).exists(), "a lock file beside the link");
}
```

**F4 s1 I-2.**
- Apply /scratch/cache/whole-diff-saveload/s1/wt's create_round.rs hunk (after :597) and its save_load.rs line (after :388) exactly.
- Add its `s1_reopen_seat_step_runs_path_call` to save_load_behaviour.rs, renamed `slp1_gui_reopen_runs_calls` and with its comment changed to `// SL-5 "What opens": reopening on the seat step runs step 3's path line call again.`
- Plan: an index row `| `slp1_gui_reopen_runs_calls` | gui | save_load_behaviour | P1c |`, FILTER P1c, and TSV line 50.
- RED (probe2.log): `left: 0, right: 1: after reopen the path line is: "The path for each seat's key shows once your node is synced (Node: Synced)."`

**F5 s2 I-1.** Row `slp1_texts_match_spec` (P1b); add it to TSV lines 26, 28, 33, 34, 36, 37, 38, 39, 44, 45, 47, 48, 49, 50, 53, 55, 59, 60, 61, 62, 63.
```rust
#[test]
fn slp1_texts_match_spec() {
    let spec = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/SPEC_gui_save_load_v0.md")).unwrap();
    let spec = spec.split_whitespace().collect::<Vec<_>>().join(" ");
    use texts::*;
    let all = [("T1", T1), ("T2", T2), ("T3", T3), ("T4", T4), ("T5", T5), ("T6", T6), ("T6b", T6B), ("T7", T7), ("T8", T8), ("T9", T9), ("T10", T10),
        ("T11", T11), ("T12", T12), ("T13", T13), ("T14", T14), ("T15", T15), ("T16", T16), ("T17", T17), ("T18", T18), ("T19", T19), ("T20", T20), ("T21", T21)];
    for (id, code) in all {
        let key = format!("{id} \"");
        let at = spec.match_indices(&key).map(|(i, _)| i).find(|&i| !spec[..i].ends_with(|c: char| c.is_alphanumeric()))
            .unwrap_or_else(|| panic!("{id}: no `{key}` in the spec")) + key.len();
        let want = &spec[at..at + spec[at..].find('"').unwrap()];
        let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(code, want, "{id}: code \"{code}\", spec \"{want}\"");
    }
}
```
RED: set texts.rs:16 T6 to `"That file exists: open it, or choose another name."`. Expected: `T6: code "That file exists: open it, or choose another name.", spec "That file exists: open it, or choose another name"`.

**F6 s2 I-2.**
- Row `slp1_draft_inputs_survive` (P1b, TSV line 24), replacing s2's `slp1_draft_names_survive` (not added).
- Imports: L1212 becomes `{Field, NbMode, PathKind, Unit}`; L1214 adds `SlotTable`.
```rust
/// Every input the draft writes, through the model's own accessors (s2 I-2).
fn inputs(m: &CreateModel) -> Vec<String> {
    let mut v = vec![format!("{:?}", (m.level(), m.entry(), m.preset(), m.slot_table(), m.current_step(), m.sibling_tick()))];
    v.push(format!("seats {:?} keys {:?}", (0..m.seat_count()).map(|s| m.seat_letter(s)).collect::<Vec<_>>(), m.keys_values()));
    v.push(format!("first words {:?}", m.first_word_checks()));
    v.push(format!("letters {:?}", m.build_seeds().iter().map(|s| (*s, m.seed_letter(*s))).collect::<Vec<_>>()));
    for r in m.participants() { v.push(format!("row {:?}", (r, m.name(r), m.roles(r), m.token(r), m.heir_card(r), Role::ALL.map(|role| m.kit_letters(r, role))))); }
    for p in m.people() { v.push(format!("person {:?}", (p, m.person_name(p), m.person_roles(p), m.person_title(p), m.person_heir_card(p)))); }
    for r in m.refuges() {
        v.push(format!("refuge {:?}", (r, m.refuge_band(r), m.refuge_name(r), m.refuge_classic(r))));
        for p in m.paths(r) {
            v.push(format!("path {:?}", (p, m.path_kind(p), m.path_people(p), m.path_keys(p), m.path_keys_after(p), m.path_unit(p))));
            v.push(format!("path {:?}", (m.field_text(p, Field::DecayWait), m.wait_on(p), m.field_text(p, Field::Wait), m.nb_on(p), m.nb_mode(p), m.field_text(p, Field::NotBefore))));
        }
    }
    v
}
/// The same edits on a model and on its loaded copy: a plane change that moves no seat (key_ids keep
/// the key fields), then one of everything added (each next id).
fn after_edits(m: &mut CreateModel) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(p) = m.refuges().first().and_then(|r| m.paths(*r).first().copied()) { m.set_field(p, Field::Wait, "301"); v.push(format!("kept {:?}", m.keys_values())); }
    v.push(format!("row {:?}", m.add_participant()));
    v.push(format!("person {:?}", m.add_person()));
    let r = m.add_refuge(Band::Middle);
    v.push(format!("refuge {r:?}"));
    if let (Some(r), Some(&p)) = (r, m.people().first()) { m.open_picker(r); m.picker_tick(p, true); m.picker_choose(PathKind::Multisig); v.push(format!("path {:?}", m.picker_add())); }
    v
}
/// `bmo_full` with the inputs it leaves at defaults set: every path field takes two values.
fn bmo_every_field() -> CreateModel {
    let mut m = bmo_full();
    assert!(m.choose_slot_table(SlotTable::Classic));
    let who = |m: &CreateModel, n: &str| m.people().into_iter().find(|p| m.person_name(*p) == n).unwrap();
    let (alice, bob) = (who(&m, "Alice"), who(&m, "Bob"));
    let dan = m.add_person(); m.set_person_name(dan, "Dan"); m.tick_role(dan, Role::Cosigner, true);
    let day = m.refuges().into_iter().find(|r| m.refuge_band(*r) == Some(Band::Everyday)).unwrap();
    m.open_picker(day);
    for p in [alice, bob, dan] { m.picker_tick(p, true); }
    m.picker_choose(PathKind::Decaying);
    let dec = m.picker_add().expect("the decaying path is added");
    m.set_path_keys(dec, 3); m.set_path_keys_after(dec, 2); m.set_path_unit(dec, Unit::Days);
    m.set_field(dec, Field::DecayWait, "30"); m.set_wait_on(dec, true); m.set_field(dec, Field::Wait, "10");
    m.set_nb_on(dec, true); m.set_nb_mode(dec, NbMode::Date); m.set_field(dec, Field::NotBefore, "2030-05-01");
    assert_eq!((m.slot_table(), m.path_keys(dec), m.path_keys_after(dec), m.path_unit(dec), m.wait_on(dec), m.nb_on(dec), m.nb_mode(dec)),
        (SlotTable::Classic, 3, 2, Unit::Days, true, true, NbMode::Date), "every setter took");
    m
}
/// The example with Ben's card open (a row heir card off its default).
fn example_open() -> CreateModel {
    let mut m = example(); let ben = m.participants()[1];
    m.set_heir_card(ben, HeirCard::Open); assert_eq!(m.heir_card(ben), HeirCard::Open);
    m
}
#[test]
fn slp1_draft_inputs_survive() {
    for (name, mut m) in [("bmo_full", bmo_full()), ("bmo_every_field", bmo_every_field()), ("example", example()), ("example_open", example_open())] {
        let mut loaded = roundtrip(&m);
        assert_eq!(inputs(&loaded), inputs(&m), "{name}: an input read back changed");
        let edits = after_edits(&mut m);
        if m.entry() == Entry::BuildMyOwn { assert!(edits[0].starts_with("kept ") && edits.last().unwrap().starts_with("path Some("), "{name}: {edits:?}"); }
        assert_eq!(after_edits(&mut loaded), edits, "{name}: kept keys or next ids differ after the load");
    }
}
```
- GREEN: passes on b03dc24 unchanged, since it is a guard. If a precondition assert fails on GREEN, STOP.
- RED: each plant below, made one at a time in a scratch copy of create/draft.rs as s2's /scratch/cache/whole-diff-saveload/s2/try.sh does, runs this row. Expected for each: `1 test run: 0 passed, 1 failed`. A plant that passes is a STOP; a NOOP is a fold error. Plants (line `old` -> `new`): 121, 142, 174 and 198 `id.0`->`0`; 122/144 `ticks`->`[false,false,false,false]`; 123/145 `numbers`->`[0,0,0,0]`; 124/143/200 `name`->`""`; 125 `sets`->`Vec::<Vec<char>>::new()`; 129/146 `heir_card_value(*heir_card)`->`json!("sealed")`; 154/214/285 `next_id`->`0`; 215 `next_path`->`0`; 175 `path_kind_word(*kind)`->`"multisig"`; 177 `keys`->`1`; 178 `keys_after`->`0`; 179 `unit_word(*unit)`->`"blocks"`; 180 `decay`->`""`; 181 `wait_on`->`false`; 182 `wait`->`""`; 183 `nb_on`->`false`; 184 `nb_word(*nb_mode)`->`"blocks"`; 185 `nb`->`""`; 199 `band_word(*band)`->`"vault"`; 202 `classic`->`false`; 222 `held.iter()…`->`Vec::<Value>::new()`; 279 `current`->`1`; 280 `entry_word(*entry)`->`"preset"`; 281 `level_word(*level)`->`"guided"`; 282 `preset`->`None::<&str>`; 283 `slot_word(*slot)`->`"none"`; 286 `seats.iter()…`->`Vec::<Value>::new()`; 287 `sibling`->`false`; 288 `first_words.iter()…`->`Vec::<Value>::new()`; 293 `key_ids.iter()…`->`Vec::<Value>::new()`.

**F7 s2 I-3.**
- TestOps `Fail` (save_file.rs:79-91): add the variant `/// The existence check says NotFound until a `create` is in the log (a file appears during the key derivation).` `MissingBeforeTmp,`
- `TestOps::len` (:150), first statement: `if self.failing(Fail::MissingBeforeTmp) && !self.log().iter().any(|e| e.starts_with("create ")) { return Err(io::Error::new(io::ErrorKind::NotFound, "injected: not there yet")); }`
- Row `slp1_create_rechecks_before_rename` (P1a, TSV line 16):
```rust
#[test]
fn slp1_create_rechecks_before_rename() {
    let dir = scratch("recheck"); let path = dir.join("work.dat");
    drop(create_file(&std_services(), &path, "pw", vec![draft(1, 10)]));
    let whole = fs::read(&path).unwrap();
    let ops = TestOps::new(); ops.fail_at(Some(Fail::MissingBeforeTmp));
    let r = OpenFile::create(&services(ops.clone(), TestClock::at(1)), &path, pw("pw"), 1, vec![draft(2, 10)]);
    assert!(matches!(r, Err(CreateError::Exists)), "{:?}", r.as_ref().err());
    drop(r);
    assert!(fs::read(&path).unwrap() == whole, "the file that appeared was replaced");
    assert!(!tmp_path(&path).exists() && lock_is_free(&path));
}
```
RED: on b03dc24 with the row added, plant file.rs:384 `return Err(CreateError::Exists);` -> `let _ = 0;` (s2's plant). Expected: the matches! assert fails with `Some(Write(Os { code: 2, kind: NotFound, .. }))`. Unplanted: `1 passed`.

**F8 s2 I-4.** In scripts/plan-saveload-gate.sh:62, replace only `c=$(grep -m1 '^CLOSE ' "$PLAN" | cut -d' ' -f2)` with s2's text verbatim (s2 report, I-4 "Fix"): `c=$(awk -v FU="$FOLLOWUPS_FILE" 'BEGIN{while((getline l<FU)>0){if(l~/^## saveload-/){n=substr(l,4)}else if(l~/^- Status: owed-to-build/&&n!=""){o[n]=1}}} /^CLOSE /&&($2 in o){print $2; exit}' "$PLAN")`. RED, run in this worktree: `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`. Expected before: `FAIL red proof: removed closing line did not fail as expected (rc=1)`. Expected after: `ok   red proof: removed closing line fails (has no CLOSE line)` and `RESULT: 0 failure(s)`.

**F9 spec and plan bookkeeping (Q4).**
- SL-15, after SL-E19 (head L542):
  `- **SL-E20 (architect, whole-diff r1 Q1, Q2).** §SL-2 "Writing" (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension).") and "The lock" (at design/SPEC_gui_save_load_v0.md@origin/main:L140-L141 "The lock is on a separate file because each save renames a new file into place.") gain: the `.tmp` created new, a regular file left at its name removed first, any other entry a T17 naming the `.tmp`; and a save file opened through a symbolic link resolved once, its lock, `.tmp`, rename and texts beside and naming the file it names. Why: each closes a case where a save wrote through a file or link the holder never named, or two windows held one file under two locks (whole-diff s1 I-1, I-3), using texts the spec already has.`
- SL-16, after head L587, add two rows: `| Architect whole-diff r1 Q1 and Q2, .tmp and linked files | Yes: SL-E20 |` and `| Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |`.
- Coverage TSV, after line 115, add:
  `SL-16	Architect whole-diff r1 Q1 and Q2, .tmp and linked files | Yes: SL-E20 |	SL-E20,slp1_tmp_left_over_replaced,slp1_tmp_symlink_refused,slp1_tmp_in_the_way_t17_names_it,slp1_symlinked_file_one_lock,slp1_symlinked_file_texts`
  and `SL-16	Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |	NOT:tests and the plan gate only, no spec text`.
- SL-18 item 2 (L612): "SL-E1 to SL-E19 are folded" -> "SL-E1 to SL-E20 are folded"; "SL-E16 and SL-E18 with phase 1" -> "SL-E16, SL-E18 and SL-E20 with phase 1"; "SL-E17 to SL-E19 edit only this spec" -> "SL-E17 to SL-E20 edit only this spec".
- Plan: `ERRATA SL-E20 P1a,P1b` after L806. Row-index rows (format of L420) and FILTER entries: P1a gets slp1_tmp_left_over_replaced, slp1_tmp_symlink_refused, slp1_symlinked_file_one_lock and slp1_create_rechecks_before_rename; P1b gets slp1_tmp_in_the_way_t17_names_it, slp1_symlinked_file_texts, slp1_texts_match_spec and slp1_draft_inputs_survive; P1c gets slp1_gui_reopen_runs_calls. Each also gets a description row (format of L567), whose what and catches are the row's assert messages above.
- Gate after the fold: `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`, then `green-group P1a`, `P1b` and `P1c`, then the full CI list and the mutation gate (production Rust changes in file.rs, model.rs and create_round.rs).

## Essential files
- crates/refugium-view/src/saveload/file.rs:50-66, 90-131, 204-231, 281-303, 314-401, 405-425, 530-543
- crates/refugium-view/src/saveload/model.rs:267-295, 394-432, 593-620
- crates/refugium-view/src/create/draft.rs:96-129, 140-155, 172-216, 220-223, 276-294
- crates/refugium-view/tests/save_file.rs:24-36, 79-175, 218-245, 288-293, 1206-1216, 1255-1385, 1796-1802
- crates/mr-gui/src/create_round.rs:595-605; crates/mr-gui/src/save_load.rs:380-392
- design/SPEC_gui_save_load_v0.md:122-141, 211-219, 270-276, 520-544, 580-590, 612
- design/PLAN_gui_save_load_v0.md:420, 522-525, 567, 800-818; design/PLAN_gui_save_load_v0-coverage.tsv:15-17, 24-63, 113-115
- scripts/plan-saveload-gate.sh:55-72
- design/agent-reports/whole-diff-saveload-s1.md:22-47, 84, 91-118; design/agent-reports/whole-diff-saveload-s2.md:12-80

Counts: 4 questions answered; 7 C/I ruled (s1 I-1, I-2, I-3; s2 I-1, I-2, I-3, I-4). Of these, 2 are transcriptions (s1 I-2 with its cite corrected, s2 I-4), 1 needed exact test text (s2 I-3) and 4 needed a ruling (s1 I-1, s1 I-3, s2 I-1, s2 I-2). 1 erratum (SL-E20); 0 prior rulings changed; 0 new Critical, 0 new Important.
