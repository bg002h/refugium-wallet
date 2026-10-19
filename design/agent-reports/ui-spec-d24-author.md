# UI spec draft 24, author record (S1 to S3)

Author: Opus, high effort (Brian approved Opus high and rulings S1 to S3,
2026-10-19). Brief: `refugium-coordinator/coordinator/briefs/gui-ui-spec-d24-author.md`.
Branch `spec/ui-d24-simplify` from `origin/main` 54d35b3.

| Commit | What |
|---|---|
| 60a028b | start: spec text from `origin/plan/ui-create-restore` (c0a3b19; errata folded at ceb7fe8) |
| 615f8fc | the draft 24 rewrite |
| (this) | this record |

Draft PR: bg002h/refugium-wallet #22. Not yet reviewed.

## 1. Rulings applied, and where

| Ruling | Contradicts draft 23 text? | Where draft 24 applies it |
|---|---|---|
| S1 no background watching | yes: check 10's 2-second poll, item 5's 2-second Scanning re-read, item 6's 2-second progress poll, R5's 2-second retry, check 2a's and (PMD-7m) checks 6 and 7's 5-second re-runs, Reconnecting and its 5-second re-runs, the 10-minute Give-up, §12.2's 60-second refresh, Pay to's `validateaddress` on focus loss. All deleted, not kept "for later" | §4.2.1 "No background watching", checks table (every state "Press Retry"), "Node not reachable" with reasons U1 to U6, "Replies after Connect" R1 to R4 and R12, node states table N1 to N7; §12.1 item 5 (Scanning ends the run), item 6 (no progress), rows E18, E25, E30; §12.2 reads on open and Refresh only, "Read from Bitcoin Core at <hh:mm>"; §12.3 Build is Send's only Core call. PMD-7m (a Brian ruling: checks 6 and 7 re-run by themselves) is superseded by S1 |
| S2 automatic rescan on doubt | yes: item 5a's "Watching, earlier scan" amber state and §12.2's Rescan button | §12.1 item 5a (not "scanned": `rescanblockchain` + item 7, by itself), the doubt text, row E11; Rescan button, row E15 and every Rescan clause deleted; §12.2 precedence item 3 (doubt text in place of amounts while it runs) |
| S3 one wallet per session | yes: per-wallet-N facts ("N scanned", "N import unfinished") and the second-set journey | §12.1 "One setup per session", session facts ("the session's setup", "scanned"), rows E5 and E29, journeys; MD24-3, MD24-4, MD24-6 |
| (A) one Core job at a time | no: it stays | §4.2.1 jobs table: every Core call now belongs to one of 7 jobs (Connect, Check, Run, Mint, Balance read, Receive read, Build); while one runs every job-starting input and Restore's fields are disabled |
| (B) any doubt means rescan | no: it stays | §4.2.1 "Any doubt means rescan"; rows E18 and E25 clear "scanned" and steps 5 and 6's results; the next run rescans by itself (S2) |

## 2. Removed ids, new ids, renamed items

