# PR D build report: lock diagnostics (network-folder note, lock holder + liveness)

- PR: **#42** (draft), https://github.com/bg002h/refugium-wallet/pull/42
- Branch: `fix/lock-diagnostics`, off origin/main `f2822557` (PR 39 merged)
- Code head (gated): `c84b1d2d1178499c1354f90cd5ba0f97f3fa2e01`. This report is added by the commit that follows it.
- Commits:
  - `d9f02e7` RED: tests and API stubs, 14 of 14 rows fail
  - `795ae2a` GREEN
  - `1166833` spec erratum D24-E7 and FOLLOWUPS
  - `c84b1d2` gate fix: the pause between lock tries is injected from mr-gui
- Source: Brian 2026-10-21 on PR 39's review Minors (`whole-diff-rescan-offer-r3.md`):
  - M1: "make error also state something like: note, network mounted folder doesn't support file lock (if we can tell that statement is true)"
  - M4: "display lock status with the id of what instance owns the lock? can we tell if that instance is running?"
- The design was the coordinator's.
- Note: the repo has no `CLAUDE.md`. I followed the brief's process: TDD, spec erratum, FOLLOWUPS.

## Files changed (16; +2391 / -47)

| File | Change |
| --- | --- |
| `Cargo.lock` | 3 dependency edges for refugium-view. No `[[package]]` added: 599 before and after. |
| `crates/refugium-view/Cargo.toml` | Adds `gethostname = "1.1.0"`, `libc = "0.2"` (cfg unix) and `windows-sys` 0.52 (cfg windows; features Win32_Foundation, Win32_Storage_FileSystem, Win32_System_IO, Win32_System_Threading). All were already in Cargo.lock. |
| `crates/refugium-view/src/restore/lock_diag.rs` | New module: `Holder` text and parse, `process_start`, `liveness`, `holder_view` / `read_holder`, `FsKind` and its classifiers, `lock_unsupported`, `lock_note`, `try_lock` / `lock` / `unlock`. Platform code is behind cfg for linux, macos, windows and others. |
| `crates/refugium-view/src/restore/scan_record.rs` | Adds the `LockWait` trait, `NoWait`, `LockPacer` and `LockFault` (a test seam). Adds `Unwritable.note` and `.cancelled`. `ScanRecords` now has `record_waiting` / `pending_waiting`; `record` / `pending` are provided methods that keep their old meaning. `FileRecords` gains `with_pacer` and `with_show_after`, plus a `take_lock` that polls and shows the holder. The lock file's holder is written and cleared. |
| `crates/refugium-view/src/restore/run.rs` | `Progress::LockWait(Option<LockWaiting>)`; `Progress` is no longer `Copy`. `RunCall.cancel`. `RunWait` reports the wait and carries the cancel flag. |
| `crates/refugium-view/src/restore/watch.rs` | `Running.lock_wait` and `.cancel`; `RestoreModel::cancel_lock_wait`. Step 6 adds the wait's lines and Cancel. The refusal text comes through `refusal_text`. |
| `crates/refugium-view/src/restore/texts.rs` | `CANCEL_LABEL`, `lock_wait_lines`, `lock_note_text`, `record_cancelled_text`, `refusal_text`. |
| `crates/refugium-view/src/restore/mod.rs` | Declares `pub mod lock_diag`. |
| `crates/mr-gui/src/round_timers.rs` | `LockPause`, a `LockPacer` that sleeps the worker thread; the module doc is updated. |
| `crates/mr-gui/src/child.rs` | The app's `FileRecords` gets `with_pacer(LockPause)`. |
| `crates/mr-gui/src/restore_round.rs` | Step 6 `(InProgress, 0)` calls `cancel_lock_wait`. |
| `crates/refugium-view/tests/lock_diag.rs` | New test file. |
| `crates/refugium-view/tests/rescan_offer.rs` | New rows. |
| `crates/mr-gui/tests/restore_behaviour.rs` | New row; `app_installed` helper. |
| `design/SPEC_ui_refugium_wallet.md` | Erratum D24-E7; §10.3 and §12.1 marked. |
| `design/FOLLOWUPS.md` | New entry `pr-d-lock-diag-provisional`; cross-note on `rescan-offer-review-deferred-minors`. |

## Tests added (14 rows)

`crates/refugium-view/tests/lock_diag.rs`:
- `lock_diag_classifier_error_kinds`
- `lock_diag_classifier_fs_types`
- `lock_diag_note_only_when_true`
- `lock_diag_holder_round_trip`
- `lock_diag_holder_malformed`
- `lock_diag_liveness_same_host`
- `lock_diag_liveness_other_host`
- `lock_diag_wait_shows_holder_after_3s_then_cancel`
- `lock_diag_wait_ends_when_lock_free`
- `lock_diag_wait_holder_changes_and_end_write_cancel`

