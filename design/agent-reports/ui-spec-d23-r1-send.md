r1-send: 0C/5I/3M/0N

# UI spec draft 23, review r1, slice send (§4.2.1, §12.3, MD23-11..15)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` at 31cda34.
Sources: Bitcoin Core source at tag `v31.1` (`/scratch/code/bitcoin`, `git
show v31.1:<file>`; v26.0 to v30.0 tags for the floor), mr at 94757414. No
node was run; every Core fact below is from v31.1 source text, with file and
line. All findings are [pre-existing] (none is in 31cda34).

## Create-input table (every RPC and mr call the slice prints or relies on)

| Call | Inputs the spec gives | Core 31.1 / mr requires | Verdict |
|---|---|---|---|
| `getnetworkinfo` | none | none | ok; `version` field present |
| `getblockchaininfo` | none | none | ok; `chain`, `blocks`, `headers`, `initialblockdownload`, `time`, `mediantime`, `pruned`, `signet_challenge` all present (`src/rpc/blockchain.cpp` v31.1 L1372-1389; `time` present from v26.0, L1231/L1261) |
| `listwallets` | none | none | ok; with `-disablewallet` the wallet RPCs are not registered (-32601) |
| `validateaddress` | address | address | ok, but see I-5 (signet accepts `tb` addresses) |
| `getaddressinfo` | address | address, wallet endpoint | M-3: endpoint not stated |
| `listunspent` | `minconf` 1 | none required | ok; `parent_descs` present |
| `getreceivedbyaddress` (change) | address, `minconf` 0 | address in wallet | ok; no change exclusion (`src/wallet/rpc/coins.cpp` v31.1 L38-47, L70) |
| `deriveaddresses` | descriptor, `[i, i]` | descriptor, range for ranged | ok |
| `api::address` (change) | card, keys, seat checks, epoch 0, slot 0, index i, `change` true, tip | `AddressArgs` (`crates/mr-cli/src/address.rs` L18-67: card, epoch, slot, index required; `change` a bool) | ok |
| `walletcreatefundedpsbt` | `inputs` [{txid,vout}], `outputs`, `locktime` 0, `options` {add_inputs, changeAddress, fee_rate, replaceable, subtractFeeFromOutputs}, `bip32derivs` | `outputs` only required (`src/wallet/rpc/spend.cpp` v31.1 L1666-1715); every named option exists | ok as to names; I-1 (input weight), I-4 (amount form) |
| `decodepsbt` | psbt | psbt | ok |

## Case tables

**Node checks (§4.2.1).** Cookie unreadable / no TCP answer / HTTP 401 /
version < 260000 / chain ≠ signet / IBD or headers ≠ blocks / tip > 2 h old /
-32601 on `listwallets` / pruned: each decided. Undecided: RPC error -28
(warm-up) on any check; HTTP status other than 200/401 (e.g. 403 from
`-rpcwhitelist`, 500); a reply that is not JSON-RPC (another service on the
port); any other RPC error code. → I-3.

**Send fields (§12.3).** From with no confirmed funds: decided. From whose
member has no path that spends at any time: undecided → I-2. Pay to invalid on
signet: decided; testnet address: decided wrongly → I-5. Amount 0, > sum,
> 8 decimals: decided; JSON form undecided → I-4. Fee rate < 1, > 1000:
decided; decimals (1.5? 1.2345?) undecided → I-4. Taproot member: decided
implicitly as wsh, wrong → I-1.

## Journey walk (send), divergences the author missed

The author's regtest run (author report lines 139-143) used a `wsh()` setup
(`witness_script` in the PSBT); no `tr()` member and no locked path was
walked. The divergences below are I-1 and I-2.

## Important

### I-1 [pre-existing] A taproot member's PSBT pays less than the typed fee rate

**Location:** §12.3 "The call", `inputs`.

