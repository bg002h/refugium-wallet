r5-send: 0C/1I/3M/0N

# UI spec draft 23, review r5, slice send (§4.2.1, §12.3, MD23-11..15, MD23-17)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` at d374f64 (r4 fold
992f728). Sources: Bitcoin Core source at tags `v31.1` and `v26.0`
(`/scratch/code/bitcoin`, `git show <tag>:<file>`); mr at 94757414
(`crates/mr-cli/src/address.rs`, `crates/mr-cli/src/export.rs`,
`crates/mr-codec/src/export.rs`); API spec at origin/master (030b2747). No node was
run: each RPC fact below is from the v31.1 source; the send flow on a watch-only
`wsh` wallet is the author's regtest run (author report item 8) and the r4 fold's.

## r4 C/I in this slice: fixed as the fold record says?

| r4 | Fixed? | Note |
|---|---|---|
| send I-1 (no build action; an edit after Review can save a stale PSBT) | yes | §12.3 "Build": the reviewer's text verbatim, plus "Core replies go through the table" and "after a refusal or error the fields are editable again and Build stays enabled"; journey row "Review … corrects the field" added. Save is never shown without its Review. |

## Deferred minors re-graded (text the fold changed)

- r4 send M-1 (Send calls other than `walletcreatefundedpsbt` had no state): the
  fold gave them row R10 (Node error). Re-graded: for `listunspent`, `decodepsbt`
  and the change step's calls it stays Minor (fails closed, rare). For
  `getaddressinfo` on an invalid Pay to it is now **Important** (I-1 below): R10
  turns an ordinary typo into a Node error and contradicts the Pay to refusal.
- r4 send M-3 (give-up Retry keeps the same credentials): Give-up text moved,
  unchanged. Stays Minor.
- r2 send M-3 (no reply mid-Send): closed by row R4.
- r3 send M-1 and M-2 (checks 1-9 not re-run while Send is open; check 10's
  triggers): the text around them was edited, not the gap. Stay Minor: a PSBT built
  while the node lags spends only outputs Core has, and is still a correct spend.
- Others in the slice (r1 M-1..M-3, r2 M-1, M-2, M-4, N-1, r3 M-3, N-1, r4 M-2,
  M-4, N-1): text untouched. None is now C or I.

## Fold record's two Not-covered items, graded

- Give-up timer during Core start-up: **Minor** (M-1 below).
- An input change while a step 6 run is in progress: §12.1's text (restore slice
  owns it). From this slice: Send uses only the WatchDescriptors of the current
  export, and the clear rule removes them, so Send cannot build from a cleared
  set's descriptors; what Balance shows when the old run reaches Watching is
  undecided. **Minor** from here (the shown amounts would be a verified set's real
  ones, labelled with its card id); the restore slice grades its screens.

## Create-input table

