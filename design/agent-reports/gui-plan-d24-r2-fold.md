# GUI plan lane D23 (draft 10), review r2 fold: record

Author: Opus, XHIGH effort (Brian approved 2026-10-19, effort trial). Brief:
`refugium-coordinator/coordinator/briefs/gui-plan-d24-r2-fold.md`. Worktree
`/scratch/code/shibboleth/rw-plan-create-restore`, branch `plan/ui-create-restore`
(PR #21), from 81874b6. Report folded: `design/agent-reports/gui-plan-d24-r2-tests.md`
(0C/3I/5M/1N). This is the last plan round: r3 Importants go to the build.

| Commit | What |
|---|---|
| fc2c944 | the fold: plan lane D23 (the three Importants, the sweep's 12 rows, the status line, the coverage table regenerated), FOLLOWUPS `gui-plan-d24-r2-deferred-minors`, and `scripts/plan-d23-mutants.py`'s entries for every changed row |
| (this) | this record |

## 1. Per finding

| Finding | Fixed how | Deviation from the reviewer's text, and why |
|---|---|---|
| tests I-1 (no "no call" row covers item 5a's rescan) | `watch_item6_no_percentage` (D23-5): three cases, each with the scripted Core holding the call open 6 s and receiving no other call: the import (as before), item 5a's first `rescanblockchain` (the doubt text and the elapsed-time display), and an item 7 pass after an import (item 7's line and the display); Catches adds the 5a poll (PMD-7n) and a poll made only during item 7's passes. `elapsed_display_redraw_no_call` (D23-5): three cases (import, 5a's rescan, an item 7 pass), the test clock not advanced before the held call; Catches adds a redraw that reads Core only while 5a rescans. `round_no_call_on_mock_time` (D23-8): the reviewer's three in-progress states (step 6 while an import runs and while 5a rescans, Balance with item 3's doubt text), and the sweep's (section 2) | Three widenings, all the same class: (1) an item 7 pass is the third long call the elapsed-time display runs over (§12.1 "Elapsed-time display": "item 7's passes are inside it"), so a poll made only during passes passed both D23-5 rows; it is a case in each. (2) `round_no_call_on_mock_time`'s list is now every job in progress (a Connect, and the first call of a Check, a Mint, a Balance read, a Receive read and a Build, each held open; a run waiting at item 3's screen; step 6 in 5a, in an import and in an item 7 pass; Balance, Receive and Send each with item 3's and item 4's texts), not only the run's: §4.2.1 "No background watching" ("No call is made on a timer") holds in every state, and the row is the one durable pin of it in `mr-gui` (the reviewer's design concern). (3) The row now says what may change in those cases: the elapsed-time display's "Elapsed:" line alone, from "0 h 00 min" to "1 h 01 min" (the run's first long call sent with the test clock at its start); without it, "change no ... state on screen" would fail a correct build in every case that shows the display |
| tests I-2 (`send_node_not_reachable_drops_unsaved`'s setup removes the PSBT) | The reviewer's Expected text: the PSBT built and not saved, its Review and "Save unsigned PSBT…" on screen; with no field change, (a) "Build PSBT" pressed again and (b) Balance's Refresh pressed, each a case; a reply of row R1, R4, R12 or R13 to that job's first call; Send disabled with its text, the fields kept as typed, the Review and Save gone, no PSBT held; then Retry and the check-again text. Pins add SND-9; Catches says how r2's setup hid the mutant. The mutant model now takes the setup as an input (`send_nr`), so a setup that removes the PSBT before the reply makes the mutant pass (shown in section 4) | One check the reviewer's text assumed, made here: that Build is enabled with a Review on screen. §12.3 "Build" lists its conditions (From chosen, Pay to not empty, Amount and Fee rate accepted, no job running), and none is "no Review"; the "enables Build again" after a field change does not add one, since JS-12 ("'Build PSBT' then gets no reply … a PSBT not yet saved dropped (§12.1 row E18)") has a PSBT on screen when Build's reply comes. So case (a) is the spec's own journey, and the row says so in a parenthesis. No STOP |
| tests I-3 (`regtest_restart_during_import` expects R4 where the spec says the import returns) | The reviewer's Pins (E18, E25, E11, R4, R12; item 7, the cookie read after its last reply) and Expected: the import returns or gets no reply, whichever the stop gives; the run ends by row R4, R12 or R13, the row and reason seen named in the assertion message, never Watching: Node not reachable, "scanned" not set, steps 5 and 6's results cleared; then the restart and item 5a's rescan to Watching. Coverage regenerated (R12 gains the row) | Two: (1) **reason U3 added to R4.** The reviewer's text accepted the reasons "U2, U1 or U7"; at v31.1 `bitcoind` runs `Interrupt` and then `Shutdown` (`src/bitcoind.cpp` L286-287); `Interrupt` makes the HTTP server answer every new request with HTTP 503 (`InterruptHTTPServer`, `src/httpserver.cpp` L446-451, `http_reject_request_cb` L292-295), and `Shutdown` reaches `StopRPC`, which deletes the cookie, only later (`src/init.cpp` L305, `src/rpc/server.cpp` L297). So item 7's next request, sent while the cookie still exists, gets HTTP 503 with a body that is not a JSON-RPC reply: row R4 with reason U3. A row accepting only U2 would fail a correct build. Checked in `/scratch/code/bitcoin` at tag v31.1 (`git show v31.1:<file>`); the gate's cite check reads the spec only, so these plan citations are this fold's own check. (2) **Catches: "a restart that keeps 'scanned'" dropped.** Item 6 clears "scanned" before the import's first call, and Retry's row E25 clears it again, so a build whose E18 keeps "scanned" still reaches 5a's rescan here: that clause could not fail this row (section 4). It is pinned where it can fail: `run_e18_node_not_reachable` (now from "scanned" held, the run's reply at item 2) and `run_journey_seat_checks_then_restart` (now from Watching). The row's Catches is the reviewer's second clause, made exact: a run that gives Watching on the import's `success` true without item 7's read and the cookie read after it |
| tests M-1 to M-5, N-1 | Not fixed: `design/FOLLOWUPS.md` `gui-plan-d24-r2-deferred-minors`, one line per id, owning phases M-1 D23-3 (a STOP before GREEN if needed, with the reviewer's suggested ruling text for Brian), M-2 D23-3 (spec text, frozen), M-3 D23-3, M-4 D23-8 and D23-2, M-5 D23-6, N-1 D23-5 | none |

## 2. Sweep (the brief's step 3)

Every D23 row read for the two classes: (A) a "no call meanwhile" assertion that covers
only some of the states, in progress or at rest, in which a plausible wrong build calls
Core; (B) a row whose setup already causes the outcome it asserts, so the named mutant
cannot fail it (most often an unstated Before: no kept results, "scanned" not held, no
amounts on screen). Each hit was fixed the way its Important was: (A) by naming the
missing states, (B) by stating the Before that holds the thing the row asserts is
removed, and its mutant model now takes that Before as an input. Section 4 shows each
named mutant passing under the r2 setup and failing under the new one.

| Row (phase) | Class | The hole | Fix |
|---|---|---|---|
| `round_no_call_on_mock_time` (D23-8) | A | beyond I-1's states: Node not reachable was two cases (N3, N6), so state 2a's 5-second re-run (draft 23's Starting, PMD-7m; reason U4) passed; no Balance item 1, 5, 6, 7 or 8 (a re-read until `scanning` is false passed); no state after row R14 ("Press <button> when it has caught up": a re-try timer passed); step 6's Wallet unusable missing; no job in progress at all | the full list in the row: N3 with each of U1 to U5, N6 with each of U1 to U7; Create step 3's not-Synced text and step 4 after R14; step 5 after R14; step 6 Wallet unusable; Balance's items 1, 2 and 5 to 8; Receive and Send after R14; every job in progress (section 1). Mutants added: 5a poll, import poll, state 2a re-run, Balance scanning re-read, R14 re-try (each fails only its own cases) |
| `watch_item6_no_percentage`, `elapsed_display_redraw_no_call` (D23-5) | A | item 7's pass (section 1) | a third case each |
| `no_call_without_a_job` (D23-2) | A | only "after a Connect gives Synced" and "after a Balance read ends": draft 23's Reconnecting (a Connect started by itself after row N6) passed every `refugium-node` row when the fake server refused it (`node_states_table` still reads Node not reachable; `job_ends_at_its_last_call_or_its_row` counts the job's own requests only), and an immediate one escapes the source scan | cases after a Balance read ended by R1, R2, R3, R4, R12 or R13 (N6) and by R10 or R14 (Synced); Catches adds Reconnecting and a job re-tried by itself |
| `create_waits_when_not_synced` (D23-3) | B | no key records stated: with a seat's record missing, Mint is disabled by the records alone, so the Reconnecting-flag mutant passes the Mint half; "both are as for a Synced node again" did not say enabled | a record for every seat (the API spec's example); after the Connect, Mint enabled and the path line shown |
| `check_waits_when_not_reachable` (D23-4) | B | no Check before the reply: "step 5 shows 'waits for Check'" held whatever E18 and E25 do | step 5 Checked first; step 5 shows no results after E18; Catches adds an E18 or E25 that keeps step 5's results |
| `watch_item6_import_objects` (D23-5) | B | "scanned" cleared before the first call, with "scanned" not held before the run: the "N import unfinished" mutant gives the same | from "scanned" held (an earlier run's E13, a descriptor missing from the scripted `listdescriptors`) |
| `run_e01_input_change_clears_results` (D23-5) | B | no kept results before: "no kept results" after held whatever the build does | each from kept results |
| `run_e14_import_failed` (D23-5) | B | the mutant "leaves 'scanned' as before the import" equals "stays cleared" when it was not held | from "scanned" held before the run |
| `run_e18_node_not_reachable` (D23-5) | B | for a run, a reply during the import (the natural "run in progress") comes after item 6 cleared "scanned", so "keeps 'scanned'" passes those 6 cases; no Before stated for kept results | each from Watching (kept results, "scanned" held), a Minted card on Create, the run's reply at item 2 (`listwallets`); the two cookie-after-item-7 cases assert "scanned" not set |
| `run_e25_connect`, `run_e26_r11_no_run`, `run_facts_session` (D23-5) | B | the same unstated Before ("scanned" held, kept results) | stated; their models already assumed it |
| `run_journey_seat_checks_then_restart` (D23-5) | B | no Watching before: "scanned" never held, so a restart that keeps it rescans anyway | after "Watch this setup" and Watching (E13; JR-21 is "after 6"); E1 leaves "scanned" |
| `balance_node_not_reachable` (D23-6) | B | a first read has no amounts or address on screen, so "amounts kept after E18" passes | Balance showing amounts from an earlier read and Receive at Address ready, then Refresh |
| `regtest_restart_during_import` (D23-5) | B | its first Catches clause (section 1, I-3 deviation 2) | dropped there, pinned in `run_e18_node_not_reachable` and the JR-21 journey row |

Rows read and not hit (for the reviewer's budget): every other D23-2 to D23-8 row. In
particular `checks_no_rerun_by_themselves` (every Connect state but Synced),
`watch_item5_scanning`, `balance_reads` and `receive_same_until_payment` (their
states rest after a read; `refugium-node` and `refugium-view` hold no timer by
`no_timer_in_node_or_models`), `run_e08` (E5 made step 5's results the kept results
before item 3's screen), `run_e13` (item 6 or 5a leaves "scanned" not held, so "set"
can fail), `send_change_drops_psbt` and `send_fields_after_error` (their setups hold
what they assert removed or restored), `create_minted_kept_on_node_change` (a card is
on screen).

## 3. Spec

No spec text affected. I-2's case (a) rests on §12.3 "Build"'s condition list and
JS-12, I-3 on §12.1 item 7's Why and §4.2.1's U3 ("Bitcoin Core is shutting down"),
the sweep on the run-state table's columns; each row now says what draft 24 already
says. No erratum D24-E3.

## 4. Machine checks

`python3 scripts/plan-d23-mutants.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md -v` on the
fold's content, the lines of every row this fold changed (each named mutant failing its
row; the I-1 mutants are timers in `mr-gui` that call Core in one state only):

```
  no_call_without_a_job: mutant "draft 23's 2-second check 10 poll" fails 10 of 10 cases, e.g. after Connect Synced gives (3, 330), the row expects (0, 0)
  no_call_without_a_job: mutant "draft 23's 5-second re-runs" fails 10 of 10 cases, e.g. after Connect Synced gives (1, 132), the row expects (0, 0)
  no_call_without_a_job: mutant "draft 23's Reconnecting (a Connect by itself after row N6)" fails 6 of 10 cases, e.g. after R1 gives (1, 1), the row expects (0, 0)
  no_call_without_a_job: mutant "a job re-tried by itself after row R10 or R14" fails 2 of 10 cases, e.g. after R10 gives (1, 1), the row expects (0, 0)
  create_waits_when_not_synced: mutant "draft 23's Reconnecting flag" fails 1 of 2 cases, e.g. Node not reachable gives enabled, the row expects disabled
  check_waits_when_not_reachable: mutant "draft 23's Reconnecting flag" fails 1 of 3 cases, e.g. Node not reachable gives enabled, the row expects disabled
  check_waits_when_not_reachable: mutant "a row E18 or E25 that keeps step 5's results" fails 1 of 3 cases, e.g. step 5 after the Connect gives Checked, the row expects waits for Check
  watch_item6_import_objects: mutant ""N import unfinished" in place of "scanned"" fails 2 of 2 cases, e.g. 1001 gives ([1000, 1], True), the row expects ([1000, 1], False)
  watch_item6_no_percentage: mutant "draft 23's 2-second progress poll during the import" fails 1 of 3 cases, e.g. import gives ("Bitcoin Core is importing this setup's descripto, the row expects ("Bitcoin Core is importing this setup's descripto
  watch_item6_no_percentage: mutant "draft 23's progress poll during 5b's rescan (PMD-7n), now item 5a" fails 1 of 3 cases, e.g. 5a gives ('Refugium cannot be sure Bitcoin Core has found e, the row expects ('Refugium cannot be sure Bitcoin Core has found e
  watch_item6_no_percentage: mutant "a poll made only during item 7's passes" fails 1 of 3 cases, e.g. pass gives ('Bitcoin Core is scanning again: it found transac, the row expects ('Bitcoin Core is scanning again: it found transac
  run_e01_input_change_clears_results: mutant "keeps the kept results" fails 3 of 3 cases, e.g. card gives K, the row expects None
  run_e14_import_failed: mutant "leaves "scanned" as before the import" fails 1 of 1 cases, e.g. success false gives True, the row expects False
  run_e18_node_not_reachable: mutant "keeps "scanned"" fails 36 of 38 cases, e.g. ('Check', 'R1') gives (True, 'Node not reachable', True, 'S', None), the row expects (True, 'Node not reachable', False, 'S', None)
  run_e18_node_not_reachable: mutant "clears the session's setup" fails 38 of 38 cases, e.g. ('Check', 'R1') gives (True, 'Node not reachable', False, None, None), the row expects (True, 'Node not reachable', False, 'S', None)
  run_e25_connect: mutant "keeps the kept results" fails 4 of 4 cases, e.g. ('Connect', 'Synced') gives (False, 'Synced', False, 'S', 'K'), the row expects (False, 'Synced', False, 'S', None)
  run_e26_r11_no_run: mutant "clears "scanned"" fails 5 of 5 cases, e.g. Check gives False, the row expects True
  run_facts_session: mutant "a session's setup cleared by a Connect" fails 1 of 5 cases, e.g. E25 gives (False, None), the row expects (False, 'S')
  run_journey_seat_checks_then_restart: mutant "a restart that keeps "scanned"" fails 1 of 1 cases, e.g. ('E13', 'E1', 'E18', 'E25') gives ('no rescan', 'Watching'), the row expects ('rescan', 'Watching')
  regtest_restart_during_import: mutant "Watching on the import's success true, without item 7's read and the cookie read" fails 3 of 4 cases, e.g. item 7 read: no cookie gives (None, None, 'Watching', True, 'no rescan'), the row expects ('R12', 'U1', 'Node not reachable', False, '5a res
  elapsed_display_redraw_no_call: mutant "a redraw that reads Core" fails 3 of 3 cases, e.g. import gives ('Elapsed: 0 h 01 min', 1), the row expects ('Elapsed: 0 h 01 min', 0)
  elapsed_display_redraw_no_call: mutant "a redraw that reads progress only while item 5a's rescan runs (watch_5b_progress, PMD-7n)" fails 1 of 3 cases, e.g. 5a gives ('Elapsed: 0 h 01 min', 1), the row expects ('Elapsed: 0 h 01 min', 0)
  elapsed_display_redraw_no_call: mutant "a display never redrawn" fails 3 of 3 cases, e.g. import gives ('Elapsed: 0 h 00 min', 0), the row expects ('Elapsed: 0 h 01 min', 0)
  elapsed_display_redraw_no_call: mutant "a redraw that reads std::time::Instant, not the clock it is given" fails 3 of 3 cases, e.g. import gives ('Elapsed: 0 h 00 min', 0), the row expects ('Elapsed: 0 h 01 min', 0)
  balance_node_not_reachable: mutant "draft 23's Reconnecting text" fails 6 of 8 cases, e.g. R1 gives Reconnecting to Bitcoin Core… Amounts and addresse, the row expects Node not reachable text
  balance_node_not_reachable: mutant "amounts kept after E18" fails 6 of 8 cases, e.g. R1 gives amounts, the row expects Node not reachable text
  send_node_not_reachable_drops_unsaved: mutant "keeps the unsaved PSBT (row E18's drop missing)" fails 8 of 8 cases, e.g. ('Build', 'R1') gives ('disabled', 'fields kept', 'Review and Save shown, the row expects ('disabled', 'fields kept', 'Review and Save gone'
  round_no_call_on_mock_time: mutant "a Balance refresh timer in round_timers.rs" fails 59 of 60 cases, e.g. Node Synced gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a refresh timer in another file under crates/mr-gui/src/" fails 60 of 60 cases, e.g. Node Synced gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a Connect re-run timer added to child.rs" fails 1 of 60 cases, e.g. scan gives fail, the row expects pass
  round_no_call_on_mock_time: mutant "a Slint Timer element in a .slint file" fails 60 of 60 cases, e.g. Node Synced gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a Connect re-run timer started only while Syncing" fails 1 of 60 cases, e.g. Node check 6 failing (N4) gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a progress poll in round_timers.rs while item 5a's rescan runs (watch_5b_progress, PMD-7n)" fails 4 of 60 cases, e.g. step 6 item 5a rescan gives (1, 'changed'), the row expects (0, 'elapsed line only')
  round_no_call_on_mock_time: mutant "draft 23's progress poll while an import runs" fails 4 of 60 cases, e.g. step 6 import gives (1, 'changed'), the row expects (0, 'elapsed line only')
  round_no_call_on_mock_time: mutant "state 2a's 5-second re-run (Node not reachable, U4)" fails 2 of 60 cases, e.g. Node Node not reachable (N3, U4) gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a Balance re-read while its read found scanning" fails 1 of 60 cases, e.g. Balance item 6 gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a job re-tried after row R14" fails 5 of 60 cases, e.g. Create step 4 after R14 gives (1, 'changed'), the row expects (0, 'unchanged')
plan-d23-mutants: 121 rows new or changed since 21fd767, 121 with a Catches cell, 173 mutants run against their rows' values, 44 spec texts checked; 0 problems
```

The red side, run once from a scratch script (not committed: it `exec`s the fold's
`plan-d23-mutants.py` and calls its models with r2's setups): under each r2 row's setup
the same named mutant passes every case, which is the defect each fix removes; and r2's
`regtest_restart_during_import` Expected (R4 only) fails a correct build when Core
deletes the cookie before item 7's next request:

```
round_no_call_on_mock_time: under r2's setup (r1's 22 resting states; mutant 5a-poll), mutant fails 0 of 22 cases (the row could not fail on it)
round_no_call_on_mock_time: under r2's setup (r1's 22 resting states; mutant import-poll), mutant fails 0 of 22 cases (the row could not fail on it)
round_no_call_on_mock_time: under r2's setup (r1's 22 resting states; mutant starting-rerun), mutant fails 0 of 22 cases (the row could not fail on it)
round_no_call_on_mock_time: under r2's setup (r1's 22 resting states; mutant scanning-reread), mutant fails 0 of 22 cases (the row could not fail on it)
round_no_call_on_mock_time: under r2's setup (r1's 22 resting states; mutant r14-retry), mutant fails 0 of 22 cases (the row could not fail on it)
watch_item6_no_percentage: under r2's setup (the import case only; mutant: a poll during item 5a), mutant fails 0 of 1 cases (the row could not fail on it)
elapsed_display_redraw_no_call: under r2's setup (the import case only; mutant: Core read only in 5a), mutant fails 0 of 1 cases (the row could not fail on it)
send_node_not_reachable_drops_unsaved: under r2's setup (fields changed back before Build; mutant keeps the PSBT), mutant fails 0 of 4 cases (the row could not fail on it)
regtest_restart_during_import: r2's Expected (R4 only) fails a correct build in 1 of 4 stop outcomes: ['item 7 read: no cookie']
regtest_restart_during_import: under r2's setup (r2's Catches "a restart that keeps scanned"; item 6 already cleared it), mutant fails 0 of 1 cases (the row could not fail on it)
no_call_without_a_job: under r2's setup (r2's two states; mutant: Reconnecting after N6), mutant fails 0 of 2 cases (the row could not fail on it)
create_waits_when_not_synced: under r2's setup (a seat's record missing; Mint half; mutant Reconnecting flag), mutant fails 0 of 1 cases (the row could not fail on it)
check_waits_when_not_reachable: under r2's setup (no Check before the reply; mutant keeps step 5 results), mutant fails 0 of 1 cases (the row could not fail on it)
watch_item6_import_objects: under r2's setup ("scanned" not held before the run), mutant fails 0 of 2 cases (the row could not fail on it)
run_e01_input_change_clears_results: under r2's setup (no kept results before), mutant fails 0 of 3 cases (the row could not fail on it)
run_e14_import_failed: under r2's setup ("scanned" not held before the run), mutant fails 0 of 1 cases (the row could not fail on it)
run_e18_node_not_reachable: under r2's setup (a run's reply during its import (item 6 cleared "scanned")), mutant fails 0 of 6 cases (the row could not fail on it)
run_journey_seat_checks_then_restart: under r2's setup (no Watching before (no E13)), mutant fails 0 of 1 cases (the row could not fail on it)
balance_node_not_reachable: under r2's setup (nothing on screen before the read), mutant fails 0 of 4 cases (the row could not fail on it)
```

`bash scripts/plan-gate-d23.sh` (full, no `KEEP_TARGET`), on 81874b6 plus the fold's
three files (the content of fc2c944), `CARGO_TARGET_DIR`
`/scratch/code/shibboleth/rw-plan-gate-d23-target`, which the gate removed at its end
with `rm -r` (checked: it, `rw-plan-gate-d23-wt` and `rw-plan-gate-d23-mr` are gone;
`git worktree list` shows no gate worktree). 320 s. The "inner: FAIL" and "regtest:
FAIL" lines are the gate's own red proofs, as designed. Output, verbatim:

```
Preparing worktree (detached HEAD 81874b6)
PASS working tree's diff applied to the scratch tree
Preparing worktree (detached HEAD 922027fe)
plan-gate-d23: refugium-wallet 81874b6 plus 3 uncommitted files, mr 922027fe, plan design/IMPLEMENTATION_PLAN_mr_gui_v1.md
PASS D23-0 lock diff is mr-codec's source line only
PASS D23-0 wizard_texts.rs: 2 paths repointed
PASS linux: fmt
PASS linux: nextest (full)
     Summary [  13.188s] 189 tests run: 189 passed, 4 skipped
PASS linux: nextest 0 failures
PASS linux: doc tests
PASS linux: clippy
PASS linux: clippy windows-gnu
PASS policy: deny --self-test
PASS policy: codec-check
PASS policy: codec-check --self-test
PASS policy: check-unwrap-deny
PASS xvfb: scripts/xvfb-tests.sh
PASS g13: scripts/g13-repro.sh parses (bash -n)
PASS regtest: nextest has --run-ignored
PASS regtest: nextest has --no-tests
PASS regtest: nextest has --no-fail-fast
PASS regtest: nextest has --features
PASS regtest: cargo tree feature check prints 0
PASS D23-0 wizard_texts filter runs
PASS D23-0 wizard_texts filter: 2 tests
PASS filter form on worker.rs: 1
PASS xvfb filter form (--run-ignored only): 1
PASS an #[ignore]d test without --run-ignored: 0 (why the xvfb form passes it)
  D23-0 default 7: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(mr_api_smoke) & (test(=api_create_s
PASS D23-0 default filter parses (0 of its rows exist yet)
PASS D23-0 as printed fails closed before its files exist
  D23-1 default 17: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(mr_panel) & (test(=panel_lines_in_
PASS D23-1 default filter parses (0 of its rows exist yet)
PASS D23-1 as printed fails closed before its files exist
  D23-2 default 49: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(transport) & (test(=rpc_request_is
  D23-2 regtest 3: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_core31_checks_pass, regtest_co
PASS D23-2 default filter parses (0 of its rows exist yet)
PASS D23-2 as printed fails closed before its files exist
PASS D23-2 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-3 default 53: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(create_round) & (test(=create_step
PASS D23-3 default filter parses (0 of its rows exist yet)
PASS D23-3 as printed fails closed before its files exist
  D23-4 default 25: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_check) & (test(=restore_ca
PASS D23-4 default filter parses (0 of its rows exist yet)
PASS D23-4 as printed fails closed before its files exist
  D23-5 default 49: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_watch) & (test(=watch_item
  D23-5 regtest 6: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_restore_fresh_watching, regtes
PASS D23-5 default filter parses (0 of its rows exist yet)
PASS D23-5 as printed fails closed before its files exist
PASS D23-5 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-6 default 21: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(balance) & (test(=balance_shown_on
  D23-6 regtest 2: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_receive_pay_next_index, regtes
PASS D23-6 default filter parses (0 of its rows exist yet)
PASS D23-6 as printed fails closed before its files exist
PASS D23-6 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-7 default 30: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(send) & (test(=send_disabled_state
  D23-7 regtest 3: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_send_psbt_member_inputs_only, 
PASS D23-7 default filter parses (0 of its rows exist yet)
PASS D23-7 as printed fails closed before its files exist
PASS D23-7 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-8 default 6: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(round_screens) & (test(=round_scree
  D23-8 xvfb 1: nix develop .#xvfb -c scripts/xvfb-tests.sh -E 'test(=xvfb_round_restore_window)'
PASS D23-8 default filter parses (0 of its rows exist yet)
PASS D23-8 as printed fails closed before its files exist
PASS D23-8 xvfb filter parses (0 rows exist yet)
PASS mr 922027fe builds
PASS mr --version names 922027fe
PASS record derivation reproduces the API spec's REC0 and REC1
PASS plan's same-seed record @1=[9a6a2580/270028h/1h/1h]tpu… matches
PASS plan's same-seed record @2=[8c7e2500/270028h/1h/2h]tpu… matches
PASS plan's same-seed record @3=[5d388376/270028h/1h/3h]tpu… matches
PASS fixture api_create_spec_example_card: set id (exit 0)
PASS fixture api_create_spec_example_card: digest (exit 0)
PASS fixture create_step3_path_line (no keys) (exit 1)
PASS fixture create_step4_wrong_path_refusal (REC1's record at @0) (exit 1)
PASS fixture create_step4_consents: --same-seed refusal (exit 1)
PASS fixture create_consent_tick_is_a_mint: --same-seed refusal at 324,699 (exit 1)
PASS fixture create_step4_consents: mints with same_seed (set id) (exit 0)
PASS fixture create_step4_consents: mints with same_seed (digest) (exit 0)
PASS fixture check_s5_1_checked (exit 0)
PASS fixture check_s5_2_not_every_seat_tied (exit 0)
PASS fixture check_missing_plate_refused_at_verify (exit 1)
PASS fixture check_s5_5_verify_refused (checksum) (exit 1)
PASS fixture restore_set_id_in_digest (exit 1)
PASS fixture check_wrong_digest (exit 1)
PASS fixture check_plates_unbound_any_order (exit 0)
PASS fixture api_address_restore_set_index0 (exit 0)
cite-check: mr citations: 53, misses: 0 ; rpc misses: 0
PASS cite check
plan-d23-coverage: ok: 272 tests, D23-0 7, D23-1 17, D23-2 52, D23-3 53, D23-4 25, D23-5 55, D23-6 23, D23-7 33, D23-8 7
PASS coverage --check
plan-d23-placement: 50 phase references checked, 0 misplaced
PASS placement check
plan-d23-refs: 61 spec ids checked against draft 24 (E 24, R 12, N 7, U 7, CHK 11 rows), 52 journey rows (JC 12, JR 26, JS 14), 13 stale-name patterns; 0 problems
PASS refs: no stale rule, every cited id and journey id is draft 24's
plan-d23-mutants: 121 rows new or changed since 21fd767, 121 with a Catches cell, 173 mutants run against their rows' values, 44 spec texts checked; 0 problems
  mutant lines: 173
PASS mutants: every new or changed row's named mutant fails its values
plan-d23-timers: at b11fae88, crates/mr-gui/src/ timer lines: `child.rs` 5 and `launcher.rs` 4; 0 problems
PASS timers: the base's mr-gui timer lines are the ones round_no_call_on_mock_time prints
plan-d23-inventory: 13 test files hit, 13 listed, 36 goldens (108 files), 0 problems
PASS inventory: every grep hit listed, counts equal
  regtest.sh Core 31.1, rows pass: exit 0:     warning: Git tree '/scratch/code/shibboleth/rw-plan-create-restore' is dirty
    regtest: Core 310100: 2 of 2 rows passed
PASS regtest.sh Core 31.1, rows pass (exit 0)
  regtest.sh Core 26.0, rows pass: exit 0:     warning: Git tree '/scratch/code/shibboleth/rw-plan-create-restore' is dirty
    regtest: Core 260000: 1 of 1 rows passed
PASS regtest.sh Core 26.0, rows pass (exit 0)
  regtest.sh RED: a failing row: exit 1:     warning: Git tree '/scratch/code/shibboleth/rw-plan-create-restore' is dirty
    regtest: FAIL [   0.002s] (2/2) refugium-node::regtest_node regtest_core31_checks_pass
    regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)
PASS regtest.sh RED: a failing row (exit 1)
PASS RED: that run printed 'Starting 2 tests' (the old Starting-count check would have passed it)
  regtest.sh RED: a wrong count: exit 1:     warning: Git tree '/scratch/code/shibboleth/rw-plan-create-restore' is dirty
    regtest: Core 310100: 2 rows run, 2 passed, expected 3 (log: target/regtest-310100.log)
PASS regtest.sh RED: a wrong count (exit 1)
  regtest.sh RED: not Core 31.1 or 26.0: exit 1:     warning: Git tree '/scratch/code/shibboleth/rw-plan-create-restore' is dirty
    regtest: /scratch/code/shibboleth/rw-plan-gate-d23-regtest-stub/bin25: not Core 31.1.0 or 26.0.0
PASS regtest.sh RED: not Core 31.1 or 26.0 (exit 1)
PASS RED coverage --check (a row renamed): exit 1: plan-d23-coverage: the plan's coverage table is stale; regenerate it
PASS RED placement (a reconciliation phase wrong): exit 1: plan-d23-placement: MISPLACED reconciliation r1 restore M6 (no member (0, 0) descript: `send_change_address` is D23-7, text says D23-6
PASS RED inventory (scroll.rs's row removed): exit 1: plan-d23-inventory: MISSING crates/mr-gui/tests/scroll.rs: a grep hit not in the inventory table
PASS RED refs (a stale id: draft 23's E21): exit 1: plan-d23-refs: MISSING E21: not a row of draft 24's run-state table
PASS RED refs (a deleted rule named: Reconnecting): exit 1: plan-d23-refs: STALE "Reconnecting": | `balance_uses_kept_results_export` | BAL-1; FOLLOWUPS r8 restore M2 | after a Check while Watching (E4), and
PASS RED refs (a journey row not the spec's): exit 1: plan-d23-refs: JOURNEY JR-25: plan has ('JR-25', 'after 6', 'stops Bitcoin Core'), the spec gives ('JR-25', 'after 6', 'stops Bitcoin Core and does not start it again')
PASS RED mutants (a new row's Catches emptied): exit 1: plan-d23-mutants: FAIL send_fee_field: new or changed since draft 9 and has no Catches cell
PASS RED mutants (send_fee_field's values back to draft 9's 1.15: r3 tests I-1): exit 1: plan-d23-mutants: FAIL send_fee_field: mutant "f64, truncated" passes every case (the row cannot fail on it)
PASS RED mutants (send_fee_field's Expected back to draft 9's text: no longer a changed row): exit 1: plan-d23-mutants: FAIL send_fee_field: stale entry (the row is gone, or unchanged since draft 9)
PASS RED timers (round_no_call_on_mock_time's child.rs count 4, the base has 5): exit 1: plan-d23-timers: FAIL the row does not print the base's counts: want "counts of matching lines, `child.rs` 5 and `launcher.rs` 4 ("
PASS RED codec-check (two mr-codec copies): exit 1: codec-check: 2 copies of mr-codec:
PASS RED check-unwrap-deny (refugium-view's deny removed): exit 1: unwrap-deny: crates/refugium-view/Cargo.toml does not deny clippy::unwrap_used
PASS RED deny (png banned): exit 2: error[banned]: crate 'png = 0.18.1' is explicitly banned
PASS RED xvfb-tests (a row that does not exist): exit 4: error: no tests to run
PASS RED g13-repro (no G13_BUILD_DIR): exit 2: g13: G13_BUILD_DIR=/scratch/code/shibboleth/rw-plan-gate-d23-no-such-dir does not exist; an admin creates it once, owned by the CI user, mode 0755
PASS RED cite check (a citation past the file's end): exit 1: MISS range crates/mr-codec/src/export.rs:999999-
PASS RED plan-gate-d23.sh itself (static part, a stale id E21 and scroll.rs's inventory row removed): exit 1: FAIL refs
PASS RED the same inner run also failed the inventory
  inner: FAIL refs
  inner: FAIL inventory
  inner: plan-gate-d23: 11 passed, 2 failed (refs inventory)
NOT COVERED: scripts/regtest.sh on a real Core (its block runs here on stub crates and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight red proof and syntax only); whether a RED row's Expected matches the spec (the mutant check runs a hand-written one-row model of the spec per new or changed row and shows the named mutant failing the row's values, not that the model is the spec or that the implementer's test asserts them; rows unchanged since draft 9 have no mutant), and whether a row asserts only what its phase builds (the placement check reads phase references, not Expected cells); whether a cited id is the right one for its row (the refs check proves only that it exists in draft 24) and stale names outside its pattern list; whether each inventory disposition is right; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); timers written outside the four scanned patterns (the timer baseline counts only those); the Slint screens.
plan-gate-d23: 101 passed, 0 failed
```

The gate's NOT COVERED line is the last line above. In short: `scripts/regtest.sh` on a
real Core, `ci/regtest/get-core.sh` and the regtest job; the windows and g13 jobs;
whether a row's Expected matches the spec (the mutant models are hand-written one-row
readings); whether a cited id is the right one; inventory dispositions; rows with no
fixture; timers outside the four scanned patterns; the Slint screens.

## 5. STOPs

None. Each fix is the reviewer's text, or a deviation recorded in section 1 that the
spec's own text decides (§12.3 "Build" and JS-12 for I-2's case (a); §12.1 item 7, the
run-state table's facts and Core 31.1's source for I-3), or a sweep fix that states a
Before the spec's tables already give. No ruling beyond the brief's was needed.

## 6. Not covered

- The gate's NOT COVERED line (section 4).
- The Core 31.1 citations new in `regtest_restart_during_import` are checked by this
  fold against `/scratch/code/bitcoin` at tag v31.1, not by the gate (its cite check
  reads the spec only).
- `round_no_call_on_mock_time`'s state list is complete against §4.2.1's node states,
  §12.1 step 6's end states and in-progress parts, §12.2's items 1 to 8 and each job
  in progress, as read by this fold; Create's step 4 refusal states, Receive's own
  refusal states (No member (0, 0), No unused address, disagree) and Send's Not built
  are not cases (no draft 23 or plausible poll is tied to them; the mock time would
  catch one there only if it is also active in a listed state).
- No review has run on this fold.