**Failure.** Advanced offers the `-tr` presets (§8.3 step 1; mr's
`TEMPLATE_PRESETS`, `crates/mr-cli/src/create.rs:463-487`, all
`tr(UNSPENDABLE(liana),{…})`: no key path). For a preselected wallet input
with no given weight, Core sizes it from the inferred descriptor
(`src/wallet/spend.cpp` v31.1 L130-137), and `TRDescriptor::
MaxSatisfactionWeight` is `1 + 65` with "FIXME: We assume keypath spend, which
can lead to very large underestimations" (`src/script/descriptor.cpp` v31.1
L1522-1525). The real spend is a script path (leaf script, control block,
signatures): for `2of3-heir-tr`'s quorum leaf about 300 WU against 66, about
60 vB per input under-counted. A 1-input PSBT at the typed 1 sat/vB then pays
about 0.7 sat/vB once signed; a node at Core 26 to 29 (default
`-minrelaytxfee` 1 sat/vB, inside this spec's 26.0 floor) refuses to relay it,
and at any rate the PSBT does not pay the rate the holder typed and the
Review implies. `walletcreatefundedpsbt` passes `override_min_fee=true`
(spend.cpp v31.1 L1767), so Core does not catch it. The `wsh()` presets are not
affected (miniscript's max satisfaction, with `use_max_sig` on a watch-only
wallet, over-counts slightly).

**Fix text** (a must-decide; recommend (a)). Add **MD23-17 Taproot members in
Send.** (a) This round, From does not list a member whose receive
`WatchDescriptor`'s `descriptor` begins `tr(`; when every member with
confirmed funds is such a member, the From field shows "This version cannot
build a PSBT for a taproot setup: Bitcoin Core would under-count its size and
fee." and Send stays disabled. (b) Each input of a `tr(` member carries
`"weight"` (an `inputs` element field, spend.cpp v31.1 L1673-1677): 4 × the
vB of mr's cost line "the <keys> path: <N> vB" for that member's any-time
path, from `api::address` at the member's epoch and slot, index 0. In §12.3
add, under `inputs`: "(only members whose descriptor begins `wsh(`, MD23-17)".

### I-2 [pre-existing] From can be a member with no path that spends at any time; the "first path" claim is unsupported

**Location:** §12.3 Fields "From"; Review's "Not signed" text; MD23-14.

**Failure.** MD23-14 (a) builds for the any-time path only (`locktime` 0,
RBF sequence). A member whose every path carries a lock exists: a `classic`
slot table's lockup slots lock the quorum path (mr's guard text "at slot 0
and every slot that does not lock it, that path spends at any time",
`crates/mr-codec/src/guard.rs:250`; consent `lockup_slot`, §8.3), and a
Manual template may lock every path. Funds can reach such a member (another
tool's address, a restored set). From lists it; Refugium builds a PSBT that
no path can satisfy at `locktime` 0, and tells the holder "This PSBT can be
signed only by the path that spends at any time (the member line's first
path)", naming a path that is not there. Separately, the label's first part
is not always the any-time one: `member_unlocks` emits the evaluator's
key-set order (`crates/mr-codec/src/export.rs:932-972`), so the "first path"
rule is undecided for a template that writes its locked branch first.

**Fix text.** From: "a member whose label has at least one part (the label's
paths are separated by `; `) that ends ` any time`, with at least one output
of 1 or more confirmations". A member with confirmed funds and no such part is
shown greyed with "No path of this member spends at any time; this version
builds PSBTs for that path only." Review: "Not signed. This PSBT can be signed
only by a path that spends at any time: <each such part of the member's
label, verbatim, joined by \" or \">. Refugium cannot sign or broadcast in this
version." Delete "(the member line's first path)".

### I-3 [pre-existing] Node checks leave Core's warm-up and every other error undecided

**Location:** §4.2.1 check table.

**Failure.** While Core starts (block index, chainstate, wallet load), its
HTTP server already answers and every RPC returns JSON-RPC error -28
(`RPC_IN_WARMUP`) with a "Loading …"/"Verifying …" message. Check 2 passes,
check 3 passes (not 401), check 4 has no `version` to read: no row decides the
state. The same holds for HTTP 403 (`-rpcwhitelist`), HTTP 500 with another
error, and a non-JSON reply from another service on port 38332. Starting Core
and then Refugium is the common order, so the Sonnet implementer meets it on
first run and must invent a state and text.

**Fix text.** Add, between checks 2 and 3: "2a | `getnetworkinfo` does not
return JSON-RPC error -28 | Starting | \"Bitcoin Core is starting: <its error
message, verbatim>. Refugium tries again every 5 seconds.\" (Retry runs
automatically every 5 seconds while in this state)". Add after the table: "Any
other failure of a call in checks 3 to 9 (an HTTP status other than 200 and
401, a reply that is not JSON-RPC, or an RPC error other than those above)
gives the state **Node error**: \"The node at 127.0.0.1:<port> answered with an
error: <HTTP status, or the RPC error's code and message, verbatim>.\""

