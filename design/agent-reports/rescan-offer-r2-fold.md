# Rescan offer: fold of whole-diff r2 (I1, and M1's test case)

Implementer: Opus, high, one implementer. Branch `fix/rescan-offer`, base head 38a2903,
fold commit **bac6d19** (code, spec erratum D24-E6 addition, FOLLOWUPS). Review:
`design/agent-reports/whole-diff-rescan-offer-r2.md`. Diff 38a2903..bac6d19: 8 files,
+806 / -72. M2, N1 and N2 are not folded and not filed (left for the coordinator).

## I1: the pending line fails closed

**Change** (`crates/refugium-view/src/restore/scan_record.rs`, `run.rs`, `watch.rs`):
- `ScanRecords::pending` now returns `Result<(), Unwritable>` (`Unwritable { path, reason }`).
  `MemoryRecords` never fails. `record()` (the end at row E13) stays silent: a lost end leaves
  the pending line, which gives the offer.
- `FileRecords::set`, for every write:
  1. create the folder;
  2. open `scan-records.lock` beside the record and take an exclusive lock
     (`std::fs::File::lock`, Rust 1.92: `flock` on Unix, `LockFileEx` on Windows);
  3. read the file, replace N's line;
  4. write `scan-records.tmp`, `sync_all` it, rename it over `scan-records` (then a
     best-effort folder flush on Unix);
  5. for a pending line, read the file back and require `holds_pending`: at least one line
     for N, and every line for N pending (no end survives);
  6. let the lock go.
  Any failure in 1 to 5 is the pending write's error. The reason is the OS error's text, or
  "its lock file scan-records.lock could not be opened/locked: …", or "reading it back did
  not show the new pending line".
- A key the file cannot hold (cookie path not UTF-8 or with a line break; a wallet with a tab
  or line break) is `Ok` and writes nothing. No line can match such a key, so no end of it can
  ever count and it always gets the offer. Refusing it would block every scan with such a
  cookie path for no gain.
- `run.rs`: the pending write moved before `Progress::Rescan` / `Progress::Importing`, so a
  refusal happens before "scanned" is cleared and before any scan call. The txcount read
  before it is harmless. New `Outcome::RecordUnwritable { refusal, rescan }`.
