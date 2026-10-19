r6-restore: 0C/2I/1M/0N

# UI spec draft 23, review r6, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at 6ee1492 (spec
text as at the r5 fold 0a8b3aa). Whole slice reviewed, plus §4.2.1's "Replies after
Connect", Reconnecting and "One step 6 run at a time", which the slice relies on.

## What was run (machine checks)

- Core v31.1 source (`/scratch/code/bitcoin`, `git show v31.1:…`): `createwallet`
  named args `wallet_name`, `disable_private_keys`, `blank`, `descriptors`,
  `load_on_startup` (`src/wallet/rpc/wallet.cpp` L352-358); `getreceivedbyaddress`
  `address`, `minconf` (`src/wallet/rpc/coins.cpp` L86-87); `listunspent` `minconf`
  (L464); `deriveaddresses` `descriptor`, `range` (`src/rpc/output_script.cpp`
  L275-276). All match the slice's calls.
- mr at 94757414 (`crates/mr-cli/src/verify.rs`): `set id: ` / `card digest: ` lines
  (L630-631; set id is `to_hex()`, so "first 8 characters" is 8 hex digits); the
  "verify: passed, but" last line has two sources: untied seats (L975-978,
  `closing_line`) and `qualified`, which only `--against` sets (L718, L794, L906).
  Restore leaves `against` at its default, so the amber state's text ("nothing ties
  every seat's key") is the only reading: right.
- Not run: a live Core. No RPC entered the slice in the r5 fold; r1-r3 ran every RPC
  shape the slice uses on 31.1 regtest.

## Create-input table (restore slice)

