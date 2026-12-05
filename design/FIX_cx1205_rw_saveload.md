# FIX_cx1205_rw_saveload: an export replaces its file whole or not at all, and a save checks slot 0's wrap

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-05.
- Track: small fix (coordinator RULES.md "Authors"). Repo refugium-wallet only (crate refugium-view). Items rwa-1 (I) and rwa-2 (I) of
  the Codex audit 2026-12-05. No new holder-visible text, no `mr` or `md-cli` flag or printed text (no toolkit manual lockstep), no `.github/`
  change.
- Base: refugium-wallet `main` at `a7ed491b` ("FOLLOWUPS: 10 lines from walk 12-05 GUI fixes (#251)"), the sha the grading cites. Every
  line number below is at `a7ed491b`; each cited fact was re-read there.
- Source (binding): coordinator `agent-reports/grade-codex-audit-1205.md` rows rwa-1, rwa-2 (grades I), its "FIX documents" item 3, and
  its fix shape ("The temp file is 0600 and create_new, is renamed with the existing finish_rename (Windows), and is removed on error").
  Background: coordinator `agent-reports/triage-codex-audit2-rwa-1205.md` sections 1 and 2 (scratch diffs in `/scratch/cache/triage2-rwa/`).
- Precedent (binding, technical): coordinator `agent-reports/architect-file-output-convention-1123.md` R2 (line 43): "the bytes go to a
  hidden temp file in the same folder, created 0600 and synced to disk. Then one rename puts it in place, and the folder is synced. If any
  step fails, the old file is byte-identical and nothing is left at the name; there is no copy fallback. A symlink keeps pointing where it
  did, and its target is replaced. A hard link is replaced at the given name only." R4 (line 45): every created file 0600, an existing
  target tightened to 0600. This FIX makes rw's six export sites meet R2 and R4 with a local writer (the grading's shape).

## 0. The defects

- rwa-1. `write_private` (crates/refugium-view/src/saveload/file.rs:377-385@a7ed491b) opens the destination itself with
  `.create(true).truncate(true)`, then writes. A write that fails part-way (a full disk, a file-size limit) leaves the old export truncated
  or partly overwritten. Create's card save keeps `m.saved = true` from the earlier save (create/mod.rs:5171-5177@a7ed491b sets it only on
  Ok), so `needs_close_question` (create/mod.rs:5183-5185@a7ed491b) does not ask and the damaged card is the only copy: data loss. The same
  writer writes the kit notes (create/mod.rs:5076), the unsigned PSBT (action/mod.rs:679, send/mod.rs:1152), the registration file
  (create/register.rs:760) and the payload plan (create/late.rs:1465), all @a7ed491b.
- rwa-2. `OpenFile::commit`'s doc (file.rs:1005-1008@a7ed491b) and §SL-7 "Changed" (design/SPEC_gui_save_load_v0.md:318@a7ed491b) promise
  that a save refuses a file that changed since this window read it, but `same` (file.rs:1021-1023@a7ed491b) compares only the length, the
  salt and slot 0's body nonce. `OpenFile` (file.rs:548-560@a7ed491b) keeps no copy of slot 0's wrap. When the 168 wrap bytes change on
  disk after Open, the next save re-seals the body under the cached K1 into the file with the damaged wrap and reports success; the
  password no longer opens the file.

## 1. Decisions (each binding on the build)

