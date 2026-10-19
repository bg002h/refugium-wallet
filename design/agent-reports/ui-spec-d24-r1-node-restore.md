r1-node-restore: 0C/5I/8M/2N

# UI spec draft 24, review r1, slice node-restore

Reviewer: Opus, medium effort, read-only. Worktree `rw-spec-d24` at c050398
(`spec/ui-d24-simplify`), base 54d35b3c. Scope: §4.2.1, §12.1, MD24-1, 2, 4, 6,
7, 9, and §12.2 text only where §12.1 depends on it.

## What I ran (machine-checked here, not re-derived by hand)

- Core 31.1 regtest (`/nix/store/...-bitcoind-31.1`) and Core 26.0 regtest
  (`.tmp/core-releases/26.0`): imported mr's own export descriptors (one `wsh`
  from `cli_tests__m12_golden__export_oh_history.snap`, one `tr` from the
  snapshots) into a blank watch-only wallet made with item 3's named arguments,
  using item 6's import object. On both versions `listdescriptors`' `desc` equals
  mr's printed descriptor byte for byte (checksum included), and a received
  output's `parent_descs` holds the exact string. So item 5's "missing" test and
  §12.2's `parent_descs` match are sound at the 26.0 floor and at 31.1.
- Core 26.0 `getblockchaininfo` has `time` (check 7 works at the floor) and has
  no `signet_challenge` (see I-4).
- Core v31.1 source (`/scratch/code/bitcoin`, tag v31.1):
  `src/wallet/wallet.cpp` L1824 (TODO: `RescanFromTime` ignores `USER_ABORT`),
  L1999-2001 (a shutdown ends a scan as `USER_ABORT`), `src/wallet/rpc/backup.cpp`
  L409-413 (only `IsAbortingRescan` gives -1), `src/httpserver.cpp` L446-455
  (new requests are refused only once `InterruptHTTPServer` runs).
- Settled and not re-checked: the cite-check (53 mr cites, 0 misses, at mr
  94757414 as §4.1.1 L409 pins); the RPC names.

## Important

### I-1 [d24] Nothing re-checks sync or tip age after a Connect, so amounts at a stale tip show as current

Where: §4.2.1 L686-688 ("No other event changes the node state ... nothing
changes it between jobs") and L707-712 (the tip a Check, Mint, Receive read or
Build uses is whatever `getblockchaininfo` returns). §12.2 "Reads" (Balance read:
`getwalletinfo`, `listunspent`, `getbalances`, with no tip read).

Scenario: the holder connects (Synced), leaves Refugium open, and the laptop
sleeps overnight, or the node loses its peers. On wake they press Balance's
Refresh before Core has caught up. The state is still Synced (only a Connect
re-runs checks 6 and 7). Balance shows amounts as of a tip hours old, under
"Read from Bitcoin Core at <now>", so a payment confirmed overnight is missing
and nothing on screen says so. Receive's `getreceivedbyaddress` scan works from
the same stale view, so it can hand out an index that has already been paid.
Restore's Check passes a stale tip to `api::export`. Draft 23's periodic reads
covered part of this. S1 removed them, and nothing moved checks 6 and 7 into the
jobs. This is the brief's "stale amount presented as current". Not grading down:
no unusual condition is needed (sleep or lost peers is ordinary).

