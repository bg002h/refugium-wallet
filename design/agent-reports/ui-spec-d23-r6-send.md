r6-send: 0C/0I/3M/0N

# UI spec draft 23, review r6, slice send (§4.2.1, §12.3, MD23-11..15, MD23-17)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` at 6ee1492 (r5 fold
0a8b3aa). Sources: Bitcoin Core source at tags `v26.0` and `v31.1`
(`/scratch/code/bitcoin`); mr at 94757414 (`crates/mr-codec/src/export.rs`);
Bitcoin Core 31.1 fetched with `ci/regtest/get-core.sh` (sha256 OK, v31.1.0) and run
on regtest with a blank watch-only wallet holding
`wsh(or_d(pk(A/0/*),and_v(v:pk(B/0/*),after(1000))))` and its `/1/*` change twin,
range [0,999], two confirmed outputs (0.5 and 0.25). Core directory and datadir
removed afterwards.

## r5 C/I in this slice: fixed as the fold record says?

| r5 | Fixed? | Note |
|---|---|---|
| send I-1 (invalid Pay to sends `getaddressinfo`'s -5 to R10) | yes | §12.3 "Build" carries the reviewer's sentence verbatim, plus the parenthetical; citation `src/wallet/rpc/addresses.cpp` v31.1 L430-438 checked (throws `RPC_INVALID_ADDRESS_OR_KEY` when `!IsValidDestination`). `validateaddress` and `getaddressinfo` decode with the same `DecodeDestination`/`IsValidDestination`, so no text passes the first and fails the second. Journey row updated. The table "Replies after Connect" is unchanged, as the record says. |

## Deferred minors re-graded (text the fold changed)

- r1 send M-3 (`getaddressinfo`'s endpoint unstated): the fold rewrote this exact
  sentence and still names no wallet. Measured: `getaddressinfo` on the root
  endpoint with two wallets loaded gives -19 "Wallet file not specified", which R10
  makes a Node error for every valid Pay to. Stays **Minor**: §12.3 "belongs to this
  setup" and step 6's "each Core call on the wallet named N" point to N; it fails
  closed. Fix stays one phrase: "call `getaddressinfo` on wallet N".
- r4 send M-4 (Pay to surrounding spaces): neighbouring sentence replaced; the gap is
  unchanged and fails closed (`validateaddress` calls the padded text invalid, the
  refusal shows). Stays Minor.
- r5 send M-3 (input change during a step 6 run): closed by the fold's §12.1 text
  (L3334: inputs, Check and "Watch this setup" disabled during a run).
- r5 send M-1, M-2: text not touched by the fold. Stay Minor.
- Others in the slice (r1 M-1, M-2; r2 M-1..M-4, N-1; r3 M-1..M-3, N-1; r4 M-1..M-3,
  N-1): text not changed by the fold. None is now C or I.

## Create-input table

| Call | Inputs the spec gives | Core 31.1 | Verdict |
|---|---|---|---|
| `getnetworkinfo`, `getblockchaininfo`, `listwallets`, `getwalletinfo` (checks 2a-10) | as r5 | as r5 | ok (unchanged since r5) |
| `validateaddress` | Pay to | address | ok; never errors |
| `getaddressinfo` | Pay to, only after `isvalid` true | address; wallet endpoint | ok after the fold; endpoint unstated (r1 M-3, Minor, above) |
| `listunspent` | `minconf` 1 | none required; `parent_descs` non-optional at v26.0 (`wallet/rpc/coins.cpp` L548) and v31.1 (L504) | ok |
| `deriveaddresses`, `getreceivedbyaddress` (change step) | change descriptor with checksum, `[i,i]`; address, `minconf` 0 | ok | ok |
| `walletcreatefundedpsbt` | named `inputs`, `outputs`, `locktime` 0, `options` {`add_inputs` false, `changeAddress`, `fee_rate` "n.nnn", `replaceable` true, [`subtractFeeFromOutputs` [0]]}, `bip32derivs` true | run: builds; `locktime` 0 and sequence 4294967293 on both inputs, version 2; change at `changepos` 1 paid to the derived change address, with 2 `bip32_derivs`; inputs carry `witness_script` and 2 `bip32_derivs`. "Send everything" builds with `changepos` -1. Empty `inputs` gives -4 "The preselected coins total amount does not cover…" | ok; no missing input |
| (v26.0 floor) `locktime` 0 | | v26.0 `FundTransaction` keeps the caller's tx and copies only outputs and new inputs from the created one (`wallet/spend.cpp` v26.0 L1322ff), so the anti-fee-sniping locktime does not reach the PSBT; v31.1 sets `m_locktime` (L1313-1319, L1501) | ok on 26.0 and 31.1 |
| `decodepsbt` | psbt | psbt | ok |

## Case tables

**Pay to.** Valid signet/testnet: accepted. Mainnet or mistyped: refusal, no
`getaddressinfo` (fixed). Own address: warning (`ismine` true on the watch-only
wallet, measured). Surrounding spaces: refusal (r4 M-4). Payment URI
(`bitcoin:tb1q…?amount=`): refusal text (fails closed).

**From.** none / `tr(` / no ` any time` part / both (r2 N-1): decided. The
` any time` test matches mr at 94757414 (`export.rs`: "any time" exactly when the
path has no lock; relative locks print "each UTXO's confirmation + …"), and the
PSBT's locktime 0 with sequence 0xfffffffd satisfies exactly those paths.

**Amount.** Above the sum: field refusal. Equal to the sum without "Send everything":
accepted by the field, then Not built with Core's text (M-2). Below by less than the
cost of change: Core drops the change to fee; Review shows the fee. u64 overflow:
r4 M-2.

**Fee rate.** 1..1000 decided; journey row's "Core builds at 0.05 sat/vB" confirmed
(fee 13 sat on Core 31.1 regtest).

**Connect states.** 2a re-runs every 5 s; 6 (Syncing) and 7 (Tip old) say "Refugium
waits" / imply waiting but have no re-run rule (M-1).

**Spend safety.** Inputs only From's confirmed outputs (`add_inputs` false; empty
inputs refused by Core). Change only to member (0, 0)'s change chain, derived by mr
and Core and compared, and recognised by Core as the wallet's (bip32 derivations on
the change output). Locktime 0 kept on 26.0 and 31.1. Sizing from the `wsh`
maximum satisfaction (never under). No path found that spends from another member,
sends change outside the setup, or pays less than the typed rate.