### I-4 [pre-existing] The JSON form of Amount and Fee rate is undecided; "Send everything" can fail or round

**Location:** §12.3 Fields "Amount", "Fee rate"; "The call" `outputs` and
"Send everything".

**Failure.** Core parses each amount's JSON text with `ParseFixedPoint`
(`AmountFromValue`, `src/rpc/util.cpp` v31.1 L98-107): at most 8 decimals for
an output amount, at most 3 for `fee_rate` in sat/vB (spend.cpp L224). The
spec does not say how Refugium holds or sends them. "Send everything" sets
Amount to the sum of `listunspent` amounts, which arrive as JSON numbers; an
implementer summing them as `f64` sends e.g. `0.30000000000000004` and Core
answers "Invalid amount" (Not built, on an ordinary two-input member), or
rounds to a value other than the inputs' sum. Fee rate: "a number from 1 to
1,000" does not say whether 1.5 or 1.2345 is accepted; the latter reaches Core
and is refused as "Invalid amount".

**Fix text.** Add under Fields: "Refugium holds every amount as whole
satoshis (u64). It parses typed amounts and Core's `amount` fields as decimal
text, never through a floating-point number, and sends each amount to Core as
a JSON string with exactly 8 decimals (for example \"0.00150000\"). With \"Send
everything\", Amount is the sum in satoshis of the inputs' amounts. Fee rate
accepts at most 3 decimals and is sent as a JSON string; its refusal text
becomes \"Fee rate: from 1 to 1,000 sat/vB, with at most 3 decimals.\""

### I-5 [pre-existing] A testnet address is a valid signet address: the journey row's refusal never happens

**Location:** §12.3 journey row "Pay to | pastes a mainnet or testnet
address | refusal | `validateaddress` on the signet node calls it invalid".

**Failure.** Signet, testnet3 and testnet4 share the base58 prefixes (111,
196) and the bech32 HRP `tb` (`src/kernel/chainparams.cpp` v31.1 L274/L280,
L387/L393, L536/L542), so `validateaddress` on a signet node calls every
testnet address valid. A test written from this row fails against the real
node, and the holder who pastes a testnet address gets no refusal: the PSBT
pays that script on signet. Mainnet (`bc`) is refused as the row says.

**Fix text.** Replace the row with: "Pay to | pastes a mainnet address |
refusal | `validateaddress` on the signet node calls it invalid" and add:
"Pay to | pastes a testnet address | not our concern | signet and testnet
share address prefixes (`tb1…`, `m`/`n`, `2`), so it is a valid signet
address and the payment goes to that script on signet".

## Minor

- M-1 [pre-existing] §4.2.1 Cookie file default on Windows checks
  `%LOCALAPPDATA%` before `%APPDATA%`, but Core 28+ keeps using the old
  `%APPDATA%\Bitcoin` when it exists (§4.2); a stale `.cookie` left in the
  other directory gives "Wrong credentials" (fails closed; needs both
  directories and a stale cookie). Check `%APPDATA%` first.
- M-2 [pre-existing] §4.2.1 check 1 text "a user name and password from your
  node's `rpcauth` setting": the `rpcauth` line holds a salted hash, not the
  password; followed literally, the holder types the hash and gets "Wrong
  credentials" (fails closed). Say "the password you created with
  `rpcauth.py`, or `rpcuser`/`rpcpassword`".
- M-3 [pre-existing] §12.3 does not say `getaddressinfo` (the `ismine`
  warning) runs on wallet N's endpoint; with two or more wallets loaded the
  default endpoint returns error -19 and the warning step has no decided
  outcome.

## Design concern (ungraded)

Change always goes to member (0, 0) (MD23-15), so a send from a later-epoch
member moves its change back to epoch 0, whose deadline is earlier; the
ruling stands, but the Review could say which member the change lands on.