| Call | Required inputs | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` | card lines, optional `digest`, `keys.keys`, `seat_checks` | ok |
| `api::export` | `card`; `height`, `time` | card, plates, seat checks, tip | ok |
| `api::address` | `card`, `epoch`, `slot`, `index`, `height`, `time` | all | ok |
| `createwallet` | `wallet_name` | named, plus four options | ok (source above) |
| `getreceivedbyaddress` | `address` | address, `minconf` 0 | ok |
| `deriveaddresses` | `descriptor` (+ `range` for ranged) | R, `[i, i]` | ok |
| `listwallets`, `listwalletdir`, `loadwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`, `rescanblockchain`, `listunspent`, `getbalances` | as r3's table | unchanged since r3 | ok |

No missing required input.

## r5 findings in this slice

- r5 I1 (input change or "Watch this setup" during a step 6 run): fixed as the fold
  record says (§12.1 paragraph, §4.2.1 "One step 6 run at a time", journey row). The
  run's end-state list is incomplete: I1 below. r5 send M-3 (the same case from Send)
  is closed by it except for I1's and M1's holes.

## Deferred minors re-graded (text the fold changed)

The fold changed §12.1's paragraph after "…start steps 5 and 6.", one §12.1 journey
row and §4.2.1 "One step 6 run at a time". No open restore minor's text is in them.
r5 M3 (HTTP 503 → R8) now also re-enables the inputs while an import is in flight
(M1 below); still Minor.

## Important

### I1 [fold] "Back" at step 6's "Create the wallet" screen leaves the run in progress for ever

**Where:** §12.1 paragraph added by the fold ("A run is in progress from its first
call until it reaches Watching, 'Watching, earlier scan', Wallet unusable, Import
failed or Core refused, or until a reply of row R1 to R4 ends it"); §12.1 step 6
item 3 ("Before the first creation in a session the screen shows once … with
'Create the wallet' and 'Back'."); §4.2.1 Reconnecting item 4.

**Failure.** The run's first calls (`listwallets`, `listwalletdir`) have been made,
so the run is in progress. At item 3 the holder reads "…unencrypted." and presses
Back (one choice, offered on screen). Back is not one of the end states, and no R1-R4
reply comes, so by the fold's text the run never ends: steps 2-4's fields, Check,
"Watch this setup", Retry and Try again stay disabled, check 10 and §12.2's refresh
never run, and the screen keeps saying "Bitcoin Core is setting up this setup's
wallet", which is false. The only way out is to quit Refugium, which stores nothing,
so every input is retyped. The same holds in a Reconnecting run that reaches item 3
for the first time in the session (a run cut off by R1-R4 before item 3): Reconnecting
item 4 ends only at the listed states, so Reconnecting never ends. Back's effect was
already unsaid before the fold; the fold made it a lock. Sonnet must decide what Back
does. One condition, offered by the screen, and no named refusal: Important.

**Fix text.** In item 3, after "with 'Create the wallet' and 'Back'.", add: "'Back'
ends the run with no further call: no wallet is created, step 6 shows its button
'Watch this setup' again, and step 6's kept results (§4.2.1) are dropped, as by an
input change; a Reconnecting that started the run then ends as when no run is due."
In the fold's paragraph, replace "Wallet unusable, Import failed or Core refused, or
until" with "Wallet unusable, Import failed or Core refused, until the holder
presses 'Back' at item 3's wallet-file screen, or until". In §4.2.1 Reconnecting item
4, after "or when no run is due", add "(or its run ended at item 3's 'Back')".

### I2 [pre-existing] Item 5a's "in this session" conditions are not scoped to wallet N: a second set loses the amber, or falls into no state

**Where:** §12.1 item 5a ("no import failed in this session (5b), and no import
(items 6 and 7) or Rescan on N has ended without an error in this session" … "until
a Rescan in this session ends without an error"); §12.2 Balance's last bullet ("A
Rescan that ends without an error clears §12.1 item 5a's amber text for the rest of
the session.").

**Failure.** Only one of 5a's three session conditions is scoped to N. Two cases, each
in a session that restores two sets (the §12 "Several setups" holder; every set whose
wallet was made in an earlier session reaches 5a):
1. The holder restores set A, presses Rescan on A's Balance, it ends; then changes the
   inputs to set B, whose wallet `watch-<B>` is from an earlier session whose import
   was cut off. B's item 5 finds nothing missing and no import or Rescan on `watch-<B>`
   ended, so B is in 5a. But "until a Rescan in this session ends" and §12.2's "clears
   … for the rest of the session" are already met by A's Rescan, so B's Balance and
   Receive show no amber: a short balance shown as whole, and Receive may hand out a
   used address, with no warning.
2. A's import failed this session (5b), and the holder then restores B (earlier
   session's wallet, nothing missing). 5a's "no import failed in this session" is
   false, 5b applies only after Try again, item 6 has nothing to import and item 7 runs
   only "after an import": a literal build reaches item 8 Watching with no amber.
In both cases the amount shown can be wrong with the safeguard removed. Not
fail-closed: Important.

**Fix text.** Item 5a, replace "no import failed in this session (5b), and no import
(items 6 and 7) or Rescan on N has ended without an error in this session" with "no
import into N failed in this session (5b), and no import into N (items 6 and 7) or
Rescan on N has ended without an error in this session", and "until a Rescan in this
session ends without an error" with "until a Rescan on N in this session ends without
an error". Item 5b, after "re-runs step 6 from item 2", add "(this applies only to
the wallet N whose import failed)". §12.2, replace "A Rescan that ends without an
error clears §12.1 item 5a's amber text for the rest of the session." with "A Rescan
on wallet N that ends without an error clears §12.1 item 5a's amber text for N for
the rest of the session; another set's wallet keeps its own."

## Minor

- M1 [fold] A step 6 call other than the long one can end the run while
  `importdescriptors` is still in flight on the first connection: item 6's 2-second
  `getwalletinfo` read getting an R8 reply (e.g. r5 M3's HTTP 503 during shutdown)
  gives Core refused, which the fold lists as an end state, so the inputs and "Watch
  this setup" are enabled again while the import runs, and whether its late reply is
  used (R11) is unsaid. Needs Core's shutdown window plus an edit in it; fail-safe on
  the next call (R4). Say that a run ends only when no call of it is in flight, or
  that the polls' replies other than R1-R4 and R11 are ignored.

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance, Receive and the "after 6" rows. New: I1 (Back at the
wallet-file screen), I2 (second set in one session after a Rescan or a failed
import), M1. Checked and sound: the fold's disable during a run reached from
Restore, Retry, Try again, Reconnecting and R7's wait; typo'd card, plate, digest and
seat check (each a named mr or field refusal); "passed, but" only from untied seats
in Restore; `watch-` plus 8 hex digits; a re-minted card reusing N; a second restore
of the same set at a later tip; §12.2's `parent_descs` filter keeping other
descriptors in N out of every amount.

## Design concern (ungraded)

The fold's disable lasts as long as an hours-long first import; r5's alternative (an
edit drops the run) would also remove I1's and M1's end-state bookkeeping.