## Journey walk (send), divergences the author missed

Holder: first signet run, node still in initial block download, cookie sign-in,
later a restored setup with funds on a `wsh` member.

- Starts Refugium while Core is still syncing: the Node screen shows "Your node is
  still syncing (block … of …). Refugium waits." and nothing re-runs; when the sync
  ends the screen stays there until the holder presses Retry (M-1).
- Wants to send all of a member's 0.75 and types 0.75 in Amount (the field's own
  maximum) instead of choosing "Send everything": Not built with "…Please allow
  other inputs to be automatically selected or include more coins manually", which
  names a control Refugium does not have (M-2; measured on Core 31.1).
- Other rows of the author's table (mainnet/mistyped address, testnet address, `tr`
  only, locked only, own address, typo seen on Review, restart during Send, comma):
  re-walked, match the text.

## Minor

- M-1 [pre-existing] §4.2.1 checks 6 and 7 at Connect: the texts say "Refugium waits"
  (6) and imply waiting (7), but only state 2a re-runs by itself; a node in initial
  block download leaves the screen stale until Retry. Fails closed. Fix: add to
  rows 6 and 7 "While in this state the checks re-run by themselves every 5
  seconds."
- M-2 [pre-existing] §12.3 Not built: an Amount equal to From's confirmed sum (the
  field accepts it) always gets Core's "…Please allow other inputs to be
  automatically selected or include more coins manually", advice the holder cannot
  follow. Fails closed. Fix: when the message begins "The preselected coins total
  amount does not cover", add the line "Lower the amount, or choose \"Send
  everything from this member\"."
- M-3 [pre-existing, fold-touched] r1 send M-3 re-graded (above): stays Minor;
  fix "call `getaddressinfo` on wallet N".

## Design concern (ungraded)

Review still does not show the effective sat/vB against the typed rate (raised
r2-r5).
