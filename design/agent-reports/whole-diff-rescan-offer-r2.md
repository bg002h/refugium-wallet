wd-rescan-offer-r2: 0C/1I/2M/2N

# Whole-diff adversarial review r2, PR #39 "GUI: reconnect offers a rescan instead of forcing one"

Reviewer: Opus, medium. Branch `fix/rescan-offer`, head d03bf42 (code head f761d43), base main 75ded546.
Read-only in `/scratch/code/shibboleth/rw-fix-rescan-offer`. Mutations ran on a `git archive HEAD` copy
(`/scratch/code/shibboleth/review-rescan-offer-copy`), target `/scratch/code/shibboleth/review-rescan-offer-target`.
Scope: the fold diff 420b9ff..f761d43 in depth, and the whole PR.

## The one question, answered

The PR implements the three rulings, and the round-2 rulings ("Never counts" and the final rule), in every path a
normal session reaches:
- a reconnect after a completed scan gives no offer and no rescan;
- a recorded end within 24 h gives none;
- an older end, no line or a pending line gives the offer only;
- pressing it runs exactly one `rescanblockchain`, plus item 7's passes;
- declining keeps Watching.

r1's C1 and I1 are closed. A pending line is replaced only by `record()`, which runs only from
`Steps::scan_ended(true)`, and that needs the full RPC evidence. No other writer exists in `src/` (grep). Mutant
M6 is killed.

One path remains where an old end still counts after a new scan of N was cut off: a pending line that was never
persisted (I1 below). It needs unusual conditions, but it fails open (a wrong result), so under RULES' likelihood
test it cannot be Minor. No fold caused it. The original build's `forget` had the same silent failure, and fold 1
disclosed it in FOLLOWUPS but did not close it.

## Important

### I1. A pending line that is not persisted leaves an earlier end live: a cut-off scan reads as recent

