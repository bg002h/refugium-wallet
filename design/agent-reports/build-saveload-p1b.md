**⚠ STOP before RED: P1b names are missing (plan "STOP and report", third bullet: a stub cannot be written because an item's signature is not in "Names").**

Done: `git merge origin/main` (a7fbb7ed S5) as its own commit 008daa7, clean, no conflict; pushed.

The STOP. The 31 P1b rows (`save_file.rs`) call the Save dialog model, the Open dialog model, the save line, the autosave state and `close_question`. "Names" fixes only: module `saveload::model` (described as "Save and Open dialog models, save line, autosave state, close question"), the function `saveload::model::close_question` (no signature), and `CreateModel::{to_draft,from_draft,has_input}` (no signature). No type names, constructors, methods, field names or return types exist for:
- the Save dialog model (path and password fields, Save-enabled reason T4, check order T5/T6b/T6/T11/T17, submit result),
- the Open dialog model (T9..T14, T18..T20, submit result),
- the save line (a type or enum for T1 / none / T2 / failure / T20),
- the autosave state (due set, mark-due, begin/finish save, failed write),
- the open-file state that `close_question` and `slp1_close_releases_lock` read,
- the `close_question` inputs and return type (none / `create::CLOSE_QUESTION` / T15 / T16),
- how the models take `SaveServices` (also unnamed as a struct: fields and constructor), and how `to_draft` returns the draft (String? `serde_json::Value`? bytes?).
`grep` of the spec, plan and all architect/plan reports finds no further signature. Writing the RED stubs would mean choosing these names, which the brief and D-2 forbid.

Needed from the architect: a Names addendum listing each type, constructor, method and return type above (or a ruling that the implementer chooses them and the rows follow).

No RED commit, no GREEN, no CI run. Tree clean except this report (uncommitted).

Secret-handling follow-ups: none found.

Counts: 1 Critical-class STOP, 0 Important, 0 other.

## Build after the Names addendum

**⚠ STOP (one item only): FOLLOWUPS `saveload-windows-home` is not done.** Its DISP line allows the change only if it is confined to `ConfigEnv`. Adding `USERPROFILE` to `ConfigEnv` (restore/scan_record.rs) breaks the all-field `ConfigEnv { .. }` literals elsewhere (rescan_offer.rs), so it is not confined. No edit made; the item stays `deferred-minor` and fails closed (on Windows the start path stays `%APPDATA%\Refugium`, a relative "Save to" name resolves against `HOME` only, and is used as typed when `HOME` is unset). Everything else in P1b is built.

Commits (branch build/saveload-p1, pushed after each):
- 73915b4 `RED P1b`: 31 rows, `unimplemented!()` stubs, gate `red P1b`: `31 rows run, all fail`.
- 6472fa9 `GREEN P1b`: gate `green-group P1b`: `GREEN P1b-save_file: 31 pass`, `checker --after P1b`, `RESULT: 0 failure(s)`.

Built: `create/draft.rs` (`to_draft`, `from_draft`, `has_input`; every struct destructured without `..`; fields of `Person`, `People`, `Plane`, `Letters`, `KeyField` widened to `pub(in crate::create)`, nothing else in those files), `saveload/model.rs` (Names addendum signatures, struct fields private), texts T1 to T16. FOLLOWUPS closed: `saveload-draft-schema`, `saveload-plan-r3-i1`. The DISP "apply P1b" lines are covered by the rows named in them; no other FOLLOWUPS edit.

Points the plan and spec leave open that I had to read one way (implementer choices, for the architect to confirm; none changes a text a holder sees, except 3):
1. A missing top-level key in a draft takes `CreateModel::new()`'s value (D-6); a missing key inside a nested object (row, person, refuge, path, tagged seed) is T14, and a `step` outside 1 to 6 is T14.
2. Save check 3 runs `ops.len`: only `Ok` is T6; any error falls through to the job, where `OpenFile::create` reports it as T17. Open check 1: `NotFound` is T10, any other `len` error is T18.
3. A lock that fails with `NotFound` (the folder does not exist) shows T17, not T19: SL-7 lists "a folder that does not exist" under write failed, T19 says "a folder that refuses locks". Other lock failures are T19.
4. After an open, the session's last written draft is the bytes in the file, so a loaded draft that the model normalises differently (a step fell back) is due once and autosave writes it.
5. `slp1_start_path` tests the home fallback only under `cfg!(windows)`; on Linux the fallback (`config_dir` is `None`) is unreachable through `ConfigEnv`, and I added no in-crate unit test of the private `start_text`.
6. The app-data folder is created with `std::fs::create_dir_all` in `CreateJob::run` (`FileOps` has no mkdir).
7. Rows added after GREEN to pin kept behaviour: none, so the planted-fault rule did not apply. The mutation gate is not run by me.

Secret-handling follow-ups (do not gate): the dialogs keep the typed passwords in plain `String` fields (`SaveDialog.password`, `.again`, `OpenDialog.password`) that are cleared on success or T5/T13 but never zeroized, and `Password::new(&str)` is built from a copy; the draft bytes held in the session (`last_written`) are public data (keys are public records).

### CI (build after the Names addendum)

- Run 42469580630 (head 6472fa99): linux and windows jobs failed. Cause: windows-gnu clippy `unused_mut` on `cases` in tests/save_file.rs (the push is under `cfg(unix)`). Fixed in acaeff6a with `#[cfg_attr(not(unix), allow(unused_mut))]`; windows-gnu and native clippy for refugium-view re-run clean locally.
- Run 42472849961 (head acaeff6aa99944a5087dcf62f4daa68c6a3be035): run decision success; regtest success; deny/codec/unwrap success; real windows (Xvfb) success; linux (nextest, clippy, clippy windows-gnu, fmt) success; windows (nextest, clippy; windows-gnu) SKIPPED (the run decision skipped it on this dispatch; the same lint is covered by the linux job's windows-gnu clippy step, which passed).
- Gate: `GREEN P1b-save_file: 31 pass`, `RESULT: 0 failure(s)`.

Counts: 1 STOP (saveload-windows-home, that item only), 0C/0I.
