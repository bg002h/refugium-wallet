r1-restore: 1C/2I/6M/0N

# UI spec draft 23, review r1, slice restore (§12.1, §12.2, MD23-6..10, MD23-16)

Reviewer: Opus, medium. Read-only on `spec/ui-create-restore` 31cda34. All findings
[pre-existing] (31cda34 only adds the rulings header; nothing in this slice is [fold]).

## What was run (machine checks, not review opinion)

- mr clap definitions read at mnemonic-refugium origin/master 94757414: `VerifyArgs`,
  `ExportArgs`, `AddressArgs`, `KeyArgs`, `SeatCheckArgs`, `TipArgs`, `GuardArgs`,
  `CardString`, `seatcheck::parse`; API spec §3.1-§3.6.
- `mr` (built f8f8b786, crates byte-identical to 94757414) on the API spec §8.3 restore
  set, signet: verify with the card lower-case, UPPER-case, in 4-character groups
  separated by spaces, plates upper-case, plates swapped (all exit 0, `verify: passed`);
  no seat checks (exit 0, `verify: passed, but seats @0, @1 are only filled…`); one
  plate (exit 1, missing seat @1); the same plate twice (exit 1); **card only, no keys
  (exit 0, `verify: passed`)**. Export with the grouped card and tip 324700/1790985704:
  exit 0; first label `member (0, 0) [card 688c769b]: …; shape 0 (id bba93cf8)`.
  Address epoch 0 slot 0 index 0: exit 0, `tb1qpa9tgjmj…3tlstfsw2n`; its stdout includes
  "this set may have addenda: … give each to `mr` with `--card`".
- Bitcoin Core 31.1 (release binary), regtest: `help` for createwallet, importdescriptors,
  getwalletinfo, listunspent, getreceivedbyaddress, rescanblockchain, listwalletdir.
  `createwallet` with the named arguments of step 6.3 succeeds. Imported mr's wsh and tr
  descriptors (including the NUMS-internal-key `tr(tpubD6Nz…)` form) with mr's import
  object: `success: true`; **`listdescriptors` `desc` and `listunspent` `parent_descs`
  are byte-equal to mr's strings with checksum** (step 6.5 and §12.2's matching hold).
  `getwalletinfo` has `txcount`, `scanning`, `private_keys_enabled`, `descriptors`.
  `getbalances` of a watch-only wallet reports under `mine`. A watch-only wallet that
  holds a spender's descriptors counts that spender's **unconfirmed change (0 conf) in
  `mine.trusted`** (measured: trusted 548.499967 → 547.4999529 with a 48.9999859 output
  at 0 confirmations).

## Create-input table (restore slice)

| Call | Required inputs (source) | Spec gives | Verdict |
|---|---|---|---|
| `api::verify` | `card` (required unless `seat_lines`) | card lines | ok |
| `api::export` | `card` required, mr1 only; `height`+`time` together, conflict with epochs/exhaustive | card, tip | ok |
| `api::address` | `card`, `epoch`, `slot`, `index`, `tip.height`, `tip.time` | all given; guards default min_lead 30 | ok |
| `createwallet` | `wallet_name` | named args as mr's line | ok (31.1 help, run) |
| `loadwallet` | `filename` | N | ok |
| `importdescriptors` | `requests[].desc`, `.timestamp` | mr's import object | ok (run) |
| `listdescriptors`, `getwalletinfo`, `listwallets`, `listwalletdir`, `getbalances` | none | — | ok |
| `listunspent` | none (minconf 0 given) | — | ok |
| `getreceivedbyaddress` | `address` | address, minconf 0 | ok (run) |
| `deriveaddresses` | `descriptor`; `range` for a ranged one | R, `[i, i]` | ok (run) |
| `rescanblockchain` | none | — | ok |

No missing required input.

## Critical

### C1. "Descriptors present" is taken as "history scanned": a short balance and a used address are shown as complete

**Where:** §12.1 step 6 items 5-8 and its journey rows "already restored this setup in an
earlier session" and "closes Refugium during the scan"; §12.2 Balance "Shown only while
the node is Synced"; §4.2.1's check list (no rescan state).

**Failure.** `importdescriptors` adds the descriptors to the wallet first and scans after,
so `listdescriptors` lists them while the scan is still running, after Core stopped
mid-scan, and after a scan that failed. Step 6.5 then finds nothing missing, step 6.7
runs "only after a new import", and the state is **Watching**. Three reachable paths:

