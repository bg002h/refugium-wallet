r3-restore: 0C/2I/1M/0N

# UI spec draft 23, review r3, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` (spec text as at
ccd49ff; HEAD 92ccf9c adds only the other slices' r3 reports). Whole slice reviewed,
not only the r2 fold 2e09651.

## What was run (machine checks)

- mr clap and verb source at mnemonic-refugium origin/master 94757414 (archived to a
  scratch dir): `CardString`, `card_strings`, `parse_id`/`parse_digest`,
  `VerifyArgs`, `AddressArgs`, `TipArgs`, `GuardArgs`, `Report::write` (trailer on
  stderr, so stdout's last line is verify's verdict), `verify.rs` L1205-1225
  (every exit-0 end is `verify: passed` or `verify: passed, but …`), `export.rs`
  `member_descs` (labels; shape loop outer, so shape 0's `member (0, 0) ` comes
  first), `entry_sources`/discovery (all need seeds: a seedless export emits member
  descriptors only), undecided-seating path (L2633-2640). API spec §3.1-§3.6, §8.2,
  §8.3.
- `mr` 0.1.0-dev (f8f8b786; crates = 94757414), signet. Minted 8 cards from
  generated `[fp/270028h/1h/jh]tpub` records: owner-heir, 2of3-heir, 3of5-2heirs
  (`none` and `classic`, 3of5 classic with `--reorder-slot`), owner-heir-tr and
  2of3-heir-tr (`classic`); plates by each card's own `kit mk1 plate for seat`
  `mk encode` line (mk 0.13.0); `mr export` of each: exit 0, 2/34/36 descriptors.
- **Key records in Restore** (API spec §8.2's REC0 with §8.3's CARD and PLATE1, as
  `@0=[…]tpub…` and unbound `[…]tpub…`): `verify` exit 0, last line `verify: passed,
  but seats @0, @1 are only filled …`; **`export` exit 1, "mr: record 1: `export`
  takes mk1 plates as keys; a `[fingerprint/path]xpub` record is a key only in
  `create`, `upgrade` and `verify` …"**; **`address` exit 1, "mr: seat @0, letter B:
  no seed and no plate given (record 1 at its path confirms a seat a seed fills, and
  never supplies its key here) …"** (I1).
