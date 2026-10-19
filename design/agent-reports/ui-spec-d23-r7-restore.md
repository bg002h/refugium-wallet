r7-restore: 0C/2I/3M/0N

# UI spec draft 23, review r7, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at ad0da4a (r6 fold
7e93bac). Whole slice reviewed, plus §4.2.1's "Replies after Connect", Reconnecting
and "One step 6 run at a time", which the slice relies on.

## What was run (machine checks)

- Core v31.1 source (`/scratch/code/bitcoin`, `git show v31.1:…`):
  - `importdescriptors` (`src/wallet/rpc/backup.cpp`): every request is processed and
    written (`ProcessDescriptorImport`, L391) before the one rescan (`RescanFromTime`,
    L409).
  - `RescanFromTime` scans with `save_progress=false` (`src/wallet/wallet.cpp` L1825);
    a wallet loaded later catches up only from its stored best block (L3182-3241,
    `ReadBestBlock`, `rescan_height = *fork_height`). So descriptors whose import scan
    was cut off are never scanned below the tip they were added at, unless a later
    import, `rescanblockchain` or Rescan covers them. This grounds I1.
  - `rescanblockchain`: `start_height` default 0, `stop_height` omitted = tip
    (`src/wallet/rpc/transactions.cpp` L830-831). `getwalletinfo`: `txcount` =
    `mapWallet.size()`, `private_keys_enabled`, `scanning` "or false", `descriptors`
    (`src/wallet/rpc/wallet.cpp` L46-108).
- mr at 94757414 (`crates/mr-cli/src/verify.rs`): `verify` exits 0 only at L560
  (seat-lines form, not used by Restore), L979 (untied: "passed, but …"), L983
  (`qualified`, only from `against`) and L986 (`verify: passed`). Step 5's table
  covers every code-0 last line Restore can reach.