1. The holder closes Refugium during the hours-long first scan (mr's own line: "each
   rescan takes hours without it") and reopens it later that day. Core is still
   scanning. Session 2: step 6 finds every descriptor, imports nothing, reaches Watching;
   §12.2 shows `getbalances` of a half-scanned wallet as the balance, and its per-member
   rows; nothing says a scan is running (§4.2's "rescan in progress" node state is not
   among §4.2.1's checks 1-9, and "Synced means all passed"). Receive's step 2 asks
   `getreceivedbyaddress` of index 0, which the scan has not reached, gets 0, and hands
   out an address that has already received.
2. Core is stopped (or restarted) during the scan. Core's import rescan does not save
   progress; on restart the wallet is at the tip, so the earlier blocks are never
   scanned for these descriptors. Every later session shows the short balance, forever,
   with no indication; the only remedy is documentation ("if the balance looks short")
   that a restoring holder cannot act on, since they do not know the true balance.
3. The import's rescan fails (**Import failed**: the entries have `success` false, but
   the descriptors are in the wallet). "Check again" reaches step 6.5, finds them, and
   goes to Watching over an unscanned wallet.

Also: mr's rescan rule (repeat passes while `txcount` rose) is lost for good if the
session closes after the import but before the passes end.

The brief's bar: a wrong balance shown. The author's walk table (row "close Refugium
mid-scan": documentation) missed paths 1 and 3 and the permanence of path 2.

**Fix text.** In §12.1 step 6, replace item 5's first sentence and add 5a and 5b:

> 5. `getwalletinfo`: while its `scanning` is not `false`, the state **Scanning**:
> "Bitcoin Core is scanning the chain for this setup (started earlier): <p> %", `p` its
> `scanning.progress` times 100, rounded down, re-read every 2 seconds; no amount and no
> address is shown, and Continue is disabled. When it reads `false`, `listdescriptors`:
> each `WatchDescriptor`'s `descriptor` … (as now).
> 5a. If nothing is missing, the session's state is **Watching, earlier scan**: as
> Watching, but §12.2's Balance and Receive show, in amber, above every amount and
> address, until a Rescan in this session ends: "This setup's wallet was set up in an
> earlier session. If Bitcoin Core stopped, or its import failed, before that session
> showed 'Watching', amounts may be short and Receive may hand out a used address.
> Rescan checks the whole chain (hours without `-blockfilterindex=1`)."
> 5b. **Import failed** gives "Try again", which runs `rescanblockchain` with no
> arguments and then item 7's rule (not a new import: the descriptors are already in
> the wallet), and Continue stays disabled until it ends without an error.

In §4.2.1 add check 10: "`getwalletinfo` on the watch wallet, once one is open:
`scanning` is `false` | Scanning | 'Bitcoin Core is scanning the chain: <p> %.
Amounts wait.'" and make §12.2's Balance, Receive and the 60-second refresh show that
state's text in place of every amount while it holds (including while §12.2's own
Rescan runs). Change the journey row "closes Refugium during the scan" to class
**warning** with the 5a text, and add a row "6 | reopens Refugium while Core still scans
| default | Scanning state, then Watching".

## Important

### I1. No state for a JSON-RPC error or a transport timeout in step 6 and Rescan; no client timeout for hours-long calls

**Where:** §12.1 step 6 items 2-7; §12.2 "Rescan"; §4.2.1 (no timeout is stated).

**Failure.** Step 6 decides only `success` false entries (Import failed) and a wallet
that can hold keys. It does not decide what the screen shows when a call returns a
JSON-RPC error or no response: `loadwallet` refusing a wallet (a legacy wallet in the
wallet dir, which Core 30+ cannot load; a wallet in use by another process);
`importdescriptors` / `rescanblockchain` refused with -4 "Wallet is currently rescanning.
Abort existing rescan or wait." (reached by C1 path 1 and by pressing Rescan twice);
"Rescan aborted by user." (`abortrescan`, or a node shutdown) which is an RPC error, not
an entry. Nor does it state an HTTP read timeout: `importdescriptors` with timestamp 0
"can take over an hour" (Core 31.1 help). A Sonnet implementer reaching for the obvious
Rust client (`bitcoincore-rpc`/`jsonrpc` `simple_http`, 15-second default timeout) times
out every first import; whether the screen then shows Watching, an error, or retries is
the implementer's choice, and Watching there is C1's short balance.

**Fix text.** Add to §12.1 after item 8: "**Core errors.** Every Core call of steps 2-7
and §12.2's Rescan has no read timeout (Refugium waits as long as the call runs; Core
answers when its scan ends). A call that returns a JSON-RPC error gives the state
**Core refused**: 'Bitcoin Core refused <method>: <error.message>' verbatim, with Retry,
which reruns step 6 from item 2; for error code -4 whose message begins 'Wallet is
currently rescanning', the Scanning state of item 5 instead. A lost connection gives
§4.2.1's 'Not reachable' state and the same Retry. In none of these states is Watching
reached or any amount shown." Add to §4.2.1: "Connections have a 10-second connect
timeout and no read timeout."

