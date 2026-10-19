r2-node-restore: 0C/0I/7M/1N

# UI spec draft 24, review r2, slice node-restore

Reviewer: Opus, medium effort or higher. Read-only on `spec/ui-d24-simplify` at 4bdd8d2
(PR #22). Base 54d35b3c. Brief: `refugium-coordinator/coordinator/briefs/gui-ui-spec-d24-r2.md`.
Scope: the whole of §4.2.1 and §12.1, MD24-1, 2, 4, 6, 7 and 9, and the r1 fold's
changes to §8.3, §12.2 and §12.3. Line numbers are `design/SPEC_ui_refugium_wallet.md`
at 4bdd8d2. Nothing was built, and no target directory was made.

## What I checked against source (Bitcoin Core tree `/scratch/code/bitcoin`, tags as named)

| Claim the slice relies on | Source | Result |
|---|---|---|
| The cookie is random on each start and written atomically | `src/rpc/request.cpp` v31.1 `GenerateAuthCookie`: 32 `GetRandBytes`, written to `.cookie.tmp`, then `RenameOver` | holds; a reader never sees a half-written cookie |
| The cookie is deleted at stop | `src/rpc/server.cpp` v31.1 L290-300 `StopRPC` -> `DeleteAuthCookie` | holds (a crash leaves the old file: see the cookie attack below) |
| Shutdown order | `src/init.cpp` v31.1 L275-277 `Interrupt` (HTTP server first), L303-306 `Shutdown` (`StopHTTPRPC`, `StopRPC` = cookie delete, `StopHTTPServer`) | new requests get 503 before the cookie goes |
| A 503 during shutdown is not a JSON-RPC body | `src/httpserver.cpp` v31.1 L283 ("Request rejected during server shutdown"), L295 (`evhttp_send_error`) | holds (U3) |
| Auth runs before warmup | `src/httprpc.cpp` v31.1 L111-131 (401) before `CRPCTable::execute`'s -28 (`src/rpc/server.cpp` L485-489) | holds: a request with an old cookie to a restarted Core is always 401 (R1) |
| A shutdown truncates `importdescriptors` with `success` true | `src/wallet/wallet.cpp` v31.1 L1823-1829 (USER_ABORT not handled), L1996-2001; `src/wallet/rpc/backup.cpp` L408-413 (`IsAbortingRescan` is false on shutdown) | holds, as the fold says |
| `abortrescan` gives -1 and is not reset before the check | `src/wallet/wallet.h` L576-577, `wallet.cpp` L1874 (reset only at scan start) | holds: R8 |
| A shutdown makes `rescanblockchain` give -1 "Rescan aborted." | `src/wallet/rpc/transactions.cpp` v31.1 L900-907 | holds: R8 |
| `signet_challenge` exists from 29.0 | `src/rpc/blockchain.cpp` v29.0 L1315, L1363-1365; absent at v28.2 | holds; `version` 290000 is 29.0.0 |
| `getwalletinfo` `txcount`, `private_keys_enabled`, `descriptors`, `scanning` (false or an object with `progress`) | `src/wallet/rpc/wallet.cpp` v31.1 L46-108; v26.0 L55-132 | hold on both |
| `createwallet` named arguments `wallet_name`, `disable_private_keys`, `blank`, `descriptors`, `load_on_startup` | `src/wallet/rpc/wallet.cpp` v31.1 L352-358 (`descriptors` "must be true") | hold |
| `rescanblockchain` with no arguments starts at 0 | `src/wallet/rpc/transactions.cpp` v31.1 L830 | holds |
| `listdescriptors` and `parent_descs` use Core's normalized form, which writes `h` | `src/wallet/scriptpubkeyman.cpp` v31.1 L1537, `src/wallet/rpc/util.cpp` L121, `src/script/descriptor.cpp` L245, L489 | Item 5's exact string compare holds because mr's export gives each descriptor in `h_form` with a recomputed checksum (`crates/mr-codec/src/app/export.rs:2546`, `export.rs:66-72`, mr master) |

Create-input table (mandatory check 1). The slice prints no `mr` command. The RPCs
it calls are `getnetworkinfo`, `getblockchaininfo`, `listwallets`, `listwalletdir`,
`loadwallet`, `createwallet`, `getwalletinfo`, `listdescriptors`, `importdescriptors`
and `rescanblockchain`. Every argument and field it names exists at v31.1, and at
v26.0 where the field is version-gated. The advice flags `-signet`, `-server`,
`-disablewallet` and `-blockfilterindex=1` are real. The cite-check script was not
re-run: the brief records it as clean on 0305470, and no citation in the slice moved
except those the fold record lists.

## r1 Importants: each fixed as the fold record says

- **I-1**: fixed. Check, Mint, Balance read, Receive read and Build each start with
  `getblockchaininfo` and checks 5 to 7 (L671-676). Failures go to row R14 and E34.
  No call is added outside the holder's job. Every (job, R14) cell has one outcome:
  Check (E34 -> E24's Check clause), Mint, Balance (§12.2 item 7), Receive, and Build
  ("fields editable again"). In the table R14 sits after R10. Their reply sets do not
  overlap (R10 needs a non-null `error`, R14 a null one), and R11 comes after R14, so
  the first match is well defined. create-balance-send M-4 (Mint's tip was not
  age-checked) is settled by this, as the fold record says.
- **I-2 (the cookie form)**: fixed, and the form is sound. I attacked it as follows:
  - *Clean stop.* The file is deleted, so the next request gets R12.
  - *Restart, on any path.* The new random cookie gives R13. If Core restarted with
    `-rpccookiefile` elsewhere, the old file is gone (R12).
  - *Crash.* The old file stays. If Core is still down, the request gets no reply
    (R4). If it restarted with a cookie, R13. If it restarted with `-rpcauth`/`-norpccookiefile`,
    the old cookie is sent and gets 401 (R1).
  - *Restart between the re-read and the request.* The old cookie gets 401, because
    auth runs before warmup (R1). Or the request gets no reply (R4).
  - *The I-2 race.* The shutdown truncates the import with `success` true, item 7's
    read is served before `Interrupt`, and the trailing cookie read comes before
    `StopRPC` deletes the cookie. In that case "scanned" is set. But Watching shows
    no amount. The only path to amounts is a Balance read, and its first request
    re-reads the cookie, which by then is gone or new (R12/R13). The request could
    also get 503 or no reply (R4). So no truncated wallet's amount can be shown.
  - *Non-restart triggers.* A second `bitcoind` on the same datadir fails its datadir
    lock before it writes a cookie. I found no non-restart trigger short of two nodes
    configured with one absolute `-rpccookiefile`, which fails closed.
  - *S1.* A file read is not a Core call, and it runs inside the holder's job, so S1
    and ruling (A) hold.
- **I-3**: fixed (L577-584, L745-747, journey L3750).
- **I-4**: fixed and consistent. The challenge display is L773-785 and the A1 note is
  L792-793. The remaining `getblocktemplate` mentions (L205 and L284 status history,
  L509-514 §4.2's v1 bullet, L782-784, L5057 fold table) all describe v1 or plan A1.
  None of them presents it as a call made this round.
- **I-5**: fixed (L575).

## Case tables (mandatory check 2)

- Checks 1-9: one outcome per check, by first failure.
- U1-U7: each reason maps to one check or row.
- R12, R13, R1-R4, R6, R8-R11, R14: first match decides, and every (row, call class)
  cell has one action.
- N1-N7: one outcome each. R14 is listed with the replies that do not change state.
- E1-E34, rows as listed: each (state, event) cell has one outcome, except that the
  display gaps under M-5 and M-7 below fail closed. M-5 of r1 (E3 after a clear) is
  still open and deferred.
- Elapsed-time display: it starts at the first long call and stops at E13, E14, E18
  or E22. E9 and E30 cannot occur after it starts, so it has no dangling state.

## Journey walk (mandatory check 3)

Every case passed:

- the node stops mid-run (R4 or R12, then E18);
- Refugium is closed mid-import (the next session gets E30, or 5a);
- Refresh during a rescan (disabled while the job runs);
- Back (E2, E8);
- a second setup (E29);
- a restart while Balance is open (R13);
- sleep or lost peers (R14);
- a second datadir (E25, then 5a).

None of them ends in a wrong address, a wrong balance, a stale amount shown as
current, or a command that fails as printed.

## Dangling text (mandatory check 4)

The only references to a poll, Reconnecting, Rescan or the 60-second refresh are in
the status history (L230, L250, L255, L267) and in §4.2's v1 "with progress", which is
r1 M-4, deferred. No removed row (R5, R7, E10 and so on) is cited as a row.

## Advice lens (mandatory check 5)

I followed each advice text literally:

- **Retry** for U1-U7. Retry runs a Connect with the Node screen's values, which
  reads the new cookie. U5 is r1 M-1, still M.
- **R14's "press <button>"**. Each job's button exists and is enabled after E34.
- **The doubt text**, and "Press Check again when it has finished". E6 exists.
- **"keep Refugium open"**. It is consistent with the close journey row; the missing
  close warning is r1 M-7.

None of them leads to a wrong card, address or binding, or to a command that fails.

## Deferred minors re-graded (mandatory check 6)

- **`[d24]` items in this slice** (r1 restore M2, M3; r2 restore M1, M5, M6; r3
  restore M1; r4 restore M1; r5 restore M2; r10 restore N1): none is now C or I. r5
  restore M2's text (R8's "-1 … after a node shutdown" for `importdescriptors`) was
  not changed by the fold. It is still inaccurate for `importdescriptors` and
  accurate for `rescanblockchain`. The truncation it describes is now caught by R13
  or R12 at the next request, so it stays M.
- **`ui-spec-d24-r1-node-restore-deferred-minors` M-1 to M-8, N-1, N-2**: the fold
  changed text only around M-5 (E18 now names R13). That makes the M-5 path more
  frequent, because every Core restart is now seen, but it still fails closed:
  Balance shows the check-again text. All stay M or N.

## MD24 grades (not settled)

MD24-1 (a), MD24-6 (a), MD24-7 (a) and MD24-9 (a) are sound as recommended, and
nothing in the fold changes that. MD24-2's choices (the start and stop rows, and the
display on §12.2) are sound. MD24-4 is ruled and implemented consistently (E29,
L3754).

## Critical

None.

## Important

None.

## Minor

- M-1 [pre-existing] At a Connect, a call after check 2 that gets no HTTP reply (Core
  stops between two of the Connect's calls) is "any other failure" (L612), so the
  state is Node error. But Node error's text template has a slot only for an HTTP
  status or an RPC error. Conditions: Core stops within the milliseconds between two
  calls of one Connect. It fails closed, with Retry.
- M-2 [pre-existing] HTTP 503 "Work queue depth exceeded" (`src/httpserver.cpp` v31.1
  L255-257) is classed as U3, "Bitcoin Core is shutting down". After a Connect it is
  R4, so E18 clears "scanned" and the next run rescans the whole chain. Conditions:
  another RPC client queues 100 or more requests, during one of Refugium's calls.
  It fails closed.
- M-3 [r1-fold] After R14 the node state stays Synced, so the status bar reads
  "Synced" beside a job's "Your node is still syncing …" or tip-old text. This is
  text only.
- M-4 [r1-fold] "The session tip is the latest tip a job read" (L771) does not say
  whether a `getblockchaininfo` that failed R14 updates it, or whether a Balance read's
  does. The read is not listed as "the tip". Only Create step 3's path line uses the
  session tip, and that line does not depend on the tip (MD24-8), so this fails
  closed.
- M-5 [pre-existing; the r1 fold extended it to R14] L662 says that in none of the
  states of R8 to R10 and R12 to R14 is "any amount shown". But after R9, R10 or R14
  on a Receive read or a Build, Balance's earlier read still shows its amounts, and
  Send's From list still shows its sums (§12.2, §12.3). Say "in place of that job's
  result" for R9, R10 and R14.
- M-6 [r1-fold] Balance's line "Read from Bitcoin Core at <hh:mm>, block <blocks>"
  (L3790) has no date. Conditions: Refugium is left open for more than a day, and the
  holder reads the time as today's and ignores the block number.
- M-7 [d24; the r1 fold extended it to R14] Mint pressed again on a Minted card,
  followed by R10 or R14, puts the error "in place of that job's result" (E24, E34).
  The spec does not decide whether the earlier, unsaved Minted card stays: §8.3's
  "stays on screen through every node state change" names neither row. A
  deterministic re-mint recovers the card. Conditions: re-pressing Mint after Minted,
  and the node falling behind in between.

## Nit

- N-1 [r1-fold] The signet-challenge line comes "from the latest Connect's
  `getblockchaininfo` reply once that Connect has passed check 5". What the Node
  screen shows when the latest Connect did not pass check 5 is not stated (blank is
  implied).

## Design concern (ungraded)

- Under ruling (B), R13 now makes every Core restart, even of a fully scanned wallet,
  cost a whole-chain rescan (hours without `-blockfilterindex=1`).