| # | Point | Decision |
|---|---|---|
| D1 | rwa-1 writer (the ruling) | `write_private(path, bytes) -> io::Result<()>` keeps its signature, so the six call sites do not change. For a regular file or no file at the target, it writes a temporary file it opens itself with `private(OpenOptions::new().write(true).create_new(true))` (the flags of `StdOps::create`, file.rs:394-398: created new, mode 0600 on Unix), writes all bytes, and syncs it with `sync_export`: `sync_all`, and on Apple targets (`cfg!(target_vendor = "apple")`), when `sync_all` fails with `raw_os_error() == Some(45)` (ENOTSUP: SMB and some FUSE volumes), a plain `fsync(2)` (`libc::fsync`, Unix only) whose result stands; any other error is returned unchanged (architect-me41-s1-i1 ruling (c); mnemonic-io-lib 0.1.5 `sync_temp`). The save file's own writer (`write_tmp`, `DiskFile::flush`) is unchanged. It renames it over the target with `finish_rename` (file.rs:715-722), which removes the temporary file when the rename fails and syncs the folder. A failure at any step removes the temporary file and returns that step's `io::Error` unchanged; the old file is byte-identical and, for a new export, nothing is at the name. |
| D2 | `finish_rename`'s parameter (DECIDED) | `finish_rename(ops: &dyn FileOps, tmp, path)` in place of `svc: &SaveServices`, since it uses only `svc.ops`; its three callers pass `&*svc.ops` (file.rs:820, file.rs:1058, last.rs:50). Reason: `write_private` has no `SaveServices`, and building `SaveServices::production()` per export would read the process environment for nothing. `write_private` uses `StdOps` (D1). |
| D3 | Temporary file name (DECIDED) | `.refugium-wallet.<pid>.<n>.tmp` in the target's folder, `<pid>` this process's id, `<n>` tried from 0 to 99 while the create fails with `AlreadyExists`; at 99 the `AlreadyExists` error is returned (nothing written). Reason: R2 says a hidden temp file; a fixed short name never meets NAME_MAX, and it cannot be the save file's own `<name>.tmp` (SL-E22: a holder's file there is never removed or written through). |
| D4 | A symbolic link at the path (R2) | A path that is itself a symbolic link is resolved with `FileOps::resolve` (file.rs:93-99, as SL-E20 does for a save file); the temporary file goes in the resolved file's folder and the rename replaces the resolved file. The link stays a link and points where it did. |
| D5 | A dangling link, or a link that cannot be resolved (DECIDED) | Written directly, as today (open with create and truncate through the link, 0600, write). Reason: there is no old file to lose, and a refusal would be a new failure for an export that works today. |
| D6 | A hard link at the path (R2) | Replaced at the given name only; the file's other names keep the old bytes (the rename replaces the name, not the inode). |
| D7 | An existing target: the preflight (DECIDED, R2 "at the me head behaviour" and R4) | Before the temporary file is made, an existing regular target is opened for writing (no truncate) and, on Unix, set to 0600; a failure (for example a read-only file, `PermissionDenied`) is returned and nothing is written. Reason: today the open for writing refuses a file the holder cannot write; without the preflight a rename would silently replace it. R4's tightening of an existing target stays. The preflight's handle is dropped with `drop(f);` after the Unix block (Windows uses it for nothing else). |
| D8 | Anything else at the target (DECIDED, R2) | A folder, a FIFO, a device, or a target whose metadata cannot be read: written directly, as today. Reason: a rename would replace a FIFO or device with a regular file; R2 writes these directly. |
| D9 | Off Unix | No mode calls; `fs::rename` replaces an existing file (Windows `MoveFileExW` with replace); a rename that fails (the file held open by another program) is returned, the old file intact, the temporary file removed. |
| D10 | Holder-visible text (rwa-1) | None changes. Each export's existing failure text shows, as today, the `io::Error` of the step that failed. The Replace question (AskReplace) and the export check (`export_refusal`, SL-E39, SL-E40) run before `write_private` as today. One new refusal, ruled by R2 (no copy fallback): a writable file in a folder where the holder cannot create a file (for example a folder at mode 0500), or a file that is itself a mount point, was overwritten in place before and is now refused with the temporary file's create error or the rename's error; the old file is unchanged and no temporary file is left. A folder the holder can write but not list (mode 0300) still works. |
| D11 | rwa-2 (the ruling) | `OpenFile` gains a private field holding slot 0's wrap bytes (`[SLOT0_OFFSET, SLOT0_OFFSET + WRAP_LEN)`, type `[u8; WRAP_LEN]` as `salt` and `body_nonce`), set in `create` from the bytes it wrote (file.rs:790) and in `open` from the bytes it read (file.rs:862). `same` (file.rs:1021-1023) also requires those bytes on disk to equal it. A difference is `SaveError::Changed` (T20) through `self.changed()`: nothing is written, the lock is released, K1 is zeroized. A save never writes the wrap (file.rs:1042 writes only the body block), so the kept copy needs no update after a save. |
| D12 | Delete | Delete goes through the same `commit`, so a changed wrap gives T20b there (§SL-9 already maps T20 to T20b); no extra row (DECIDED: the check is one line shared by every body change). |
| D13 | Rows (DECIDED) | The grading's two RED rows carry its names. Five more rows, named in the same `rwa1_`/`rwa2_` form, pin D1, D4, D5, D6 and D7. They are FIX rows, not §SL-14 TRACE rows (SL-14 ids must be `sl<phase>_<name>`, scripts/spec-saveload-gate.sh check 2). |

## 2. Spec delta (design/SPEC_gui_save_load_v0.md, applied in the GREEN commit)

