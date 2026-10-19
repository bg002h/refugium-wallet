r9-restore: 0C/1I/4M/0N

# UI spec draft 23, review r9, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at f8e1375 (r8 fold
433e583). Whole slice reviewed, plus §4.1.1 and §4.2.1 ("Replies after Connect", R0,
Reconnecting, Give-up, "One Core job at a time"), which the slice relies on. Nothing
built; no target directory made; Core not run.

## What was run / read (machine checks)

- `git diff e5949fc 433e583`: the fold changed E1-E6, E8, E10, E13, E15-E18, E21-E24
  and added E25-E28, R0, the check-again text, 5a's amber text and 5b's parenthesis.
  It adds no Core RPC, argument, field or error code, so the r1-r3 Core 31.1 runs
  (import object, `listdescriptors` `desc` and `listunspent` `parent_descs` byte-equal
  to mr's strings, `getwalletinfo` fields, -4/-18/-35/-28/401 replies) still ground
  the slice.
- mr at 94757414 (`crates/mr-cli/src/verify.rs`): every exit-0 path of a restore-shaped
  verify (no `seat_lines`, no `against`) ends `verify: passed` (L985) or
  `verify: passed, but ` (L982, L1215, L1219, via `closing_line`); L559's
  "passed for the seeds these lines name" needs `seat_lines`, which Restore never sets.
  So step 5's table has no undecided verify-code-0 cell.
- `crates/mr-codec/src/seatcheck.rs:62` `parse(&str) -> Result<SeatCheckArg, &'static str>`
  exists at 94757414, as the field rule says.

## Create-input table (restore slice)

| Call | Required inputs | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` | card lines, optional `digest`, `keys.keys`, `seat_checks` | ok |
| `api::export` | `card`; `height`, `time` together | card, plates, seat checks, tip | ok |
| `api::address` | `card`, `epoch`, `slot`, `index`, tip | all | ok |
| `createwallet` | `wallet_name` | named, plus four options | ok |
| `rescanblockchain` | none | no arguments | ok |
| `listwallets`, `listwalletdir`, `loadwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`, `listunspent`, `getbalances`, `deriveaddresses`, `getreceivedbyaddress` | as r3's table | unchanged since r3 | ok |

No missing required input.

## r8 C/I in this slice

- r8 I1 (a Reconnecting started by another call never ends the Rescan): fixed. E18's
  Event is "any call", its After ends any run or Rescan; R0 drops every reply to a
  call in flight at Reconnecting; E16 starts no run. Walked: Rescan running, check
  10's poll gets R4: E18 ends the Rescan, clears facts and results; the Rescan's late
  reply (success or -1) is R0 (E27); after E16 the holder re-Checks and Watches, item 5
  waits on Scanning if Core still scans, then 5a (amber).
- r8 I2 (facts survive a Connect to another node): fixed. E25 clears every wallet's
  facts and the kept results; E2/E3 disable step 1 during a run, a Rescan or
  Reconnecting; Connect's own checks go to the checks table (Replies intro).

## Ruling (B) check: Watching with no amber after doubt

E12 (no amber) needs "N scanned", set only by E13 after an import, a 5b pass or a
Rescan ends without an error since the latest Connect or Reconnecting; E13 needs item
7's `txcount` reads, so a `success` import cut short by a shutdown (r5 M2) meets 503
(R8, E22: "N import unfinished" stays, next run 5b) or no reply (R4, E18: facts
cleared, next run 5a). A late success to a call in flight at E18/E25 is R0. Every
import is timestamp 0 and every rescan has no start height, so each E13 covers the
whole chain for every descriptor in N. No path reaches Watching without amber after
doubt.

## (D) matrix against the spec

Every cell matches the spec's one outcome, with one wording difference in the record
only (E21 / Rescan: the record says "run starts at item 2", the spec "item 5's
Scanning, then item 2"; the spec is unambiguous). The matrix has no row for a Check
(mr worker) overlapping an input change: I1.

## Important

### I1 [pre-existing] A Check still running when an input changes gives its result afterwards: step 5 shows, and Watch watches, the set of inputs no longer on screen

**Where:** §12.1 rows E1 and E4; §4.1.1 "Calling convention" ("mr is working. This
can take a minute." and no Cancel; a call runs to its end). Rows E18 and E25 (fold)
say "a Check still running gives no result"; E1 says nothing, and E4's After
("step 5's results replaced by this Check's") applies whenever the Check ends.

**Failure.** Nothing disables steps 2 to 4 while a Check's `api::verify`/`api::export`
runs (E3: no run, no Rescan, fields enabled). The holder types set X's card, plates
and seat checks, presses Check, sees during "mr is working" that this is the wrong
kit, and types set Y's card, plates and seat checks (E1: results cleared). X's Check
then ends: by E4 step 5 shows **Checked** (green) with X's set id while the fields
hold Y. "Watch this setup" (E5) watches `watch-<X>`; Balance shows X's members and
amounts as this setup's. Receive then runs `api::address` with Y's inputs against X's
R: "Addresses disagree … a bug in Refugium" (fails closed); Send's From lists X's
members. A Sonnet implementer must decide whether a stale Check's result lands; the
literal text says it does. One condition only (editing a field while mr works, the
natural moment to fix a noticed typo), and the Balance shown is not the typed set's:
the likelihood test does not apply.

**Fix text.** Row E1's After: "no run; no step 5 or step 6 results; a Check still
running gives no result (as rows E18 and E25)". Row E4's After, append: "If row E1,
E18 or E25 happens before this Check ends, it gives no result and step 5 keeps the
state those rows leave." Fold record (D) matrix: add a "Check running" column (E1:
no result; E18/E25: no result; E5: disabled until the Check ends).

## Minor

- M1 [fold] §12.2 Receive has no "without kept results" clause (Send has one, §12.3):
  say Receive shows the check-again text without kept results, and that R is taken
  from the kept results' export (not step 5's newer results), so a Check without
  "Watch this setup" cannot hand out an address from an unwatched or earlier-session
  wallet with no amber.
- M2 [pre-existing] Balance's precondition is "kept results exist", which also holds
  after a run that ended Import failed, Core refused or Wallet unusable, and during a
  run (check 10 paused); say Balance, Receive and Send show amounts and addresses only
  while N is Watching or Watching, earlier scan, and otherwise step 6's state text.
- M3 [fold] Row E26 shows §12.2's amounts on a check 10 reply with `scanning` false,
  which can arrive during a Rescan between item 7's passes; Balance's "(… including
  while this screen's own Rescan runs)" reads either way. Say no amount is shown while
  a Rescan runs (transient, the next pass may raise it).
- M4 [fold] R10's Retry runs checks 1 to 10 through "Replies after Connect" (E24), so a
  check 5-7 whose reply is R11 but whose content fails (Syncing, Tip old) has no
  decided state; say R10's Retry classifies checks 1 to 9 by the checks table, as
  Connect's Retry does (fold record "Not covered" flagged this).

## Deferred minors re-graded (text the fold changed)

- r8 M1, r8 M3, r7 M3: closed by ruling (A) as FOLLOWUPS says; confirmed in E15, E4,
  E3 and E2.
- r8 M2 (§12.2's export after E4): Balance now names kept results; still Minor.
- r7 M1 (E13's screen at a Rescan's end): E13 reworded only in its facts column;
  still Minor.
- r6 M1 (R8 on the 2-second poll ends the run while `importdescriptors` is in
  flight): E22/E23 changed; the late reply is either unused (no run) or used by a
  Retry's run (E23), and both readings end correctly (5b, or a finished timestamp-0
  import); still Minor.
- r2 M2 (5b/Rescan "txcount before the import"): 5b's parenthesis changed only;
  still Minor.
- r5 M1 (give-up wording during start-up): Give-up's Retry text changed only; still
  Minor.

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance, Receive and the "after 6" rows, plus: Core restart
during an import and during a Rescan (E18, R0, 5a); a 10-second poll timeout on a
busy node during an import (E18, then Scanning, then 5a); shutdown mid-import
returning `success` (R8/R4, never E13); a second restore of the same set (same
session E12, later session 5a); a second set after a Rescan on the first (per-N
facts); Connect to a second node (E25); typo'd card, digest, plate, seat check (named
refusals); "passed, but" (amber, MD23-10). New: I1 (input change during a Check),
M1-M4.

## Design concern (ungraded)

A Check (mr worker) is the one long operation outside "One Core job at a time";
treating it as a job (inputs and Connect disabled while it runs) would remove I1's
class.
