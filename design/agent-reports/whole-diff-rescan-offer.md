wd-rescan-offer: 1C/1I/5M/2N

# Whole-diff adversarial review, PR #39 "GUI: reconnect offers a rescan instead of forcing one"

Reviewer: Opus, medium. Branch `fix/rescan-offer`, head cf8677b (code head 6cee103), base main 75ded546.
Read-only in `/scratch/code/shibboleth/rw-fix-rescan-offer`. Mutations ran on a `git archive HEAD` copy
(`/scratch/code/shibboleth/review-rescan-offer-copy`), target `/scratch/code/shibboleth/review-rescan-offer-target`;
both removed afterwards.

## The one question, answered

Within one session the three rulings are built correctly. A reconnect keeps "scanned", nothing rescans by itself,
the offer appears only when "scanned" does not hold, pressing the button runs exactly one `rescanblockchain` (plus
item 7's passes), and declining keeps Watching. The record is written only at E13 on the rescan path.
**There is one false-"recent" path (C1).** A single completed whole-chain pass in `debug.log` counts as "the scan
completed", although Refugium's own completion rule (item 7: "any pass that finds something needs another, the first
included") may never have run. **There is one test gap that lets a funds-relevant regression pass (I1).**

## Critical

### C1. One completed pass in `debug.log` sets "scanned" without item 7's repeat-pass rule

- **Location.**
  - `crates/refugium-view/src/restore/scan_record.rs` `log_scan_end` (L331-359): the latest whole-chain
    `Rescan completed` counts as the end.
  - `run.rs` `recent_end` and `all()`: a recent end gives 5b and sets "scanned".
  - Spec §12.1 "The scan's end from earlier sessions", "Bitcoin Core's `debug.log`" bullet.
- **Why this is wrong.**
  - The erratum defines "scanned" as an import or rescan that ended without an error, "row E13, item 7's cookie read
    included".
  - Item 7 is mr's rescan rule (`mr-codec` `export.rs` `rescan_rule`): after an import, rerun `rescanblockchain`
    while `txcount` rose, "a pass widens a descriptor's range only when it sees a newly used index".
  - A restore of a used wallet always finds transactions on its first pass. So the import's own `Rescan completed`
    line is exactly the pass that mr says is **not** sufficient.
  - `debug.log` cannot show whether item 7 ran or was satisfied.
- **Failure scenarios.** Each needs one condition, plus a restore of a wallet with history, which is the normal case.
  1. **Refugium is closed or crashes during the hours-long import.**
     - Core keeps running the RPC and finishes; its log shows `[N] Rescan started from block <genesis>` …
       `Rescan completed`.
     - Item 7's passes never run.
     - The record was removed at the import's start and never written.
     - Next session within 24 h: nothing is missing, so `log_scan_end` gives that end, which is recent. The result is
       5b: no offer, no note, and "scanned" set.
  2. **Core stops after the import returns, but before item 7's first pass.**
     - This is an E18 on item 7's `getwalletinfo`.
     - The `Bitcoin Core version v` line resets only `started`, never `best`, so the import's end still counts.
     - Same session, Reconnect, Check, Watch: no offer.
  3. **The holder ran one `bitcoin-cli rescanblockchain` by hand.**
     - `regtest_scanning_ends_run` now asserts this gives no offer.
- **Result.** Amounts and addresses can miss payments at indices the first pass widened into, and they are shown as
  complete, with no offer and no note. This is the funds-relevant direction the brief names. Ruling 1's "if scan not
  completed recently it should offer one" is unmet.
- **Fix (a decision for the spec, then the build).**
  - Replace "remove N's line when an import or 5c starts" with "write a *pending* line for N", and replace that line
    with the end at E13.
  - While N has a pending line, no `debug.log` end counts (5a, offer).
  - This covers scenarios 1 and 2.
  - For scans Refugium never started (scenario 3), the spec must say whether a single external pass counts. It can
    count only if Brian accepts that it bypasses mr's repeat-pass rule; otherwise only the record counts as
    "completed", and `debug.log` serves only to *cancel*.
  - Add rows for scenarios 1 and 2 (a log with the import's completed pass and no record → offer).

## Important

### I1. Import path: "record only after item 7" is unpinned (mutant survives)

- **Location.**
  - `run.rs` `all()`, the import branch: `self.item_6(&missing)?; self.item_7(before)?; self.record_end();`.
  - Test `rescan_ruling_record_written_on_success_only`.
- **Evidence.**
  - **Mutant M6** moves `record_end()` before `item_7` in the import branch: **12/12 pass (survives)**.
  - **The same mutant on the 5c branch (M7)** is killed by `rescan_ruling_cut_scan_not_completed` and
    `_record_written_on_success_only`.
  - The row's cut-off cases (R4, R13 "before item 7's cookie read", R8) all go through `rescan()`. Its only
    import-path failure is E14, which fails inside item 6.
- **Failure scenario this lets through.** A future edit writes the record before item 7, or before its cookie read.
  - Then a Core restart during item 7's pass on the first restore leaves a fresh record.
  - Next session (or after Reconnect): 5b, no offer, and the scan is incomplete. That is a false "recent".
  - The current code is correct. The guarantee has no test on the most common path (first import).
- **Fix.** Add import-path cases to `rescan_ruling_record_written_on_success_only`:
  - an import, then item 7's `rescanblockchain` failing with R4;
  - an import, then item 7 with the cookie changed (R13);
  - in each, assert that nothing is recorded.
  - Check that M6 is then killed.

## Minor

- **M1.** An earlier session's end found at item 5 sets "scanned" for the rest of the session, even past 24 h after
  that end. A strict reading of "during that session or within 24 hours" would offer after hour 24. This is an extra
  offer missing, not a missed scan, because the scan did end. It is a PROVISIONAL item ("when recent is judged") that
  Brian should ratify explicitly.
- **M2.** A stale `debug.log` beside the cookie file still counts after the holder switched to `-debuglogfile`
  elsewhere. Then a later cut-off scan logged to the new file is unseen. Two unusual conditions: the setting changed
  within 24 h, and the scan was cut after the change.
- **M3.** `debug_log_scan_end` reads the whole `debug.log` into memory (`fs::read`) on the run thread. Core shrinks it
  only at start-up, so with `-debug=…` it can be many GB, and the run stalls or runs out of memory.
- **M4.** If this computer's clock is set back by days, an old record or log end looks recent. Two unusual
  conditions: the clock is set back, and a completed scan falls in the shifted window.
- **M5.** Core logs `Rescan completed` even when blocks failed to read (`ScanResult::FAILURE` keeps looping). Pruned
  nodes are refused at Connect, so this leaves only block corruption: unusual, and Core reports it elsewhere.

## Nit

- **N1.** The abort and interrupt branch in `log_scan_end` is an equivalent mutant. Mutant M2 replaces it with `false`
  and survives, because the reset of `best` at a whole-chain start already cancels the earlier end. The branch is
  harmless redundancy, but no row pins it.
- **N2.** `FileRecords::write_all` uses a fixed `scan-records.tmp` name with no fsync. Two concurrent instances could
  interleave, and a power loss can leave the file empty. Both fail to "no record", which gives an offer, so they fail
  safe.

## Mandatory checks

1. **Ruling paths.** All five paths are walked in code (`watch.rs` `scanned`/`offered`/`begin_rescan`; `run.rs`
   `all()`) and tests:
   - reconnect after a scan: `rescan_ruling_reconnect_after_scan_no_offer`;
   - a wallet from an earlier session: `_earlier_session_offers`;
   - an earlier end within 24 h: `_record_within_24h_no_offer` and `_log_within_24h_no_offer`;
   - pressing: `_offer_press_rescans_once` asserts exactly one no-argument `rescanblockchain`;
   - declining: `_decline_keeps_watching`.
   - The run uses `SystemClock` in production (`restore_round.rs` L382), so record times are the wall clock.
   - The gap is C1.
2. **False "recent".**
   - Handled correctly:
     - a cut-off scan: an abort, an interrupt, or a crash followed by `Bitcoin Core version v`;
     - a later whole-chain start cancels earlier ends;
     - a future timestamp gives the offer;
     - another wallet's line: the exact `[N] ` tag, mutant M5 killed;
     - another network's log: the genesis check;
     - rotation and shrink: these lose the start line, so the result fails toward an offer;
     - the record of another port or wallet does not count.
   - The parser matches Core's line text as quoted from v26.0 and v31.1 `wallet.cpp` in the build report, and the real
     signet line.
   - Open: C1 (item 7), M2, M4, M5.
3. **Record file.**
   - It is replaced through a temporary file and a rename.
   - Only `child.rs` installs `FileRecords`, and only with a real node.
   - It is written only after item 7 on both branches in the current code (I1: one branch is untested).
   - A wrong header gives an empty record (an offer). Malformed lines are skipped.
   - No secret: it holds only a port, a path and a wallet name.
4. **Mutations** on the scratch copy, filter `rescan_ruling`, baseline 12/12:
   - M1, no reset at a Core start: killed (`_log_within_24h_`);
   - M2, no reset at an abort or interrupt: survives, an equivalent mutant (N1);
   - M3, `<` in place of `<=` at the 24 h boundary: killed (`_log_`, `_record_within_24h_`);
   - M4, future ends count: killed (`_record_within_24h_`);
   - M5, a loose wallet tag: killed (3 rows);
   - M6, import-branch `record_end` before item 7: **survives** (I1);
   - M7, the same on the 5c branch: killed.
5. **Advice lens.**
   - The offer text and the note match behaviour in every case they reach.
   - The note shows only while `offered()`, which needs Watching and the kept results. Then step 6 shows the button,
     enabled when Synced. "Restore, step 6, offers a rescan" therefore always leads to a live button.
   - The note is gone after E25, because the kept results are cleared.
   - The claim "amounts and addresses wait until it ends" is true: the rescan text replaces them (`Amounts::Rescanning`).
   - The offer's claim "no record … in this session or the last 24 hours" is false only under C1, in the other
     direction: there, no offer shows at all.
6. **Erratum D24-E6.**
   - It quotes ruling 1, ruling 2 (binding) and the STOP 1 ruling verbatim, with the justification (74 to 76 s on
     signet in the walk, hours on mainnet, and why Core facts cannot be used).
   - The rewritten tests are listed with reasons in the build report: the main section, plus the fold's three regtest
     rewrites.
   - The erratum's definition of "scanned" ("item 7's cookie read included") is the definition that C1's `debug.log`
     path does not honour.
