r5-restore: 0C/1I/3M/0N

# UI spec draft 23, review r5, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at d374f64 (spec
text as at the r4 fold 992f728). Whole slice reviewed, plus §4.2.1's "Replies after
Connect" table and Reconnecting text that the slice's step 6, Balance, Receive and
journey rows rely on.

## What was run (machine checks)

- Bitcoin Core v31.1 source (`/scratch/code/bitcoin`, `git show v31.1:…`):
  - `src/wallet/rpc/backup.cpp` L366-447 (`importdescriptors`): -4 "Wallet is
    currently rescanning…" at L368 (R7 ok); after `RescanFromTime`, -1 "Rescan
    aborted by user." only when `IsAbortingRescan()` (L413).
  - `src/wallet/wallet.cpp` L1813-1833 (`RescanFromTime`: "TODO: this should take
    into account failure by ScanResult::USER_ABORT"; only `FAILURE` changes the
    returned time), L1883 and L1997-2001 (a shutdown request ends the scan as
    `USER_ABORT`, not via `fAbortRescan`). So a node shutdown during the import's
    scan makes `importdescriptors` return `success` true for every entry, not -1
    (M2).
  - `src/wallet/rpc/transactions.cpp` L900-908: `rescanblockchain` throws -1
    "Rescan aborted." on `USER_ABORT`, shutdown included (R8 right for it).
  - `src/httpserver.cpp` L283, L292-296, L448-454: once shutdown starts, Core answers
    new requests with HTTP 503 ("Request rejected during server shutdown", or an
    empty 503 from `evhttp_send_error`) until the listener closes (M3).
- Not run: a live Core. No RPC or argument entered the slice in the r4 fold; r1-r3
  ran every RPC shape the slice uses on 31.1 regtest, including the byte equality of
  `listdescriptors` `desc` / `listunspent` `parent_descs` with mr's exported strings
  on 8 cards (r3), which step 6.5 and §12.2's filter rely on.

## Create-input table (restore slice)