- **Run table rows removed:** E10 (5a's amber wait for Rescan; S2), E15 (Rescan; S2),
  E16 (Reconnecting passes; S1), E17 (Give-up; S1), E19 (R5's retry; S1, MD24-7),
  E21 (R7's wait; S1, MD24-7), E27 (R0's dropped reply; nothing is ever in flight
  outside its job), E28 (Give-up's Retry; S1).
- **Run table rows kept** (same id, text rewritten to S1 to S3): E1 to E9, E11 (now
  every "not scanned" case: item 5a), E12 (now item 5b), E13, E14, E18 (now "Node not
  reachable"), E20, E22, E23, E24 (now R10 only, every non-run job), E25, E26.
- **Run table rows new:** E29 (a Check ends with a set id other than the session's
  setup: Watch disabled, S3), E30 (item 5 finds `scanning`: the run ends in
  Scanning, with "Check again"), E33 (R9 to Build: Not built; split from E24 so each
  row has one outcome).
- **Replies rows removed:** R0 (late replies; no call is in flight outside its job),
  R5 ("Wallet already loading." now in R8), R7 ("currently rescanning" now in R8).
  **Kept:** R1 to R4 (now Node not reachable), R6, R8, R9, R10 (now ends its job; no
  Node error state after a Connect), R11. **New:** R12 (cookie unreadable before a
  request).
- **Checks removed:** check 10 (Balance's read does its `getwalletinfo` test).
- **States removed:** Reconnecting; Give-up; "Watching, earlier scan"; after-Connect
  Node error (R10's); the separate Connect states Cookie unreadable, Not reachable,
  Starting and Wrong credentials (each is now Node not reachable with reason U1, U2
  or U3, U4, U5: MD24-1). **New states:** Node not reachable, Not connected, step 6's
  Scanning as a run's end.
- **Facts removed:** "N import unfinished"; per-wallet scoping of "N scanned".
  **New:** the session's setup; "scanned" (one for the session).
- **Items renamed:** step 6 item 5a = not scanned, rescan by itself (draft 23's 5b
  behaviour extended to 5a's case); item 5b = scanned, Watching (draft 23's 5c).
- **New ids:** N1 to N7 (node states table), U1 to U6 (Node not reachable reasons),
  MD24-1 to MD24-10.
- **Counts:** run table 28 rows to 23; replies table 12 rows to 10; timers 9 to 0
  (2 s x4, 5 s x3, 60 s, 10 min).

## 3. Errata D23-E0 to D23-E13

The brief names E0 to E11; E12 and E13 (from the plan's r2 fold) are in the same
block, so all fourteen are dispositioned. No `[D23-En]` mark remains in the body.

| Erratum | Disposition |
|---|---|
| E0 cookie sign-in only | folded: §4.2.1 Sign in with row, with Brian's words; check 1's text is reason U1; the Give-up part is moot (S1) |
| E1 no sibling list | folded: §8.3 step 2 row, with PMD-2's reason |
| E2 Print disabled, close question counts only Save | folded: §8.3 Minted, with PMD-3's reason |
| E3 Windows `%APPDATA%` first | folded: §4.2.1 Cookie file row, with its reason |
| E4 empty values dropped | folded: §12.1 "What each field accepts", with its reason |
| E5 HTTP 503 non-JSON body is R4 | folded: R4 and reason U3 (and check 2 at a Connect) |
| E6 item 6's poll replies ignored | **moot (S1)**: no poll exists |
| E7 amounts only while Watching | folded: §12.2 "What Balance shows" (the latest run ended at Watching) |
| E8 no amounts while a Rescan runs | folded and generalised: no Rescan exists (S2); no amounts while any part of a run is in progress (§12.2 items 3 and 4) |
| E9 missing plate is verify's refusal | folded: §12.1 step 5 examples and the step 3 journey |
| E10 `kit-notes.txt` default | folded: §8.3 Minted |
| E11 5b's first rescan shows item 6's poll | **moot (S1)**: no poll; item 5a's rescan shows the doubt text |
| E12 Rescan's end refreshes Balance | generalised: no Rescan or timer exists; §12.2 "No amount read before the latest run reached Watching is ever shown" |
| E13 Receive follows Balance | folded: §12.2 Receive's first paragraph |

## 4. Must-decide (draft 24)

| Item | Decided as | Brian? |
|---|---|---|
| MD24-1 Node not reachable at a Connect (checks 1, 2, 2a, 3) | (a) the one state, with a reason line | no |
| MD24-2 Progress during a long import or rescan | (a) none: every 2-second read goes | **yes** (hours with no percentage) |
| MD24-3 S3 and Create | (a) S3 binds the watch wallet only; Create mints freely | **yes** (the ruling's words say "restores or creates at most one setup") |
| MD24-4 Opening another setup | (a) close Refugium and open it again; no Start over control | no (the brief asked for the smallest safe one, decided) |
| MD24-5 When Balance and Receive read | (a) on open and on Refresh, never by itself | **yes** (S1 names only "a Refresh") |
| MD24-6 When the session's setup is fixed | (a) when the first run passes item 4 | no |
| MD24-7 Core's busy replies | (a) -4 loading and -4 rescanning join R8 (Retry); item 5's `scanning` ends the run | no |
| MD24-8 The tip for Create | (a) path line at the session tip, no call; Mint is a job reading the tip | no |
| MD24-9 R10 after a Connect | (a) ends its job, error in place, its button enabled again | no |
| MD24-10 Send's sums | (a) from Balance's latest read; Build re-checks; Pay to checked by Build only | no |

## 5. Plan-review findings and open d23 deferred minors against draft 24

"Removed" means the spec text the finding was about is gone; "still applies" means
the plan re-fold still owes it (the spec text it relies on survives, sometimes
renamed). "Folded" means draft 24's errata fold settles the spec side.

### Importants, plan reviews r1 to r3

| Finding | Draft 24 |
|---|---|
| r1 build I1 pin bump breaks `wizard_texts` | still applies |
| r1 build I2 phase-close filter counts | still applies |
| r1 build I3 regtest gate per Core | still applies (its R5/R7/Reconnecting rows are re-pointed to R8 and E18) |
| r1 build I4 D23-2 rows need later surfaces | still applies, smaller: the Reconnecting, check 10, R5 and R7 rows are removed by S1 and MD24-7; R1 to R4/R12's effects on later screens and the job lock remain |
| r1 build I5 precedence rule vs PMD rulings | removed (folded): PMD-2, PMD-3, PMD-5 and PMD-7c are body text |
| r1 tests I-1 D23-2 rows assert later models | as r1 build I4 |
| r1 tests I-2 Minted card stays | still applies, now on Node not reachable: §8.3 and row E18 say the card stays |
| r1 tests I-3 every alternative of a row | still applies: E2 (one case per job), E6 (3 events), E13 (2), E18 (6 jobs x 5 replies), E24 (5 jobs), E25 (2), E26 (5 jobs) |
| r1 tests I-4 Receive's 5a amber | removed by S2 (no "Watching, earlier scan"; the doubt text replaces the address while item 5a runs, §12.2 item 3) |
| r1 tests I-5 S5-4 unreachable | still applies (plan test); the spec example is folded (E9) |
| r1 tests I-6 `--same-seed` fixture | still applies |
| r1 tests I-7 f64 amounts | still applies |
| r1 tests I-8 PMD rulings vs frozen spec | removed (folded): 7c, 7e, 7k in the body; 7l moot (S1); 7o, 7p are §12.2's precedence list |
| r1 tests I-9 kit-notes default name | removed (folded, E10) |
| r1 tests I-10 `mr_gui::` filters | still applies |
| r2 build I-1 existing tests and goldens | still applies |
| r2 build I-2 `regtest.sh` exit status | still applies |
| r2 tests I-1 Rescan's end refreshes Balance | removed by S1 and S2 (no Rescan, no timer); its successor rule, §12.2 "No amount read before the latest run reached Watching", needs a test |
| r2 tests I-2 RCV-0 has no test | still applies: Receive follows §12.2's precedence list (8 cases) |
| r2 tests I-3 close question per card | still applies |
| r3 build I-1 how `mr-gui` gets its Core; the start-up try in tests | still applies (S1 keeps the start-up try: row N1) |
| r3 tests I-1 fee f64 case | still applies |
| r3 tests I-2 Rescan disabled unless Watching | removed by S2 (no Rescan button) |
| r3 tests I-3 Reconnecting's own checks; Give-up forever | removed by S1 (no Reconnecting, no Give-up; a Connect's own checks are classified by the checks table, node table N3 to N5) |
| r3 tests I-4 Send's change-chain outputs | still applies |

### Open plan deferred minors (r1, r2) and r3's Minors

| Finding | Draft 24 |
|---|---|
| r1 build M1, M2, M3, M4, M5, N1, N2 | still apply |
| r1 tests M-1 to M-7, M-9, M-10, N-1 | still apply |
| r1 tests M-8 race-dependent regtest rows | still applies (the -4 loading and rescanning cases are now R8) |
| r1 tests M-11 check 1's advice with `rpcpassword` | removed: reason U1 says "Refugium signs in with the cookie file only in this version" (the text was rewritten for S1, and the item's owner was draft 24) |
| r1 tests M-12 ruling (B) end to end | still applies, reshaped: after Retry, Check and Watch, item 5a rescans by itself, then Watching |
| r1 tests M-13 first-matching row | still applies, reshaped: R5/R7 are R8; the case is now -4 "Wallet already loading." on a non-run call (R10) |
| r1 tests N-2 `watch_poll_replies` under R8; `receive_open_rows_never` | first half removed by S1 (no poll); second still applies |
| r2 tests M-1 refresh during a run or Reconnecting | removed by S1 (no refresh timer) |
| r2 tests M-2 JobLock and Reconnecting | removed by S1: E18 ends the job on its own call's reply; nothing is in flight |
| r2 tests M-4, M-6, M-7, M-9, M-11, N-1 | still apply (M-6: R1 still exists) |
| r2 tests M-5 5b case of `watch_poll_replies` | removed by S1 |
| r2 tests M-8 check 10 before each refresh | still applies, reshaped: each Balance read starts with `getwalletinfo` |
| r2 tests M-10 `send_disabled_states` Give-up | removed by S1 |
| r2 build M-1 to M-4, N-1, N-2 | still apply (N-1: name draft 24's merge commit) |
| r3 build M-1, M-2 | still apply |
| r3 tests M-1, M-2, M-3, M-5 to M-10, M-12, N-1 | still apply |
| r3 tests M-4 E24 R10's Retry and the facts | removed by MD24-9 (R10 has no Retry; the job's own button) |
| r3 tests M-11 no check 10 before step 6 | removed by S1 (no check 10) |

### Reconciliation items S1 to S3 change (plan "D23 follow-up reconciliation")

| Item | Was | Draft 24 |
|---|---|---|
| r6 restore M1 / PMD-7l (poll replies) | `watch_poll_replies` | removed by S1 |
| r6 send M-1 / PMD-7m (states 6 and 7 re-run) | `checks_6_7_rerun` | removed by S1: Retry only |
| r7 restore M1 (Rescan's end screen) | `run_e13`, `balance_rescan` | removed by S2 |
| r7 restore M2 / PMD-7n (5b progress) | `watch_5b_progress` | removed by S1 |
| r8 restore M1, M3; r9 must-decide | Rescan and Check under (A) | Rescan parts moot (S2); Check under (A) stays |
| r9 restore M2, M3 / PMD-7o, 7p | Balance tests | still apply, as §12.2's precedence list |
| r9 restore M4 (R10's Retry content failures) | `reply_r10_retry_states_by_checks_table` | removed by MD24-9 |
| r10 restore M1 (E18 and a running mr worker) | `run_e18` | removed by (A) and S1: E18 comes only from a call's reply, never during an mr call |
| r11 restore M1 (E24's "state before Check") | `run_e24` | still applies; E24 now says it |
| r11 restore M2 (Check enabled after E24) | `run_e24` | removed by MD24-9 (enabled again at once) |
| r2 send M-3 / r4 send M-1 (no reply, Not built wording) | R4, R10 | still apply (R4; R10 rewritten) |

### Spec deferred minors owned by "UI spec draft 24"

Not folded here (brief scope is S1 to S3; RULES: Minors not fixed in a fold), except
r1 tests M-11 above. Those S1 removes are marked; **the rest still apply and their
owning phase "UI spec draft 24" has now passed**: the coordinator re-owns them
(draft 25 or the build).

| Items | Draft 24 |
|---|---|
| r3 send M-1 (checks 1 to 9 only at Connect) | removed by S1 (by design: no background watching) |
| r3 send M-2 (check 10's triggers for Send) | removed by S1 (Send follows Balance's read) |
| r4 send M-3 ("Change connection…" after Give-up) | removed by S1 (no Give-up) |
| r5 restore M1, r5 send M-1 (Give-up text during start-up) | removed by S1 and MD24-1 (reason U4 says Core is starting) |
| r1 create M-1, M-4, M-5; r1 restore M2, M3; r2 create M-1, M-2, M-3 (legend part), N-1; r2 restore M1, M5, M6; r2 send M-2; r3 create M-1, M-3; r3 restore M1; r3 send M-3, N-1; r4 create M-1, M-2; r4 restore M1; r5 restore M2; r6 send M-2; r10 restore N1 | still apply (re-own) |

## 6. Overlap matrix

Each row of both tables walked against (i) a job-start input pressed while the row's
Before holds ("overlap") and (ii) a Node not reachable reply (rows R1 to R4, R12).
"Disabled" = §4.2.1: while a job runs every job-starting input is disabled.
"No call" = no job runs, so no reply can arrive.

| Row | Overlapping job start | Node not reachable reply |
|---|---|---|
| E1 (no job) | starting a job disables steps 2 to 4's fields, so E1 cannot follow | no call |
| E2 (a job) | disabled | E18 ends the job; the open step's fields are enabled again (E3) |
| E3 (no job) | the job starts; then E2 holds | no call |
| E4 Check press | disabled while the Check runs | at its tip read: E18 (no result); during `api::verify`/`api::export` no Core call is in flight |
| E5 Watch | disabled during the run | any run call: E18 (run ends, kept results and "scanned" cleared, session's setup kept) |
| E29 Check's end, other set id | none runs (the Check has ended) | no call |
| E6 Try again / Retry / Check again | disabled | as E5 |
| E7 Create the wallet | disabled (run in progress) | `createwallet`: E18 |
| E8 Back at item 3 | disabled until it; the run is waiting with no call in flight | no call in flight while the screen waits |
| E9 Wallet unusable | disabled | `getwalletinfo`: E18 |
| E30 Scanning | disabled | `getwalletinfo`: E18 |
| E11 item 5a rescan | disabled (hours; Mint too, MD24-8) | `rescanblockchain` or `getwalletinfo`: E18; "scanned" stays cleared |
| E12 Watching | disabled | the run has ended: no call |
| E13 end without error | disabled | the run's last reply was R11 |
| E14 Import failed | disabled | the reply was R11 |
| E18 itself | after it no job runs; Retry is E25 | n/a |
| E20 R6 | disabled | next call (item 4): E18 |
| E22 R8 | disabled | the reply was R8 |
| E23 R11 | disabled | next call: E18 |
| E24 R10 (non-run job) | disabled | the reply was R10 |
| E33 R9 | disabled | the reply was R9 |
| E25 Connect | disabled | classified by the checks table: N3 (facts already cleared by E25) |
| E26 R11 (non-run job) | disabled | next call: E18 |
| N1 start-up | disabled (a Connect) | N3 |
| N2, N3, N4, N5 | disabled (a Connect) | the checks table decides (N3) |
| N6 | disabled (a job runs) | is the reply (E18) |
| N7 (no job) | the press starts the Connect | no call |

No row has an outcome that depends on a second job, because no second job can start.

## 7. Machine checks

```
$ python3 design/agent-reports/ui-spec-create-restore-cite-check.py   # on 60a028b
rpc misses: 0
$ python3 design/agent-reports/ui-spec-create-restore-cite-check.py   # on 615f8fc
mr citations: 53, misses: 0
rpc misses: 0          (exit 0)
```

Core 31.1 (`bash mnemonic-refugium/ci/regtest/get-core.sh /scratch/code/shibboleth/d24-core`,
tarball SHA-256 OK, `bitcoind` v31.1.0; regtest):

```
$ bitcoin-cli -regtest help rescanblockchain
1. start_height    (numeric, optional, default=0) block height where the rescan should start
2. stop_height     (numeric, optional) ... If none is provided it will rescan up to the tip at return time of this call.
$ bitcoin-cli -regtest help getwalletinfo
  "scanning" : {   (json object) current scanning details, or false if no scan is in progress
    "progress" : n (numeric) scanning progress percentage [0.0, 1.0]
$ bitcoin-cli -regtest -named createwallet wallet_name=w disable_private_keys=true blank=true descriptors=true load_on_startup=false
{ "name": "w" }
$ bitcoin-cli -regtest -rpcwallet=w rescanblockchain        # descriptors present, after unloadwallet / loadwallet
{"start_height":0,"stop_height":101}
$ bitcoin-cli -regtest -rpcwallet=w getwalletinfo | grep scanning
  "scanning": false,
```

An attempt to show on regtest an import whose own scan misses funds (timestamp
`now` with `setmocktime` +1 day, and a numeric timestamp tip + 1 day) did not miss
them (`txcount` 101 straight after `importdescriptors`), so the spec claims no
regtest proof of a missed scan; item 5a rests on ruling (B) and S2.

Core source lines moved (not changed) into R8 and the reasons, at v31.1 (`git -C
/scratch/code/bitcoin show v31.1:<file>`):

```
src/wallet/wallet.cpp:368:  error = Untranslated("Wallet already loading.");
src/wallet/rpc/backup.cpp:368:  throw JSONRPCError(RPC_WALLET_ERROR, "Wallet is currently rescanning. Abort existing rescan or wait.");
src/wallet/rpc/transactions.cpp:856:  throw JSONRPCError(RPC_WALLET_ERROR, "Wallet is currently rescanning. Abort existing rescan or wait.");
src/wallet/rpc/backup.cpp:413:  throw JSONRPCError(RPC_MISC_ERROR, "Rescan aborted by user.");
src/wallet/rpc/transactions.cpp:907:  throw JSONRPCError(RPC_MISC_ERROR, "Rescan aborted.");
src/httpserver.cpp:283:  hreq->WriteReply(HTTP_SERVICE_UNAVAILABLE, "Request rejected during server shutdown");
src/httpserver.cpp:295:  evhttp_send_error(req, HTTP_SERVUNAVAIL, nullptr);
src/rpc/protocol.h:80:  RPC_WALLET_NOT_FOUND = -18
src/rpc/protocol.h:50:  RPC_IN_WARMUP = -28
src/wallet/rpc/wallet.cpp:261:  throw JSONRPCError(RPC_WALLET_ALREADY_LOADED, "Wallet \"" + name + "\" is already loaded.");
```

`mr`: `mr --version` is `mr 0.1.0-dev (922027fe)`. Draft 24 adds or changes no `mr`
command or mr text; D23-E9's verify text, folded as body text, is the one run at
922027fe for that erratum. The Core directory was removed (`rm -r`); no target
directory was made.

## 8. Size

| | draft 23 + errata (60a028b) | draft 24 (615f8fc) |
|---|---|---|
| spec lines | 5,083 | 5,190 |
| §4.2.1 | 164 | 189 |
| §12.1 | 256 | 257 |
| §12.2 | 82 | 104 |
| §12.3 | 118 | 122 |

The text is longer, the machine smaller: the new tables (jobs, node states, the six
reasons, §12.2's precedence list) and "Must-decide (draft 24)" (about 90 lines) put
into rows what draft 23 left to prose, while rows, states, facts and timers fell
(section 2).

## 9. STOPs

None. No Core fact contradicts a ruling. The one point beyond S1's list (Create's
Mint and its step 3 path line need a tip, and S1's list does not name them) is
MD24-8, not a STOP.

## 10. Not covered

- The open spec deferred minors owned by "UI spec draft 24" (section 5) are not
  folded; their owning phase has passed and they need a new owner.
- §4.2's v1 bullets ("Import and rescan show progress", "rescan in progress (with
  progress)") are v1 text and unchanged; §4.2.1 says where this round differs.
- The status block's history lines for draft 23's folds still name draft 23's
  "Reconnecting" and "per wallet N" texts, which draft 24 removed (history, not
  rules).
- Draft 23 R8's "after `abortrescan` or a node shutdown" parenthetical is kept as it
  was (r5 restore M2 still applies).
- The plan (`IMPLEMENTATION_PLAN_mr_gui_v1.md` lane D23) and FOLLOWUPS are not
  updated; section 5 is the plan re-fold's input.
- No review has run on draft 24.