`crates/refugium-view/tests/rescan_offer.rs`:
- `lock_diag_run_cancel_refuses_scan` (E39 import and E38 rescan cases, then a retry once the lock is free)
- `lock_diag_run_end_write_cancel_silent`
- `lock_diag_run_lock_error_note` (5 injected error and fs cases)

`crates/mr-gui/tests/restore_behaviour.rs`:
- `lock_diag_wait_and_cancel_on_step6` (Slint testing backend, as the file's other rows)

What the rows cover:
- **Classifier.** Gets injected `io::Error` kinds and raw codes, plus raw `f_type`, `f_fstypename` and `GetDriveTypeW` values. No row needs NFS on the machine that runs it.
- **Liveness, same host.**
  - This process: Running.
  - A spawned child that has exited: NotRunning.
  - Same pid with start + 1: NotRunning.
  - Injected probes for the remaining answers.
- **Liveness, other host.** The probe is never called.
- **Malformed lock files.** 11 cases of text, plus missing, non-UTF-8 and 1 MiB files. All give "unknown holder" and none panics.

Results, each run once and captured:
- RED (`rw-pr-d-logs/red.log`): "14 tests run: 0 passed, 14 failed".
- GREEN rows (`green-rows.log`): 13/14. The GUI row needed the Cancel wiring, after which `green-gui-row.log` shows 1/1.
- After the gate fix (`green2-rows.log`): "32 tests run: 32 passed" for `lock_diag_*`, `no_timer_in_node_or_models`, `round_no_call_on_mock_time` and `binary(rescan_offer)`.

## Gate

Every CI job of `.github/workflows/ci.yml` was run locally as the workflow defines it: inside `nix develop .#` (or `.#xvfb`), with `CARGO_NET_OFFLINE=true`, and `CARGO_TARGET_DIR=/scratch/code/shibboleth/rw-pr-d-lock-diag-target-nix`. Each step was captured once to `/scratch/code/shibboleth/rw-pr-d-logs/<step>.log`, by `rw-pr-d-logs/gate-linux.sh` and `gate-rest.sh`. These are the final runs, on `c84b1d2`:

| Step (CI job) | Command | Result (quoted from log) |
| --- | --- | --- |
| fmt (linux) | `cargo fmt --all --check` | exit 0 |
| nextest (linux) | `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | "541 tests run: 541 passed, 5 skipped" (14 `lock_diag_*` PASS lines) |
| doctest (linux) | `cargo test --locked --workspace --doc` | 3 × "test result: ok. 0 passed; 0 failed" (the workspace has no doc tests), exit 0 |
| clippy (linux) | `cargo clippy --locked --workspace --all-targets -- -D warnings` | exit 0 |
| clippy-win (linux) | `… --target x86_64-pc-windows-gnu -- -D warnings` | exit 0 |
| deny (policy) | `bash scripts/deny.sh --self-test` | "advisories ok, bans ok, sources ok"; "deny: self-test passed (a planted banned crate fails the check)" |
| codec (policy) | `bash scripts/codec-check.sh` and `--self-test` | exit 0 and exit 0 |
| unwrap-deny (policy) | `bash scripts/check-unwrap-deny.sh` | planted unwraps fail; "the unplanted tree, generated Slint module included, passes", exit 0 |
| regtest 31.1 | `scripts/regtest.sh <core 31.1>` | "regtest: Core 310100: 16 of 16 rows passed" |
| regtest 26.0 | `scripts/regtest.sh <core 26.0>` | "regtest: Core 260000: 3 of 3 rows passed" |
| regtest clippy | `cargo clippy … --features refugium-node/test-regtest,refugium-view/test-regtest --all-targets -- -D warnings` | exit 0 |
| test-regtest checks | `cargo tree … \| grep -c test-regtest` and the Cargo.toml `git grep` | "count=0", "none" |
| xvfb | `nix develop .#xvfb -c scripts/xvfb-tests.sh` | "5 tests run: 5 passed, 0 skipped" |

Also run:
- **`lock_diag.rs` on its own**, with rustc 1.92.0, `clippy -D warnings -A dead_code`, on aarch64-apple-darwin, x86_64-pc-windows-gnu and x86_64-unknown-linux-gnu: all clean (`rw-pr-d-logs/maccheck.log`). This is the only check that reaches the macOS branch, because CI builds no macOS.

Not run locally:
- **ci.yml `windows` job:** needs a native Windows runner. The Windows code path is compiled and clippy-checked by `clippy-win` above, but not executed.
- **g13.yml (G-13 and G-8):** needs `/var/lib/refugium-g13-build`, which does not exist on this machine, and creating it needs an admin. I did not create it. CI runs both on the PR.

The first gate run failed, which is why `c84b1d2` exists:
- **`no_timer_in_node_or_models`:** the poll's `thread::sleep` sat inside refugium-view, which ruling S1 / plan NODE-1 forbids.
- **clippy:** two lints in test code.

The fix keeps behaviour the same. The pause is a `LockPacer` the app injects from `round_timers.rs`, the one module allowed timers. The wait counts pauses and reads no clock.

## Erratum added

**D24-E7** (PROVISIONAL). It is inserted after D24-E6 in the erratum block, and the frozen-draft line now reads "D24-E1 to D24-E7". Marked in:
- §10.3 "This round": the lock file names its holder while held.
- §12.1 "The pending line fails closed": the note text and Cancel's text.
- §12.1 "Two Refugium processes": the wait, its lines and Cancel.

Text summary, the full text being in the spec:
- **Holder line.** The lock file holds `refugium lock holder 1` and `<pid>\t<start>\t<host>` while held, and is emptied before release. On Windows the lock is one byte at offset 2^62.
- **The wait.** The write tries every 100 ms. After 3 s, step 6 shows who holds the lock (liveness by pid + start time on this computer; the name only for another computer; "unknown holder" for a malformed or empty file) and a Cancel button.
- **Cancel.** Before a scan: rows E38/E39 with the cancelled text. At row E13's end: not written, silently.
- **The note.** Added only when the folder's fs is a known network one, or when the lock error says there is no lock. FUSE and 9p are never claimed.

## Every provisional string, verbatim

(`<…>` filled at run time.) Also in FOLLOWUPS `pr-d-lock-diag-provisional` (status owed-to-brian):

1. Step 6 button: "Cancel"
2. Wait lead: "Another Refugium is writing its scan record, so this one is waiting for its lock file, <lock file path>."
3. Holder, running: "The lock is held by Refugium process <pid> on this computer (<host>), which is still running."
4. Holder, not running: "The lock is held by Refugium process <pid> on this computer (<host>), which is no longer running."
5. Holder, cannot tell: "The lock is held by Refugium process <pid> on this computer (<host>); Refugium cannot tell whether it is still running."
6. Holder, another computer: "The lock is held by Refugium process <pid> on another computer, <host>; Refugium cannot check from here whether it is still running."
7. Holder unknown: "The lock file does not say which process holds it (unknown holder)."
8. What Cancel does: "Cancel stops waiting and leaves the scan record as it is."
9. Rows E38/E39 after Cancel: "Refugium did not write its scan record, <path>: you cancelled the wait for its lock file. It did not start the scan: without that record, a scan cut short could later count as finished. Try again when the other Refugium has let go of the lock."
10. Note, network fs (appended after the existing E38/E39 text): "Note: that folder is on a network file system (<fs>), and network-mounted folders often do not support file locks." `<fs>` is one of nfs, smb, cifs, smb2, afs, coda, ncp, ceph, smbfs, afpfs, webdav, or "Windows network drive".
11. Note, no lock (appended): "Note: the file system that folder is on could not provide a file lock, which is common for network-mounted folders."
12. Internal reason, never shown because Cancel shows string 9: "the wait for its lock file was cancelled"
13. Lock file form: `refugium lock holder 1` followed by `<pid>\t<start or ->\t<host>`

## STOPs

None. The calls below were not settled by the brief's design. Each is settled by an existing spec rule or forced by the decided design; Brian may switch any of them in the same batch:

- **Cancel before a scan refuses the scan through rows E38/E39.** "The pending line fails closed" requires this: the scan cannot start without the pending line. The refusal uses its own text (string 9), because the existing advice ("Free space… writable") does not describe the fix.
- **Cancel at row E13's end write is silent.** The spec already says "When row E13's end cannot be written, Refugium says nothing". The session's "scanned" is still set, as for any failed end write, and the next session offers the rescan.
- **Windows locks one byte at 2^62, not the whole file.** The decided design ("writes … into the lock file") requires this. std's whole-file `LockFileEx` makes the holder line unreadable to every other handle. Mutual exclusion is unchanged, and it still conflicts with a PR 39 build's whole-file lock.
- **The note is appended after the existing advice, which is left unchanged.** Brian's words were "make error also state". The advice still cannot fix a no-lock fs (PR 39 r3 M3).
- **The wait and Cancel appear on step 6 only.** Other screens keep showing the Run's line, as before.
- **A holder with no start time on file gives "cannot tell", never "running".** A pid alone is not safe against reuse.

## Side effects on this machine

- I ran `rustup target add aarch64-apple-darwin --toolchain 1.92.0` for the macOS type check.
- `/usr/bin/cargo` on PATH is the system Rust (1.98), not the pinned 1.92. All gate runs went through `nix develop`, which uses 1.92.0 as CI does.
