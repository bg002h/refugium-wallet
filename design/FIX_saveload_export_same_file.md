# FIX_saveload_export_same_file: an export refuses any name of this window's open save file, by file identity

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23.
- Track: small fix (coordinator RULES.md "Authors"), class other (not a funds path: T3, a save file never holds funds). It touches only refugium-wallet (refugium-view and mr-gui). It adds one text (T49), one public type (`FileId`), one `FileOps` method with a default (`file_id`) and replaces one public function (`is_open_save_file` becomes `export_refusal`). It changes no `mr` or `md-cli` flag or printed text, so the toolkit manual does not change. No `.github/` change.
- Base: refugium-wallet `main` at `73b4faa7` ("Merge pull request #183"). Line numbers below are from that commit.
- Source: coordinator `reports/security-sweep/grade/routing.md` row `saveload-export-same-file`; graded row 33 (`rw-saveload-hardlink-export-overwrite`, M regraded I; row 37 its duplicate) of coordinator `agent-reports/grade-security-sweep-rw-misc.md`; rw FOLLOWUPS `saveload-whole-diff-r2s1-n1` (FOLLOWUPS.md:4276-4282).
- Ruling (Brian 2026-11-23, product point P11, binding): fix now, with a file-identity check: "i will forget if we don't fix it now." (coordinator `status/sweep-product-rulings.md`). It replaces his 2026-11-09 v0 out-of-scope ruling for the alias class (FOLLOWUPS.md:4282) for this window's open file.
- Brian's priorities, used for every decision below: correct results first, then the fewest holder steps, then the lowest build cost.

## 0. The defect