Fix text (§4.2.1, after the jobs table): "Every job other than a Connect and a
Run begins with `getblockchaininfo` (a Balance read gains it as its first call),
and applies checks 5, 6 and 7 to its reply. When one fails, the job ends with no
result. The node state stays Synced, nothing is cleared, and the job's screen
shows that check's text in place of its result, its own button (Check, Mint,
Refresh, Build PSBT) enabled again (as row R10). Under Balance's amounts the line
reads 'Read from Bitcoin Core at <hh:mm>, block <blocks>.'" Add the matching E24
clause in §12.1 and a row in "Journey decisions" ("after 6 | computer slept, then
Refresh | refusal | check 6 or 7's text; Refresh again once caught up").

### I-2 [d24] A Core restart that no reply shows keeps "scanned", so a half-scanned wallet can reach Watching and show amounts

Where: §12.1 session fact "scanned" (L3614-3615; cleared only by an import
start, E18 and E25), §4.2.1 "Any doubt means rescan" (L667-672), and the journey
row at L3671.

Facts: at v31.1, a node shutdown ends `importdescriptors`' scan as `USER_ABORT`.
`RescanFromTime` ignores that, so the call returns `success` true for every
entry (wallet.cpp L1824, L1999-2001; backup.cpp L409-413; deferred r5 restore
M2). The shutdown flag is set before `InterruptHTTPServer` starts refusing
requests (httpserver.cpp L446-455), so item 7's `getwalletinfo`, sent at once,
can still be served. The txcount does not rise, E13 sets "scanned", and step 6
shows Watching.
- If N then loads on the restarted Core (the holder's `wallet=` line or
  `loadwallet N true`), the next Balance read succeeds: Refugium re-reads the new
  cookie before each request, so there is no 401 and no -18. Balance then shows
  the partial scan's amounts. That is a wrong balance.
- In the ordinary case (no autoload), any restart Refugium does not see keeps
  "scanned". The next job may be a Check, whose only Core call is a non-wallet
  `getblockchaininfo`, which succeeds. "Watch this setup" then loads N and gives
  5b Watching with no rescan. L3671's journey row says this path rescans; it does
  not. (Here the data is complete through `loadwallet`'s catch-up, so this half
  is a text defect only.)

The amounts path needs three unusual conditions: (1) Core stops during the
import's scan; (2) the scan ends before the HTTP server refuses requests and
before item 7's read arrives; (3) N loads at Core's start by the holder's own
setting. RULES say a wrong result stays C or I however rare. I grade it I
because the rule is to stop at the first restart Refugium can see.

Fix text (§4.2.1): "At a Connect, after check 9, Refugium reads `uptime` and
records Core's start as this computer's monotonic time minus `uptime`. Every
later job's first call is `uptime`. When it gives a start more than 5 seconds
later than the recorded one, Core has restarted since the Connect: row R13, 'as
R12', Node not reachable, reason U7 'Bitcoin Core has restarted since Refugium
connected', with E18's clearing. Item 7's final read is followed by `uptime`
before row E13 sets 'scanned'." Then L3671 holds as written.

### I-3 [pre-existing] Which port and cookie file a job uses after a Connect is undecided

Where: §4.2.1 Node screen (L559-567), Connect (L569-574: a Connect uses "the
Node screen's values"), and L620-622 ("reads the cookie file again before every
request"). No text says which values the non-Connect jobs use. Editing Port or
Cookie file without pressing Connect is not an event in N1-N7 or E1-E33. (E2
disables those fields only while a job runs.)

Scenario: Synced on 38332 and Watching. The holder edits Port to a second node's
port and does not press Connect, then opens Balance. If the implementer reads
the fields, the read goes to the other node with no checks and no E25 clearing.
On that node an N from an earlier session (possibly half-scanned) is loaded, and
its amounts show as this setup's. That is a wrong balance and doubt reaching
amounts without the rescan. If the implementer uses the Connect's values, it is
safe. A Sonnet implementer has to choose.

Fix text: "Every job other than a Connect uses the port and cookie-file path of
the latest Connect that gave Synced. Editing a Node screen field changes nothing
until Connect is pressed (row E25). While a field differs from those values, the
Node screen says 'Not used until you press Connect.'"

### I-4 [d24] `getblocktemplate` on Core 26.0 to 28.x belongs to no job

Where: §4.2.1 L713-715 (the `signet_challenge` "is shown on the Node screen";
`getblocktemplate` on 26.0 to 28.x) against L645-650 ("Every call ... belongs to
exactly one job"; Connect = "checks 1 to 9"). Core 26.0's `getblockchaininfo`
has no `signet_challenge` (run, above), so on 26 to 28 the value needs a call
that no job lists. The order, the error mapping and the effect of a failure are
also undecided.

Fix text (simplest): "On Core 29.0 and later the Node screen shows
`getblockchaininfo`'s `signet_challenge`. On Core 26.0 to 28.x it shows 'Signet
challenge: not shown for Core before 29.0', and no call is made." Or add it to
the Connect as check 9a, with "a failure shows 'unknown' and changes no state".

### I-5 [pre-existing] The cookie-file default when no cookie exists yet is undecided

Where: Node screen, Cookie file: "default the first that exists of ...". When
Refugium starts before Core (an ordinary order), none exists. Neither the field's
value nor whether the default is resolved again at a later Connect is decided. An
empty or stale path makes U1's "Press Retry when Bitcoin Core is running" fail
after the holder starts Core. Likelihood: it fails closed, but it needs only one
ordinary choice, so it is not Minor.

Fix text: "When none exists, the default is the first path of the list for this
system (Windows: the `%APPDATA%` path when the directory `%APPDATA%\Bitcoin`
exists, otherwise the `%LOCALAPPDATA%` path). Until the holder edits the field,
every Connect resolves the default again."

## Minor

- M-1 [d24] U5 + "Press Retry when Bitcoin Core is running": Core is running and
  refuses the cookie (cookie of another datadir, or a Port that does not match),
  so Retry cannot help. Conditions: two nodes or datadirs; mismatched fields.
- M-2 [d24] U1 tells a holder whose cookie exists but cannot be read
  (permissions: Core runs as another OS user, cookie owner-only) that Core
  "writes it when it starts". Conditions: Core under another user; holder not in
  its group.
- M-3 [pre-existing] Wallet unusable's "rename or unload it": unloading does not
  help, because item 3 reloads N from `listwalletdir`. The text also names no next
  step (press Check, then "Watch this setup"). Conditions: a hand-made wallet
  with N's name that holds keys; the holder picks "unload".
- M-4 [pre-existing, now contradicted] §4.2 L529-530 "Import and rescan show
  progress" and L534 "rescan in progress (with progress)" contradict MD24-2's
  ruling, and "Where this differs from plan A1" does not list it.
- M-5 [d24] After E18 or E25 clears the results, E3 has step 6 show "the latest
  run's state", which can be Watching with Continue, while §12.2 shows the
  check-again text. Say that step 6 shows "Watch this setup", disabled, as E1.
- M-6 [d24] R3/U6 says "it has restarted" also when another client unloaded N.
  The text only.
- M-7 [d24] The journey row "closes Refugium during the import or the rescan" is
  class "warning", but no warning at close is decided (the elapsed display's
  "keep Refugium open" is the only text).
- M-8 [d24] The elapsed display's "monotonic clock" may stop while the system is
  suspended (Linux `CLOCK_MONOTONIC`), so it under-reports. Name a boot-time
  clock, or accept this.

Deferred minors re-graded (`[d24]` items in this slice: r1 restore M2, M3; r2
restore M1, M5, M6; r3 restore M1; r4 restore M1; r5 restore M2; r10 restore N1):
none is now C or I. r5 restore M2 is confirmed against the v31.1 source cited
above. On its own it stays M, because item 7's read after the import catches an
ordinary shutdown (R4). Its race variant is folded into I-2.

## Nit

- N-1 [d24] L708 cites §4.2 "Amounts and dates are never invented"; that
  sentence is in §10.2 (L3252).
- N-2 [pre-existing] Check 6's `headers` equals `blocks` can fail for a moment
  while a new block arrives. Retry fixes it.

## Checked and found sound (no finding)

The checks table order (a 401 during warmup reaches check 3 as U5); one outcome
per cell in N1-N7 and in R1-R12 by first match. E1-E33: each (state, event) cell
has one outcome (except M-5). There are no references to R5, R7, E10 or other
removed rows, or to poll, Reconnecting, Rescan, the amber state or the 60-second
refresh, except M-4.

On the brief's first question: with no unobserved restart, a node failure or an
app restart cannot leave a half-imported wallet shown as complete. A new session
starts without "scanned", so it rescans at 5a. A failure mid-run clears through
E18, and an `abortrescan` gives Core refused through R8. The restart that no
reply shows is I-2.

MD24-1 (a), MD24-6 (a), MD24-7 (a) and MD24-9 (a) are sound as recommended.
MD24-2's choices (from the first long call to the run's end, also shown on
§12.2/§12.3) are sound.

## Design concerns (ungraded)

- An idle press of Connect on a healthy node clears "scanned", so the next run
  rescans the whole chain (hours) without a word of warning first.
- A Core call that never returns (bitcoind hung or SIGSTOPped) holds the only job
  slot. With no read timeout and no cancel, closing Refugium is the only way out.
