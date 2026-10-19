# UI spec draft 23, review r4 fold: record

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r4-fold.md`. Branch
`spec/ui-create-restore`, base dddfc90, fold commit 992f728. Reviews folded:
`ui-spec-d23-r4-create.md` (0C/1I/3M/0N), `ui-spec-d23-r4-restore.md` (0C/2I/3M/0N),
`ui-spec-d23-r4-send.md` (0C/1I/4M/1N). Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| create I-1 (stale step 3 key records kept after a step 1/2 change mint into another seat) | Reviewer's text verbatim as §8.3 "Key fields after a change", placed after the whole "Gating this round" paragraph (not mid-paragraph), with a one-sentence reason citing the r4 run; reviewer's journey row added (at 3) | Placement only |
| restore I1 (Reconnecting re-runs step 6 for cleared results) | Folded into the one table (Brian 2026-10-19): §4.2.1 defines "step 6's kept results" (step 5's set id and `WatchDescriptor`s used by a step 6 run this session, not cleared by a later change to steps 2-4); the table's last column for R1-R4: step 6 runs once with them, or, when there are none, no run and Reconnecting ends with the Restore step showing its own state. §12.1 gains the reviewer's added sentence (reworded to name the kept results); journey row "after 6" for amber -> edit seat checks -> restart | Reviewer's item 3/4 prose replaced by the table column plus a short item 3 that points to it ("as the table's last column says") |
| restore I2 (-28 warm-up after a restart lands in Node error) | Table row R2: -28 on any call starts Reconnecting; during Reconnecting it is check 2a (Starting); §12.1 "after 6" row names -28. Live run: right after a restart, `getwalletinfo` on N gave -28 "Loading banlist…" (HTTP 500) | none |
| send I-1 (no build action; edited fields can save a stale PSBT) | Reviewer's "Build" text verbatim in §12.3 after the Pay-to own-address sentence; added: Core replies to these calls go through the table, and after a refusal or error the fields are editable and Build stays enabled; "Not built" now tied to row R9; journey row (Review, corrects Pay to) | The two added clauses: the reviewer's text made the fields read-only while building but did not say when they unlock on failure |
| Brian's one-table ruling | §4.2.1 "Replies after Connect": rows R1 HTTP 401, R2 -28, R3 -18, R4 no reply, R5 -4 "Wallet already loading." (`loadwallet`), R6 -35 (`loadwallet`), R7 -4 "Wallet is currently rescanning…" (`importdescriptors`, `rescanblockchain`, Rescan), R8/R9/R10 any other JSON-RPC error or non-JSON-RPC body, split by call (step 6 and Rescan: Core refused; `walletcreatefundedpsbt`: Not built; every other call: Node error), R11 success. Columns: calls, action, screen and text, step 5/6 results. Deleted prose: the Reconnecting trigger sentence, items 3/4's step-6 conditions, "A call that gets HTTP 401, -18 or no reply while Reconnecting runs…", the -4/-35 sentences of "One step 6 run at a time", check 10's "(error -18: Reconnecting…)", the Node error paragraph's after-Connect scope (now "At Connect … checks 2a to 9"), §12.1's "Core errors" body (now a pointer), §12.3's generic "Bitcoin Core refusing". Journey rows in §12.1 (Retry/Rescan while scanning, restart, stop, new amber row) and §12.3 (restart) point at the table | R10 is a decision the table forced: before, an error from §12.2's calls or §12.3's calls other than `walletcreatefundedpsbt` had no state (r4 send M-1). I gave them the existing catch-all, Node error, not the reviewer's Minor wording (Not built), so as not to fold a Minor; recorded in the FOLLOWUPS line for send M-1. Correction made while verifying: `rescanblockchain`'s abort text is "Rescan aborted." (`transactions.cpp` L907), not "Rescan aborted by user." (`importdescriptors` only, `backup.cpp` L413); R8 names both |

## Core checks run

Bitcoin Core 31.1 via `ci/regtest/get-core.sh /scratch/code/shibboleth/core-r4fold`
(sha256 OK), regtest, raw HTTP with the cookie (curl) and `bitcoin-cli`, 3000 blocks,
a 36-descriptor `wsh(multi(1,…))` watch wallet, range 0..999, `load_on_startup` false:

- Right after a restart: `getwalletinfo` on N -> -28 "Loading banlist…" (HTTP 500); also seen on `getnetworkinfo` at first start.
- `getwalletinfo` on a not-loaded wallet -> -18 "Requested wallet does not exist or is not loaded" (HTTP 500), before and after a restart.
- After `stop`: no reply (curl exit 7), `.cookie` gone; after restart the old cookie -> HTTP 401.
- Concurrent `loadwallet`: second -> -4 "Wallet already loading.", `getwalletinfo` meanwhile -18; first ended after 1,376 ms; then `loadwallet` -> -35 "Wallet \"w\" is already loaded.".
- `rescanblockchain` while `importdescriptors` scanned -> -4 "Wallet is currently rescanning. Abort existing rescan or wait.". A second `importdescriptors` during the import did not error (it waited and succeeded), so R7 is named for both calls on the source (`backup.cpp` L368), not on this run.
- `getreceivedbyaddress` on a bad address -> -5 "Invalid Bitcoin address" (an R10 case).
- `abortrescan` did not land inside a scan in time (scans too short); the -1 texts are cited from v31.1 source only.
- Source lines re-read at v31.1: `rpc/server.cpp` L485-489, `rpc/protocol.h` L80, `wallet/wallet.cpp` L368, `wallet/rpc/wallet.cpp` L261, `wallet/rpc/backup.cpp` L368, L413, `wallet/rpc/transactions.cpp` L856, L907, `httprpc.cpp` L115, L131, `rpc/request.cpp` L104-107.

Core directory and datadirs removed afterwards.

## Other machine checks

Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`) at 992f728:
`mr citations: 53, misses: 0`, `rpc misses: 0`. `git diff --check` clean.

## Minors and Nits

Not fixed: FOLLOWUPS `ui-spec-d23-r4-deferred-minors` (status `deferred-minor`, owning
phase "GUI plan update (create/restore)"), one line each: create M-1..M-3; restore
M1..M3; send M-1..M-4, N-1.

Re-grade note for the next review: the fold touched text of r4 send M-1 (now Node
error via row R10), r4 send M-3 (Give-up text moved, unchanged), r2/r4 restore M3
(Reconnecting text rewritten, 5a unchanged).

## STOPs

None.

## Not covered

- Signet itself not run (regtest only); Core 26 to 30 not run.
- The give-up's 10 minutes count while check 2a reports Starting; a node whose warm-up exceeds 10 minutes reaches the give-up (Retry restarts it). Not decided further.
- An input change while a step 6 run is in progress (and "Watch this setup" for a new card while an old run is in progress; "One step 6 run at a time" disables only Retry and Try again): pre-existing, not in r4's findings.
- The r4 design concerns (create: no tie from "before the first deposit" to Receive; restore: digest typed with spaces; send: effective sat/vB not shown) are ungraded and not folded.
- No re-review of this fold.