- Not run: a live Core. No RPC entered the slice in the r6 fold; r1-r3 ran every RPC
  shape the slice uses on 31.1 regtest (r3: `listdescriptors` `desc` and `parent_descs`
  equal mr's strings on 8 cards).

## Create-input table (restore slice)

| Call | Required inputs | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` | card lines, optional `digest`, `keys.keys`, `seat_checks` | ok |
| `api::export` | `card`; `height`, `time` | card, plates, seat checks, tip | ok |
| `api::address` | `card`, `epoch`, `slot`, `index`, `height`, `time` | all | ok |
| `createwallet` | `wallet_name` | named, plus four options | ok |
| `rescanblockchain` | none | no arguments (start 0, stop tip) | ok |
| `getreceivedbyaddress`, `deriveaddresses`, `listwallets`, `listwalletdir`, `loadwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`, `listunspent`, `getbalances` | as r3's table | unchanged since r3 | ok |

No missing required input.

## r6 C/I in this slice

- r6 I1 (Back at item 3 locks the run): fixed as the record says. Row E8 ends the run;
  §4.2.1's kept-results definition, R1's last column and Reconnecting item 4 agree with
  it (checked each).
- r6 I2 (5a's conditions not scoped to N): fixed for the two cases the report gave
  (second set after a Rescan, second set after a failed import): facts are per N, and
  item 5 is now exhaustive (5a/5b/5c partition the two facts). The per-N fact still
  hides one case within the same N: I1 below.
- R-rows' calls column vs rows E18-E24 (the record's "Not covered"): R1-R4 -> E18,
  R5/R6 (`loadwallet`) -> E19/E20, R7 (items 5b, 6, 7, Rescan) -> E21, R8 (items 2-7,
  Rescan) -> E22, R9/R10 -> E24, R11 -> E23: match. Items 5a/5b/5c match rows
  E10-E12. The rows that let a Rescan and a run coexist do not: I2 below.

## Deferred minors re-graded (text the fold changed)

- r2 M3 and r4 M3 (an import interrupted in this session shows 5a's "earlier session"
  text): still Minor for N's first import (the amber shows). The fold's per-N fact
  "N scanned" makes the same interruption of a *later* import into the same N show no
  amber at all: that case is Important, reported as I1.
- r2 M2 (5b and Rescan read `txcount` "before the import"): 5b's text was rewritten
  and still says "then item 7's rule"; still Minor.
- r6 M1 (R8 on the 2-second poll ends the run during an import): row E22 restates it;
  still Minor.
- r1 M4, r5 M2, r5 M3: text not changed by the fold.

## Important

### I1 [pre-existing] A second import into the same wallet N, cut off, leaves N "Watching" with no amber and its new descriptors never scanned

**Where:** §12.1 table "Step 6's run state, per wallet N", Terms ("N scanned", "N
import failed"); item 5's 5a/5b/5c; rows E12, E14, E18, E22. The substance predates the
fold (pre-fold 5a: "no import … or Rescan on N has ended without an error in this
session"); the fold restated it as a per-N fact.

**Failure.** "N scanned" is a fact about N, but whether a scan is complete is a fact
about each descriptor. Journey, following the spec's own advice: the holder restores
with one plate from the wrong kit and no seat check; step 5 gives "Checked, not every
seat tied" (amber text: "Before anyone deposits, add the seat checks … and check
again"); "Watch this setup" imports those descriptors into N = `watch-<set id>` and
the import ends: "N scanned" is set. The holder adds the seat checks, mr refuses the
wrong plate, they type the right one, Check passes and "Watch this setup" runs again on
the same N (the set id comes from the card). Item 6 imports the new, correct
descriptors; Core writes them first and then scans (backup.cpp L391, L409). Bitcoin
Core restarts during that hours-long scan (row R4, E18), or the scan is aborted (R8,
E22). On the next run, item 5 finds nothing missing; "N scanned" holds and "N import
failed" does not (neither R1-R4 nor R8 sets it), so 5c: **Watching**, no amber. Core
never scans those descriptors below the tip they were added at (`save_progress=false`,
wallet.cpp L1825; load catches up from the stored best block, L3182-3241). Balance
shows the set's funds short (often 0) with no warning, and Receive's
`getreceivedbyaddress` sees no history, so it hands out index 0 even if it was paid.
The same holds when a later Check in one session reaches a new member at a later tip
(§12.1 "Each session runs steps 5 and 6 again at the node's current tip"). Wrong
balance, not fail-closed: the likelihood test does not apply. Graded Important to match
r6 I2 (the same missing-amber class); the coordinator may raise it.

**Fix text.** In the Terms, replace the second fact with: "**N import unfinished**:
an import into N (item 6) has started in this session, and no import (items 6 and 7),
item 5b pass or Rescan on N has ended without an error since." In item 6, before
"Before the first call the screen shows", add: "Before its first call, Refugium sets
'N import unfinished'." Replace "N import failed" with "N import unfinished" in items
5b and 5c and rows E11, E12 and E13. Item 5b's parenthesis reads: "(an import into N
in this session added its descriptors but did not finish their scan: it failed, or
Bitcoin Core stopped or refused during it)". Row E14's facts cell reads: "'N import
unfinished' stays set; 'N scanned' unchanged". This also closes deferred r2 M3 and
r4 M3.

### I2 [fold] A Rescan and a step 6 run can run at once; rows E13, E21 and E22 then end or start the wrong run

**Where:** §12.1 rows E1 ("no run in progress (a Rescan may be running …)"), E3, E5,
E13, E21, E22; §4.2.1 "One step 6 run at a time".

**Failure.** Row E15 forbids a Rescan during a run, but nothing forbids a run during a
Rescan: E1 and E3 allow input changes while a Rescan runs, and E5's Before is only "no
run in progress". A Rescan takes hours without `-blockfilterindex=1` (item 5a's own
text), so a holder with two sets (§12) restores set B while set A's Rescan runs. Then:
- A's Rescan ends: row E13, After "no run; N is Watching", screen "Watching (item 8)".
  Read literally, B's run (at item 6 or 7) ends: its inputs re-enable while B's import
  runs, item 7's rescan rule never runs for B (mr: "any pass that finds something needs
  another"), "N_B scanned" is never set, and B's screen shows "Watching" during B's
  import. After B's scan ends, B's Balance shows without item 7's passes and without
  amber: a possibly short balance with no warning.
- A's Rescan gets R8 (row E22: "no run", Core refused): same end of B's run; its
  "Retry" (E6) restarts a run "with the kept results", which are B's, not A's.
- A's Rescan gets R7 (row E21: "run in progress: item 5's Scanning, then item 2"):
  a second run starts while B's is in progress, against "at most one run".
- Without restoring B, only changing an input during A's Rescan (E1) clears the kept
  results; an R8 or R7 to the Rescan then leads to E6 or E21 "with the kept results",
  which do not exist: undecided.
Sonnet must decide which run each row ends or starts. One condition (restore a second
set, or edit an input, during an hours-long Rescan) and a wrong-balance outcome:
Important.

**Fix text.** Treat a running Rescan like a run for the inputs. Row E1's Before:
"no run in progress and no Rescan running". Row E3's Before: "no run in progress and no
Rescan running". Row E5's Before: "no run in progress and no Rescan running; step 5
Checked or 'Checked, not every seat tied'". Row E2's Before: "run in progress, or a
Rescan running", and its screen cell adds: "(while a Rescan runs, the line reads
'Bitcoin Core is rescanning this setup's wallet. The card, plates and seat checks can
change when it ends.')". In §4.2.1 "One step 6 run at a time", after "row E2)", add:
"; while a Rescan runs, 'Watch this setup' and §12.1's inputs are disabled the same
way". Delete E1's parenthesis "(a Rescan may be running: it goes on, and its end counts
for its own N, row E13)".

## Minor

- M1 [fold] Row E13's screen for a Rescan's end is "**Watching** (item 8)", step 6's
  state, though the Rescan was started from Balance; say "a Rescan's end leaves the
  open screen as it is (Balance refreshes)".
- M2 [fold] Row E11 (5b): the screen during 5b's first `rescanblockchain` is "item 7's
  texts", which exist only for the extra passes; no progress text or 2-second
  `getwalletinfo` read is given for it (check 10 does not run during a run). Say item
  6's progress line and poll apply.
- M3 [pre-existing] Opening step 1 (Node) during a run is in no row (E2 covers steps 2
  to 4, E3 needs no run): whether its Connect, with a changed port or sign-in, is
  enabled mid-run is unsaid. Say step 1's fields and Connect are disabled as in row E2.

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance, Receive, the "after 6" rows and the fold's two new rows.
New: I1 (correct a plate after "passed, but", then the second import into the same N
is cut off), I2 (restore or edit during an hours-long Rescan), M1-M3. Checked and
sound: Back at item 3 (E8); a second set after a Rescan or failed import on the first
(E10-E13, per N); typo'd card, digest, plate and seat check (each a named mr or field
refusal); "passed, but" reachable only from untied seats (`against` default); every
code-0 verify last line covered; `watch-` plus 8 hex digits; ranges 0..999 on import
and Receive; §12.2's `parent_descs` filter keeping other descriptors in N out of every
amount; a second restore of the same set in a later session (5a amber until a Rescan).

## Design concern (ungraded)

Facts per N stand in for scan completeness per descriptor; a per-descriptor record
(or always running 5b after any import not seen to end) would remove this class.
