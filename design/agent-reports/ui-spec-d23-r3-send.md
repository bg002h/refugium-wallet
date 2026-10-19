r3-send: 0C/2I/3M/1N

# UI spec draft 23, review r3, slice send (§4.2.1, §12.3, MD23-11..15, MD23-17)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` at ccd49ff (r2 fold
2e09651). Sources: Bitcoin Core source at tags `v31.1` and `v26.0`
(`/scratch/code/bitcoin`, `git show <tag>:<file>`); mr at 94757414
(`crates/mr-cli/src/address.rs`); API spec at origin/master. No node was run;
every Core fact below is read from source with file and line.

## r2 C/I in this slice: fixed as the fold record says?

| r2 | Fixed? | Note |
|---|---|---|
| I-1 HTTP status vs RPC error | yes | §4.2.1: JSON-RPC 1.0, body read first, classified by `error.code` whatever the status; Node error parenthesis replaced. `JSONErrorReply` 500/404 confirmed in `src/httprpc.cpp` v31.1 |
| I-2 Send not gated by check 10 / 5a | yes | §12.3 intro paragraph, check 10's sentence names §12.3, journey row added. Residual: check 10's run triggers still name only §12.2's screens (M-2) |

Deferred minors re-graded (fold-touched text: §4.2.1's Node error paragraph, check
10, the -18 rule, §12.3's intro): r2 send M-3 (no reply mid-Send has no state) is
now reached by the fold's own restart journey row and is folded into I-1 below;
the others (r1 send M-1..M-3, r2 send M-1, M-2, M-4, N-1) are in untouched text
and stay Minor/Nit.

## Create-input table

| Call | Inputs the spec gives | Core 31.1 requires | Verdict |
|---|---|---|---|
| `getnetworkinfo`, `getblockchaininfo`, `listwallets` (checks 2a-9) | none | none | ok; `time`/`mediantime` present at v26.0 (`src/rpc/blockchain.cpp` L1261) |
| `getwalletinfo` (10) | wallet N | wallet endpoint | ok |
| `validateaddress` | address | address | ok |
| `getaddressinfo` | address | address, wallet endpoint | endpoint unstated (r1 deferred M-3) |
| `listunspent` | `minconf` 1, wallet N | none required | ok; `parent_descs` present |
| `deriveaddresses` / `getreceivedbyaddress` (change) | change descriptor `[i,i]`; address, `minconf` 0, wallet N | as given; `getreceivedbyaddress` needs IsMine (`src/wallet/rpc/coins.cpp` L41-47), index within the imported 0..999 | ok |
| `api::address` (change) | card, keys, seat checks, epoch 0, slot 0, index i, `change` true, tip | `AddressArgs` has `change: bool` (`address.rs` L41-42, 94757414) | ok |
| `walletcreatefundedpsbt` | named `inputs` [{txid,vout}], `outputs` [{addr:"x.xxxxxxxx"}], `locktime` 0, `options` {add_inputs false, changeAddress, fee_rate "n", replaceable true, [subtractFeeFromOutputs [0]]}, `bip32derivs` true | only `outputs` required (`src/wallet/rpc/spend.cpp` v31.1 L1666-1720); `version` defaults to `CTransaction::CURRENT_VERSION` (`coincontrol.h` L25) | ok |
| `decodepsbt` | psbt | psbt | ok |

No missing required input.

## Case tables

**Send fields.** From: none / `tr(` / no any-time part / both (r2 N-1, deferred):
decided except "both". Pay to: valid, mainnet, testnet, own address: decided.
**Amount and Fee rate: the accepted text is undecided** for `,`, a leading `.`, an
exponent, a sign, surrounding spaces and a trailing `.` (I-2). Core refusal: Not
built. Inputs: all confirmed outputs of the member's receive and change chains;
Core always spends every preselected input with `add_inputs` false. Send
everything: SFFO on output 0, inputs' sum, no change: decided.

**Node during Send.** Scanning: disabled (decided). -18: re-run step 6
(decided). Core restarted with cookie sign-in: the next call is HTTP 401, not
-18, and no rule maps a 401 outside check 3 (I-1). Core down: no reply, no state
(r2 M-3, now inside I-1). Node leaves Synced (tip old, syncing) while Send is
open: checks 1-9 are not re-run, Send stays enabled (M-1).

## Journey walk (send), divergences the author missed

Holder: restored setup, wallet N watching, funds on a `wsh` member, cookie
sign-in (the default).

- Restarts Core while Send is open (the author's own row, "after 6 | restarts
  Bitcoin Core"): Core writes a fresh random cookie on start
  (`src/rpc/request.cpp` v31.1 L104-107, `GetRandBytes`), so Refugium's next call
  with the cookie it read at Connect gets HTTP 401; the row's "the next call on N
  gets -18" never happens, and what the screen shows is undecided (I-1).
- Types "0,001" (a European decimal comma) or "1,000" in Fee rate (the refusal
  text itself writes "1,000"): accepted or refused is the implementer's choice
  (I-2).
- Picks "Send everything": a change address is still derived and a refusal there
  stops Send, though no change output can exist (M-3).

## Important

### I-1 [fold] After a Core restart under cookie sign-in, calls get HTTP 401, not -18; no state for it

**Location:** §4.2.1, the -18 rule ("Core restarted, and N is created with
`load_on_startup` false … Refugium re-runs §12.1 step 6 from item 2"); §12.1's
journey row "after 6 | restarts Bitcoin Core while Balance, Receive or Send is
open | default | the next call on N gets -18"; §12.3's "Meanwhile Send is
disabled".

**Failure.** The spec reads the cookie at check 1 and never says it is read
again. Core generates a new random cookie at every start
(`src/rpc/request.cpp` v31.1 L104-107), so after the restart every call that
uses the old cookie is refused with HTTP 401 before any RPC runs
(`src/httprpc.cpp` v31.1 L115, L131). The fold's -18 rule and journey row assume
the call reaches the wallet; with the default sign-in it does not. A 401 outside
check 3 is excluded from Node error ("HTTP 401 aside") and assigned nowhere, so
an implementer must decide: keep showing the last amounts and an enabled Send,
show an error, or re-connect. During the restart window itself the calls get no
reply, which also has no state (r2 M-3). The fold's measurement on regtest used
`bitcoin-cli`, which re-reads the cookie on every call, so it could not see this.
No wrong spend results (the build call fails), but the default the fold wrote
for an ordinary action is wrong and the replacement is undecided.

**Fix text.** In §4.2.1, after the -18 rule, add: "With cookie sign-in, Refugium
reads the cookie file again before every request (Core writes a new random cookie
each time it starts, `src/rpc/request.cpp` at v31.1 L104-107). After Connect, a
call that gets no HTTP reply, or HTTP 401, makes Refugium re-run checks 1 to 9
every 5 seconds until they pass, and §12.2's and §12.3's screens show the failing
check's state in place of every amount and address (Send disabled, its fields
kept, a PSBT not yet saved dropped, as for -18); when they pass, the screen's
calls run again, and a -18 then follows the rule above." In §12.1's journey row
"after 6 | restarts Bitcoin Core …", read: "while Core is down or its cookie
changes, the node checks re-run every 5 seconds (§4.2.1); then the next call on N
gets -18, and Refugium re-runs step 6 from item 2 (`loadwallet`) …".

### I-2 [pre-existing] The text Amount and Fee rate accept is not defined

**Location:** §12.3 Fields, Amount ("sBTC, more than 0, at most 8 decimals") and
Fee rate ("a number from 1 to 1,000 with at most 3 decimals"); §12.3 Amounts
("parses typed amounts … as decimal text"; "the fee rate is sent as … the
decimal text as typed").

**Failure.** §5.4 fixes "." only for display. For input, nothing says whether
`,` is a decimal comma, a thousands separator or refused, nor whether ".5",
"5.", "1e-3", "+1" or surrounding spaces are accepted. A holder in a
decimal-comma locale types "0,001": an implementer who strips group separators
reads 1 sBTC and, when the member holds that much, builds a PSBT paying 1000
times the intended amount (Review shows it, but the PSBT pays wrongly as
built). Fee rate's own refusal text writes "1,000", inviting that spelling, and
"as typed" sends any accepted spelling to Core verbatim. An undecided parse of a
money field is the implementer's judgement.

**Fix text.** In §12.3 Fields, Amount's Accepts: "sBTC, typed as digits with an
optional "." and 1 to 8 digits after it (the text, with leading and trailing
spaces removed, matches `^[0-9]+(\.[0-9]{1,8})?$`; no sign, exponent, `,` or
other separator), more than 0, at most From's confirmed sum; or "Send everything
from this member"", refusal: "Amount: digits with "." as the decimal point, more
than 0, at most <sum> sBTC, with at most 8 decimals." Fee rate's Accepts: "sat/vB,
the text (spaces removed at both ends) matching `^[0-9]+(\.[0-9]{1,3})?$`, from 1
to 1000", refusal: "Fee rate: from 1 to 1000 sat/vB, digits with "." as the
decimal point, at most 3 decimals." In Amounts, read "the fee rate is sent as a
JSON string of the matched text".

## Minor

- M-1 [pre-existing] Checks 1 to 9 run only at Connect and Retry; while Send is
  open the node can fall to Syncing or Tip old and Send stays enabled. Say Send is
  also disabled, with that state's text, unless the node is Synced, and that
  checks 5 to 7 re-run when Send's "Build" is pressed. Fails closed in practice
  (inputs are explicit).
- M-2 [fold] Check 10 runs "each time §12.2's screens open or refresh"; §12.3 now
  depends on it but is not a trigger. Add "and when Send opens and before its
  `walletcreatefundedpsbt` call".
- M-3 [pre-existing] With "Send everything" no change output exists, yet the
  change address is derived first and its refusal (e.g. mr refusing epoch 0)
  stops Send. Say the change step is skipped with "Send everything".

## Nit

- N-1 [pre-existing] The change step reuses Receive's "No unused address" text,
  which names receiving payments; on the change chain say "change address".

## Design concern (ungraded)

`wsh` inputs are sized by Core from the miniscript's largest satisfaction, not
the any-time path's, so the paid rate exceeds the typed one; Review shows the fee
but not the resulting sat/vB (raised in r2, not folded).