`is_open_save_file` (crates/refugium-view/src/saveload/file.rs:303-310) resolves a path that is itself a symbolic link, then asks whether `<name>.lock` beside it is there and held. Any other name for the same file has no `.lock` under its name: a hard link, a symbolic link to a hard link (the link resolves to the hard link's name), a Windows stream name (`work.dat::$DATA`) or 8.3 short name, a bind mount, or the open file itself after its `.lock` was deleted. For each, the check answers "not open", the export asks the Replace question, and Replace writes the export over the open save file. The next save then refuses with T20 and the work since the last save is lost. The RED rows of §4 show this on the base.

## 1. Decisions (each one is binding on the build)

| # | point | decision | why |
|---|---|---|---|
| D1 | What "the same file" is | Two paths name the same file when their `FileId`s are equal. A `FileId` is two `u64`s, `volume` and `index`. Unix (Linux, macOS): `std::fs::metadata(path)` (it follows symbolic links), `volume` = `MetadataExt::dev()`, `index` = `MetadataExt::ino()`. Windows: open `path` with `std::fs::OpenOptions` with `access_mode(0)`, `share_mode(FILE_SHARE_READ \| FILE_SHARE_WRITE \| FILE_SHARE_DELETE)` and `custom_flags(FILE_FLAG_BACKUP_SEMANTICS)` (`std::os::windows::fs::OpenOptionsExt`), then `GetFileInformationByHandle` on its handle (`as_raw_handle() as HANDLE`, as `restore/lock_diag.rs:581` does); a zero return is `io::Error::last_os_error()`; `volume` = `dwVolumeSerialNumber`, `index` = `(nFileIndexHigh as u64) << 32 \| nFileIndexLow as u64`; the handle is closed when the `File` drops. Any other target: `Err(io::ErrorKind::Unsupported)`, which D5 refuses | std's own Windows `volume_serial_number`/`file_index` are unstable on the pinned 1.92.0 (`windows_by_handle`). The windows-sys 0.52 refugium-view already links (Cargo.toml `[target.'cfg(windows)'.dependencies]`, features `Win32_Foundation` and `Win32_Storage_FileSystem`) has `GetFileInformationByHandle`, `BY_HANDLE_FILE_INFORMATION`, `FILE_SHARE_*` and `FILE_FLAG_BACKUP_SEMANTICS`, so no crate and no feature is added. Access 0 reads the identity of a file another program holds without sharing; `FILE_FLAG_BACKUP_SEMANTICS` lets a folder path open, so a folder still reaches the export's own failure as today rather than T49 |
| D2 | The seam | `FileOps` gains `fn file_id(&self, path: &Path) -> io::Result<FileId>`, a default method calling D1 (like `is_regular_file` and `resolve`, file.rs:72-82). `FileId` is `pub`, derives `Debug, Clone, Copy, PartialEq, Eq`, and has `pub fn new(volume: u64, index: u64)` so a test's `FileOps` can return a chosen identity. No existing `FileOps` impl changes | Every test fake keeps compiling; S1 and S2 inject identities and failures through it |
| D3 | Which save files the target is compared with | Every save file this process holds open: a process-wide list in file.rs of the paths of every `OpenFile` from the moment `OpenFile::create` or `OpenFile::open` returns it until its `close()` runs (`close` is also what `Drop` runs, file.rs:282-286 and :713-718). Each entry is the `OpenFile`'s own `path` field (the resolved path `open` stores, file.rs:507, or `create`'s path), with a token so `close` removes exactly its own entry; a second `close` removes nothing. The list is a `static` `Mutex`; a poisoned lock is used through `PoisonError::into_inner` (no unwrap) | A window holds at most one open file (§SL-6 "One open file"), but while a save runs that `OpenFile` sits in a `SaveJob` on a worker thread (model.rs:2197-2199), and the Send and Refresh/Move forward exports (balance_round.rs:557, :950) have no handle on the save session at all. A process-wide list reaches every caller and every place the file can be. One process is one window (mr-gui `child.rs:161` makes one `AppWindow`) |
| D4 | When identity is read | At each check (on Save and again on Replace), never cached. A save renames a new file over the path (file.rs:695-700), so the open file's identity changes at every save; a hard link made before a save names the old file, which the window no longer writes, and is not refused | Correct results: the check compares what is on disk at the moment the export would write |
| D5 | The check, in order (`export_refusal`) | 1. Today's test, unchanged: `resolve`, then `<name>.lock` is a regular file and its lock is held (file.rs:304-309) gives T29. 2. The process's list (D3) is empty: no refusal (with no save file open in this window, the identity test reads nothing, so an export with no file open is exactly as today). 3. `ops.file_id(path)`: `NotFound` gives no refusal (nothing is there to overwrite); any other error gives T49. 4. For each listed path, `ops.file_id(listed)`: `NotFound` skips it (no file is at the open file's name, so the target cannot be it); any other error gives T49; an equal `FileId` gives T29. 5. Otherwise no refusal | Fail closed (the brief): when the check cannot tell, the export is refused with its reason. `NotFound` is not "cannot tell": it is a definite "no file" |
| D6 | The function | `pub fn export_refusal(ops: &dyn FileOps, path: &Path) -> Option<String>` replaces `pub fn is_open_save_file` (removed, so every caller must move). It returns T29 as it is, or T49 filled with `texts::fill`, `<path>` = `path.display()` (the path the export was given, also when the failure was reading a listed file) and `<error>` = the `io::Error`'s `to_string()` (the pairs `model.rs` `with_error`, :169-177, uses for T17 to T19) | One function gives the text, so the three call sites cannot disagree |
| D7 | Callers | `mr-gui/src/save_load.rs:170` `export_refused(&self, path) -> Option<String>` returns `file::export_refusal(&*self.svc.borrow().ops, path)`. `create_round.rs:1143-1144`: `if let Some(t) = ctl.save.export_refused(Path::new(&path)) { SaveResult::Failed(t) } else { ... }`. `balance_round.rs:557-558` and `:950-951`: the same with `file::export_refusal(&StdOps, Path::new(&path))`. Nothing else changes in those functions | The refused path keeps today's return: `SaveResult::Failed(text)` |
| D8 | What the holder sees on a refusal | As T29 today (§SL-6 "Exports and the open file"): the export writes nothing, asks no Replace question, and its dialog stays open with the path, showing T29 or T49 in its message line. The dialogs: Create's "Save as text file…" and kit-notes Save (CreateBridge `save-message`), Send's PSBT Save (SendBridge `save-message`), Refresh the wait and Move forward's PSBT Save (ActionBridge `save-message`). No exit code: mr-gui keeps running; no dialog other than the export's own | Unchanged path for T29; T49 takes the same path |
| D9 | T49 | "Refugium Wallet could not check whether <path> is the open save file: <error>. Choose another name." A `pub const T49` in `saveload/texts.rs`, after T29. Logged for the wording review (§7) | It follows T17 to T19 ("Refugium Wallet could not <verb> <path>: <error>.") and ends with T29's instruction, the one step that always works |
| D10 | What is not refused | A different file (a different `FileId`), a path with nothing there, any path while this window has no save file open, and a hard link made before the open file's last save (D4). A symbolic link to the open file stays refused (step 1 still resolves it, and step 4 now also catches it because `metadata` follows links) | Exports are otherwise unchanged |
| D11 | Another window's open file | Step 1 still refuses the other window's own names (its `.lock` held). A hard link, stream name or 8.3 name of a file another window (process) has open, or that file after its holder deleted its `.lock`, is still not refused: this window cannot list another process's open files. Residue, FOLLOWUPS `saveload-export-alias-other-window` (grade I, §8) | The ruling is a file-identity check; a cross-process registry of open-file identities is a new on-disk mechanism (§9), not a small fix |

## 2. Spec delta (design/SPEC_gui_save_load_v0.md, applied in the GREEN commit)

S1. §SL-6, the paragraph "**Exports and the open file.**" (L302) becomes, whole:

> **Exports and the open file.** Every export (Create's "Save as text file…" and kit-notes Save, Send's PSBT Save, Refresh the wait and Move forward's PSBT Save) checks its path before the Replace question, on Save and again on Replace: when the path names a save file a window has open, this window or another, the export writes nothing, asks no Replace question, and its dialog stays open with the path and shows T29 "This is the open save file. Choose another name." in its message line. A path names a window's open save file when its `.lock` is there and held (Open's test for T11), or when it is the same file as a save file this window has open, under any name and whether or not its `.lock` is there. The same file is the same device and inode on Linux and macOS, and the same volume serial number and file index on Windows, read each time the export checks. When this window has a save file open and the identity of the path, or of the open file, cannot be read, the export is refused the same way with T49 "Refugium Wallet could not check whether <path> is the open save file: <error>. Choose another name." With no save file open anywhere, exports are unchanged.

S2. §SL-14 TRACE gains these five rows, in this order, after the row `sl1_password_nfkd` (L499, the last phase-1 row); their quotes occur verbatim in S1:

| Rule | Spec sentence | Expected behaviour | Phase |
|---|---|---|---|
| sl1_export_refuses_hard_link | or when it is the same file as a save file this window has open, under any name | Create's "Save as text file…" at a hard link to the open save file (and, on Unix, at a symbolic link to that hard link) shows T29 on Save and on Replace, asks no Replace question, and leaves the open file's bytes as they were; a different file in the same folder still asks Replace and is written | 1 |
| sl1_export_refuses_open_file_lock_gone | whether or not its `.lock` is there | With the open save file's `.lock` deleted, Create's "Save as text file…" at the open file's own path shows T29 on Save and on Replace and leaves its bytes as they were | 1 |
| sl1_export_refuses_stream_name_windows | under any name | (Windows) Create's "Save as text file…" at `work.dat::$DATA` and at a hard link to the open `work.dat` shows T29 on Save and on Replace and leaves its bytes as they were | 1 |
| sl1_export_same_file_by_identity | The same file is the same device and inode on Linux and macOS, and the same volume serial number and file index on Windows, read each time the export checks. | `export_refusal` gives T29 for a path whose `file_id` equals the open file's (a test `FileOps`) and none for another identity; two held files are each refused through a hard link, a closed one is not, and a hard link made before a save is not refused after it | 1 |
| sl1_export_identity_unreadable_refuses | When this window has a save file open and the identity of the path, or of the open file, cannot be read, the export is refused the same way with T49 | With a file open, a `file_id` failure on the export's path, or on the open file's path, gives T49 filled with the export's path and the error; `NotFound` on the path gives no refusal; with no file open, a failing `file_id` is never called | 1 |

S3. §SL-15 gains, as its last bullet (after SL-E37, L610):

> - **SL-E39 (Brian 2026-11-23, product point P11; FIX_saveload_export_same_file).** §SL-6 "Exports and the open file" (at design/SPEC_gui_save_load_v0.md@origin/main:L302 "checks its path before the Replace question, on Save and again on Replace") also refuses any name of this window's open save file by file identity (Unix device and inode, Windows volume serial number and file index), whether or not its `.lock` is there, and refuses with the new T49 when the identity cannot be read; the export list names Refresh the wait and Move forward's PSBT Save, which already checked (balance_round.rs:557). Why: a hard link, stream name, short name or bind mount of the open file has no `.lock` under its name, so Replace wrote the export over the open save file (security sweep row `rw-saveload-hardlink-export-overwrite`, graded I); Brian: "i will forget if we don't fix it now."

S4. §SL-16 rulings record gains the row `| Brian 2026-11-23 P11, exports refuse the open save file by file identity | Yes: SL-E39 |` as its last row (after L670).

S5. §SL-17 "Existing tests that change": the row `mr-gui send_behaviour::send_screen_builds_and_saves` (L686) Why becomes `§SL-6 "Exports and the open file": the PSBT Save refuses an open save file's path with T29, and a hard link to a save file this process holds (SL-E39)`; the row `refugium-view save_file::slp1_texts_match_spec` (L693) Why gains `; T49 joins (SL-E39)`.

S6. §SL-19: in the first bullet, "T23, T25, T26, T27, T28, T29, T30 and T31," becomes "T23, T25, T26, T27, T28, T29, T49 (SL-E39), T30 and T31,".

S7. `crates/refugium-view/src/saveload/texts.rs` module doc (L1-3): "T29, T30," becomes "T29, T49, T30,". The doc of `export_refusal` cites "SL-6 "Exports and the open file", SL-E23, SL-E39".

No other spec text states the export rule: `git grep -n "Exports and the open file\|T29" 73b4faa7 -- design/SPEC_gui_save_load_v0.md` gives L302, L593 (SL-E23, an erratum, kept as history), L686 and L754, each handled above. Outside it, `git grep -ln T29 73b4faa7 -- 'design/*.md'` names `PLAN_gui_save_load_v0.md` (L251-253 and L822: the texts list; L839: `slp1_gui_export_refuses_open_file`, unchanged; L1143: FOLLOWUPS `saveload-xfeature-m4`, step 1 unchanged), `FIX_gui_reopen_unengraved.md` (history), `SPEC_w14s4_root.md` (its own S4-T29, another text), `FOLLOWUPS.md` and agent reports (history). The plan and its coverage TSV are not edited: `scripts/plan-saveload-check.py` is not a standing gate and fails on the base (44 failures, run 2026-11-23, `FOLLOWUPS=design/FOLLOWUPS.md`), the precedent of FIX_gui_reopen_unengraved.md §7.

## 3. Rows (TRACE rows, phase 1; tests carry these names exactly)

TRACE rows: the Rule cell and these legs are binding.

- `sl1_export_refuses_hard_link` (mr-gui `tests/save_load_behaviour.rs`, both platforms). Fixture: `open_create`, `minted`, `first_save` at `home/work.dat` (services with real locks), its bytes read; `std::fs::hard_link(work.dat, home/alias.dat)`; on Unix also `symlink(alias.dat, home/via-alias.dat)`. For each name: set `save-path`, `invoke_save`: `save-ask-replace` false, `save-open` true, `save-message` = T29; `invoke_replace`: `save-message` = T29. Then: `work.dat`'s bytes equal the bytes read; `home/alias.dat.lock` does not exist; `home/notes.txt` (written "notes") asks Replace, and Replace closes the dialog and changes its bytes. Mutant caught: the base's name-only check (§4 R1); a check comparing only the resolved name; a "refuse everything" check (the notes leg).
- `sl1_export_refuses_open_file_lock_gone` (mr-gui `tests/save_load_behaviour.rs`, `#[cfg(unix)]`: on Windows a held `.lock` may not be deletable while open). Fixture as above, then `remove_file(home/work.dat.lock)`. Save and Replace at `work.dat` give T29, no Replace question, bytes unchanged. Mutant caught: the base's step 1 alone (§4 R2).
- `sl1_export_refuses_stream_name_windows` (mr-gui `tests/save_load_behaviour.rs`, `#[cfg(windows)]`, runs on CI's `windows` job). Fixture as above; names `home/work.dat::$DATA` and a hard link `home/alias.dat`. Each: T29 on Save and Replace, no Replace question; bytes unchanged. 8.3 short names are not a leg: their generation is off by default on non-system NTFS volumes (`fsutil 8dot3name`), so a runner may have none; `sl1_export_same_file_by_identity` covers any other name by identity. Mutant caught: a Windows `file_id` that reads the name (or the lock) instead of the handle's identity.
- `sl1_export_same_file_by_identity` (refugium-view `tests/save_file.rs`, both platforms). Legs: (a) a test `FileOps` wrapping `StdOps` whose `file_id` returns `FileId::new(7, 7)` for `d/alias.dat` and for the held `d/a.dat`, and `FileId::new(7, 8)` for `d/other.dat` (both files written): with `a.dat` created and held, `export_refusal(&ops, alias)` = `Some(T29)`, `export_refusal(&ops, other)` = `None` (this models a bind mount, an 8.3 name or any alias no test can make without root); (b) `StdOps`: `a.dat` and `b.dat` created and held as `fa` and `fb` (`create_file(&std_services(), ...)`, save_file.rs:228 and :248), hard links `a-alias.txt` and `b-alias.txt`: each gives `Some(T29)`; after `fb.close()`, `b-alias.txt` gives `None`; (c) a hard link `a-old.txt` made, then `fa.save(item_id(&fa), &[draft(3, 8)])` (helpers of save_file.rs:232 and :252): `a-old.txt` gives `None` and a hard link `a-new.txt` made after the save gives `Some(T29)`. Mutant caught: a check against only the first held file (b), a registry entry left after `close` (b), an identity cached at open (c).
- `sl1_export_identity_unreadable_refuses` (refugium-view `tests/save_file.rs`, both platforms). A test `FileOps` wrapping `StdOps` whose `file_id` fails with `io::Error::new(PermissionDenied, "planted")` for a chosen path and counts its calls. Legs: (a) no `OpenFile` held: `export_refusal(&ops, d/x.dat)` (file written, planted failure) = `None` and the count is 0; (b) `a.dat` held, the planted failure on `d/x.dat`: `Some("Refugium Wallet could not check whether <d/x.dat> is the open save file: planted. Choose another name.")` (`<d/x.dat>` = `d.join("x.dat").display()`); (c) `a.dat` held, the planted failure on `a.dat`'s path, the export to `d/x.dat` (a different real file): the same text, naming `d/x.dat`; (d) `a.dat` held, `d/none.dat` not there: `None`. Mutant caught: fail open on an error (b, c); a `NotFound` treated as an error (d); identity read with no file open (a).

## 4. RED rows (run against 73b4faa7)

Each row below was written as a test in this worktree on the base, run, and its output pasted; the tests were then removed (this commit adds only this document). Command (Linux, `/scratch/cache/fakebin` first in PATH): `env -u DISPLAY -u WAYLAND_DISPLAY nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 -p <crate> --no-fail-fast -E 'test(<name>) | ...'`, output to a file and grepped.

- R0 (the data loss itself, a probe, not a row). With `work.dat` open, Create's "Save as text file…" at a symbolic link to a hard link of it, then at the hard link, then Replace:

      PROBE via-alias.dat: ask_replace=true message=""
      PROBE alias.dat: ask_replace=true message=""
      PROBE after Replace: work.dat 4194336 bytes -> 31720 bytes, unchanged=false

- R1 `sl1_export_refuses_hard_link`, mr-gui (fails at its first name, the hard link):

      FAIL [   0.580s] (3/4) mr-gui::save_load_behaviour sl1_export_refuses_hard_link
      .../export_hard_link/home/alias.dat: the Replace question was asked for an alias of the open save file

- R2 `sl1_export_refuses_open_file_lock_gone`, mr-gui:

      FAIL [   0.443s] (1/4) mr-gui::save_load_behaviour sl1_export_refuses_open_file_lock_gone
      the Replace question was asked for the open save file with its .lock gone

- R3 `send_screen_builds_and_saves` with §5's leg, mr-gui (its existing legs pass first; the new leg fails):

      FAIL [   0.904s] (4/4) mr-gui::send_behaviour send_screen_builds_and_saves
      a hard link to the held save file was not refused

- Guard, the notes leg of R1 on its own (probe `probe_base_notes_leg`, the leg's exact steps): `PASS [   1.172s] (1/1) mr-gui::save_load_behaviour probe_base_notes_leg`, so Replace of a different file closes the dialog and writes it on the base, as the leg expects after the fix.
- Guard, same run as R1: `slp1_gui_export_refuses_open_file` PASS (the open file's own names, a symbolic link to it and another window's held name are refused on the base, and stay so). Summary line: `4 tests run: 1 passed, 3 failed`.
- R4 `sl1_export_same_file_by_identity` leg (b), run on the base through the base's name for the check (`is_open_save_file(&StdOps, a-alias.txt)` with `a.dat` and `b.dat` held; the row's final form calls `export_refusal`):

      FAIL [   0.943s] (2/2) refugium-view::save_file sl1_export_every_held_file
      a hard link to the first held file is not refused

  (The probe ran under the name `sl1_export_every_held_file`; the row is `sl1_export_same_file_by_identity`.)
- R5 `sl1_export_same_file_by_identity` legs (a) and (c) and `sl1_export_identity_unreadable_refuses`: they need the D2 seam, so on the base they do not compile:

      error[E0433]: failed to resolve: could not find `FileId` in `file`
      error[E0425]: cannot find function `export_refusal` in module `refugium_view::saveload::file`

- R6 `sl1_export_refuses_stream_name_windows`: not run here (no Windows host, no wine). Its RED is owed at the build's RED commit on CI's `windows` job; expected failure on its first name, `work.dat::$DATA`: "the Replace question was asked" (the base's lock name for it, `work.dat::$DATA.lock`, is not a regular file, so step 1 answers "not open").
- Bind mount: no row makes one. A bind mount needs `CAP_SYS_ADMIN`; unprivileged it needs a user namespace, and `unshare(CLONE_NEWUSER)` fails with `EINVAL` in a multi-threaded process (the test harness runs each test on a spawned thread, and the Slint backend starts more), so the test process cannot enter one, and a child that mounts inside its own namespace is invisible to the test process. Ubuntu 24.04 runners also restrict unprivileged user namespaces through AppArmor. A bind mount gives the same `st_dev` and `st_ino` as its source (one superblock), so `sl1_export_same_file_by_identity` (a) covers it through the seam.

## 5. Tests that change

- mr-gui `send_behaviour::send_screen_builds_and_saves` gains a leg after its `drop(held)`: an `OpenFile::create` (real `StdOps`, `KdfParams::TEST`) at `dir/held.dat`, a hard link `dir/held-alias.psbt`; the PSBT Save at the hard link keeps the dialog open with no Replace question and shows T29; `held.dat`'s bytes are unchanged; the `OpenFile` is dropped. This is the Send call site's row (balance_round.rs:950, bare `StdOps`). Refresh/Move forward's call site (balance_round.rs:557) has no new row: D6 removes `is_open_save_file`, so it cannot compile without moving to `export_refusal`, and the function is the one these rows test.
- refugium-view `save_file::slp1_texts_match_spec`: its list (save_file.rs:3461 region) gains `("T49", T49)` and T49's spec text.
- No other test calls `is_open_save_file` (`grep -rn is_open_save_file crates/*/tests` at the base: no match). `slp1_gui_export_refuses_open_file` (save_load_behaviour.rs:768) is unchanged and must stay green: its names are the open file under two spellings, a symbolic link, another window's held name and two different files.

## 6. Coverage map (spec sentence -> row)

| S1 sentence | row |
|---|---|
| "Every export (Create's ... Refresh the wait and Move forward's PSBT Save) checks its path before the Replace question, on Save and again on Replace" | Create: `sl1_export_refuses_hard_link`; Send: `send_screen_builds_and_saves`; Refresh/Move forward: compile (§5) |
| "the export writes nothing, asks no Replace question, and its dialog stays open with the path and shows T29" | `sl1_export_refuses_hard_link`, `sl1_export_refuses_open_file_lock_gone`, `sl1_export_refuses_stream_name_windows`, `send_screen_builds_and_saves` |
| "when its `.lock` is there and held (Open's test for T11)" | existing `slp1_gui_export_refuses_open_file`, `send_screen_builds_and_saves` |
| "or when it is the same file as a save file this window has open, under any name" | `sl1_export_refuses_hard_link`, `sl1_export_refuses_stream_name_windows`, `sl1_export_same_file_by_identity` (a) |
| "whether or not its `.lock` is there" | `sl1_export_refuses_open_file_lock_gone` |
| "The same file is the same device and inode on Linux and macOS, and the same volume serial number and file index on Windows, read each time the export checks." | `sl1_export_same_file_by_identity` (b, c) on the Linux and Windows CI jobs; macOS is not a CI target (not this FIX's) |
| "the export is refused the same way with T49 ..." | `sl1_export_identity_unreadable_refuses` (b, c), `slp1_texts_match_spec` |
| "With no save file open anywhere, exports are unchanged." | `sl1_export_identity_unreadable_refuses` (a), the notes leg of `sl1_export_refuses_hard_link`, existing `slp1_gui_export_refuses_open_file` |

## 7. Wording review

Proposed row for mnemonic-refugium `design/WORDING_REVIEW.md` (direct push after the PR merges; not in this PR):

- **T49** (mr-gui export dialogs' message line, an export's path whose file identity cannot be read while a save file is open; text decided by the FIX author under the mr-gui path speed ruling; source: refugium-wallet design/FIX_saveload_export_same_file.md; status: settled when Brian tests): > Refugium Wallet could not check whether <path> is the open save file: <error>. Choose another name.

## 8. FOLLOWUPS (proposed in the builder's report, direct-pushed after the PR merges; none in the PR)

    - [saveload-whole-diff-r2s1-n1] status=open grade=N kind=ux owner=none filed=2026-11-09 src=design/agent-reports/whole-diff-saveload-r2-s1.md repo=rw :: Two hard links to one save file still give two names and two locks (file.rs open/lock), so two windows can each open and autosave their own name and the first rename splits the inode; nothing is lost. (2026-11-23: its export half is fixed for this window's open file by FIX_saveload_export_same_file; the other-window export half is saveload-export-alias-other-window.)
    - [saveload-export-alias-other-window] status=open grade=I kind=input owner=none filed=2026-11-23 src=design/FIX_saveload_export_same_file.md refs=saveload-whole-diff-r2s1-n1 repo=rw :: An export with Replace to a hard link, stream name, 8.3 short name or bind mount of a save file ANOTHER window has open, or to that file after its holder deleted its .lock, is still not refused: the identity check (SL-E39) sees only this process's open files and the .lock test finds no held lock under that name, so the export writes over the other window's open file. Candidate fix: each window also holds a lock named by its open file's identity in a per-user folder, retaken after every save.

## 9. Not in this FIX

- Another window's open file under another name (D11; `saveload-export-alias-other-window`). A fix needs a mechanism every window can see: for example a lock file named `<volume>-<index>.lock` in a per-user folder, taken at open and retaken after every save (the identity changes, D4). It adds an on-disk artefact and a spec section, so it is its own unit.
- Two windows opening two hard links of one save file (`saveload-whole-diff-r2s1-n1`'s first half, grade N).
- ReFS 128-bit file ids: `GetFileInformationByHandle`'s 64-bit index is not guaranteed unique there. The only wrong result it can give is two different files with one index, which refuses an export (T29) and loses nothing; `GetFileInformationByHandleEx(FileIdInfo)` would end it.
- A Replace export over a save file no window has open is unchanged (it is the holder's choice, asked by the Replace question).

## 10. Gate

The builder runs, once each, to a file, and greps it:
- `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 --workspace --all-targets --no-fail-fast` under `env -u DISPLAY -u WAYLAND_DISPLAY`, `/scratch/cache/fakebin` first in PATH: every §3 row and every §5 test passes, and the five new names each match one test (`sl1_export_refuses_stream_name_windows` matches zero on Linux; it is counted on the Windows CI job).
- `nix develop .# -c cargo clippy --locked --workspace --all-targets -- -D warnings` and the same with `--target x86_64-pc-windows-gnu` (CI's linux job; it compiles D1's Windows branch).
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/spec-saveload-gate.sh` and its `--self-test`: 0 failures, with the counts moving from the base's `cites 94, trace rows 93, errata 39, tests-that-change 40, stops left 0, build-impact slugs 9: 0 failures` (run 2026-11-23) to cites 95, trace rows 98, errata 40, tests-that-change 40 (S2's quotes occur in S1, S3's cite matches L302 at the base, S5's test names exist). `scripts/spec-gates.sh`'s other four gates already fail on the base and are not this FIX's.
- `cargo fmt --check`; CI green on the PR head, including the `windows` job (the only place `sl1_export_refuses_stream_name_windows` and the Windows legs of the other rows run).

Not covered by this gate: macOS (not a CI target); a real bind mount or 8.3 name (covered by identity through the seam, `sl1_export_same_file_by_identity` (a)); another window's process (D11).