- Bitcoin Core 31.1 (`ci/regtest/get-core.sh`, sha256 OK), regtest:
  - step 6.3's `createwallet` named arguments and step 6.6's import object for all 8
    cards' descriptors (2 to 36 each): every entry `success` true;
    `listdescriptors`' `desc` equals the exported `descriptor` string, checksum
    included, for **every** descriptor of all 8 cards (`wsh` and `tr`, `classic`
    and `none`): 0 mismatches, so step 6.5's "missing" test and §12.2's
    `parent_descs` filter (r2 I1's fold) hold beyond the §8.3 set;
  - funded receive index 0 of two descriptors per card: every `listunspent 0`
    entry's `parent_descs` holds an exported string;
  - after `stop` and restart, a concurrent pair: `loadwallet N` in flight, then
    `getwalletinfo` on N gives **-18** and a second `loadwallet N` gives **-4
    "Wallet already loading."**; after the first returns, `loadwallet N` gives
    **-35 "Wallet \"N\" is already loaded."**; `loadwallet` of the 36-descriptor
    3of5 classic wallet took **4,922 ms** (twice, 102-block chain), of a
    2-descriptor wallet 94 ms (I2).
- Core v31.1 source (`/scratch/code/bitcoin`, tag v31.1): `src/wallet/wallet.cpp`
  `LoadWallet` ("Wallet already loading." while the name is in
  `g_loading_wallet_set`), `src/wallet/rpc/wallet.cpp` `loadwallet`
  (`RPC_WALLET_ALREADY_LOADED`, "is already loaded.").
- Not run: signet itself (regtest only); Core 26-30.

## Create-input table (restore slice)

| Call | Required inputs (source) | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` (required unless `seat_lines`) | card lines; optional `digest`; `keys.keys`; `seat_checks` | ok (run) |
| `api::export` | `card`; `height` with `time` | card, keys, seat checks, tip | ok for plates; **a key record is refused** (I1) |
| `api::address` | `card`, `epoch`, `slot`, `index`, `height`, `time` | all given | ok for plates; **a key record is refused** (I1) |
| `createwallet` | `wallet_name` | five named args | ok (run) |
| `loadwallet` | `filename` | N | ok; -4 / -35 under concurrency (I2) |
| `importdescriptors` | `requests[].desc`, `.timestamp` | mr's import object | ok (run, 8 cards) |
| `listwallets`, `listwalletdir`, `getwalletinfo`, `listdescriptors`, `getbalances`, `rescanblockchain` | none | none | ok |
| `listunspent` | none | `minconf` 0 | ok (run) |
| `getreceivedbyaddress` | `address` | address, `minconf` 0 | ok (r2 run) |
| `deriveaddresses` | `descriptor`; `range` when ranged | R, `[i, i]` | ok (run) |

No missing required input.

## r2 findings in this slice

- r2 I1 (Balance summed every output of N): fixed as the fold record says (§12.2
  bullet 2 filter by `parent_descs`; journey row). Re-measured above on 8 cards:
  the string equality the filter relies on holds for every preset.
- r2 I2 (-18 after a Core restart): fixed as recorded (§4.2.1 -18 rule; journey row
  "after 6"). Residual: I2 below.
- Deferred minors re-graded (`ui-spec-d23-r{1,2}-deferred-minors`, restore): the
  fold changed §12.2 bullet 2 and §4.2.1. r2 M1 (`lockunspent`): still Minor
  (Refugium locks nothing; needs an outside lock). r2 M3 (interrupted import ->
  5a): the -18 rule adds a route to it (Core restarted during this session's import),
  still covered by 5a's amber text: Minor. r2 M5 (`loadwallet` wait with no text):
  measured ~5 s; its consequence is I2, the missing text alone stays Minor. r1 M1
  (multi-shape `member (0, 0) `), M2 (legends incl. `--try-seatings`, `@i=`), M5
  (digest spaces), M6 (no member (0, 0) descriptor): text unchanged by the fold;
  none is now C or I (verified: shape 0 is first in export order; address's default
  shape is 0).

## Important

### I1 [pre-existing] Step 3 takes key records, but `api::export` and `api::address` refuse every record: the documented own-kit path is a dead end

**Where:** §12.1 step table row 3 ("Plate or key record … `[fingerprint/path]xpub`
record"); "What each field accepts" (plate or key record bullet); journey row "3 |
has only their own kit, which holds no mk1 plate for their own seat | refusal, then
documentation | … the holder may type that seat's key record from their own signer
instead, which mr accepts (`--keys` takes records) and verify then reports as 'only
filled' unless a seat check ties it"; §4.1.1 legend "`--keys` is the field Plates
and key records."

**Failure.** Run above: with a record for seat @0 (bound or unbound) and the other
seat's plate, `verify` passes ("only filled", the amber state is promised), then
step 5's `api::export` exits 1 ("record 1: `export` takes mk1 plates as keys; a
`[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and
`verify` …") and `api::address` would exit 1 too. The holder the journey row
describes (own kit, no plate for their own seat) is told by the spec to do exactly
this, and can never reach Watching; the field invites a value no later call of this
flow accepts. Fails closed (mr's refusal names the problem and its `mk encode`
remedy), but the spec's own documented path fails as written, which the likelihood
test keeps at I.

**Fix text.** §12.1 table row 3: "Plates": "one entry per mk1 plate, 'Add another'
for more; a plate's strings may be on one line or several". Replace the plate/record
bullet with: "A plate must begin `mk1` (either case), or `@`, a seat number, `=` and
`mk1`; otherwise: 'Entry <n> is not an mk1 plate (it begins mk1).' An entry that
begins `[`, or `@<n>=[`, is refused instead with: 'Entry <n> is a key record.
Restore needs each seat's mk1 plate: mr's export and address take plates only. Your
kit notes print, for each seat, a `kit mk1 plate for seat @<i>` line with the `mk
encode` command that makes it offline.' It is passed as typed; mr seats unbound
plates itself …". Journey row 3 "has only their own kit": class "refusal", text:
"export refuses the missing seat (mr's text names where that plate is: another kit,
or the extra plate); a key record typed instead is refused at entry (above): the
holder makes the plate offline from the kit notes' `mk encode` line, or gets it from
the kit that holds it." Add a §12.1 legend override: on Restore's screens the `--keys`
legend reads "`--keys` is the field Plates."

### I2 [fold] The -18 rule starts a step 6 run per -18, with no rule for one already running: check 10's 2-second poll collides with a ~5 s `loadwallet` and lands in "Core refused"

**Where:** §4.2.1 the -18 paragraph ("In check 10, and in any call §12.2 or §12.3
makes on wallet N, JSON-RPC error -18 … Refugium re-runs §12.1 step 6 from item
2 …") with check 10 ("every 2 seconds while it fails"); §12.1 step 6 item 3 and
"Core errors in step 6 and Rescan".

**Failure.** Core restarts while Balance is open (r2's ordinary event). Check 10 gets
-18, so step 6 re-runs: `listwallets` (N absent), `listwalletdir`, `loadwallet N`.
Measured on Core 31.1: `loadwallet` of a 36-descriptor watch wallet takes ~4.9 s, and
while it runs `getwalletinfo` on N still gives -18. Whether check 10 keeps polling in
the -18 state, and whether a -18 during a running step 6 starts another, is not
said; the plain reading (check 10 "fails" until Watching, and each -18 "re-runs step
6") gives a second run whose `loadwallet` Core answers -4 "Wallet already loading."
(measured), or, if its `listwallets` ran before the first load ended and its
`loadwallet` after, -35 "… is already loaded." (measured). Neither message begins
"Wallet is currently rescanning", so step 6 shows **Core refused** ("Bitcoin Core
refused loadwallet: Wallet already loading.") while the first run reaches Watching:
two runs drive one screen, and which state shows is undecided. Fails closed (no
amount shown; Retry recovers) but on nearly every Core restart with a full-size
wallet, and the implementer must decide the concurrency; the likelihood test needs
two unusual conditions and this has one.

**Fix text.** Add after the -18 paragraph of §4.2.1: "One step 6 run at a time:
while a run of §12.1 step 6 is in progress (from Restore, Retry, Rescan, Try again
or this rule), check 10 and §12.2's refresh do not run, a -18 from any call starts
no second run, and the screens show that run's states. In item 3, `loadwallet` error
-4 whose message is 'Wallet already loading.' gives the text 'Bitcoin Core is loading
this setup's wallet.' and re-runs step 6 from item 2 after 2 seconds; error -35
('Wallet \"N\" is already loaded.') goes on at item 4. While item 3's `loadwallet`
runs, the screen shows 'Bitcoin Core is loading this setup's wallet.'" (The last
sentence also closes r2 M5.)

## Minor

- M1 [pre-existing] Unbound plates whose origin paths do not seat them (a
  `--no-fingerprints` card with shared paths) make export exit 0 with "… undecided
  … rerun with `--try-seatings` … or bind each with `@i=`; nothing is emitted for
  this card" (`export.rs` L2633-2640), so step 5 shows "Nothing to watch" with no
  hint that `@i=` binding in step 3 is the remedy; same family as r1 M2 (legends).

## Journey walk (divergences from the author's tables)

Re-walked steps 1-6, Balance and Receive with the §8.3 set and the 8 minted cards.
New divergences: I1 (own kit, record typed for own seat), I2 (Core restart with
Balance open, full-size wallet), M1 (undecided plates). Checked and sound: card in either case, grouped or chunked (`card_strings`
splits on `mr1` either case); typo'd card, plate, seat check, digest (mr refuses,
code 1); set id typed as digest; verify's exit-0 last line is always one of the two
the table names (no third row needed); second restore of the same set (N loaded,
nothing re-imported, 5a); foreign descriptors in N excluded from every amount (r2 I1
fold, string equality measured on 8 cards incl. `tr`); seedless export emits only
member descriptors, so no discovery/entry descriptor reaches Balance; Receive's
first `member (0, 0) ` match is shape 0, matching `api::address`'s default shape.

## Design concern (ungraded)

Restore's only key form is now the mk1 plate, which this round's holder makes
offline (MD23-4); a later round that lets `export` take a record (or the GUI encode
the plate) would remove the own-kit dead end rather than refuse it.