| Call | Inputs the spec gives | Core 31.1 requires | Verdict |
|---|---|---|---|
| `getnetworkinfo` (2a, 3, 4) | none | none | ok; -28 `RPC_IN_WARMUP` (`rpc/protocol.h` L50) |
| `getblockchaininfo` (5, 6, 7, 9, tip) | none | none | ok; `chain`, `blocks`, `headers`, `time`, `mediantime`, `initialblockdownload`, `pruned` present at v26.0 (`rpc/blockchain.cpp` L1228-1237) and v31.1 |
| `listwallets` (8) | none | none | ok |
| `getwalletinfo` (10) | wallet N | wallet endpoint | ok |
| `validateaddress` | Pay to | address | ok; never errors on a bad address (returns `isvalid` false) |
| `getaddressinfo` | Pay to | address, wallet endpoint | **throws -5 on an invalid address** (`wallet/rpc/addresses.cpp` L433-438), see I-1; endpoint unstated (r1 M-3, deferred) |
| `listunspent` | `minconf` 1, wallet N | none required | ok |
| `deriveaddresses`, `getreceivedbyaddress` (change step) | R's change descriptor at `[i,i]`; address, `minconf` 0, wallet N | address must be IsMine or -4 "Address not found in wallet" (`wallet/rpc/coins.cpp` L38-46); i is within the imported 0..999 | ok |
| `api::address` (change) | card, keys, seat checks, epoch 0, slot 0, index i, `change` true, tip; rest default | `AddressArgs` (`address.rs:17-67`): `card`, `epoch`, `slot`, `index` required; `shape` defaults to 0; `change` is a bool | ok |
| `walletcreatefundedpsbt` | named `inputs` [{txid,vout}], `outputs` [{addr: "x.xxxxxxxx"}], `locktime` 0, `options` {`add_inputs` false, `changeAddress`, `fee_rate` "n.nnn", `replaceable` true, [`subtractFeeFromOutputs` [0]]}, `bip32derivs` true | only `outputs` required (`wallet/rpc/spend.cpp` L1663-1721); `changeAddress` accepted here (`PreventOutdatedOptions` applies only to `send`/`sendall`, L1261, L1378) | ok; no missing input |
| `decodepsbt` | psbt | psbt | ok |
| Save | base64 decoded to binary, `.psbt` | BIP 174: binary file, `.psbt` | ok |

## Case tables

**Pay to.** valid signet/testnet: accepted. Own address: warning. Mainnet or
mistyped: `validateaddress` `isvalid` false gives the Pay to refusal, **but** the
`getaddressinfo` the same sentence runs gets -5, which R10 classifies as Node error
and "no other text of this spec classifies such a reply": two decided outcomes for
one input (I-1). Surrounding spaces: undecided (r4 M-4, deferred).

**From.** none / `tr(` / no ` any time` part / both: decided (both: r2 N-1
deferred). The " any time" test matches mr's label (`crates/mr-codec/src/export.rs`
L962-966: "any time" exactly when the path has no lock; `crates/mr-cli/src/export.rs`
L3080-3092, L3149: a slot's note for s>0 starts with "; row: ", so it is its own
part).

**Amount, Fee rate.** regexes, bounds, comma, sign, exponent, "007": decided;
u64 overflow: r4 M-2 deferred.

**Core during Send.** Scanning: disabled. R1-R4: Reconnecting (fields kept, unsaved
PSBT dropped). `walletcreatefundedpsbt` error: Not built (R9). Other Send calls'
errors: Node error (R10); what Send keeps across R10's Retry: undecided (M-2).

**Spend safety (the one question).** Inputs: only the From member's confirmed
outputs, `add_inputs` false (Core adds none). Change: `changeAddress` on member
(0, 0)'s change chain, derived by mr and by Core and compared. Locktime: the
explicit 0 is kept (`FundTransaction` sets `m_locktime = tx.nLockTime`,
`wallet/spend.cpp` L1501; anti-fee-sniping only when unset, L1313-1319); sequence
0xfffffffd. Sizing: `wsh` from the descriptor's maximum satisfaction
(`wallet/spend.cpp` L126-139) with maximum-size signatures, since a wallet with
private keys disabled cannot grind R (`CWallet::CanGrindR`, `wallet/wallet.cpp`
L4119-4122): Core never under-sizes, it overpays at most by the gap to the largest
path. `tr(` refused (MD23-17). Fee cap: 1000 sat/vB plus Core's `-maxtxfee`; a
dropped sub-viable change goes to fee, but Review shows the fee and warns above a
tenth. No path found that spends from another member, sends change outside the
setup, or pays less than the typed rate.

## Journey walk (send), divergences the author missed

Holder: restored setup, Watching, funds on a `wsh` member, cookie sign-in.

