r4-send: 0C/1I/4M/1N

# UI spec draft 23, review r4, slice send (§4.2.1, §12.3, MD23-11..15, MD23-17)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` at 62bc3ae (r3 fold
d1e7457). Sources: Bitcoin Core source at tags `v31.1` and `v26.0`
(`/scratch/code/bitcoin`, `git show <tag>:<file>`); mr at 94757414
(`crates/mr-codec/src/export.rs`); API spec at origin/master; BIP 174 (bitcoin/bips
master, Encoding section). No node was run: the send flow on Core 31.1 (watch-only
`wsh` wallet, `parent_descs`, `changeAddress` required, preselected-coins refusal,
SFFO giving changepos -1) is the author's run (author report item 8), and the
amount and fee-rate spellings are the r3 fold's run; I re-read the source each
relies on.

## r3 C/I in this slice: fixed as the fold record says?

| r3 | Fixed? | Note |
|---|---|---|
| I-1 401 after a Core restart (cookie) / no reply has no state | yes | §4.2.1 "Reconnecting": cookie re-read before every request; 401, -18 or no reply after Connect pauses polls, replaces amounts and addresses, disables Send (fields kept, unsaved PSBT dropped), re-runs checks 1-9 every 5 s, step 6 once, give-up at 10 min. Citations checked at v31.1: `request.cpp` L100-107 (`GetRandBytes`), `httprpc.cpp` L115/L131 (`HTTP_UNAUTHORIZED`), `protocol.h` L80 (-18), `wallet.cpp` L368 ("Wallet already loading."), `wallet/rpc/wallet.cpp` L261 (-35) |
| I-2 Amount / Fee rate accepted text | yes | regexes, refusal texts, and the send form (8 / 3 decimals, no leading zeros); `AmountFromValue` `rpc/util.cpp` L98-107 and `spend.cpp` L224 (`decimals=3`) checked |

## Deferred minors re-graded (text the fold changed)

- r2 send M-3 (no reply mid-Send): closed by Reconnecting.
- r2 send M-1 (Amounts names only `amount` for decimal parsing; `fee`, `value`
  not): the fold rewrote that paragraph and kept the gap. Stays Minor: it affects
  only Review's displayed fee/values (§12.2's "every amount Core returns" rule
  arguably covers it), never the PSBT's bytes.
- r3 send M-1 (checks 1-9 not re-run while Send is open) and M-2 (check 10's
  triggers omit Send): the fold edited the check 10 and Reconnecting text around
  them. Stay Minor: a PSBT built while the node lags or scans uses only outputs
  Core has, and is still a correct, smaller spend.
- Others in the slice (r1 M-1..M-3, r2 M-2, M-4, N-1, r3 M-3, N-1): text untouched.
  None is now C or I.

## Create-input table

| Call | Inputs the spec gives | Core 31.1 requires | Verdict |
|---|---|---|---|
| `getnetworkinfo`, `getblockchaininfo`, `listwallets` (checks 2a-9) | none | none | ok; signet port 38332 (`chainparamsbase.cpp` L50); -28 (`protocol.h` L50); 404 only for -32601 (`httprpc.cpp` L41-58) |
| `getwalletinfo` (10) | wallet N | wallet endpoint | ok |
| `validateaddress` | Pay to | address | ok (whitespace handling undecided, M-4) |
| `getaddressinfo` | Pay to | address, wallet endpoint | endpoint unstated (r1 M-3, deferred) |
| `listunspent` | `minconf` 1, wallet N | none required | ok; `parent_descs` from 24.0, below the 26.0 floor |
| `deriveaddresses`, `getreceivedbyaddress` (change step) | change descriptor `[i,i]`; address, `minconf` 0, wallet N | as given; IsMine required (`wallet/rpc/coins.cpp` L41-47), change outputs counted (L63-70) | ok |
| `api::address` (change) | card, keys, seat checks, epoch 0, slot 0, index i, `change` true, tip | per API spec | ok |
| `walletcreatefundedpsbt` | named: `inputs` [{txid,vout}], `outputs` [{addr: "x.xxxxxxxx"}], `locktime` 0, `options` {add_inputs false, changeAddress, fee_rate "n.nnn", replaceable true, [subtractFeeFromOutputs [0]]}, `bip32derivs` true | only `outputs` required (`spend.cpp` L1666-1721); `version` defaults to 2 (`coincontrol.h` L25, `transaction.h` L284); `fee_rate` in sat/vB | ok; no missing required input |
| `decodepsbt` | psbt | psbt | ok |
| Save | base64 decoded to binary, `.psbt` | BIP 174: "Binary PSBT files should use the .psbt file extension." | ok (MD23-13) |

## Case tables

**Fields.** From: none / `tr(` / no ` any time` part (mr's label: a part is "any
time" exactly when the path has no lock, `export.rs` L962-966) / both (r2 N-1,
deferred): decided. Pay to: valid / mainnet / testnet / own address: decided;
pasted with surrounding spaces or a newline: undecided (M-4). Amount: regex,
0, over sum, comma, sign, exponent: decided; 20+ digits: undecided overflow (M-2).
Fee rate: 0.5, 5000, 1000.000, 1000.001, "007": decided.

**Screen flow.** What starts the build, the order of the calls, and what an edit
after a built PSBT does: **undecided** (I-1).

