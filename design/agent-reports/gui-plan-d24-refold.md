# GUI plan lane D23, re-fold onto UI spec draft 24 (plan draft 10), record

Author: Opus, high effort (Brian approved 2026-10-19). Brief:
`refugium-coordinator/coordinator/briefs/gui-plan-d24-refold.md`. Worktree
`/scratch/code/shibboleth/rw-plan-create-restore`, branch `plan/ui-create-restore`
(PR #21), from c0a3b19.

| Commit | What |
|---|---|
| 21fd767 | merge of `origin/main` b11fae88 (UI spec draft 24, PR #22): the spec taken whole from main; FOLLOWUPS both sides kept (the deferred-minor entries' two owning-phase lines joined) |
| bada11c | the re-fold: plan lane D23 (draft 10), FOLLOWUPS, the gate (`scripts/plan-gate-d23.sh`, `plan-d23-coverage.py`, new `plan-d23-refs.py` and `plan-d23-mutants.py`) |
| (this) | this record |

After the merge, `git diff b11fae88 -- design/SPEC_ui_refugium_wallet.md` is empty.

## 1. Changes, per part of the lane

| Part | What changed | Why |
|---|---|---|
| Heading, "What this lane is", "Starts from" | draft 10 on UI spec draft 24 (main b11fae88); the spec wins with no exception; draft 24 is frozen (a plan need against it is a STOP); plan phases written "plan A1, plan U1 …" | draft 24 folded D23-E0 to D23-E13 into its body and keeps no errata, so ruling R1's exception is gone; "plan U1" keeps plan phases apart from reasons U1 to U7 in the id check |
| Crates and seams | `refugium-node` holds the cookie compare (R12, R13), Node not reachable U1 to U7, rows R1 to R4, R6, R8 to R14, node states N1 to N7, the seven jobs, "Which values a job uses", the session tip and challenge line, no timer; `ScriptedCore` compiled only with `debug_assertions`; `refugium-view` holds the session facts and the elapsed display's text, no timer or clock; `mr-gui` holds the only two local timers (elapsed redraw, clipboard clear) | S1, S3, MD24-2, draft 24 r1 I-1 to I-5 |
| **Test seams** (new) | the node factory passed to `shell::install`, `start_up_connect` in the real child, ScriptedCore for every in-process test and the screenshot harness (status bar "Not connected"), the debug-only hook `REFUGIUM_TEST_HOOK=scripted-core-restore-set` for the xvfb row; the fake HTTP server; the clocks; the cookie-path resolver as a seam | plan review r3 build I-1, the reviewer's fix text (its first option; the factory's type and the hook's reach to a Balance read are this fold's) |
| Test conventions | the **Catches** column: every row new or changed in draft 10 names its wrong implementation; `plan-d23-mutants.py` runs it | author-brief rule (r1 I-7 → r3 I-1) |
| Regtest counts and `scripts/regtest.sh` | `EXPECT_310100` 2 / 8 / 10 / 13 and `EXPECT_260000` 1 / 2 / 2 / 2 at D23-2 / 5 / 6 / 7; the block's first line `EXPECT_310100=2` | D23-2's regtest rows are 3 now (one removed, one renamed) |
| Existing tests and goldens | every `shell::install` call gains the ScriptedCore argument in D23-2's RED commit; the `shell-start` goldens show "Not connected" | r3 build I-1 |
| D23-0, D23-1 | unchanged | |
| D23-2 | re-written: Goal and plan ids NODE-1 to NODE-4, JOB-1, JOB-2; `transport.rs` (cookie compare; the I-5 default); `checks.rs` (checks 1, 2, 2a, 3 as Node not reachable U1 to U5, texts ending "press Retry", the challenge from `getblockchaininfo` only, no re-run); `replies.rs` (R12, R13, R1 to R4 as U5, U4, U6, U2/U3, R8 with MD24-7's messages, R10 as the job's error, R14 per job and button, first-matching row re-cased); `jobs.rs` (replaces `reconnect.rs`: the lock over seven jobs, a job's end, values a job uses, the node states table, the session tip, no call and no timer without a job); `node_screen.rs` per I-1; regtest rows 3 | S1, MD24-1, MD24-7, MD24-9, draft 24 r1 I-1 to I-5 |
| D23-3 | path line at the session tip with no call (MD24-8); Mint is a job (tip read, R14, R10: new `create_mint_tip_read_fails`), Mint disabled during any job (JC-8); `create_waits_when_not_synced`, `create_minted_kept_on_node_change`; JC ids renumbered | MD24-8, (A), r1 I-1, E18, E25 |
| D23-4 | Check is a job (verify, then its own tip read, then export); disabled during any job; `check_waits_when_not_reachable`; Pins D23-E9 → ruling R2 | (A), r1 I-1 |
| D23-5 | re-written: Goal and plan ids FACTS, ONE-1, ELAP-1; `restore_watch.rs` (item 4 sets the session's setup; item 5 ends in Scanning; 5a rescans by itself; item 6 clears "scanned", no percentage; 5a's `txcount`; the cookie read after item 7; inputs disabled per job; the elapsed display's text); `restore_run.rs` one row per draft 24 run-state row (24) with a Cases cell, each Before also tested violated, plus `run_facts_session`, `run_one_setup_mint_free` and two journeys; regtest rows re-cast; `elapsed_display_redraw_no_call` | S1, S2, S3, MD24-2, MD24-3, MD24-6, MD24-7, r1 I-2; the author-brief "Before met and violated" rule |
| D23-6 | `balance_shown_only_when` (§12.2's list, items 1 to 8, and three "both apply" cases), `balance_reads` (the job, on open and Refresh only, the read line), `balance_no_amount_read_before_watching` (author §5: r2 tests I-1's successor rule), `balance_node_not_reachable`; Receive follows Balance and reads on open and Refresh only | S1, S2, MD24-5, r1 I-1 |
| D23-7 | SND-2 removed; Send enabled only while Balance shows amounts; From from Balance's latest read; Pay to checked by Build only; Build a job with its tip read first and no second tip read; `send_build_sum_changed`; the fee rate's values (r3 tests I-1); change-chain outputs (r3 tests I-4); `send_node_not_reachable_drops_unsaved` | S1, MD24-10, r3 tests I-1, I-4 |
| D23-8 | Node screen from any screen while not Synced (Not connected and Node not reachable); the xvfb row through the hook | r3 build I-1 |
| Implementer protocol | "Known open points": a phase's assigned draft 24 Minors are read on entry; a needed decision is a STOP | step 5 |
| **D23 journey ids** (new) | JC-1 to JC-12, JR-1 to JR-26, JS-1 to JS-14, generated from draft 24's tables; draft 9's JC-8 to JC-11 are JC-9 to JC-12 | draft 24 added a JC row and re-wrote §12.1's journeys; the ids now resolve by a check |
| Coverage | regenerated with the spec's own row lists (checks, U, R, N, E, journeys) read from draft 24; plan ids NODE, JOB, FACTS, ONE, ELAP added, CHK-10 and SND-2 gone | step 4 |
| **D23 rows removed by draft 24** (new) | the table below (§2) | step 2 |
| Reconciliation | re-dispositioned for draft 24; the 24 `[d24]` items and every item of the three draft 24 entries re-owned (§5) | step 5 |
| Rulings | each marked Stands, Folded or Superseded (§4) | brief "Rulings" |
| Plan status block, revisions table, §6 | draft 10; UI spec draft 24 at b11fae88 | |

Counts: `plan-d23-coverage: ok: 269 tests, D23-0 7, D23-1 17, D23-2 52, D23-3 51, D23-4
25, D23-5 55, D23-6 23, D23-7 33, D23-8 6` (draft 9: 274 tests).

## 2. Rows removed

As the plan's table "D23 rows removed by draft 24" lists them, each with its rule and
its successor: `check_10_scanning`, `check_10_not_during_reconnecting_or_run`,
`checks_6_7_rerun`, `reply_r0_in_flight_at_reconnecting`, `reply_r0_in_flight_at_connect`,
`reply_r5_wallet_already_loading`, `reply_r7_currently_rescanning`, `reply_r10_node_error`
(renamed `reply_r10_job_error`), `reply_r10_retry_states_by_checks_table`, the four
`reconnect.rs` rows, `regtest_restart_gives_reconnecting` (renamed),
`regtest_no_signet_challenge_on_regtest`, `create_waits_while_reconnecting`,
`create_minted_kept_while_reconnecting`, `check_waits_while_reconnecting`,
`watch_item6_progress`, `watch_5b_and_rescan_txcount`, `watch_5b_progress`,
`watch_poll_replies`, `run_e10_earlier_scan`, `run_e11_import_unfinished_5b`,
`run_e12_scanned_5c`, `run_e15_rescan`, `run_e16_reconnecting_ends`, `run_e17_giveup`,
`run_e18_reconnecting_starts`, `run_e19_r5_loading`, `run_e21_r7_rescanning`,
`run_e24_r9_r10_no_run` (split), `run_e27_r0_dropped`, `run_e28_giveup_retry`,
`run_facts_per_wallet`, `regtest_restore_second_session_earlier_scan`,
`regtest_rescan_during_import`, `balance_amounts_while_watching`,
`balance_no_amounts_during_rescan`, `balance_refresh`, `balance_rescan`,
`balance_amber_earlier_scan`, `balance_r1_text`, `receive_hidden_while_check10_fails`,
`receive_amber_earlier_scan`, `send_amber_earlier_scan`,
`send_payto_checked_blur_and_build`, `send_reconnecting_drops_unsaved`. Spec ids gone
from the coverage table: CHK-10, R0, R5, R7, E10, E15, E16, E17, E19, E21, E27, E28; plan
id SND-2.

## 3. Plan review r3 findings

| Finding | Disposition | Where |
|---|---|---|
| r3 build I-1 (how `mr-gui` gets its Core; the start-up try in tests) | folded, the reviewer's first fix option | "Test seams"; `node_screen_only_when_defaults_fail`; `xvfb_round_restore_window`; "Existing tests and goldens" |
| r3 tests I-1 (`send_fee_field`'s f64 case cannot fail) | folded, the reviewer's values | `send_fee_field` (1.001 → "1.001", 2.01 → "2.010"); the mutant check shows draft 9's 1.15 passing f64 (red proof) |
| r3 tests I-2 (Rescan disabled unless Watching) | settled by draft 24 (S2: no Rescan button) | |
| r3 tests I-3 (Reconnecting's own checks; give-up forever) | settled by draft 24 (S1: no Reconnecting, no give-up; a Connect's own calls are the checks table's, rows N3 to N5) | |
| r3 tests I-4 (Send's change-chain outputs) | folded, the reviewer's fix text | `send_from_list`, `send_everything`, `send_call_arguments`, `regtest_send_psbt_member_inputs_only` |

r3's Minors and Nits are not fixed: FOLLOWUPS `gui-plan-d23-r3-deferred-minors`, one line
per id with its owning phase; tests M-4 (MD24-9) and M-11 (S1) are settled by draft 24,
as `ui-spec-d24-author.md` §5 grades them.

Against §5's grading I differ in four places, each recorded in FOLLOWUPS: plan r2 tests
M-6 (§5: still applies) is settled, because the rewritten regtest restart row no longer
claims the old cookie's 401 (rows R12 and R13 decide before any request); plan r1 tests
M-13 and r2 tests M-8 are reshaped by rows this fold had to rewrite
(`reply_first_matching_row`, `balance_reads`), so their text is annotated; draft 24 r1
create-balance-send M-7 (Pay to trim) is already decided by ruling PMD-7s
(`send_payto_trim`), so it is owned by D23-7 with that test rather than left open.

## 4. Earlier rulings superseded or folded by draft 24

| Ruling | Draft 24 |
|---|---|
| Ruling R1 (the D23 rulings over spec draft 23's text) | superseded: every erratum is body text; the spec binds with no exception |
| PMD-7f (no default cookie: the first path) | superseded by §4.2.1 Cookie file (draft 24 r1 I-5) |
| PMD-7l (poll replies ignored) | superseded (S1: no poll) |
| PMD-7m (states 6 and 7 re-run every 5 seconds) | superseded (S1: Retry only) |
| PMD-7n (5b's first rescan polls) | superseded (S1, MD24-2) |
| D23-E12 (Balance refreshed when a Rescan ends) | superseded (S1, S2), generalised as §12.2 "No amount read before the latest run reached Watching" |
| D23-E6, D23-E11 | moot (S1), as the author record says |
| PMD-2, PMD-3, PMD-5, PMD-7c, 7e, 7k, 7o, 7p, ruling R2, ruling R3, D23-E13 | folded (body text) |
| PMD-1, PMD-4 (the dialog), PMD-6, PMD-7a, 7b, 7d, 7g to 7j, 7q, 7r, 7s, ruling R4 | stand (they decide points draft 24 leaves open) |
| r2 fold's placement moves (`balance_refresh`'s Reconnecting clause; PMD-7b in `send_change_address`) | the first gone with its row; the second stands |

## 5. Deferred minors re-owned

Every item owned by "GUI plan re-fold onto draft 24" and every item of the plan's
draft 9 table owned by "UI spec draft 24" now has a D23 phase or is settled. In FOLLOWUPS
each is tagged at its end (`[d24 → D23-n]`, `[→ D23-n]` or `[settled by draft 24
(<rule>)]`; 71 tags), and each entry's Owning phase line says so; the plan's table
"D23 follow-up reconciliation" has one row per item.

| Entry | Items | Owner |
|---|---|---|
| `ui-spec-d23-r1` to `-r11-deferred-minors`, `[d24]` items | r1 create M-1, M-4, M-5; r2 create M-1, M-2, M-3 (legend), N-1; r3 create M-1, M-3; r4 create M-1, M-2 | D23-3 |
| same | r1 restore M2; r2 restore M6; r3 restore M1; r4 restore M1 | D23-4 |
| same | r1 restore M3; r2 restore M5; r5 restore M2; r10 restore N1 | D23-5 |
| same | r2 restore M1 | D23-6 |
| same | r2 send M-2; r3 send M-3, N-1; r6 send M-2 | D23-7 |
| same, settled by draft 24 | r3 send M-1, M-2; r4 send M-3; r5 restore M1, send M-1 (S1, MD24-1); r6 restore M1, send M-1; r7 restore M1, M2; r8 restore M1; r9 restore M4; r10 restore M1; r11 restore M2; r2 restore M3, r4 restore M3 (S3); r2 send M-4 (r1 I-5) | none |
| `ui-spec-d24-r1-node-restore` | M-1, M-2, M-6, N-1, N-2 → D23-2; M-3, M-4, M-5, M-7, M-8 → D23-5 | as listed |
| `ui-spec-d24-r1-create-balance-send` | M-3, M-5, N-4 → D23-3; M-2, N-1, N-2, N-3 → D23-6; M-1, M-6, M-7, M-8, M-9 → D23-7; M-4 settled by draft 24 (R14, E34) | as listed |
| `ui-spec-d24-r2-node-restore` | M-1 to M-4, N-1 → D23-2; M-5, M-6 → D23-6; M-7 → D23-3 | as listed |
| `gui-plan-d23-r3-deferred-minors` (new) | build M-1 D23-2, M-2 D23-8; tests M-1 D23-2, M-2 D23-4, M-3 D23-3, M-5 D23-3, M-6 D23-3, M-7 D23-5, M-8 D23-2, M-9 D23-7, M-10 D23-6, M-12 D23-1, N-1 D23-5; M-4, M-11 settled by draft 24 | as listed |

Plan r1/r2 deferred minors that draft 24 removed are annotated (r1 tests M-11, N-2's
first half; r2 tests M-1, M-2, M-5, M-6, M-10 settled; r1 tests M-12, M-13 and r2 tests
M-8 reshaped; r2 build N-1 done by "Starts from"), as §5 grades them except M-6 (§3).

## 6. Gate

`KEEP_TARGET=1 bash scripts/plan-gate-d23.sh`, on 21fd767 plus the fold's diff (the
content of bada11c), `CARGO_TARGET_DIR` under `/scratch/code/shibboleth/`. New this
fold: part 4's reference check (`plan-d23-refs.py`: stale names outside "removed"
lines and Catches cells, every U/R/N/E/CHK id a draft 24 row, the journey ids draft
24's rows) and mutant check (`plan-d23-mutants.py`); part 6's stub rows are draft 10's;
part 7's red proofs for both new checks and the gate itself on a stale id. The mutant
check found one defect of this fold before commit: `default_cookie_paths`'s
"resolved again" case (a `%LOCALAPPDATA%` cookie appearing after a first Connect that
had resolved the same path) could not fail a resolve-once implementation; the case is
now Core 26.0 writing `%APPDATA%` after the first Connect resolved `%LOCALAPPDATA%`.

Full output (cargo's "Git tree is dirty" lines and blank lines removed):

```
Preparing worktree (detached HEAD 21fd767)
PASS working tree's diff applied to the scratch tree
Preparing worktree (detached HEAD 922027fe)
plan-gate-d23: refugium-wallet 21fd767 plus 4 uncommitted files, mr 922027fe, plan design/IMPLEMENTATION_PLAN_mr_gui_v1.md
PASS D23-0 lock diff is mr-codec's source line only
PASS D23-0 wizard_texts.rs: 2 paths repointed
PASS linux: fmt
PASS linux: nextest (full)
     Summary [  12.892s] 189 tests run: 189 passed, 4 skipped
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
  D23-3 default 51: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(create_round) & (test(=create_step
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
  D23-8 default 5: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(round_screens) & (test(=round_scree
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
plan-d23-coverage: ok: 269 tests, D23-0 7, D23-1 17, D23-2 52, D23-3 51, D23-4 25, D23-5 55, D23-6 23, D23-7 33, D23-8 6
PASS coverage --check
plan-d23-placement: 43 phase references checked, 0 misplaced
PASS placement check
plan-d23-refs: 61 spec ids checked against draft 24 (E 24, R 12, N 7, U 7, CHK 11 rows), 52 journey rows (JC 12, JR 26, JS 14), 13 stale-name patterns; 0 problems
PASS refs: no stale rule, every cited id and journey id is draft 24's
plan-d23-mutants: 117 rows new or changed since 21fd767, 117 with a Catches cell, 148 mutants run against their rows' values, 40 spec texts checked; 0 problems
  mutant lines: 148
PASS mutants: every new or changed row's named mutant fails its values
plan-d23-inventory: 13 test files hit, 13 listed, 36 goldens (108 files), 0 problems
PASS inventory: every grep hit listed, counts equal
    regtest: Core 310100: 2 of 2 rows passed
PASS regtest.sh Core 31.1, rows pass (exit 0)
    regtest: Core 260000: 1 of 1 rows passed
PASS regtest.sh Core 26.0, rows pass (exit 0)
    regtest: FAIL [   0.003s] (2/2) refugium-node::regtest_node regtest_core31_checks_pass
    regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)
PASS regtest.sh RED: a failing row (exit 1)
PASS RED: that run printed 'Starting 2 tests' (the old Starting-count check would have passed it)
    regtest: Core 310100: 2 rows run, 2 passed, expected 3 (log: target/regtest-310100.log)
PASS regtest.sh RED: a wrong count (exit 1)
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
  inner: plan-gate-d23: 10 passed, 2 failed (refs inventory)
NOT COVERED: scripts/regtest.sh on a real Core (its block runs here on stub crates and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight red proof and syntax only); whether a RED row's Expected matches the spec (the mutant check runs a hand-written one-row model of the spec per new or changed row and shows the named mutant failing the row's values, not that the model is the spec or that the implementer's test asserts them; rows unchanged since draft 9 have no mutant), and whether a row asserts only what its phase builds (the placement check reads phase references, not Expected cells); whether a cited id is the right one for its row (the refs check proves only that it exists in draft 24) and stale names outside its pattern list; whether each inventory disposition is right; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); the Slint screens.
plan-gate-d23: 98 passed, 0 failed
```

Mutant lines (`python3 scripts/plan-d23-mutants.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md -v`
prints all 148), for example:

```
  default_cookie_paths: mutant "PMD-7f: always the first path" fails 2 of 6 cases, e.g. ('windows', set(), False) gives %APPDATA%\Bitcoin\signet\.cookie, the row expects %LOCALAPPDATA%\Bitcoin\signet\.cookie
  default_cookie_paths: mutant "resolved once at start-up" fails 1 of 6 cases, e.g. ('two-connects',) gives ('%LOCALAPPDATA%\\Bitcoin\\signet\\.cookie', '%LOC, the row expects ('%LOCALAPPDATA%\\Bitcoin\\signet\\.cookie', '%APP
  elapsed_display_text: mutant "start reset at each item 7 pass" fails 1 of 7 cases, e.g. (3700, 'pass at 3000') gives Elapsed: 0 h 11 min, the row expects Elapsed: 1 h 01 min
  run_e18_node_not_reachable: mutant "keeps "scanned"" fails 36 of 36 cases, e.g. ('Check', 'R1') gives (True, 'Node not reachable', True, 'S', None), the row expects (True, 'Node not reachable', False, 'S', None)
  run_e18_node_not_reachable: mutant "clears the session's setup" fails 36 of 36 cases, e.g. ('Check', 'R1') gives (True, 'Node not reachable', False, None, None), the row expects (True, 'Node not reachable', False, 'S', None)
  balance_shown_only_when: mutant "another order (items 1 and 2 swapped)" fails 1 of 13 cases, e.g. (('kept', False), ('synced', False)) gives item2, the row expects item1
  balance_shown_only_when: mutant "draft 23's amounts during Watching, earlier scan" fails 1 of 13 cases, e.g. (('run', '5a'),) gives amounts, the row expects item3
  send_fee_field: mutant "f64, truncated" fails 2 of 4 cases, e.g. 1.001 gives (1000, '1.000'), the row expects (1001, '1.001')
```

Red proofs, in the output above: the regtest runner on a failing row, a wrong count and
a wrong Core; coverage, placement, inventory; refs on a stale id (E21), a deleted rule
named (Reconnecting) and a journey row altered; mutants on an emptied Catches cell,
draft 9's fee value (r3 tests I-1 reproduced: the f64 mutant passes) and a row reverted
to draft 9; codec-check, unwrap-deny, deny, xvfb, g13, the cite check; and
`plan-gate-d23.sh` itself, whose inner run on a plan copy with a stale id and an
inventory row removed fails exactly `refs` and `inventory`.

## 7. STOPs

None. No draft 24 rule needed a decision the spec does not make to be planned, no plan
need contradicts draft 24, and no gate check failed without an obvious fix.

Open points the build will meet (not STOPs: no row asserts them, and the implementer
protocol makes each a STOP of its phase if the build needs it; Brian may rule them
before D23-3):

- the consent tick at step 4: a Mint job (a tip read) or a bare `api::create` call at
  the last Mint's tip (`ui-spec-d24-r1-create-balance-send-deferred-minors` M-5;
  `create_step4_consents` passes either way);
- Mint pressed again on a Minted card, then ended by row R10 or R14: whether the earlier
  card stays (`…create-balance-send…` N-4, `ui-spec-d24-r2-node-restore-deferred-minors`
  M-7).

## 8. Not covered

The gate's own line:

NOT COVERED: scripts/regtest.sh on a real Core (its block runs here on stub crates and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight red proof and syntax only); whether a RED row's Expected matches the spec (the mutant check runs a hand-written one-row model of the spec per new or changed row and shows the named mutant failing the row's values, not that the model is the spec or that the implementer's test asserts them; rows unchanged since draft 9 have no mutant), and whether a row asserts only what its phase builds (the placement check reads phase references, not Expected cells); whether a cited id is the right one for its row (the refs check proves only that it exists in draft 24) and stale names outside its pattern list; whether each inventory disposition is right; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); the Slint screens.

Also: the text formats draft 24 leaves to the implementer (R10's and Node error's
"code and message", the `<blocks>` number's form in the read line) are asserted by
containment, not by an exact string; no review has run on draft 10.