- Pastes an address from the wrong network (a mainnet `bc1q…`, the author's own
  journey row) or mistypes one character, then tabs to Amount. Focus loss runs
  `validateaddress` and `getaddressinfo`; the second returns -5; R10 replaces every
  amount and address with "The node at 127.0.0.1:38332 answered with an error: -5
  …" and a Retry that re-runs checks 1 to 10; the bad text is still in Pay to, so
  the next focus loss repeats it (I-1). Author's row says "refusal" only.
- Leaves Core catching up after a laptop sleep of several days, or after an unclean
  shutdown with a long start-up: Reconnecting gives up at 10 minutes while the node
  is up and progressing (M-1).
- A 60-second Balance refresh or a Send call errors while Review is on screen: the
  Node error replaces the Review's amounts; whether the built PSBT and Save return
  after Retry is not said (M-2).

## Important

### I-1 [fold] An invalid Pay to sends `getaddressinfo`'s -5 to row R10: Node error replaces the screen instead of the Pay to refusal

**Location:** §12.3 "Build" ("Pay to is checked with `validateaddress` (and
`getaddressinfo` for the own-address warning) when the field loses focus and again
when Build is pressed") with §4.2.1 "Replies after Connect", row R10 (fold
992f728) and its rule "the first row that matches decides, and no other text of
this spec classifies such a reply"; §12.3 journey row "Pay to | pastes a mainnet
address | refusal".

**Failure.** `getaddressinfo` throws `RPC_INVALID_ADDRESS_OR_KEY` (-5) for any
address that does not decode on the node's chain (`src/wallet/rpc/addresses.cpp`
at v31.1 L430-438: "Make sure the destination is valid … throw
JSONRPCError(RPC_INVALID_ADDRESS_OR_KEY, error_msg)"), while `validateaddress`
returns `isvalid` false. The spec runs both on the same focus loss and never says
`getaddressinfo` waits for `isvalid` true. R10 then binds: the state Node error
"in place of every amount and address", with a Retry that re-runs checks 1 to 10;
the bad text stays in Pay to, so the next focus loss repeats it. The spec thus
decides two outcomes for one input (the Pay to refusal, and Node error), and the
table says its own wins. A Sonnet implementer following R10 literally shows a
mainnet or mistyped address as a node fault. Fails closed (no PSBT), but the path
needs only one ordinary condition (a pasted wrong-network or mistyped address), so
the likelihood test does not make it Minor; and it is an undecided point the
implementer must resolve.

**Fix text.** Replace the sentence in §12.3 "Build" with: "Pay to is checked with
`validateaddress` when the field loses focus and again when Build is pressed.
Only when `validateaddress` returns `isvalid` true for the same text does
Refugium call `getaddressinfo` (for the own-address warning); with `isvalid`
false, Pay to shows its refusal text, no `getaddressinfo` call is made, and Build
stays disabled."

## Minor

- M-1 [fold] Give-up during a long start-up or catch-up (fold record's Not-covered
  item): checks 6/7/2a can fail for over 10 minutes on a running, progressing node
  (days asleep, unclean shutdown); the give-up says "Refugium cannot reach Bitcoin
  Core. Start it with `-signet`" followed by a state text that says "Refugium tries
  again every 5 seconds" or "Refugium waits", while it has stopped. Fails closed;
  Retry recovers. Say the give-up does not run while the last failing check is 2a,
  6 or 7, or word the text for those states.
- M-2 [fold] R10 during Build or while Review is shown: whether Send's fields stay
  read-only, and whether the built PSBT, Review and Save survive Retry, is not said
  (Reconnecting says it for R1-R4; R10 does not). Fails closed (Save is never shown
  without its Review). Say R10 drops an unsaved PSBT and leaves the fields editable,
  as Reconnecting does.
- M-3 [pre-existing] Input change while a step 6 run is in progress (fold record's
  Not-covered item): see above; restore slice owns the screens.

## Design concern (ungraded)

Review still does not show the effective sat/vB (fee over the PSBT's maximum
vsize); with `wsh` sized by the largest path, the paid rate can sit well above the
typed one (raised r2-r4, not folded).
