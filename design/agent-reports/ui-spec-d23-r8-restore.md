r8-restore: 0C/2I/3M/0N

# UI spec draft 23, review r8, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at 2c735ab (r7 fold
883b9ab). Whole slice reviewed, plus §4.2.1's "Replies after Connect", Reconnecting
and "One step 6 run at a time", which the slice relies on. Nothing built; no target
directory made.

## What was run (machine checks)

- `git diff ea97692 883b9ab`: the fold touched §4.2.1 "One step 6 run at a time",
  items 5a-5c and 6, the Terms, rows E1-E3, E5, E6, E10-E14 and the status block. It
  adds no Core RPC, argument, field or error code.
- Not run: a live Core. No RPC entered the slice in the r6 or r7 folds; r1-r3 ran every
  RPC shape the slice uses on 31.1 regtest, and r7 grounded the scan facts
  (`importdescriptors` writes before it scans, `save_progress=false`) in v31.1 source.

## Create-input table (restore slice)

| Call | Required inputs | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` | card lines, optional `digest`, `keys.keys`, `seat_checks` | ok |
| `api::export` | `card`; `height`, `time` | card, plates, seat checks, tip | ok |
| `api::address` | `card`, `epoch`, `slot`, `index`, `height`, `time` | all | ok |
| `createwallet` | `wallet_name` | named, plus four options | ok |
| `rescanblockchain` | none | no arguments | ok |
| `getreceivedbyaddress`, `deriveaddresses`, `listwallets`, `listwalletdir`, `loadwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`, `listunspent`, `getbalances` | as r3's table | unchanged since r3 | ok |

No missing required input.

## r7 C/I in this slice

- r7 I1 (a later import into the same N, cut off, shows no amber): fixed as the record
  says. Item 6 sets "N import unfinished" before its first call; only E13 clears it;
  E14, E18, E21 and E22 leave it set, so the next run's item 5 gives 5b. Walked: second
  import cut off by R4 (E18), by R8 (E22), by `success` false (E14), by R7 (E21,
  nothing written), by an item 7 pass refused after a `success` import: each reaches
  5b. 5b's parenthesis covers every in-session way the fact stays set. Closes r2 M3 and
  r4 M3 (confirmed).
- r7 I2 (a run can start during a Rescan): fixed for the paths the report named (E1,
  E3 split, E5, E6 blocked; E13, E21, E22 then have one owner). E3's split Before is
  sound for steps 2-6. Two paths the fold record's re-walk missed remain: a Reconnecting
  started by a call that is not the Rescan's (I1 below), and step 1, which the split
  enables during a Rescan (I2 below).

## Deferred minors re-graded (text the fold changed)

- r2 M2 (5b and Rescan run item 7's rule, which reads `txcount` "before the import"):
  5b's text was rewritten and still says "then item 7's rule"; still Minor.
- r7 M2 (E11's screen text): row renamed only; still Minor.
- r7 M3 (opening step 1 during a run is in no row): E3 was rewritten; during a run,
  steps 1, 5 and 6 are still in no row (E2 is steps 2-4, E3 needs no run); still Minor
  for a run. For a Rescan the fold now enables step 1 explicitly: that part is I2.
- r6 M1 (R8 on the 2-second poll), r5 M2/M3, r1 M4: text not changed by the fold.

## Important

### I1 [pre-existing] A Reconnecting started by a call other than the Rescan's never ends the Rescan; E16 then starts a run while "a Rescan running" holds

**Where:** §12.1 rows E18 (L3531), E16 (L3529), E13, E22; §4.2.1 Reconnecting item 1
(L600), R11 (L594), check 10 (L541: it polls every 2 seconds while it fails, so all
through a Rescan); "One step 6 run at a time" (L628). The r7 fold record lists this
case under "Not covered".

**Failure.** During a Rescan (hours without `-blockfilterindex=1`), check 10 polls
`getwalletinfo` every 2 seconds and the Rescan's `rescanblockchain` is one long call.
Bitcoin Core restarts (or one poll's connect times out on a busy node): the poll's
reply is R4 (or R1-R3) first, and Reconnecting starts. E18 does not apply: its Event is
a reply "to one of its calls", and the poll is not the Rescan's call. No other row ends
the Rescan. Reconnecting item 1 says the in-flight call's result "is not used"; R11
drops a success. Then:
- When checks 1 to 9 pass, R1's last column and E16 start a run with the kept results.
  E16's Before does not exclude a running Rescan, so a run and a Rescan coexist: the
  r7 I2 state again.
- If the Rescan's late reply is a success, it is dropped: "a Rescan running" is never
  cleared, so E1, E3 (steps 2-4), E5 and E6 stay blocked for the session, steps 2 to 4
  show "Bitcoin Core is rescanning this setup's wallet" though nothing scans.
- If its late reply is an error (R4 when the connection closes, R8 -1 "Rescan
  aborted."), whether R1-R10 classify a reply to a call in flight is unsaid (item 1 and
  R11 cover only a result). Classified, E18 sends Reconnecting back to item 2, and E22
  ends "run in progress", which is now E16's run, mid-import.
Sonnet must decide which run each reply ends and when the Rescan stops counting. One
unusual condition (a Core restart during an hours-long Rescan, which the amber text
itself invites); undecided, so Important.

**Fix text.** Row E18: Before "run in progress, or a Rescan running"; Event "a reply of
row R1, R2, R3 or R4 (§4.2.1) to any call (one of the run's or the Rescan's, check 10,
or any other screen's)"; After "no run and no Rescan running: the run or Rescan ends
with no result, and no later reply to a call of it is used; Reconnecting (as row R1
says)". §4.2.1 Reconnecting item 1, replace "the result of a call still in flight is
not used" with "no reply to a call still in flight, a result or an error, is used or
classified by any row of 'Replies after Connect'". "One step 6 run at a time", replace
"a reply of row R1 to R4 to a call of that run ends the run" with "a reply of row R1 to
R4 to any call ends any run in progress and any Rescan running (§12.1 row E18)".

### I2 [fold, on pre-existing per-N facts] N's session facts survive a Connect to another node; a stale "N scanned" turns a cut-off wallet on the new node into plain Watching, no amber

**Where:** §12.1 Terms "N's session facts" (L3500: "per wallet name N"), item 5c, row
E12; row E3 (L3516), whose fold text enables step 1's fields during a Rescan;
§4.2.1 screen "Node" (Port and sign-in editable, Connect). No text says what a later
Connect does to N's facts, kept results or a running Rescan.

**Failure.** Facts are keyed by the wallet name only, and N is the same on every node
(`watch-` plus the set id). Journey: the holder restores set S on node A (port 38332):
E13 sets "A's" "N scanned". They open step 1 (E3: fields enabled, and since the fold
explicitly so during a Rescan), change Port to a second signet node B (for example a
second datadir) and Connect. Check 10 on B gets -18 (R3) for N not loaded, Reconnecting
runs step 6 with the kept results on B (E16). B has a wallet N from an earlier session
whose import scan was cut off (r7 I1's case: descriptors present, scan short). Item 5:
nothing missing, "N scanned" holds (from A), "N import unfinished" does not: 5c,
**Watching** with no amber. Balance shows S's funds short (often 0) and Receive's
`getreceivedbyaddress` sees no history on B, so it hands out a used index. During a
Rescan on A the same Connect also lets A's late Rescan reply set "N scanned" while B's
run is in progress (E13). Rare (two signet nodes on one computer, a switch mid-session,
a cut-off N on the second), but a wrong balance with no warning is not fail-closed, so
the likelihood test does not apply.

**Fix text.** Row E3's Before: "no run in progress and no Rescan running, unless the
step is 5 or 6 (during a Rescan, steps 1 to 4 are row E2)"; row E2's Event: "the
holder opens step 1, 2, 3 or 4", and its screen cell adds "(step 1: Port, Sign in with
and Connect disabled)". Add to the Terms after "N's session facts": "A Connect from step
1 (§4.2.1) that passes checks 1 to 9 after one has already passed in this session
clears every wallet's two facts and step 6's kept results; every set must then press
Check and 'Watch this setup' again, and item 5 gives 5a until an import or Rescan on
that node ends (row E13). Reconnecting (rows R1 to R4) does not clear them." This also
closes r7 M3 for a Rescan.

## Minor

- M1 [pre-existing] Row E15's Before lacks "no Rescan running": a second "Rescan" press
  during its own Rescan (the journey row "presses Retry or Rescan while Core scans")
  gets R7 and E21 starts a run during a Rescan, contrary to the fold record's re-walk;
  harmless outcome (both end Watching), but say Rescan is disabled while a Rescan runs.
- M2 [pre-existing] §12.2's "this export's `WatchDescriptor`s" is unsaid after row E4
  (Check while Watching, step 5's results replaced, kept unchanged): say §12.2, Receive
  and Send use the kept results' export until row E5 runs again (either reading misses
  the same un-imported member's funds, so no extra wrong amount).
- M3 [fold] Row E4's Before lacks "no Rescan running" while E2 disables Check on steps 2
  to 4 during a Rescan; at step 5 (E3) Check stays enabled. Harmless (E5 is blocked),
  but say which.

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance, Receive, the "after 6" rows, and every path through the
fold's E1/E2/E3/E5/E6 and the new "N import unfinished" fact. New: I1 (Core restart
during a Rescan, seen first by check 10's poll), I2 (Connect to a second node
mid-session), M1-M3. Checked and sound: a later import into the same N cut off by
R4/R8/R7/`success` false (5b); "passed, but" then seat checks then a second import;
a second set after a Rescan or failed import on the first (per N); typo'd card,
digest, plate and seat check (named refusals); Back at item 3 (E8); a second restore
of the same set in a later session (5a amber until a Rescan); ranges 0..999 on import
and Receive; §12.2's `parent_descs` filter.

## Design concern (ungraded)

The run/Rescan state is spread over two flags whose ends are listed row by row; one
"Core work in progress on N" state ended by every Reconnecting would remove I1's class,
and keying facts by node (or clearing them on Connect) removes I2's.
