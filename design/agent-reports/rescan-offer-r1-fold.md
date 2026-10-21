# Rescan offer: fold of whole-diff r1 (C1, I1)

Implementer: Opus, high, one implementer. Branch `fix/rescan-offer`, base head 420b9ff,
fold commit **5ab5076** (code + spec erratum D24-E6 + FOLLOWUPS). Review:
`design/agent-reports/whole-diff-rescan-offer.md`. Diff 420b9ff..5ab5076: 10 files,
+1021 / -132.

Three coordinator relays of Brian's words (2026-10-21) arrived during the fold. All three
are quoted in D24-E6 and all were applied:
- "Bitcoin address/wallet scans have an opening and a closing line in debug.log"
- "Multiple users may scan simultaneously, so knowing when your scan starts and ended matters"
- "Debug log may not be enough". This overrode the relay's earlier point that debug.log
  could clear a pending run, so no start time is stored in the pending line.

## Core facts used (checked in `/scratch/code/bitcoin` at tags v26.0 and v31.1)

- **Scan lines** (`wallet.cpp` `ScanForWalletTransactions`, v31.1 L1871/1896/1997/2000/2003,
  v26.0 L1840/1865/1958/1961/1964):
  - `Rescan started from block %s... (%s)`, with the variant `fast variant using block filters`
    or `slow variant inspecting all blocks`;
  - `Still rescanning. At block %d. Progress=%f`;
  - `Rescan aborted at block …`;
  - `Rescan interrupted by shutdown request at block …`;
  - `Rescan completed in %15dms`.
  - `RescanFromTime: Rescanning last %i blocks` precedes an import's rescan. The load-time
    catch-up writes `Rescanning last %i blocks (from block %i)...`.
- **Transactions.** `AddToWallet %s  %s%s %s` (txid, `new`, `update`, state) is logged
  for every transaction added (v26.0 L1133, v31.1 L1109). The only other insertion into
  `mapWallet` is loading.
- **Range widening.** `DescriptorScriptPubKeyMan::MarkUnusedAddresses` logs `%s: Detected a
  used keypool item at index %d, …` and then calls `TopUp()` (v26.0 scriptpubkeyman.cpp
  L2207, v31.1 L1073). `TopUp` widens `range_end` to `next_index + keypool`. So Core widens
  ranges during a scan and never rescans the blocks behind it. This is mr's reason for item 7.
- **Every line carries the wallet tag.** `WalletLogPrintf` prefixes `[<wallet>]` for both
  the wallet and its SPKM.