**Core during Send.** Scanning: disabled. 401 / -18 / no reply: Reconnecting.
`walletcreatefundedpsbt` error: Not built. Any other Send call's JSON-RPC error
(`listunspent`, `getaddressinfo`, the change step's calls, `decodepsbt`): no
state (M-1). Node falls to Syncing / Tip old: Send stays enabled (r3 M-1,
deferred).

**Spend safety.** Inputs: only the From member's outputs (`add_inputs` false;
Core adds none, `m_allow_other_inputs` false with preselected inputs). Change:
`changeAddress` on member (0, 0)'s change chain, mr and Core agree. Sizing: `wsh`
by max satisfaction (overpays only); `tr(` refused. Locktime 0, sequence
0xfffffffd. Fee cap: 1000 sat/vB, plus Core's `-maxtxfee` refusal. No path found
that spends from another member, sends change outside the setup, or pays less
than the typed rate.

## Journey walk (send), divergences the author missed

Holder: restored setup, watching, funds on a `wsh` member, cookie sign-in.

- Fills From, Pay to, Amount, Fee rate. Nothing names the action that builds the
  PSBT, nor when Pay to is validated (I-1).
- Sees Review, notices a typo in Pay to (or the wrong amount), corrects the field
  and presses "Save unsigned PSBT…": whether Save writes the PSBT already built
  (to the typo'd address) or refuses is the implementer's choice (I-1).
- Pastes the address from an email with a trailing newline: refused as "not a
  signet address" or accepted after trimming, undecided (M-4).
- Core restarts with new `rpcauth` credentials (user-name sign-in): Reconnecting
  runs check 3 until the 10-minute give-up; Retry repeats it; no way back to the
  Node screen to type the new password short of closing Refugium, which drops
  every typed input (MD23-5) (M-3).

## Important

### I-1 [pre-existing] Send's screen flow is undecided: no build action, and a field edited after Review can save a PSBT that differs from the fields

**Location:** §12.3, between **Fields** and **Save** ("The call", "Review", "Save").

**Failure.** §12.3 lists fields, then "The call", "Review" and "Save", but never
says what starts the call (no button is named; r3's M-1 had to invent "Build"),
in what order the change step, `validateaddress`, `getaddressinfo`, `listunspent`,
`walletcreatefundedpsbt` and `decodepsbt` run, or what happens to a built PSBT
when the holder then changes From, Pay to, Amount, "Send everything" or Fee rate.
Reconnecting drops an unsaved PSBT, but nothing else does. A Sonnet implementer
who keeps Review and Save live after an edit lets a holder who corrected a
typo'd Pay to (or Amount) save the PSBT built before the correction: a PSBT that
pays the wrong address or amount, while the fields show the right one. Review
shows the PSBT's own outputs, so the screen is not false, but the holder's last
action was the correction, and the saved file contradicts it. Fails open (a
wrong PSBT is written), so the likelihood test does not apply.

**Fix text.** Add to §12.3, after the Fields table: "**Build.** A button "Build
PSBT", enabled when From is chosen and Pay to, Amount (or "Send everything") and
Fee rate are each accepted. Pay to is checked with `validateaddress` (and
`getaddressinfo` for the own-address warning) when the field loses focus and
again when Build is pressed. Build runs, in this order, stopping at the first
refusal or error: the change address (below), `listunspent`, `walletcreatefundedpsbt`,
`decodepsbt`; the screen shows "Building…" and the fields are read-only meanwhile.
On success the Review block and "Save unsigned PSBT…" appear under the fields.
Any later change to From, Pay to, Amount, "Send everything" or Fee rate removes
the Review block and the PSBT (a PSBT not yet saved is dropped) and enables
Build again; Save is never shown without the Review of the PSBT it writes."

## Minor

- M-1 [pre-existing] A JSON-RPC error from a Send call other than
  `walletcreatefundedpsbt` (`listunspent`, `getaddressinfo`, the change step's
  `deriveaddresses`/`getreceivedbyaddress`, `decodepsbt`) has no state; say each
  gives Not built as "Bitcoin Core refused <method>: <message>". Fails closed.
- M-2 [fold] The Amount and Fee rate regexes are unbounded; a 20+ digit Amount
  overflows a u64 parse (a panic with debug assertions). Say a value whose
  satoshis (or thousandths) do not fit in a u64 is refused with the field's text.
- M-3 [fold] After the Reconnecting give-up, Retry re-runs with the same
  credentials and cookie path; no route to the Node screen to change them (new
  `rpcauth`, moved datadir). Add "Change connection…" beside Retry, opening Node
  with its values kept. Fails closed; needs user-name sign-in or a moved cookie.
- M-4 [pre-existing] Pay to's handling of surrounding spaces or a newline is not
  said; say spaces and line breaks at both ends are removed before
  `validateaddress`.

## Nit

- N-1 [fold] §12.3 Amounts: "its whole part without leading zeros" read literally
  gives "" for amounts below 1 sBTC (Core refuses ".00150000"); add "(0 when it is
  zero)". The `"0.00150000"` example already shows the intent.

## Design concern (ungraded)

Review shows the fee but not the effective sat/vB; with `wsh` sized by the
largest satisfaction, the paid rate can exceed the typed one noticeably (raised
in r2/r3, not folded).