- **Location.**
  - `crates/refugium-view/src/restore/scan_record.rs`, `FileRecords::set` and `write_all`: every failure is silent.
    If `fs::write(tmp)` fails, nothing is renamed and the old file stays. `ScanRecords::pending` returns nothing.
  - `crates/refugium-view/src/restore/run.rs`, `pending_start`: the result is never checked, and the import or
    rescan is sent anyway.
  - Spec §12.1 "The scan record": "When it cannot be read or written, Refugium goes on without it and says
    nothing."
  - FOLLOWUPS `rescan-offer-provisional`, record form: this case is disclosed as provisional ("an older end that
    can still count").
- **Failure scenario.**
  1. Session 1 completes N's import, and the record holds `Ended(T)`.
  2. Within 24 h, N needs a new import. This happens if the holder deleted the wallet directory, or the node's
     datadir was wiped and resynced at the same path and port. Item 3 then creates N and item 5 finds every
     descriptor missing.
  3. The pending write fails, for example because the disk is full or the config folder became read-only. The file
     still holds `Ended(T)`.
  4. The import's scan is cut off: Refugium is closed or crashes, or Core stops after the import returns `success`
     (`USER_ABORT` is ignored, Core's own TODO at v31.1 `wallet.cpp` L1824).
  5. Next session, still within 24 h of T: item 5 finds nothing missing (`importdescriptors` adds descriptors
     before it scans), `recent_scan_end` reads `Ended(T)`, and the result is 5b.
  - **Result:** no offer and no note, and "scanned" is set, while the scan of the current wallet never finished.
    Amounts and addresses can miss payments and are shown as complete. Ruling 1 is unmet, and so is the spec's
    "while a pending line stands no end counts", because the pending line never existed.
- **Second trigger.** A lost update between two Refugium processes sharing `scan-records`. One setup per session,
  but two processes can each have a different setup.
  - B reads `[N1: Ended T]`, A writes `[N1: pending]`, then B writes `[N1: Ended T, N2: …]`.
  - Before the pending line existed, this was N2's "fails to no record". Now it can bring back an old end over a
    pending line.
  - This is not a fold-caused change in kind: the build's `forget` had the same lost-update outcome.
- **Likelihood conditions** (RULES): (1) a record that was writable at T is unwritable now; (2) a new import or
  rescan of N within 24 h of T; (3) that scan is cut off. Each is unusual, but the tool does not fail closed: it
  shows unscanned amounts as complete. That rules out Minor.
- **Caused by a fold?** No. The build (6cee103, `forget` failing silently) had it. Fold 1 (5ab5076, author Opus
  high) kept it and disclosed it in FOLLOWUPS.
- **Fix (a spec decision, then the build).** Make the pending write fail closed:
  - `pending()` returns whether the line was persisted, checked by reading it back;
  - on failure, the run stops before item 6 or item 5c's call with a named refusal (the record file's path and the
    OS error), so no scan starts that the record cannot cover;
  - alternatively, remove the record file, and refuse only if that also fails.
  - For the second trigger, use a per-process unique temp name plus a re-read just before the rename, or an
    advisory lock. That also closes deferred N2.
  - Add rows: (a) a FileRecords at a path whose write fails after an earlier end was written, then an import that
    is cut → assert the next session offers, or the run refused; (b) the same through the public API with a
    read-only directory.

## Minor

- **M1.** Mutant E1 survives: accepting a missing `lastprocessedblock` as evidence (`(Some(_), None) => true` in
  `item_7`) passes all 60 rows. The code is correct, and Core 26.0 and 31.1 always send the field, so this is a
  test gap for a future regression only. Add a case "lastprocessedblock absent" to `rescan_ruling_rpc_evidence_rule`.
  *Fold-caused* (fold 1, Opus high, added the rule without this case).
- **M2.** On the import path with no item-7 pass, the evidence is only the `success` entries and `scanning` false.
  No `stop_height` exists. Core returns `success` true for an import that a shutdown interrupted (v31.1
  `wallet.cpp` L1824 TODO, `backup.cpp` L409-416). So a false E13 needs item 7's `getwalletinfo` and the cookie
  read to be served in the instant between Core's shutdown request and `InterruptHTTPServer`, which rejects
  requests on current connections (v31.1 `httpserver.cpp` L446-455), before `DeleteAuthCookie`. This is
  practically unreachable. But the PR removed what healed it: a later Core restart no longer clears "scanned", and
  the end now persists for 24 h. Not fold-caused (the rescan ruling's build).

## Nit

- **N1.** `Network::genesis()` (`crates/refugium-node/src/node.rs`) is now unused public API. Its doc comment still
  cites "The scan's end from earlier sessions", meaning the deleted `debug.log` genesis check. Fold 2 left it.
- **N2.** Row E37's offer is word-for-word the pre-scan offer. After an hours-long rescan that ends without
  evidence (for example a block arriving between the pass and `getwalletinfo`, FOLLOWUPS "tip check"), the holder
  cannot tell that the scan ran and was not counted. This is the safe direction. Fold 1.

## Mandatory checks

1. **Ruling paths.** Walked in `run.rs` `all()`, `watch.rs` `offered`, `scanned`, `begin_rescan` and `finish_run`,
   and in rows:
   - `rescan_ruling_reconnect_after_scan_no_offer`: E25 and E18 leave "scanned", which is keyed on port and
     cookie;
   - `_record_within_24h_no_offer`: just now, 1 h, exactly 24 h → no offer; 24 h + 1 s, the future, none,
     another port, another wallet → offer;
   - `_earlier_session_offers`;
   - `_offer_press_rescans_once`;
   - `_decline_keeps_watching`.
   - The run's clock is `SystemClock` (`restore_round.rs` L382), not the monotonic one.
2. **False "recent".**
   - `debug.log` code is fully gone from `src/`: only two comments mention it. The test helpers that write a log
     remain only to show that it is never read.
   - Pending covers a cut scan, a closed or crashed app mid-import, and Core stopping before item 7.
   - Core's -4 "Wallet is currently rescanning" on `rescanblockchain` or `importdescriptors` gives a non-Watching
     end with the pending line kept (`_rpc_evidence_rule`).
   - Another user's scan visible at item 7's last read (`scanning` true) gives E37.
   - A future timestamp is not recent.
   - Another port's or wallet's line does not count.
   - Open: I1, M2. r1's M4 (clock set back) is unchanged and deferred.
3. **Record file.**
   - Writes use a temp file and a rename. Only `child.rs` installs `FileRecords`, and only for a real node.
   - The end is written only at E13 with evidence; the pending line is written before every import and 5c call.
   - A wrong header gives an empty record; a malformed line is skipped. Both fail to the offer.
   - It holds no secret.
   - A crash between the pending write and the end leaves the pending line, which gives the offer.
   - A crash inside a write leaves the old file intact. The scan's call had not been sent yet, so this is safe.
   - The silent-failure case is I1.
4. **Mutations** (scratch copy; `rescan_offer`, `restore_run` and `restore_watch`; baseline 60/60):

   | Mutant | Change | Result |
   |---|---|---|
   | B1 | `now - end < RECENT_SECS` (24 h boundary) | killed by `record_within_24h_no_offer` |
   | B2 | `RECENT_SECS = 86_401` | killed by `record_within_24h_`, `debug_log_never_counts` |
   | E1 | a missing `lastprocessedblock` accepted | **survived** (M1) |
   | E2 | 5c pending written after the pass | killed by `rpc_evidence_rule`, `record_written_on_success_only` |
   | E3 | `stop_height + 1 >= lastprocessedblock` | killed by `rpc_evidence_rule` |
   | S1 | end recorded without evidence | killed by `rpc_evidence_rule` |
   | M6 (r1) | import `record_end` before item 7 | killed by `rpc_evidence_rule`, `pending_core_stopped_before_item7_offers`, `record_written_on_success_only` |

   No mutation on the `debug.log` parser was possible: the parser is deleted.
5. **Advice lens.**
   - The offer and note are shown only while `offered()` holds (Watching, kept results, not "scanned"), and the
     button is live when the node is Synced.
   - "No record … in this session or the last 24 hours" is true in every case the offer reaches: no line, pending,
     an old end, or E37 in-session. It is false only under I1, and there in the other direction: no offer shows.
   - The note's "Restore, step 6, offers a rescan" always leads to the button.
   - The rescan text's "amounts and addresses show when it ends" holds (`Amounts::Rescanning`).
6. **Erratum D24-E6.**
   - It quotes ruling 1, ruling 2 (binding), STOP 1, the three round-2 relays and "Never counts", verbatim.
   - It gives the why: `MarkUnusedAddresses`/`TopUp`, failing open on log lines, and the extra offer being the
     safe direction.
   - It marks STOP 1's `debug.log` half as superseded.
   - The rewritten and removed rows are listed with reasons in `rescan-offer-r1-fold.md` "Fold 2" and in
     FOLLOWUPS.