rwa-1: none. A grep of design/SPEC_*.md for "in place", "truncat" and "fs::write" finds no sentence about how an export writes (the only
"truncating in place" is the doc comment at file.rs:374), so the grading's condition for spec text is not met.

S1. §SL-7 "Changed", line 318. Old:

> - **Changed.** A save finds the open file missing, of another size, with another salt, or with a slot 0 body nonce other than the one this window last read or wrote

New:

> - **Changed.** A save finds the open file missing, of another size, with another salt, with a slot 0 body nonce other than the one this window last read or wrote, or with a slot 0 wrap other than the one this window last read or wrote

(Lines 319 to 322, the architect cite and T20, are unchanged.)

S2. §SL-15 gains, after the SL-E40 bullet (line 619), one bullet:

> - **SL-E41 (Codex audit 2026-12-05 item rwa-2, graded I; FIX_cx1205_rw_saveload).** §SL-7 "Changed" (at design/SPEC_gui_save_load_v0.md@origin/main:L318 "A save finds the open file missing, of another size, with another salt, or with a slot 0 body nonce other than the one this window last read or wrote") also refuses a slot 0 wrap other than the one this window last read or wrote. Why: a save into a file whose wrap had changed on disk re-sealed the body under the key this window holds and reported success, and the password then no longer opened the file (row rwa2_save_refuses_a_damaged_wrap).

S3. §SL-16's table gains, after its last row (line 680), one row:

> | Codex audit grading 2026-12-05 rwa-2, a save also checks slot 0's wrap | Yes: SL-E41 |