| Call | Required inputs | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` | card lines, optional `digest`, `keys.keys`, `seat_checks` | ok (r4 run) |
| `api::export` | `card`; `height`, `time` | card, plates, seat checks, tip | ok (r3 run) |
| `api::address` | `card`, `epoch`, `slot`, `index`, `height`, `time` | all | ok (r4 run) |
| `listwallets`, `listwalletdir`, `loadwallet`, `createwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`, `rescanblockchain`, `listunspent`, `getbalances`, `getreceivedbyaddress`, `deriveaddresses` | as r3's table | unchanged since r3 | ok |

No missing required input.

## r4 findings in this slice

- r4 I1 (Reconnecting re-runs step 6 for cleared results): fixed as the fold record
  says. §4.2.1 defines "step 6's kept results"; R1's last column runs step 6 only
  with them, else ends Reconnecting with the Restore step's own state; §12.1 L3323-3326
  adds the sentence; journey row "after 6" (amber, edit, restart) added. Both r4
  cases (cleared results; Check for set B with no step 6 for B) now decided: none
  are kept results, so no run.
- r4 I2 (-28 warm-up): fixed. R2 matches -28 on every call → Reconnecting; during
  Reconnecting it is check 2a; journey row names -28.

## Fold record's two "Not covered" items, graded

- Input change during a step 6 run: **I1** below.
- Give-up during Core start-up: **M1** below.

## Deferred minors re-graded (text the fold changed)

- r2 M3 / r4 M3 (interrupted import → 5a's "earlier session" text): the table now
  routes it (R4 → Reconnecting, R8 → Core refused → Retry); with 5a's "no import
  (items 6 and 7) … has ended without an error", an import cut off before item 7
  ends still gets 5a's amber. Fail-safe: still **Minor**.
- r2 M5 (`loadwallet` with no text): R5 gives text for -4; a first-session
  `loadwallet` of a long-unloaded N still has none: still Minor.
- r4 restore M1, M2; r3 M1; r2 M1, M2, M4, M6; r1 M1-M6: text not changed by the
  fold; not re-graded.

## Important

### I1 [pre-existing] An input change, or "Watch this setup", while a step 6 run is in progress is undecided

**Where:** §12.1 L3322-3326 ("every step can be revisited, and changing any input
of steps 2 to 4 clears steps 5 and 6's results. Such a change also ends their use by
§4.2.1's Reconnecting …"); §4.2.1 "One step 6 run at a time" L612-615 (disables only
Retry and Try again).

**Failure.** A first import with timestamp 0 runs for hours (§12.1 item 6 shows mr's
own "each rescan takes hours" line), and the amber state "Checked, not every seat
tied" tells the holder to go back to step 4, add seat checks and check again. Nothing
stops them doing so mid-import. The spec says the change clears steps 5 and 6's
results, but not what happens to the run still in progress: whether it goes on,
whether its later states (Watching, Import failed) are still shown, or whether its
Continue opens §12.2 and with which `WatchDescriptor`s. Nor is "Watch this setup"
for the new results disabled, so a second run can start while the first is in
progress, against the section's own title. Sonnet must choose. One plausible
choice shows a wrong balance: the holder changes the card (set B) mid-import of set
A, presses Check, then the old run reaches Watching and Continue opens §12.2. Balance
then reads wallet `watch-<A>` filtered by B's descriptors and shows 0 sBTC Confirmed
with no amber, or reads A's descriptors and shows set A's balance under set B's
inputs. Receive cross-checks against mr and fails closed ("Addresses disagree").
Balance has no such check. Likelihood: one condition (editing during a long import,
which the amber text invites). The outcome is not fail-closed, so Important.

**Fix text.** §12.1, after "…the holder's next Check and 'Watch this setup' start
steps 5 and 6.", add: "While a run of step 6 is in progress (§4.2.1 'One step 6 run
at a time'; a run Reconnecting starts included), the fields of steps 2 to 4, Check
and 'Watch this setup' are disabled, with the line 'Bitcoin Core is setting up this
setup's wallet. The card, plates and seat checks can change when it ends.' A run is
in progress from its first call until it reaches Watching, Watching, earlier scan,
Wallet unusable, Import failed or Core refused, or until a reply of row R1 to R4
ends it (§4.2.1)." In §4.2.1 "One step 6 run at a time", replace "and Retry and Try
again are disabled" with "and Retry, Try again and 'Watch this setup' are disabled
(and §12.1's inputs, as §12.1 says)". Add the §12.1 journey row: "| 6 | goes back to
steps 2 to 4 while step 6 runs (for example, to add seat checks after 'Checked, not
every seat tied') | refusal | the inputs, Check and 'Watch this setup' are disabled
with the line above until the run ends |".

## Minor

- M1 [pre-existing] Give-up during Core start-up or catch-up (check 2a Starting,
  6 Syncing or 7 Tip old for more than 10 minutes, e.g. after an unclean shutdown or
  a long stop) shows "Refugium cannot reach Bitcoin Core. Start it with `-signet` …"
  for a node that is running, followed by 2a's own "Refugium tries again every 5
  seconds" after it has stopped trying. It fails closed and Retry recovers: Minor.
  Decide the give-up's wording for 2a/6/7, or exclude them from the timer.
- M2 [fold] R8's parenthetical says `importdescriptors` gives -1 "Rescan aborted by
  user." "after `abortrescan` or a node shutdown". At v31.1 a shutdown ends the scan
  as `USER_ABORT`, which `RescanFromTime` ignores (`wallet.cpp` L1824 TODO,
  L1999-2001). The call then returns `success` true for every entry (`backup.cpp`
  L408-413), and only `abortrescan` gives -1. It is safe only because item 7 cannot
  finish on a stopping node and 5a counts an import as ended after items 6 *and* 7.
  Fix the parenthetical, and say there that a `success` reply does not end the import
  until item 7 does.
- M3 [fold] During Core's shutdown window, new requests get HTTP 503 ("Request
  rejected during server shutdown", `httpserver.cpp` L283, L295). A body that is not
  JSON-RPC is R8 (Core refused) for step 6's calls and R10 (Node error) for check 10
  and §12.2, not R4 Reconnecting. So a Core stop can land in a manual-Retry state
  instead of the journey row's Reconnecting and give-up. It fails closed: Minor. Add
  "HTTP 503" to R4's Reply cell.

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance, Receive and the "after 6" rows against the fold's
table. New: I1 (amber → step 4 during the import; card changed mid-import), M1
(restart with a slow start), M3 (Core stop seen mid-shutdown). Checked and sound:
- the r4 I1 cases through "kept results";
- -28/-18/401/no reply after a restart (R1-R4, Reconnecting, step 6 with kept
  results, 5a only when no import or Rescan on N ended this session);
- R5/R6 around `loadwallet`;
- R7 for §12.2's Rescan (it falls back to step 6 from item 2, and 5a's amber stays
  until a Rescan really ends);
- a second restore of the same set at a later tip (a new member is missing, and its
  timestamp-0 import rescans the whole wallet, so Watching without 5a is right);
- 5a scoped "on N" across two sets in one session.

## Design concern (ungraded)

I1's fix keeps the holder from adding seat checks until the first import ends
(hours). If that is too strict, the alternative is to let an input change drop the
run, use none of its replies, and keep "Watch this setup" disabled until its
in-flight call returns. It is more text for Sonnet to follow.
