r1-create-balance-send: 0C/0I/9M/4N

# UI spec draft 24, review r1, slice create-balance-send (§8.3, §8.4, §12.2, §12.3, MD24-3, 5, 8, 10)

Reviewer: Opus, medium. Read-only on `spec/ui-d24-simplify` at c050398 (base 54d35b3c).
Nothing built (no target dir made). mr runs used the installed `mr 0.1.0-dev (922027fe)`
(= mr master); Core facts checked against `/scratch/code/bitcoin` at tag v31.1. No node
was run: the RPC shapes this slice uses are unchanged from draft 23, where the send and
restore reviewers ran them on Core 31.1 (d23 r1-r6 send, r1-r3 restore).

## Answer to the one question

For this slice, yes: a Sonnet implementer can build Create, Balance, Receive and Send
from draft 24 without a judgement that could give a wrong address, a wrong balance, a
PSBT that spends from the wrong member, change outside the wallet, or an overpayment.
The S1 rewrite of §12.2/§12.3 is consistent with §4.2.1's jobs table and §12.1's E
rows. What is left are fail-closed gaps and undecided cells with no wrong result
(Minors below). No dangling poll, Reconnecting, Rescan, amber-state or 60-second
refresh text remains in the slice. The "60 seconds" at §12.2 is the clipboard rule,
and "amber" in §8.3/§12.2 is a colour, not the removed state.

## Create-input table

| Call | Spec gives | Real thing | Verdict |
|---|---|---|---|
| `mr create` (§8.3 example) | owner-heir, `none`, REC0/REC1, roles `creator`/`heir1`, seat map `B,P`, tip 324,700 / 1,790,985,704 | run at 922027fe: exit 0, set id `c28a084c0fcb06a1`, digest `7cd98b1f15bf0b1b`, the card string as printed | ok |
| `mr create` without keys (path line) | keys empty | exit 1, `mr: create needs a key for every seat: … typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'; \`mr\` never generates a seed` | ok |
| step 4's amber lines | stdout lines beginning `seat ` containing `typed, not checked against a seed` | both seats print one | ok |
| step 5's slice | from the first `kit ` line up to `closing checklist:` | first `kit ` line is `kit creator (creator):`; `closing checklist:` present | ok |
| `CreateRequest` "all 71 fields" | §8.3 lists | 71 `pub` fields in `crates/mr-codec/src/app/request.rs`; every one named in §8.3 (four as consents) | ok (machine-checked) |
| `getblockchaininfo` (Mint, Receive, Build tips) | `blocks`, `mediantime` | as mr's own `SPEND_LINE_HOW` asks | ok |
| `getwalletinfo`, `listunspent` (minconf 0 / 1), `getbalances` | `scanning`, `parent_descs`, `confirmations`, `mine.trusted`/`untrusted_pending` | `parent_descs` is `ToNormalizedString` (`src/wallet/rpc/util.cpp` v31.1 L115-125); measured to match export checksums in d23 r2/r3 | ok |
| `deriveaddresses` + `getreceivedbyaddress` (Receive, change) | R at `[i,i]`; minconf 0 | IsMine required, else -4 "Address not found in wallet" (`src/wallet/rpc/coins.cpp`); i ≤ 999 is inside the imported range | ok |
| `validateaddress`, `getaddressinfo` | Pay to's text | -5 for a non-decoding address at `addresses.cpp` L430-438 (checked) | ok |
| `walletcreatefundedpsbt` | named args, `fee_rate` string with 3 decimals, amounts as 8-decimal strings | `AmountFromValue` `src/rpc/util.cpp` L98-107 and `fee_rate` decimals 3 at `spend.cpp` L224 (checked); `override_min_fee` is set, so the 1 sat/vB floor is Refugium's own | ok |
| `decodepsbt` | the result's `psbt` | as given | ok |
| testnet/signet prefixes | `chainparams.cpp` L274-280, L387-393, L536-542 | `tb`, 111, 196 at each (checked) | ok |

## Case tables (summary)

- **What Balance shows** (8 items) against the states (not Synced / no kept results /
  5a rescan / other run part / run ended non-Watching / read found scanning / read R10
  / no read yet / amounts). Each state reaches exactly one item, in order. During a
  run, kept results exist (E5), so item 2 never hides item 3 or 4. Item 1's "a
  check's" does not literally cover Node error or Not connected (N-2), but kept
  results are cleared in both cases, so the outcome is still decided.
- **Reads**: a Balance read, a Receive read and a Build each have one start condition
  and one disabled text. A Receive read's condition wording differs from its
  parenthesis (N-1). The stricter reading, "Balance showing amounts", is decided by
  the paragraph's first sentence.