- **The signet walk's real log** (`/scratch/bitcoin-signet/signet/debug.log`, wallet
  `watch-c28a084c`):
  - the import's pass has `MarkUnusedAddresses … index 0` and `AddToWallet <txid>  new
    Confirmed …`;
  - item 7's second pass has the same txids with no flag (`<txid>   Confirmed`) and no
    MarkUnused line.
- **Log rate limit.** Core 31.1 drops lines from any source location past 1 MiB per hour
  (`logging.h` RATELIMIT_*). While it drops any, it prefixes `[*] ` to every line, including
  its own `Excessive logging detected from …`, and later writes `Restarting logging from …`
  (`logging.cpp`).
- **`rescanblockchain`** returns `start_height` and `stop_height` ("The height of the last
  rescanned block. May be null in rare cases if there was a reorg…"). It throws `Rescan
  failed. Potentially corrupted data files.` or `Rescan aborted.` (both versions).
- **Concurrent scans of one wallet.** `rescanblockchain` and `importdescriptors` both refuse
  with RPC_WALLET_ERROR (-4) `Wallet is currently rescanning. Abort existing rescan or wait.`
  (v26.0 transactions.cpp L876 and backup.cpp; v31.1 L856 and backup.cpp L368).
- **`getwalletinfo`** includes `lastprocessedblock {hash, height}` via
  `AppendLastProcessedBlock` (v26.0 wallet.cpp L136, v31.1 L130), and `scanning`.

## C1: change

The scan's end now comes from a hierarchy. It is spec §12.1 item 7, rows E13 and the new
E37, and "The scan's end from earlier sessions"; the D24-E6 fold paragraph states the same.

**1. Refugium's own scan.**
- `ScanRecords::pending` replaces `forget`. When an import (item 6) or item 5c's rescan
  starts, N's line becomes `pending\t<port>\t<wallet>\t<cookie>`, replacing any end. The
  write is atomic (temp file, then rename), like the other writes.
- Only row E13 writes the end, and E13 now needs **Core's RPC evidence**
  (`Steps::item_7` → `scan_ended`):
  - every call returned without an error;
  - each `rescanblockchain` pass's `stop_height` is a number at or past the
    `lastprocessedblock.height` of the `getwalletinfo` read right after it;
  - item 7's rule finished, with its cookie read;
  - item 7's last `getwalletinfo` shows `scanning` false.
- No Core call is added; these are the replies item 7 already reads.
- Without that evidence the run gives **row E37**: Watching with the offer, "scanned" not
  set, and the pending line kept.
- Core's -4 refusal of a second scan is row R8 (Core refused), so the run ends and the
  pending line stays. It is never treated as complete.

**2. A recorded end decides alone.** `debug.log` is not read. This replaces "newest wins".

**3. `debug.log` counts only for N with no line at all** (PROVISIONAL rule 2, below).

While a pending line stands, nothing counts and `debug.log` is not read
(`scan_record::recent_scan_end`).

Both pairing rules Brian named hold, and rows pin them:
- **Opening and closing.** N's genesis opening must be followed by N's closing, with no
  Core start, abort, interruption or other opening of N between.
- **Concurrent users.** Another wallet's lines never open, close or cancel N's pair.

## PROVISIONAL rule 2 (`debug.log` with no record line)

**The rule.** A matched pair of N's own lines counts only when all of these hold:
- the pass added no transaction (no `[N] AddToWallet <txid>  new…`);
- it widened no range (no `[N] MarkUnusedAddresses: Detected a used keypool item`);
- no line inside the pair shows dropped log lines (`[*]`, `Excessive logging detected from`,
  `Restarting logging from`);
- it closed within 24 h;
- by RPC now, item 5's `getwalletinfo` has `scanning` false (otherwise the run already ends
  in Scanning, row E30) and `lastprocessedblock.height` at or past the session tip the
  Check read (`Node::session_tip`, passed in a new `RunCall::tip`).

If any check fails, or `debug.log` is unreadable, the run offers.

**Why a bare pair is not enough.** Core widens ranges during the scan and does not revisit
earlier blocks. A completed pass therefore says the pass ended, not that the wallet is
complete. A pass with neither an AddToWallet `new` line nor a MarkUnused line is exactly
item 7's last pass: `txcount` did not rise and no range widened.

**Alternative: "debug.log never counts".** To switch, make the `None` arm of
`recent_scan_end` return `false`. The rows that then expect the offer are listed in
FOLLOWUPS `rescan-offer-provisional`.

**Recommendation: keep "debug.log never counts".**
- The rule infers "found nothing" from the *absence* of two log lines. Core does not promise
  that log format, and it was checked only at v26.0 and v31.1. A future rename would fail
  open.
- A stale log after a `-debuglogfile` change (M2) remains possible.
- The benefit is now small. Refugium's own runs record reliably, so the rule only spares an
  offer after a holder's own `rescanblockchain` or when the record file cannot be written.
  An extra offer is the safe direction.

**Residual risk.** If neither a pending line nor an end can be written (an unwritable config
folder), the wallet falls to rule 2. That is still safe under the rule's own claim.

## I1: change

`rescan_ruling_record_written_on_success_only` now has two import-path cases:
- an import, then Core stops at item 7's `rescanblockchain` (R4);
- an import, then Core restarts before item 7's cookie read (R13).

In each, the import reports `txcount` 0 → 2, so item 7 makes a pass. Every cut case in
the row now also asserts `mark == Pending` (the pending line stays) besides `last == None`.

## Rows (all pass; 18 in the `rows` job, 4 in `regtest-rows`)

**New, in `crates/refugium-view/tests/rescan_offer.rs`:**
- **`rescan_ruling_pending_app_closed_mid_import_offers`** (C1 scenario 1)
  - The import call is held in flight, as if Refugium closed or crashed mid-import. The
    record file is exactly the header plus the pending line.
  - The next session's `debug.log` holds the import's pass and also a later clean pass.
  - Control: the same log with no record gives no offer.
  - With the pending line, the offer shows and the line stays.
- **`rescan_ruling_pending_core_stopped_before_item7_offers`** (C1 scenario 2)
  - The import returns, then item 7's `getwalletinfo` gets no reply (E18). The pending line
    stays.
  - Same session: Reconnect, Check and Watch with a completed `debug.log` pass give the offer.
  - The next session also gives the offer.
- **`rescan_ruling_log_pass_rule`**: 17 cases.
  - The holder's own one-pass rescan, clean or adding a transaction.
  - The import's pass alone, and the import's pass followed by item 7's clean pass.
  - Latest pass decides; `update` and blank flags count as clean; `newupdate` does not.
  - Another wallet's `new` line inside N's pass; a `new` line after the pass;
    `-logthreadnames`.
  - A MarkUnused widening line; the `[*]` / Excessive / Restarting lines inside the pass;
    rate-limit lines before the pass.
  - Interleaved logs: another wallet completes while N's pass is cut off gives the offer;
    both complete with lines mixed gives no offer.
- **`rescan_ruling_log_needs_rpc_now`**
  - `lastprocessedblock` at the tip: no offer.
  - One block behind, or missing: offer.
  - `scanning` true: Scanning (E30), "scanned" not set.
- **`rescan_ruling_rpc_evidence_rule`**
  - All evidence holds (rescan, and import): no offer, the end recorded.
  - `stop_height` null; `stop_height` short of `lastprocessedblock`; `scanning` true at the
    last read; item 7's pass short. Each gives Watching with the offer and the pending line
    kept (E37).
  - A -4 "Wallet is currently rescanning" refusal on `rescanblockchain` and on
    `importdescriptors`: not finished, pending kept.

**New, in `crates/refugium-view/tests/regtest_restore.rs`:**
- **`regtest_rescan_ruling_log_pass_rule`**, on Core 31.1 and 26.0:
  - Session 1 creates N. The test pays N's index-0 address while N is removed, so session 2's
    import finds it. Item 7 makes exactly one further pass.
  - On real Core, the import's pass has `[N] AddToWallet … new` and `[N] MarkUnusedAddresses:
    Detected a used keypool item`, and `log_scan_end` over the log cut at the import's end is
    None.
  - The full log gives Some (item 7's pass).
  - Session 3, with no record, gets no offer.
- `scripts/regtest.sh` now expects 17 rows on 31.1 and 4 on 26.0; the new row is added to
  the 26.0 filter.

**Changed:**
- **`rescan_ruling_both_older_offers`.** The record decides alone. "Record older, log 1 h" now
  expects the offer, and a case was added for a log pass that added a transaction.
- **`watch_support::walletinfo`** gains `lastprocessedblock` at `TIP_HEIGHT`.
- **mr-gui `restore_behaviour.rs` `usable()`** gains `lastprocessedblock` at 324700, the
  rescan path's evidence. Without it, `rescan_ruling_offer_on_step6` correctly kept the offer.

## Mutants (`rescan_ruling_` filter, 17 rows; all 17 killed; log `r1-mutants.txt`)

| Mutant | Killed by |
|---|---|
| M6, reviewer's: import `record_end` before `item_7` | `record_written_on_success_only`, `pending_core_stopped_before_item7_offers`, `rpc_evidence_rule` |
| M7: 5c `record_end` before `item_7` | `cut_scan_not_completed`, `record_written_on_success_only`, `rpc_evidence_rule` |
| P1: a pending line ignored (falls to `debug.log`) | `pending_app_closed_mid_import_offers`, `pending_core_stopped_before_item7_offers` |
| P2f: pre-fold behaviour, file store (start removes the line) | `pending_app_closed_…`, `pending_core_stopped_…` |
| P2m: pre-fold behaviour, memory store | `record_written_on_success_only`, `rpc_evidence_rule` |
| P3: pending written after item 6, not before | `pending_app_closed_…`, `record_written_…`, `rpc_evidence_rule` |
| P4: no AddToWallet-new rule | `log_pass_rule`, `both_older_offers` (in its first run) |
| P5: no dropped-lines rule | `log_pass_rule` |
| P6: any AddToWallet line counts as new | `log_pass_rule` |
| P7: the "found" flag not reset at a new opening | `log_pass_rule`, `pending_app_closed_…` |
| P8: no MarkUnused rule | `log_pass_rule` |
| R1: evidence ignored (always E13) | `rpc_evidence_rule` |
| R2: no `scanning` check | `rpc_evidence_rule` |
| R3: no `stop_height` check | `rpc_evidence_rule` |
| R3b: null `stop_height` accepted | `rpc_evidence_rule` |
| R4: no `lastprocessedblock`-at-tip check (rule 2) | `log_needs_rpc_now` |
| R5: record end and `debug.log` "newest wins" (the old rule) | `both_older_offers` |

## Minors and Nits

Not folded; they are to be deferred. Effects of this fold on them:
- **M5** ("Rescan completed" logged even on a scan failure): **moot for Refugium's own runs.**
  Their end now rests on RPC, and `rescanblockchain` throws on FAILURE. It still applies to
  rule 2.
- **M3** (`debug.log` read whole): exposure is reduced, since the log is read only when N has
  no record line. Not moot.
- **N2** (fixed temp name, no fsync): still fails safe, but its argument changes. "No record"
  now falls to rule 2 rather than straight to an offer.
- **M1, M2, M4 and N1:** unchanged.

## Gate (on the tree of 5ab5076; logs `/scratch/code/shibboleth/rw-fix-rescan-offer-logs/gate-r1/`)

```
fmt exit=0 (2s)
nextest exit=0 (66s)
doc exit=0 (4s)
clippy exit=0 (29s)
clippy-win exit=0 (29s)
deny exit=0 (2s)
codec exit=0 (0s)
codec-self exit=0 (1s)
unwrap exit=0 (62s)
xvfb exit=0 (35s)
regtest31 exit=0 (54s)
regtest26 exit=0 (13s)
regtest-clippy exit=0 (1s)
tree exit=0 (1s)
toml exit=0 (0s)
rows exit=0 (45s)
regtest-rows exit=0 (6s)
done
nextest:      528 tests run: 528 passed, 5 skipped
xvfb:         5 tests run: 5 passed
regtest:      Core 310100: 17 of 17 rows passed; Core 260000: 4 of 4 rows passed
rows:         18 tests run: 18 passed (17 rescan_offer + rescan_ruling_offer_on_step6)
regtest-rows: 4 tests run: 4 passed (Core 31.1)
```

**Gate notes:**
- An earlier run, in `gate-r1-aborted-fmt/`, failed `fmt` on one regtest assertion I had
  edited after formatting. I stopped it, ran `cargo fmt`, and ran the whole gate again; the
  run above is that second one.
- The gate ran on the working tree, which was then committed unchanged.
- I did not wait for PR CI.
