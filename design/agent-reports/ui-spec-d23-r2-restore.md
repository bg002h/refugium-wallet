r2-restore: 0C/2I/6M/0N

# UI spec draft 23, review r2, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` 1841828 (fold
b092499). Whole slice reviewed, not only the fold diff.

## What was run (machine checks)

- mr clap definitions at mnemonic-refugium origin/master 94757414: `VerifyArgs`,
  `ExportArgs`, `AddressArgs`, `TipArgs`, `CardString`, `card_strings`,
  `read_card_any_network`; API spec §3.1-§3.6, §8.3.
- `mr` 0.1.0-dev (f8f8b786; crates byte-identical to 94757414), signet, API spec §8.3
  set: export with plates + seat checks + tip 324700/1790985704: exit 0, 34
  descriptors, first label `member (0, 0) [card 688c769b]: …`; verify: `set id:
  2137a84b584e5429` (so N = `watch-2137a84b`), `card digest: 688c769b7ed82cee`, last
  line `verify: passed, but seats @0, @1 are only filled …` without seat checks.
  Card given as one value `"CARD CARD"` and as two values: same refusal ("2 separate
  single-string cards"): mr's `card_strings` splits a whitespace-joined value before
  each `mr1` piece, so §12.1's whitespace rule is harmless for a chunked card
  whichever way the field is joined. Typo'd plate: code 1, "the mk1 checksum does not
  verify … (`mk repair` …)". Typo'd seat check: code 1, "this run's keys give …, not
  `--seat-check` value 1 …". One plate only: export code 1 "nothing to export", the
  missing-seat line naming letter, fingerprint and origin path.
- Bitcoin Core 31.1 (`ci/regtest/get-core.sh`, sha256 OK), regtest:
  `createwallet` with step 6.3's five named arguments succeeds (`getwalletinfo`:
  `private_keys_enabled` false, `descriptors` true, `scanning` false, `txcount`);
  `importdescriptors` with mr's import object for all 34 descriptors: 34
  `success: true`; `deriveaddresses R [0,0]` and `[1,1]`; `getreceivedbyaddress`
  `minconf` 0 counts 1.5 confirmed + 0.1 mempool = 1.6, an unused index 0;
  `listunspent 0` `parent_descs` end in the export's checksums (`#pgrskta0` for
  member (0, 0)'s receive chain, `#94w64qr8` for member (0, 1)'s); `getbalances`
  trusted 2.2 / untrusted_pending 0.1 equals listunspent's split.
  **`lockunspent` of the 0.7 output: `listunspent 0` drops it (3 → 2 entries) while
  `getbalances` `trusted` stays 2.2** (M1).
  **After `stop` and restart, `listwallets` is `[]` and `getwalletinfo` on
  `watch-2137a84b` returns error -18 "Requested wallet does not exist or is not
  loaded"** (I2).
- Core v31.1 source (raw.githubusercontent, tag v31.1): `src/wallet/rpc/backup.cpp`
  L366-368 (-4 "Wallet is currently rescanning…"), L409-413 (RescanFromTime, -1
  "Rescan aborted by user."), L414-440 (a short scan rewrites entries to `success`
  false, "Rescan failed for descriptor …"); `src/rpc/protocol.h` L50 (-28), L71 (-4).
  The fold's citations match.
- Removed afterwards: the Core download, datadir and target dir.

## Create-input table (restore slice)