- `watch.rs`:
  - **Row E38** (refused at 5c, "Rescan the chain"): `Ended::Watching` with the refusal kept
    in `Latest::refusal`. Step 6 shows `[offer, refusal]`, the offer amber, "Rescan the chain"
    live, Continue enabled, amounts Watching, the note shown. "Scanned" and the record are
    unchanged. (The run counter still moves, as for every run, so a §12.2 read is redone.)
  - **Row E39** (refused before an import): new `Step6State::RecordUnwritable` /
    `Ended::RecordUnwritable(text)`, with "Retry" (row E6's `again_gate`), Continue disabled,
    `Amounts::RunEnded(RecordUnwritable)`, and §12.2 item 5 shows its text. mr-gui's
    `restore_round.rs` maps it to kind 3 with Retry → `begin_again`.

**Refusal text** (`texts::record_unwritable_text`, PROVISIONAL):

> Refugium could not write its scan record, <path>: <reason>. It did not start the scan:
> without that record, a scan cut short could later count as finished. Free space on that
> disk, or make that folder writable for your user account, then try again.

**Concurrency choice:** an exclusive advisory lock on `scan-records.lock`, held from the read
to the read-back. It was chosen over "a unique temp name plus a re-read before the rename",
because that still leaves a window between the re-read and the rename. Cost: one more empty
file in the config folder (§10.3's file list now names it and the temp file), and a write
waits while another process holds the lock. PROVISIONAL (FOLLOWUPS). The lock also covers
r1's deferred N2 (fixed temp name) between Refugium processes.

**Spec** (`design/SPEC_ui_refugium_wallet.md`):
- D24-E6 gains a "Whole-diff r2 fold (I1)" paragraph, and its section list now names rows E6
  and E35 to E39.
- §10.3 lists the lock and temp files.
- Items 5c and 6: the pending line is written before "scanned" is cleared (rows E38 and E39
  when it cannot be).
- "The scan record": a read failure means no line; a failed end write is silent. New bullets
  "The pending line fails closed" (the full text, the reasons, the unholdable key) and "Two
  Refugium processes".
- New rows E38 and E39. E6 adds Scan record unwritable / Retry. The rows that end a run add
  E38 and E39.
- §12.2 item 5 adds the state. New journey row (read-only config folder or full disk:
  refusal).

**FOLLOWUPS** `rescan-offer-provisional`: the "record form" line no longer says failures are
silent. Three new lines: BUILT I1, PROVISIONAL wording, PROVISIONAL lock (with its
alternative and the switch).

## Rows (`crates/refugium-view/tests/rescan_offer.rs`)

- **`rescan_ruling_record_unwritable_refuses_scan`**
  - Three blocks: read-only folder (the temp file cannot be made), read-only folder with no
    lock file (the lock cannot be opened), and a file where the config folder should be
    (ENOTDIR).
  - Each block on two paths:
    - 5c (an end older than 24 h on file, offered) → E38;
    - an import (every descriptor missing, an end 1 h ago on file: the reviewer's case) → E39.
  - Each asserts:
    - no `rescanblockchain` or `importdescriptors`;
    - the exact refusal text with the path and the OS error;
    - the record bytes unchanged and no temp file left;
    - "scanned" unchanged.
  - Advice lens: after the folder is fixed, the same button ("Rescan the chain", or Retry)
    scans and reaches E13 with the end recorded.
  - Extra cases:
    - "scanned" held from an E13 this session, then an import refused: "scanned" stays (pins
      the order);
    - a non-UTF-8 cookie key: `Ok`, nothing written, never a line.
  - The read-only cases skip with a message when run as root (a probe write). They ran here
    (uid 1000, 0 skips).
- **`rescan_ruling_record_read_back_mismatch_refuses`**: a step hook
  (`FileRecords::with_step_hook`, `WriteStep::Renamed`) changes the file between the rename
  and the read-back. Cases:
  - an earlier end of N is back (5c, and an import → E39);
  - N's line is gone;
  - an end of N beside the pending line;
  - a control with nothing in between, which scans (E13).
- **`rescan_ruling_record_two_writers_no_lost_update`**:
  - Two `FileRecords` on one file. B (recording N2's end, or N2's pending line) has read the
    file when A starts writing N1's pending line.
  - Asserts that A waited for B's lock (it did not finish within 1.5 s) and A's result is
    `Ok`.
  - The file then holds N1 pending and B's N2 line.
  - N1's next session offers.
- **M1**: case "rescan: lastprocessedblock absent" in `rescan_ruling_rpc_evidence_rule` (E37,
  pending kept).

## Mutants (`rescan_ruling_` filter, 17 rows; all 6 killed; `rw-fix-rescan-offer-logs/r2-mutants.txt`, logs `r2/mut-*.log`)

| Mutant | Killed by |
|---|---|
| Q1: the pending error ignored, the scan starts | `record_unwritable_refuses_scan`, `record_read_back_mismatch_refuses` |
| Q2: no read-back | `record_read_back_mismatch_refuses` |
| Q3: no lock | `record_two_writers_no_lost_update` |
| Q4 (M1): a missing `lastprocessedblock` accepted | `rpc_evidence_rule` |
| Q5: pending written after `Progress::Importing` | `record_unwritable_refuses_scan` |
| Q6: the read-back accepts a surviving end beside the pending line | `record_read_back_mismatch_refuses` |

## Gate (on the tree of bac6d19; logs `/scratch/code/shibboleth/rw-fix-rescan-offer-logs/gate-r2/`, script `gate-r2.sh`)

```
fmt exit=0 (2s)
nextest exit=0 (137s)
doc exit=0 (5s)
clippy exit=0 (23s)
clippy-win exit=0 (42s)
deny exit=0 (2s)
codec exit=0 (1s)
codec-self exit=0 (0s)
unwrap exit=0 (232s)
xvfb exit=0 (49s)
regtest31 exit=0 (57s)
regtest26 exit=0 (7s)
regtest-clippy exit=0 (4s)
tree exit=0 (1s)
toml exit=0 (0s)
rows exit=0 (80s)
regtest-rows exit=0 (9s)
done
nextest:      527 tests run: 527 passed, 5 skipped
xvfb:         5 tests run: 5 passed
regtest:      Core 310100: 16 of 16 rows passed; Core 260000: 3 of 3 rows passed
rows:         17 tests run: 17 passed (16 rescan_offer + rescan_ruling_offer_on_step6)
regtest-rows: 3 tests run: 3 passed (Core 31.1)
```

The gate ran on the working tree (base head 38a2903 plus the fold), which was then committed
unchanged. I did not wait for PR CI.

## For the next review

- The refusal wording, the state name "Scan record unwritable" and the lock file are
  PROVISIONAL.
- `again_gate`'s doc comment has one over-long line (cosmetic; left so the gated tree is the
  committed tree).
