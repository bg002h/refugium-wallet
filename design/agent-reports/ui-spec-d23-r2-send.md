r2-send: 0C/2I/4M/1N

# UI spec draft 23, review r2, slice send (§4.2.1, §12.3, MD23-11..15, MD23-17)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` at 1841828 (fold
b092499). Sources: Bitcoin Core source at tags `v31.1` and `v26.0`
(`/scratch/code/bitcoin`, `git show <tag>:<file>`), mr at 94757414
(`git show 94757414:<file>` in mnemonic-refugium), API spec at origin/master. No
node was run: every Core fact below is read from source, with file and line.

## r1 C/I in this slice: fixed as the fold record says?

| r1 | Fixed? | Note |
|---|---|---|
| I-1 taproot fee | yes | From greys `tr(` members with MD23-17's text; `inputs` carry no `weight`; MD23-17 text matches §12.3 |
| I-2 no any-time path | yes | From's ` any time` part test; Review joins the parts with " or ". Checked against `member_unlocks` (`crates/mr-codec/src/export.rs:927-972`) and the label format (`crates/mr-cli/src/export.rs:3148-3154`): the slot note (`; row: <ops>`, ` (lock-up)`, ` (open: not for receiving)`) and the shape part never end ` any time` (Row's Display is its ops, `crates/mr-codec/src/eval.rs:201-205`), so the test is sound |
| I-3 warm-up, other errors | partly | 2a and Node error added, but the classification conflicts with how Core returns RPC errors: I-1 below |
| I-4 amount JSON forms | yes | `fee`/`value` parsing not named: M-1 |
| I-5 testnet address | yes | rows split |

Deferred minors re-graded: send M-1, M-2, M-3 texts were not changed by the fold
(`git diff b092499~1 b092499` touches no cookie, `rpcauth` or `getaddressinfo`
line); none is now C or I.

## Create-input table

| Call | Inputs the spec gives | Core 31.1 / mr requires | Verdict |
|---|---|---|---|
| `getnetworkinfo` (2a, 3, 4) | none | none | ok; -28 thrown during warm-up (`src/rpc/server.cpp` v31.1 L488) |
| `getblockchaininfo` (5, 6, 7, 9) | none | none | ok |
| `listwallets` (8) | none | none | ok; -32601 under `-disablewallet` |
| `getwalletinfo` (10) | wallet N | wallet endpoint | ok |
| `validateaddress` | address | address | ok |
| `getaddressinfo` | address | address, wallet endpoint | endpoint unstated (deferred send M-3) |
| `listunspent` | `minconf` 1, wallet N | none required | ok |
| `deriveaddresses`, `getreceivedbyaddress` (change) | R's change descriptor `[i, i]`; address, `minconf` 0 | as given | ok |
| `api::address` (change) | card, keys, seat checks, epoch 0, slot 0, index i, `change` true, tip | `AddressRequest` | ok |
| `walletcreatefundedpsbt` | `inputs` [{txid, vout}], `outputs` [{addr: "x.xxxxxxxx"}], `locktime` 0, `options` {add_inputs false, changeAddress, fee_rate "n", replaceable true, [subtractFeeFromOutputs [0]]}, `bip32derivs` true | `outputs` only required (`src/wallet/rpc/spend.cpp` v31.1 L1666-1715); every option name in `RPCTypeCheckObj` (L485-512) | ok. `locktime` 0 is kept: FundTransaction sets `m_locktime = tx.nLockTime` (`src/wallet/spend.cpp` v31.1 L1501), so no anti-fee-sniping height; `override_min_fee` true (L1767) |
| `decodepsbt` | psbt | psbt | ok |

## Case tables

**Node checks (§4.2.1).** Cookie unreadable, not reachable, -28, 401, version,
chain, IBD/headers, tip age, -32601, pruned, scanning: each has a row. The
mapping from a reply to a row is undecided whenever an RPC error arrives with a
non-200 HTTP status, which is every RPC error under JSON-RPC 1.0 and every RPC
error on Core 26/27: I-1. Cookie path when no default exists: M-4.

**Send fields (§12.3).** From: no confirmed funds / `tr(` / no any-time part:
decided; both `tr(` and no any-time part: which text undecided (N-1). Pay to
valid / mainnet / testnet / own address: decided. Amount 0, > sum, > 8 decimals,
JSON form: decided. Fee rate < 1, > 1000, > 3 decimals: decided. Core refuses:
Not built. Connection lost mid-Send: undecided (M-3). Send while check 10 fails
or while item 5a's amber text holds: undecided (I-2).

## Journey walk (send), divergences the author missed

Holder: a restored setup, wallet N watching, funds on a `wsh` member.

- Starts Core and Refugium together (the common order): 2a should show
  Starting; the HTTP-status clause can turn it into Node error, and on a
  `-disablewallet` node turn check 8 into Node error (I-1).
- Restores in a new session (5a), or clicks Send while Core still scans: Send
  lists members with sums Core has not finished counting, and "Send everything
  from this member" builds a PSBT that leaves coins behind with no amber text
  (I-2).
- Core restarts while Send builds: no decided state (M-3).

## Important