| Call | Required inputs (source) | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` (required unless `seat_lines`) | card lines, optional `digest` | ok |
| `api::export` | `card`; `height` requires `time` and conflicts with `epochs`/`exhaustive` | card, keys, seat checks, tip | ok (run) |
| `api::address` | `card`, `epoch`, `slot`, `index`, `tip.height`, `tip.time` | all given; `shape` None = 0; guards default | ok |
| `createwallet` | `wallet_name` | five named args | ok (run 31.1) |
| `loadwallet` | `filename` | N | ok |
| `importdescriptors` | `requests[].desc`, `.timestamp` | mr's import object | ok (run, 34/34) |
| `listwallets`, `listwalletdir`, `getwalletinfo`, `listdescriptors`, `getbalances`, `rescanblockchain` | none | none | ok (help + run) |
| `listunspent` | none | `minconf` 0 | ok (run) |
| `getreceivedbyaddress` | `address` | address, `minconf` 0 | ok (run) |
| `deriveaddresses` | `descriptor`; `range` for a ranged one | R, `[i, i]` | ok (run) |

No missing required input.

## r1 findings in this slice

- r1 C1 (present is not scanned): fixed as the fold record says (item 5 Scanning
  loop, 5a, 5b, §4.2.1 check 10, journey rows). Residual: M3 below.
- r1 I1 (RPC errors, no read timeout): fixed ("Core errors in step 6 and Rescan";
  §4.2.1 10 s connect / no read timeout; -4 and -1 classified, cites verified).
  Residual: I2 below (an error class the fold's check 10 routes to a dead end).
- r1 I2 (Balance arithmetic): fixed (satoshi integers, `confirmations` split,
  `getbalances` check). Residual: I1 below (which outputs the top-line sums).
- Deferred minors re-graded (`ui-spec-d23-r1-deferred-minors`, restore M1-M6): the
  fold did not change their text (Receive step 1, legend list, item 6, item 7, field
  rules); none is now C or I. Restore M4 (item 7's "before the import") is now also
  reached by the fold's 5b and Rescan wording: M2 below, still Minor.

## Case table: §12.2 Balance (the rule with an undecided cell)

| Wallet N holds | Top-line Confirmed (bullet 2 as written) | Member rows | `getbalances` check line |
|---|---|---|---|
| only this export's descriptors | members' sum | per member | absent |
| also another descriptor with funds X | members' sum + X (**undecided**: the journey row says extras are "ignored by §12.2") | per member | "counts X outside these members" |
| a member output locked with `lockunspent` (value L) | short by L | that member short by L | "counts L outside these members" (wrong attribution) |

## Important

### I1 [fold] Balance's top-line sums every output in wallet N, not the set's members; the spec says both

**Where:** §12.2 Balance bullet 2 ("From `listunspent` with `minconf` 0: **Confirmed**
is the sum of the outputs with `confirmations` 1 or more, **Unconfirmed** the sum of
those with `confirmations` 0"), against §12.1's journey row "has a wallet N on the
node made by something else … if it is watch-only, its extra descriptors are left and
ignored by §12.2" and item 5 "Descriptors the wallet holds beyond these are left as
they are".

**Failure.** Bullet 2 sums all of `listunspent`, which lists every output of every
descriptor in N. Wallet N keeps descriptors that are not this export's whenever
(a) it was made by something else (the case the journey row names), or (b) an earlier
session imported another export into the same N: N is named by the set id (MD23-6),
which comes from the card alone, so a session that watched with a wrong plate in the
"Checked, not every seat tied" state (MD23-10, the plate's key never tied) and a later
session with the right plate (the amber text itself tells the holder to "add the seat
checks … and check again") both import into N, and the first session's descriptors
stay ("left as they are"). Funds at those descriptors (a signet deposit made in the
amber state, which MD23-9 allows) are then shown in Confirmed as this setup's balance,
while no member row holds them. The bullet-4 check line then reports the same amount
as "outside these members", so the screen states two totals that disagree, and the
headline one is not the set's. A literal implementer follows bullet 2; one who
follows the journey row filters by `parent_descs`; the spec decides neither.

**Fix text.** Replace bullet 2's first sentence with: "From `listunspent` with
`minconf` 0, only the outputs whose `parent_descs` include the `descriptor` (with its
checksum) of one of this export's `WatchDescriptor`s count: **Confirmed** is the sum of
those with `confirmations` 1 or more, **Unconfirmed** the sum of those with
`confirmations` 0. An output of any other descriptor in wallet N is in no amount on
this screen; the `getbalances` check below counts it." Leave the check line as is (it
then reports exactly those outputs).

### I2 [fold] After Core restarts mid-session, check 10 gets -18 and lands in Node error, whose Retry never reloads wallet N

**Where:** §4.2.1 check 10 and the "Any other failure of a call in checks 2a to 10 …
Node error … with 'Retry'" paragraph; §12.1 step 6 item 3 (`load_on_startup` false);
§12.2 (Balance, Receive and their 60-second refresh run check 10 first).

**Failure.** Wallet N is created with `load_on_startup` false, so a Core restart
(an upgrade, a reboot of the node machine) unloads it. Measured on Core 31.1: after
`stop` and restart, `listwallets` is `[]` and `getwalletinfo` on N returns error -18
"Requested wallet does not exist or is not loaded". Check 10 is a `getwalletinfo` on
N; -18 is "an RPC error other than those above", so the state is **Node error**, and
"Retry re-runs the checks", which never call `loadwallet` (only §12.1 step 6 item 3
does). Checks 1 to 9 pass, check 10 fails again: Balance, Receive and Send stay in
Node error for the rest of the session. Whether revisiting Restore's step 6 re-runs
its items is not said, so the holder's only certain way out is to close Refugium and
type every input again. Fails closed (no amount is shown), but the case is missing and
the path needs one ordinary event; per the likelihood test it is not Minor.

**Fix text.** Add after the Node error paragraph of §4.2.1: "In check 10, and in any
call §12.2 or §12.3 makes on wallet N, JSON-RPC error -18 (\"Requested wallet does not
exist or is not loaded\": Core restarted, and N is created with `load_on_startup`
false) is not a Node error: Refugium re-runs §12.1 step 6 from item 2, which loads N
with `loadwallet`, and §12.2's screens show step 6's states, in place of every amount
and address, until it reaches Watching or Watching, earlier scan."

## Minor

- M1 [pre-existing] §12.2: `listunspent` omits outputs locked with `lockunspent`
  while `getbalances` counts them (measured, 31.1), so a member row is short and the
  check line calls the locked amount "outside these members". Refugium locks nothing
  (§12.3); needs an external lock. Say it on the screen when `listlockunspent` is
  non-empty, or decide how locked outputs are attributed (not run).
- M2 [fold] §12.1 5b and §12.2 Rescan run "item 7's rule", which reads `txcount`
  "before the import"; there is no import there. Say "before the first
  `rescanblockchain`" for those two uses.
- M3 [fold] An import interrupted in this session by a lost connection or -1 "Rescan
  aborted by user." (not `success` false) leads, on Retry, to 5a: the amber text then
  says "set up in an earlier session", and no forced rescan runs as in 5b. The amber
  warning still covers the short balance; treat a this-session interruption as 5b.
- M4 [pre-existing] §12.1 "What each field accepts": a blank line in Card strings (a
  paste's trailing newline) or an empty "Add another" entry is refused as "Line <n> is
  not a card string" / "Entry <n> is neither …". Say blank lines and empty entries are
  dropped before the checks.
- M5 [pre-existing] §12.1 item 3: `loadwallet` of an N last loaded long ago runs a
  catch-up scan before it returns, with no progress (N is not loaded yet, so
  `getwalletinfo` cannot report it); no screen text is given for that wait. Give one
  ("Bitcoin Core is loading this setup's wallet …").
- M6 [pre-existing] §4.1.1 legend list: mr's plate checksum refusal names `mk repair`
  (run above); there is a legend for `mr repair` only. Add "`mk repair`: not part of
  this version: re-read the plate and type it again."

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6 and Balance/Receive with the §8.3 set. New divergences are I1
(second session after the amber path, or a foreign N), I2 (node restart while
Balance is open), M3 (Core stopped during this session's import), M4 (paste with a
trailing newline), M5 (first session after months). Checked and sound: card in either
case, grouped, chunked joined or split; set id typed as digest; typo'd card, plate,
seat check, digest (all refused by mr, code 1); second restore of the same set (N
loaded, nothing re-imported, 5a until Rescan); a later tip adding members (imported
with timestamp 0, whole-wallet rescan); Receive's double derivation (mr and Core
agree at index 0, `tb1qpa9t…`/`bcrt1qpa9t…`); `getreceivedbyaddress` counts mempool
payments, so an address with an unconfirmed payment is not re-shown.

## Design concern (ungraded)

Wallet N is keyed by the card's set id alone, so every export ever imported under one
set id accumulates in one Core wallet with no way in this round to drop stale
descriptors; I1 makes the screens ignore them, but they keep costing rescan time.