- **Send fields × Build**: every refusal stops at one place. The new d24 check ("sum
  to less than Amount") covers a typed Amount but not "Send everything" with no
  confirmed outputs left (M-6).
- **Rows E1/E18/E24/E25/E26/E33 × Create/Balance/Receive/Send**: each cell has one
  outcome, with two exceptions. An unsaved PSBT under E1/E25 is undecided (M-8), and
  R10 on a second Mint while a card is shown is undecided (N-4).

## Journey walk, divergences

- Create: the holder sits on step 3 with the node not Synced. They press Retry from
  the status bar and stay on step 3, and the path line never re-runs (M-3).
- Create: the node stalls mid-session and the holder later mints. Mint's tip is not
  checked for age (M-4). I measured that the card does not depend on the tip (same
  set id and digest at heights 324,700, 324,701, 324,760, 324,850 and 330,000), so
  only the kit notes' texts and dates move.
- Balance: the app is left open overnight (an hours-long rescan invites this). "Read
  at 14:05" does not say which day (M-2).
- Send: Balance was read hours ago and Send shows those sums with no age (M-1).
  Build re-reads, and Review shows the real inputs' count and sum, so no PSBT is
  wrong.
- Send: Pay to is pasted with a trailing newline or space (M-7).
- Send: a PSBT is built and not saved, then the holder types in Restore step 2 (E1)
  or presses Connect (E25) (M-8).
- Restart of Core while Send is open: the new cookie is read before each request, so
  the first wallet call (`getaddressinfo` on N) gets -18, which is R3 and gives Node
  not reachable U6. This is as the journey row says.

## Advice lens

- "Press Refresh to read this setup's amounts.", "Press Refresh when it has
  finished.", "Before you give it to a second payer, press Refresh…" and "keep
  Refugium open": each, followed literally, reaches an enabled control and gives the
  stated outcome.
- "Mint waits for … a synced node (Node: <state>)." leads to the Node screen's Retry.
  Followed while on step 3, the path line is left stale (M-3).
- "Open step 6 to go on." (Balance item 5) is outside this slice for Wallet unusable;
  the node-restore slice owns it.

## Deferred minors re-graded (`[d24]`, this slice)

None is now C or I. r1 create M-1, M-4, M-5; r2 create M-1, M-2, M-3, N-1; r3 create
M-1, M-3; r4 create M-1, M-2; r2 send M-2 (§4.2.1 L731 "for the quorum path only"
still stands); r3 send M-3 (still true: §12.3 Build derives the change address
before checking "Send everything"), N-1; r6 send M-2: each stays Minor or Nit, and
each still fails closed.

## MD24 grades

- MD24-3 (ruled (a)): implemented faithfully (§12.1 "One setup per session", §8.3).
- MD24-5 (ruled (a)): implemented faithfully (§12.2 Reads, Receive).
- MD24-8 (a): sound. Every path is `m/270028'/1'/<j>'` whatever the tip (re-run
  above). See M-3 for when the line re-runs.
- MD24-10 (a): sound. Build re-checks Amount against its own `listunspent`, and
  Review shows the real inputs. See M-1 for the age of the From sums.

## Minor

- M-1 [d24] §12.3: From shows the confirmed sums of Balance's latest read with no read
  time. Add under From: "Confirmed sums as Bitcoin Core gave them at <hh:mm>
  (Balance). Build reads them again."
- M-2 [d24] §12.2 "Read from Bitcoin Core at <hh:mm>": no date. Under S1 a session can
  span days. Show "<yyyy-mm-dd> <hh:mm>" when the read was not today.
- M-3 [d24] §8.3 "The path for each seat": it runs "when step 3 opens, and again after
  any change to steps 1 or 2". A Retry that gives Synced while step 3 is open leaves
  "shows once your node is synced (Node: Synced)". Add "and when the node state
  becomes Synced while step 3 is open".
- M-4 [pre-existing] §8.3/§4.2.1: Mint's `getblockchaininfo` reply is not checked
  against check 6 or 7. Under S1, "Synced" can come from a Connect long before, and
  mr never reads the clock (`crates/mr-codec/src/tip.rs:5`). The card is unchanged
  (measured above), and only the kit notes' dated texts are affected. Unusual
  conditions: the node stalls mid-session, and the holder mints without
  reconnecting.
- M-5 [d24] §8.3 "Consents at step 4": "the tick re-runs `api::create`" does not say
  whether the tick is a Mint job (fresh tip, disabled while a job runs) or a bare call
  at the last Mint's tip. Say "the tick runs a Mint (§4.2.1) with the field set".
- M-6 [d24] §12.3 Build: with "Send everything", the new "sum to less than Amount" check
  cannot fire. When Build's `listunspent` finds no confirmed output for From, Core is
  sent `inputs` [] and amount 0 and refuses, which shows as R9. Add: "With 'Send
  everything' and no such output, Build ends with From's text 'No member has
  confirmed funds yet.'"
- M-7 [pre-existing] §12.3 Pay to: unlike Amount and Fee rate, Pay to has no trim
  rule. A pasted trailing space or newline gets "Bitcoin Core does not accept this as
  a signet address." Say "with leading and trailing spaces removed".
- M-8 [d24] §12.3/§12.1: only E18 says an unsaved PSBT is dropped. When E1 or E25
  stops Balance showing amounts, whether Review and Save stay is undecided. Add
  "rows E1 and E25" to that sentence.
- M-9 [pre-existing] §12.3 From: mr appends a slot's note to the last path part
  (`crates/mr-codec/src/app/export.rs` L2467-2480, L2533-2540), so an open-row
  member's "… any time (open: not for receiving)" is greyed with the false "No path
  of this member spends at any time". It fails closed. Unusual conditions: a
  `classic` table, and funds sent to an open row by another tool.

## Nit

- N-1 §12.2 Receive: "under the same conditions as Balance's read (Balance showing
  amounts)". Those two differ. Say "only while Balance shows amounts".
- N-2 §12.2 item 1: name Node error's text (and Not connected) too.
- N-3 §12.2 `getbalances` check: the difference can be negative. Say it is shown with
  a minus sign (amounts are otherwise unsigned, §12.3).
- N-4 §12.1 E24 for a Mint when a card is already Minted: "R10's text in place of the
  job's result" against §8.3's "only a change to steps 1 to 3 clears it". Say the
  earlier card stays.

## Design concern (ungraded)

Change from any member goes to member (0, 0)'s change chain (*pending* MD23-15), and
Review's "Change, back to this setup" does not name that member. That member's paths
and dates can differ from the From member's.