### I-1 [fold] Node error's "HTTP status other than 200 and 401" catches Core's own RPC errors, so -28 (Starting) and -32601 (Wallets disabled) are undecided

**Location:** §4.2.1, the paragraph after the check table ("Any other failure of a
call in checks 2a to 10 (an HTTP status other than 200 and 401, …) gives the
state **Node error**"), with checks 2a and 8.

**Failure.** Under legacy JSON-RPC (a request without `"jsonrpc": "2.0"`), Core
answers every RPC error with an HTTP error status: `JSONErrorReply` sets 500, or
404 for -32601, or 400 for -32600 (`src/httprpc.cpp` v31.1 L40-58, reached from
the single-request path L230-235; v26.0 L74-90). Only JSON-RPC 2.0 requests get
HTTP 200 with the error in the body (v31.1 L159-165), and 2.0 exists only from
Core 28.0; Core 26.0 and 27.x, inside this spec's floor, always reply 500/404.
The spec does not say which JSON-RPC version Refugium sends. So check 2a's -28
arrives as HTTP 500 and check 8's -32601 as HTTP 404: each matches both its own
row and the Node error clause. An implementer who tests the HTTP status first
(the order the parenthesis lists) shows "Node error … HTTP 500" with a manual
Retry instead of Starting's automatic 5-second retry on every ordinary start,
and Node error instead of "Wallets disabled" with its remedy. The holder gets
no wrong data (fails closed), but the case is the common start order, so the
likelihood test does not make it Minor; and which rule wins is a decision the
spec leaves to the implementer.

**Fix text.** In §4.2.1, after the sentence "Connect runs the checks …", add:
"Refugium sends JSON-RPC 1.0 requests (no `jsonrpc` member). Core then answers
an RPC error with HTTP 500, or 404 for -32601 (`src/httprpc.cpp` at v31.1
L40-58). Refugium reads every reply's body first: a body that is a JSON-RPC
reply with a non-null `error` is classified by that error's `code` and
`message` (checks 2a and 8, §12.1's Core errors, §12.3's Not built), whatever
the HTTP status." Replace the Node error parenthesis with: "(HTTP 401 aside, an
HTTP reply whose body is not a JSON-RPC reply, or an RPC error other than those
above)".

### I-2 [fold] Send is not gated by check 10 (Scanning) or item 5a ("Watching, earlier scan")

**Location:** §4.2.1 "Check 10 … while it fails, §12.2's screens show its text
in place of every amount and address"; §12.2 Balance/Receive; §12.3 From and
"Send everything".

**Failure.** The fold scoped check 10's gate and item 5a's amber text to §12.2
(Balance and Receive). Send is §12.3, opened from the Balance screen, and lists
each member "with its label and confirmed sum" from `listunspent`. While Core
scans (check 10 fails) or after an earlier session's possibly unfinished scan
(5a), those sums can be short. Whether Send is reachable then, and whether it
shows the amber text, is undecided. Read literally, Send shows amounts that
§12.2 hides, and "Send everything from this member" builds a PSBT over only the
outputs found so far: the holder is told everything was sent while coins stay
behind, with nothing on screen saying so. No coin is spent wrongly, but the
"everything" result is wrong and the point is one the implementer must decide.

**Fix text.** In §12.3, before **Fields**, add: "Send is disabled, with check
10's text, while §4.2.1's check 10 fails. While §12.1 item 5a's amber text
holds, Send shows it, in amber, above From, and the "Send everything from this
member" choice adds: "Only the outputs Bitcoin Core has found so far."" In
§4.2.1 check 10's sentence, read "§12.2's and §12.3's screens".

## Minor

- M-1 [fold] §12.3 "Amounts" names only Core's `amount` fields for decimal-text
  parsing; the result's `fee` and `decodepsbt`'s output `value`s shown in Review
  are not named, and an `f64` parse shows e.g. `0.00000212` as 211 sat and can
  shift the tenth-of-the-amount warning. Read "Core's `amount`, `fee` and
  `value` fields".
- M-2 [pre-existing] §4.2.1 "Where it differs from plan A4" says "for the quorum
  path only"; §12.3 and MD23-14 build for a path that spends at any time, which
  in `owner-heir` is a single key, not a quorum. Read "for a path that spends at
  any time only".
- M-3 [pre-existing] A Send call (`listunspent`, `deriveaddresses`,
  `getreceivedbyaddress`, `walletcreatefundedpsbt`, `decodepsbt`) that gets no
  reply (Core stopped mid-Send) has no state: Not built names only "Bitcoin Core
  refusing". Fails closed; say it gives §4.2.1's Not reachable.
- M-4 [pre-existing] §4.2.1 Cookie file "default the first that exists of: …"
  does not say what the field holds, and which path Cookie unreadable's text
  names, when none exists (the first-run case before Core made the cookie).
  Fails closed.

## Nit

- N-1 [fold] §12.3 From: a member that is both `tr(` and has no ` any time` part
  gets which greyed text (or both) is not said.

## Design concern (ungraded)

Core sizes a `wsh` input from the miniscript's largest satisfaction, not the
any-time path's, so the paid rate can exceed the typed one; Review shows the fee
but not the resulting sat/vB.
