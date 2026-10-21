wd-rescan-offer-r3: 0C/1I/4M/1N

# PR #39 review r3 (fold-scoped: 38a2903..bac6d19), head 76714f1

Reviewer: Opus, medium. Read-only; scratch copy `git archive 76714f1`, own target dir.

## Answer to the one question

The code closes r2 I1. Every scan-starting path (item 5c "Rescan the chain",
item 6 import, and Retry/the button re-entering them) calls `pending_start`
before `Progress::*` and before any `rescanblockchain`/`importdescriptors`;
a failure returns `Outcome::RecordUnwritable` with no Core scan call, the
record bytes and "scanned" unchanged (only the `txcount` read precedes it).
The lock (`std::fs::File::lock`: `flock(LOCK_EX)` / `LockFileEx` exclusive)
is held from read to read-back, released by drop on every `?` path and on
unwind, and released by the kernel on crash or kill, so a stale lock file
never blocks. A non-UTF-8 key writes nothing and always gets the offer. No
wrong result found. But the fold's own test fails on Windows CI (I1 below),
so the PR's suite is red.

## Important

### I1 (fold-caused): `rescan_ruling_record_unwritable_refuses_scan` fails on Windows CI

- Location: `crates/refugium-view/tests/rescan_offer.rs`, `fn block`,
  `Block::FolderIsFile` arm: `Some("Not a directory (os error 20)".to_owned())`
  is hard-coded for every platform, and the case runs on every platform
  (only `read_only` is `cfg(unix)`).
- Failure: the CI `windows (nextest ...)` job (run 39622708147, job
  119300051819, on head 76714f1) ran it and failed:
  `513 tests run: 512 passed, 1 failed`; panic at `rescan_offer.rs:1018`
  (assert_e38's lines) with left `... scan-records: Cannot create a file when
  that file already exists. (os error 183). ...` vs right
  `... Not a directory (os error 20). ...`. The product behaved correctly
  (E38 refusal, no scan); only the expected text is Linux-specific. The fold
  report's gate ran Linux plus `clippy-win` only, and did not wait for PR CI.
  A red suite blocks.
- Fix: take the expected reason from the OS, not a literal: e.g. in `block`,
  after writing the file, return
  `fs::create_dir_all(folder).unwrap_err().to_string()` (or `cfg`-split the
  literal: Unix "Not a directory (os error 20)", Windows "Cannot create a file
  when that file already exists. (os error 183)"). Then run the Windows job
  (full CI) before offering.

Also: on Windows this FolderIsFile block is the only case that exercises
E38/E39 at all (`read_only` returns `None` there), so after the fix it must
still run there, not be `cfg`'d out.

## Minor (one line each; all caused by the fold)

- M1: a config folder whose file system refuses `flock`/`LockFileEx` (e.g.
  NFSv3 home without lockd: ENOLCK; any `Unsupported`) refuses every import
  and rescan forever, with advice (free space / make writable) that cannot fix
  it. Fails closed; conditions: config folder on a network FS AND that mount
  lacking a lock service. Provisional lock choice; worth one spec line.
- M2: a cookie path (or wallet name) ending in `\r`: written as `...\r\n`,
  `str::lines` strips `\r\n`, so the read-back never matches and E38/E39
  refuse every time (before the fold this key silently got the offer). Fails
  closed; conditions: a cookie file whose name really ends in CR, which
  Connect then reads. Fix: treat `\r` like `\n` in `set`'s unholdable-key test.
- M3: advice lens: for the ENOTDIR/183 reason (a file stands where the folder
  should be) and for READ_BACK_REASON, "free space or make that folder
  writable" does not describe the fix (remove the file; for read-back, just
  try again). Retry/the button still recover once fixed. Provisional wording.
- M4: `lock()` blocks with no timeout: if another Refugium process hangs while
  holding the lock (e.g. `sync_all` on a stalled disk), this run's job hangs
  at the pending write (before any progress text) or at E13's end write; the
  only way out is quitting a process. Conditions: two Refugium processes on
  one config folder AND one stalled inside a write.

## Nit

- N1 (fold-caused): `rescan_ruling_record_two_writers_no_lost_update` proves
  the wait by a 1.5 s timeout; it cannot false-PASS on the real code (a slow
  runner only errs toward "waited"), but costs ~3 s per run.

## Checks done

1. Paths: run.rs 5c and item 6 both `self.pending_start(..)?` before
   `(self.report)(Progress::..)`; watch.rs maps `rescan: true` to
   `Ended::Watching` + `Latest::refusal` (offer stays: `offered` keys on
   `Ended::Watching` and `!scanned`), `rescan: false` to
   `Ended::RecordUnwritable` with Retry via `again_gate`; mr-gui maps
   `RecordUnwritable` index 0 to `begin_again`. Tests pin no scan call, the
   record bytes, no temp file, "scanned" unchanged, recovery after unblock.
2. Lock: opened `create(true).write(true).truncate(false)`, locked before
   `read_all`, dropped after read-back; early `?` returns and unwind drop it;
   kernel releases on crash/kill. Windows CI passed `two_writers` and
   `read_back_mismatch` (LockFileEx per handle conflicts in-process as
   required). `scan-records.lock` and the temp file are in §10.3's list.
   Toolchain pinned 1.92 (`File::lock` stable since 1.89).
3. Non-UTF-8 key: `set` returns `Ok(())` before any I/O; `mark` can never
   match (parsed lines are UTF-8); pinned by the test's unholdable block.
4. Mutations (scratch copy, filter `test(/rescan_ruling_/)`, 16 rows), all
   killed:
   - A `holds_pending` accepts no line (drop `!marks.is_empty()`): killed by
     `record_read_back_mismatch_refuses`.
   - B E38 refusal not shown under the offer: killed by
     `record_unwritable_refuses_scan`, `record_read_back_mismatch_refuses`.
   - C `again_gate` drops `RecordUnwritable` (Retry dead): killed by both.
   - D unholdable key returns `Err`: killed by `record_unwritable_refuses_scan`.
   - E lock-file open failure ignored (returns `Ok`): killed by
     `record_unwritable_refuses_scan`.
   Baseline on the scratch copy: 6/6 `rescan_ruling_record*` rows pass (Linux).
5. Advice lens: E38 "then try again" = press "Rescan the chain" (enabled,
   scans once fixed); E39 = Retry (enabled with kept results and Synced).
   Read-only and full-disk cases are correctly advised; M1 and M3 cover the rest.