Code doc comments that change in the GREEN commit (not spec, listed so review sees them): file.rs:374-376 (`write_private`: "truncating in
place as `std::fs::write` does" becomes the D1, D4 to D8 behaviour), file.rs:533-535 (`SaveError::Changed`: adds "or another slot 0 wrap"),
file.rs:120-121 (`is_held`: "Every export writes with `std::fs::write`" becomes "Every export opens its file for writing (`write_private`)"), and the new field's doc ("slot 0's wrap as this window last read or wrote it (SL-E41)").

## 3. Rows (tests carry these names exactly)

New file crates/refugium-view/tests/export_write.rs, `#![cfg(unix)]`, its own test binary because RLIMIT_FSIZE is process-wide (DECIDED:
under `cargo test` threads a limit set by one test would hit others). Each test works in its own folder under `CARGO_TARGET_TMPDIR`. A
write failure is made with `setrlimit(RLIMIT_FSIZE, 40)` and SIGXFSZ ignored (EFBIG, as a full disk), restored after the call. The old
export is the 32 bytes `OLD EXPORT, 32 bytes of content!`.

| Row | Asserts | Today (a7ed491b) |
|---|---|---|
| rwa1_failed_overwrite_keeps_old_export | `write_private` of 100 bytes over the old export under the limit returns Err; the file holds the old 32 bytes; the folder holds only `export.txt` | FAIL: the file holds 40 bytes of `N` |
| rwa1_failed_new_export_leaves_nothing | `write_private` of 100 bytes to an absent `export.txt` under the limit returns Err; the folder is empty | FAIL: `left: ["export.txt"]` |
| rwa1_export_over_a_hard_link_replaces_that_name_only | `a.txt` holds the old bytes, `b.txt` a hard link to it; `write_private(b.txt, "new")`; `b.txt` holds `new`, `a.txt` the old bytes | FAIL: `a.txt` holds `new` |
| rwa1_export_through_a_symlink_replaces_its_target | `link.txt` -> `real.txt` (relative); `write_private(link.txt, "new")`; `link.txt` is still a symlink reading `real.txt`; `real.txt` holds `new`; the folder holds only the two names | PASS (guard for D4) |
| rwa1_export_through_a_dangling_symlink_creates_its_target | `link.txt` -> `missing.txt` (absent); `write_private(link.txt, "new")` is Ok; `link.txt` is still a symlink; `missing.txt` holds `new`, mode 0600 | PASS (guard for D5) |
| rwa1_export_refuses_a_read_only_file | `export.txt` holds the old bytes at mode 0400; `write_private(export.txt, "new")` is Err with kind `PermissionDenied`; the file holds the old bytes; the folder holds only `export.txt` (mode restored before the asserts) | PASS (guard for D7) |

crates/refugium-view/tests/save_file.rs gains, at its end:

| Row | Asserts | Today (a7ed491b) |
|---|---|---|
| rwa2_save_refuses_a_damaged_wrap | create `work.dat` under "pw" with `draft(1, 10)` and drop it; `OpenFile::open` it; flip bit 0 of the byte at `SLOT0_OFFSET + 50` on disk (inside the wrap; salt and body nonce unchanged); `add_item(1, &[draft(2, 10)])` is `Err(SaveError::Changed)`; `is_open()` is false; the file's bytes are the planted bytes | FAIL: `a changed wrap is T20, got Ok(<random id>)` |

One unit row in file.rs `mod tests` (every platform), GREEN-only (the function is new; its RED is a compile failure):
`rwa1_enotsup_from_the_full_sync_falls_back_to_fsync_on_apple_only`: ENOTSUP on Apple with a passing plain sync is Ok; a failing plain sync's error stands; off Apple ENOTSUP is returned; EIO on Apple is returned.

`rwa1_export_refuses_a_read_only_file` assumes the tests do not run as root (root may write a 0400 file); CI and the gate run as a normal
user.

## 4. RED rows (run against a7ed491b)

Run from the worktree root with the coordinator's cargo environment (briefs/cargo-env-standard-1124.md), the seven rows of section 3 applied
as a scratch change (test sources kept for the builder in `/scratch/cache/cx1205-rw-saveload/scratch/export_write.rs` and `rwa2.rs`), then
removed: `. ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo nextest run --locked -p refugium-view --test export_write
--test save_file --no-fail-fast -E 'test(/^rwa/)'`. Output (grepped from the logs `red.log`, first run of six rows, and `red2.log`, all seven):

- `FAIL refugium-view::export_write rwa1_failed_new_export_leaves_nothing`: `assertion left == right failed: a failed new export leaves no file  left: ["export.txt"]  right: []`
- `FAIL refugium-view::export_write rwa1_export_over_a_hard_link_replaces_that_name_only`: `the other name keeps the old bytes  left: [110, 101, 119]  right: [79, 76, 68, ...]`
- `FAIL refugium-view::export_write rwa1_failed_overwrite_keeps_old_export`: `the old export survives a failed replace  left: [78 x 40]  right: [79, 76, 68, ...]`
- `FAIL refugium-view::save_file rwa2_save_refuses_a_damaged_wrap`: `a changed wrap is T20, got Ok(<random id>)`
- `PASS rwa1_export_through_a_symlink_replaces_its_target`, `PASS rwa1_export_through_a_dangling_symlink_creates_its_target`,
  `PASS rwa1_export_refuses_a_read_only_file` (guards, by design)
- `Summary [0.125s] 7 tests run: 3 passed, 4 failed, 257 skipped` (red2.log; the first run of six: `6 tests run: 2 passed, 4 failed`)

Each FAIL is the defect: the in-place truncate (rwa-1, three rows) and the missing wrap comparison (rwa-2).

## 5. Scratch GREEN (the ruling's fix, applied as a scratch change, then removed)

Scratch fix: D1 to D11 as written above (diff kept for the builder at `/scratch/cache/cx1205-rw-saveload/scratch-fix.diff`, 65 lines
changed in file.rs, 1 in last.rs), applied with the rows, then both removed. Commands and results:

- The CI nextest line, whole workspace, DISPLAY unset (before D5's dangling-link branch was added): `cargo nextest run --locked --workspace
  --exclude mr-gui-ui --all-targets --no-fail-fast` gives `Summary [233.905s] 2418 tests run: 2418 passed (1 slow), 22 skipped`; the six
  rows then present all PASS. No other test needed a change.
- After D5's branch and the seventh row: `cargo nextest run --locked -p refugium-view --lib --test export_write --test save_file
  --no-fail-fast` gives `Summary [1.916s] 305 tests run: 305 passed, 0 skipped`, the seven rows and
  `write_private_creates_0600_and_tightens_an_existing_file` among them; `cargo clippy --locked -p refugium-view --all-targets -- -D
  warnings` exits 0.
- The spec delta S1 to S3 applied: `FOLLOWUPS_FILE=design/FOLLOWUPS.md COORD_ROOT=<coordinator root> scripts/spec-saveload-gate.sh`
  reports failures on the base spec (the count drifts with the cited files) and the same (identical FAIL lines, diff exit 0) on the edited spec, with cites 96 -> 97 and errata
  41 -> 42: SL-E41's cite matches line 318 at origin/main. These are older `@origin/main` cites that drifted (the gate is not in CI and
  needs `SL_BASE_REV`); they are not this FIX's.

## 6. Tests that change

- crates/refugium-view/src/saveload/file.rs:1170 `write_private_creates_0600_and_tightens_an_existing_file` (unit test): its assertion
  message "replaced in place, truncated" (file.rs:1186) becomes "replaced whole"; its asserts are unchanged and pass.
- No other existing test changes: the whole-workspace scratch run above passed with every existing test as it is.
- New: the seven rows of section 3 (export_write.rs new; save_file.rs gains one test at its end).

## 7. Coverage map (sentence or decision -> row)

| Sentence or decision | Row |
|---|---|
| D1 "the old file is byte-identical" | rwa1_failed_overwrite_keeps_old_export |
| D1 "for a new export, nothing is at the name"; D1 the temporary file removed | rwa1_failed_new_export_leaves_nothing, rwa1_failed_overwrite_keeps_old_export (folder listing) |
| D4 symlink resolved, the link stays | rwa1_export_through_a_symlink_replaces_its_target |
| D5 dangling link written directly | rwa1_export_through_a_dangling_symlink_creates_its_target |
| D6 hard link at the given name only | rwa1_export_over_a_hard_link_replaces_that_name_only |
| D7 preflight refuses a file the holder cannot write | rwa1_export_refuses_a_read_only_file |
| D1 ENOTSUP fallback on Apple | rwa1_enotsup_from_the_full_sync_falls_back_to_fsync_on_apple_only |
| R4 0600 for a new and an existing export | write_private_creates_0600_and_tightens_an_existing_file (existing) |
| S1 "or with a slot 0 wrap other than the one this window last read or wrote"; D11 | rwa2_save_refuses_a_damaged_wrap |

Not covered by a row: D3's 100-name retry and D9 (Windows); D8 (FIFO or device). These are reviewed by reading.

## 8. Wording review, lockstep, CI

- No new or changed holder-visible text (T20 and every export's failure text are reused as they are): no design/WORDING_REVIEW.md row.
- No `mr` or `md-cli` change: no toolkit manual lockstep.
- No `.github/` change.

## 9. Review class

`coordinator/scripts/review-class.sh` on the scratch diff (committed temporarily, then reset) prints `C other production` (saveload/file.rs, saveload/last.rs)
and `D tests/docs/evidence` (the two test files). Class B by judgement (the grading's floor):
`write_private` writes the unsigned PSBT (action/mod.rs:679, send/mod.rs:1152) and the registration file (create/register.rs:760).

## 10. Build order and base

1. One branch from refugium-wallet `main` (a7ed491b or later). RED commit: the seven rows of section 3; run them and record that the four
   RED rows fail as in section 4 (the three guards pass).
2. GREEN commit: D1 to D11 in file.rs and last.rs (D2's caller), the doc comments of section 2, S1 to S3 in the spec, and section 6's
   assertion message. The seven rows pass; then `cargo fmt --all`.
3. Gate: the full CI of refugium-wallet (`.github/workflows/ci.yml`: fmt, clippy, nextest with `--workspace --exclude mr-gui-ui --all-targets`,
   doctests, the Windows build, cargo deny, `ci/code-docs-check.sh`), plus the spec gate compared with main's (it exits 1 on main with older failures that are not this FIX's; their count drifts with the files they cite): from the worktree root,
   `git show origin/main:design/SPEC_gui_save_load_v0.md > ../spec-main.md; FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/spec-saveload-gate.sh ../spec-main.md > ../gate-main.log; FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/spec-saveload-gate.sh > ../gate-head.log; diff <(grep FAIL ../gate-main.log) <(grep FAIL ../gate-head.log)`.
   It passes when the diff prints nothing and exits 0 (the same FAIL lines, none naming SL-E41 or line 318); any added FAIL line is this
   FIX's and blocks. Do not edit the older cites.
4. No dependency: the other cx1205 FIX docs for this repo (create, send, readback) do not edit saveload/ or the two test files here, and
   the six `write_private` call sites do not change; it lands in any order with them.

## 11. FOLLOWUPS (proposed in the builder's report, direct-pushed after the PR merges; none in the PR)

- [cx1205-rw-export-writer-iolib] status=open grade=N kind=tooling owner=none filed=2026-12-05 src=design/FIX_cx1205_rw_saveload.md repo=rw :: write_private (refugium-view saveload/file.rs) is a local copy of file-output convention R2 (temp, rename, symlink target replaced); convention step U8 routes rw exports through mnemonic-io-lib write_private, which also handles standard-stream aliases; move to it, or record that the local writer stays.

(Linted: `coordinator/scripts/followups-lint.py` exit 0; the same line with `grade=X` exits 1.) The FIX-routed items rwa-1 and rwa-2 need
no line (the grading: "each FIX doc tracks them").