### I2. Balance: "Confirmed" includes unconfirmed change, and the "outside these members" comparison is undecided (which totals, and in what arithmetic)

**Where:** §12.2 Balance bullets 1-3.

**Failure.** (a) "Confirmed" is `getbalances` `mine.trusted`, which counts the wallet's
own unconfirmed change (measured on 31.1 above). Every spend this round exists to prepare
(§12.3: signed and broadcast elsewhere, change to member (0, 0)) puts that change in
"Confirmed" while it has 0 confirmations. (b) The per-member rows' split into confirmed
and unconfirmed from `listunspent` minconf 0 is not defined (by `confirmations` ≥ 1? by
`safe`? by Core's trusted rule?). (c) "When the members' sums differ from `getbalances`"
does not say which sums (per column or the total) or how they are compared. With the
natural reading (confirmed column vs `trusted`), the case in (a) prints "Bitcoin Core
counts <x> sBTC in this wallet outside these members" when nothing is outside; JSON
amounts summed as `f64` and compared for equality print it for rounding error alone
(0.1 + 0.2 ≠ 0.3), with a difference that formats as 0.00000000.

**Fix text.** Replace bullet 1 to 3 with: "From `listunspent` with `minconf` 0, each amount
read as an integer number of satoshis (the JSON number's decimal text, never a float):
**Confirmed** the sum of outputs with `confirmations` ≥ 1, **Unconfirmed** the sum with
`confirmations` 0, each shown with 8 decimals and 'sBTC'. One row per member … (as now),
with the same split. `getbalances` is read only for the check: when `mine.trusted` +
`mine.untrusted_pending`, in satoshis, differs from the members' Confirmed + Unconfirmed
total, the line 'Bitcoin Core counts <difference> sBTC in this wallet outside these
members.' (difference = the first minus the second, which is never shown when 0)."

## Minor

- M1 §12.2 Receive step 1: on a card with two or more shapes several `WatchDescriptor`s
  begin `member (0, 0) ` with `change` false (one per shape); the spec says "the" one.
  Say "the first in the export's order (shape 0, which `api::address` uses by default)".
  Fails closed (Addresses disagree) if another is picked.
- M2 §4.1.1 legend list has no line for flags mr prints on the restore path: `--card`
  (address/export: "this set may have addenda … give each to `mr` with `--card`"),
  `--try-seatings` and `@i=` (export's "undecided: rerun with `--try-seatings`, or bind
  each with `@i=`", which lands in "Nothing to watch" with no hint that step 3 accepts
  `@<seat>=`), `--history` (export's "run `--history` as well for: …"). Add legend
  lines; fail closed.
- M3 §4.2.1 / §12.1: mr's rescan prerequisite "`-keypool` left at 1000 or more"
  (`crates/mr-codec/src/export.rs:1183`) is neither checked nor shown; a smaller
  `-keypool` narrows the range Core widens to past index 999. Show the line before the
  first import, as item 6 shows `export.rs:1203`.
- M4 §12.1 step 6.7: with more than one `importdescriptors` call (over 1,000
  descriptors), "read `txcount` before the import and after it" does not say before the
  first and after the last call. Say so.
- M5 §12.1 "What each field accepts": the digest is validated "once its spaces are
  removed" but `digest` = "the digest" does not say the spaces are removed in the value
  sent; sent with spaces, mr answers "this is not that engraving" for the right digest.
  Say "`digest` = the digest with its spaces removed".
- M6 §12.2 Receive step 1: no state when no `WatchDescriptor` matches member (0, 0)
  (a slot 0 the row check or a slot refusal leaves out). Give one: "No receive member:
  mr's export lists no member (0, 0) for this card; this version cannot hand out
  another."

## Checked and found sound (not findings)

Card strings in either case and in spaced groups, plates in either case and either
order, `@i=` bindings, seat-check stripping then `seatcheck::parse`, and MD23-10's
amber state all behave as §12.1 says (runs above). The verdict table's cells cover
every exit-0 return of `verify` reachable without `seat_lines`/`hot_record`
(`verify.rs` L979, L983, L986); the trailer is on stderr, so stdout's last line is the
verdict. Wallet-name, `getwalletinfo` usability check, import object, range and batch
size (1,000,000 scripts / 1,000 per descriptor) match mr. Re-minted card (MD23-6) and
second restore (no re-import, `load_on_startup` false then `loadwallet`) are correct
apart from C1. Verify passes on the card alone with no keys; export then refuses the
missing seats, so the Checked text is never reached without keys.

## Design concern (ungraded)

A set with an addendum card is watched only through its main card this round (the
address and export panels say "this set may have addenda"); funds at addendum members
are absent from the balance with no screen text beyond mr's line. Fold J is out of
scope, so this is noted only.
