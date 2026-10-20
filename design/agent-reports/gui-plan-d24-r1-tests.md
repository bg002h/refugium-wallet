r1-tests: 0C/4I/9M/1N

# GUI plan draft 10 (lane D23 on UI spec draft 24), review r1, slice `tests`

Reviewer: Opus, medium effort. Read-only on `plan/ui-create-restore` at 001865f (base
`origin/main` b11fae88). Scope: the lane's coverage table and every RED row against
draft 24's behaviour tables (§4.2.1, §8.3 steps 1 to 5 with MR-1/MR-2, §12.1, §12.2,
§12.3), and "D23 rows removed by draft 24".

## What was run

- `cargo build --locked` in `/scratch/code/shibboleth/review-gui-plan-d24-r1-tests-target`
  inside `nix develop .#`: exit 0 (2 m 10 s). Target dir removed afterwards.
- `python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md --check`:
  `ok: 271 tests, D23-0 7, D23-1 17, D23-2 52, D23-3 53, D23-4 25, D23-5 55, D23-6 23,
  D23-7 33, D23-8 6`. `--filters D23-6` prints a 21-row nextest expression and 2
  regtest rows (matches the tables: balance.rs 9, receive.rs 11, balance_behaviour.rs 1).
- D23-0 step 3's printed check, `cargo nextest run --locked -p refugium-view -E
  'binary(wizard_texts) & (test(=preset_descriptions_are_the_pinned_mr_sources) |
  test(=preset_notes_are_the_pinned_mr_sources))'`: "Starting 2 tests across 1
  binary", 2 passed (at today's pin; the command parses and selects 2).
- `cargo nextest run --help` (0.9.140): `--run-ignored`, `--no-tests`, `--no-fail-fast`
  exist (the regtest runner's flags).
- "D23 rows removed by draft 24" against the draft 9 lane (`21fd767`): every RED-row
  name in draft 9 and not in draft 10 (extracted from both lanes' tables) is listed in
  the removed table, and every listed name is gone. Nothing dropped silently. The four
  "none" replacements (`reply_r10_retry_states_by_checks_table`, `watch_poll_replies`,
  `run_e15_rescan`, `run_e27_r0_dropped`) pin rules draft 24 deleted (R10's Retry, the
  poll, Rescan, R0): checked against the spec text.
- f64 truncation values the rows claim (python): `1.001`×1000 → 1000, `2.01`×1000 →
  2009, `0.29`, `1.15`, `0.00000029` ×1e8 → 28,999,999, 114,999,999, 28; `0.4567`×100
  floor 45. All as the rows say.
- Slint 1.18.1 source (`i-slint-backend-testing-1.18.1/testing_backend.rs` L50-60,
  L226-234): `mock_elapsed_time` advances only Slint's animation tick and fires Slint
  timers; `std::time::Instant::now()` does not move (I-1 below).
- Plan r3 tests Importants against the re-fold record: I-1 folded (`send_fee_field`
  1.001 / 2.01, values above); I-2 settled (S2: no Rescan); I-3 settled (S1: no
  Reconnecting); I-4 folded (`send_from_list`, `send_everything`, `send_call_arguments`,
  `regtest_send_psbt_member_inputs_only` carry the change-chain output). All four hold.

## Important

### I-1 [refold] `elapsed_display_redraw_no_call` cannot pass on the seam the plan fixes

Location: D23-5, `crates/mr-gui/tests/restore_behaviour.rs`, row
`elapsed_display_redraw_no_call`; "Test seams", *Clocks* ("The elapsed-time display's
model takes the monotonic clock's value at the run's first long call and now
(`std::time::Instant` in `mr-gui`); `mr-gui`'s tests drive its redraw with the Slint
testing backend's mock time").

Failure: the row advances the Slint testing backend's mock time by 61 s and expects
"Elapsed: 0 h 01 min". `i_slint_backend_testing::mock_elapsed_time` (1.18.1,
`testing_backend.rs` L50-60) advances `CURRENT_ANIMATION_DRIVER`'s tick and fires the
timers; it does not move `std::time::Instant`. A correct build on the fixed seam (both
clock values from `Instant`) has its redraw timer fire after 61 mock seconds, computes
`Instant::now() - start` ≈ milliseconds, and still shows "0 h 00 min": the row fails
with the rule kept. The seam is "fixed here, not by the implementer", so the
implementer cannot change the clock source without a STOP, and D23-5 cannot close
GREEN as planned.

Fix text (Test seams, *Clocks*, replace the elapsed sentence): "The elapsed-time
display's model takes two monotonic clock values, the run's first long call's and
now's. `mr-gui` reads both from a `MonotonicClock` it is given (production:
`std::time::Instant`); its tests pass a test clock, and `elapsed_display_redraw_no_call`
advances that clock and the Slint testing backend's mock time
(`i_slint_backend_testing::mock_elapsed_time`) by the same 61 seconds, the mock time
firing the once-a-minute redraw timer." And add to the row's Catches: "a redraw that
reads the time from somewhere other than the clock it is given (the test clock's 61
seconds not shown)".

### I-2 [refold] S1 ("no call on a timer") has no pin in `mr-gui`, where every timer lives

Location: D23-2 `no_timer_in_node_or_models`, `no_call_without_a_job`,
`checks_no_rerun_by_themselves`; D23-6 `balance_reads`, `receive_same_until_payment`;
the crates table ("`mr-gui` … the two local timers the spec gives … neither makes a
Core call").

Failure: every S1 row but one is a `refugium-node` or `refugium-view` test: the
source scan covers only `crates/refugium-node/src/` and `crates/refugium-view/src/`,
and the model rows' "fake clock advanced by 61 minutes" moves only the model's
`Clock`. The plan puts the timers in `mr-gui` (Slint timers), so draft 23's 60-second
Balance refresh, its Receive re-read, or a 5-second Connect re-run of state 2a,
written as a `slint::Timer` in `mr-gui` that calls the model's Refresh or Retry, passes
every row: `balance_reads`' and `receive_same_until_payment`'s Catches name exactly
that wrong build ("draft 23's 60-second refresh", "the address replaced by the
60-second refresh") but cannot see it. The one `mr-gui` row, `elapsed_display_redraw_no_call`,
watches only step 6 during an import. S1 is Brian's ruling and §4.2.1 states it as a
guarantee ("No call is made on a timer … an amount or address on screen changes only
when the holder opens its screen or presses Refresh"). Not a refusal, so the
likelihood test does not apply.

Fix text: add to D23-8, `crates/mr-gui/tests/round_screens.rs`:

| `round_no_call_on_mock_time` | NODE-1; S1; RCV-7 | with a ScriptedCore that records every call, each round screen in each state it can rest in (the Node screen Synced and in each failing state; Create step 3 and step 4 Minted; Restore step 5 Checked, step 6 Watching, Scanning, Core refused and Import failed; Balance with amounts and with the check-again text; Receive at Address ready; Send with a Review; each case named): the Slint testing backend's mock time advanced by 61 minutes makes no call and changes no amount or address on screen; and `crates/mr-gui/src/` holds `slint::Timer` or `Timer::` only at the elapsed-time redraw and the clipboard clear (a source scan, as `no_timer_in_node_or_models`) | a `slint::Timer` in `mr-gui` that refreshes Balance or Receive, or re-runs a Connect (draft 23's 60-second refresh and 5-second re-runs) |

and extend the coverage table's NODE-1 links (the script regenerates it).

### I-3 [pre-existing] `no_read_timeout` passes a client with any read timeout over 12 seconds

Location: D23-2, `crates/refugium-node/tests/transport.rs`, row `no_read_timeout`
("a reply after 12 seconds is used"; empty Catches, unchanged since draft 9).

Failure: §4.2.1 decides "no read timeout: Refugium waits as long as a call runs (an
`importdescriptors` with timestamp 0 'can take over an hour')". A client built with
`set_read_timeout(Some(Duration::from_secs(30)))`, or 300, or 3,600, passes the row,
and nothing else catches it: the regtest imports are short, and the scripted Core holds
a reply open for 6 seconds at most. On signet, a first restore's timestamp-0 import
without `-blockfilterindex=1` is the normal path, so such a client aborts it, classifies
the dropped connection as row R4 (Node not reachable, "no node answers at 127.0.0.1",
a wrong reason), clears "scanned", and every later run rescans and aborts the same way:
the holder never reaches Watching. Likelihood test: condition (3) fails (a long import
is the main journey, not an unusual state), so it stays I; and the rule is behaviour
the row cannot fail on.

Fix text (row's Expected and Catches): "the client's configured read timeout is none
(the configured value is asserted, as `connect_timeout_is_10s` asserts its own; with
`std::net::TcpStream`, `read_timeout()` is `Ok(None)` on the stream it sends on), and a
reply after 12 seconds is used" | Catches: "a read timeout of any length (30 seconds
and 1 hour both pass a 12-second reply alone)".

### I-4 [refold] A re-Mint ending in mr code 1 or 2 is undecided, and the plan points the implementer at the wrong open point

Location: D23-3 (`create_remint_failure_keeps_card` covers R10 and R14 only);
"Implementer protocol", *Known open points* ("for example, a Mint pressed again on a
Minted card and then ended by row R10 or R14, D23-3"); the Mint fold record
(`gui-plan-d24-mint-rulings.md` §4) names the gap but the plan does not.

Failure: MR-2 keeps the earlier card on "any other failure", so a re-Mint at a later
tip that mr refuses (code 1, or code 2) keeps it; but neither the spec nor the plan
says where §4.1.1's refusal state and its panel show beside the kept card, nor which
panel "Save as text file…" then writes (§8.3: "writes the panel's lines"). The reading
an implementer most easily takes, the latest panel, writes mr's refusal to
`kit-notes.txt`, and the close question, which "counts the card as saved" after a
save, then lets Refugium close with the card's kit notes saved nowhere: the only
record of the setup this round is lost, and mr refuses to mint it again at the new
tip. That is a wrong result (a file that claims to be the kit notes, and a skipped
close question), so rarity does not lower it. Conditions: Minted; Mint pressed again
with no change (JC-9, a listed journey); the later tip moves mr's answer to code 1 or
2 (rare: mr gave the same card at 324,699 and 324,700). Meanwhile *Known open points*
names as its example a case MR-2 has decided and a row asserts, so it sends the
implementer to the decided point and not to the open one.

Fix text: either take Brian's ruling now and add the case to
`create_remint_failure_keeps_card` ("(e) the re-Mint's `api::create` returns code 1
(a constructed `Outcome`): the earlier card, its panel and "Save as text file…" stay
as in (a); the refusal's failure lines and panel show <where Brian rules>; "Save as
text file…" writes the earlier card's panel lines; closing asks the close question
unless the earlier card was saved"), or, until he rules, replace *Known open points*'
example with: "for example (D23-3, both STOPs before GREEN): a re-Mint on a Minted card
that ends in mr's code 1 or 2 (where §4.1.1's refusal state shows beside the kept card,
and which panel 'Save as text file…' writes); and the consent tick while the node is
not Synced (disabled with Mint's 'waits' text, or records the consent)".

## Minor

- M-1 [refold] Consent tick while the node is not Synced (the Mint fold's first known
  gap). Graded Minor by the likelihood test: (1) fails closed: a tick-Mint is refused
  by the job rule ("a job other than a Connect runs only while the node is Synced"), or,
  if wrongly started, its own tip read meets R13/R12 or R14, or mints a valid card at a
  real tip (states 4, 8, 9, Node error); no wrong card or binding; (2) no printed
  command fails; (3) conditions: Advanced with a consent refusal on screen, then the
  node leaves Synced before the tick. Add a case (d) to
  `create_consent_tick_is_a_mint` once decided (covered by I-4's STOP text).
- M-2 [refold] `run_inputs_disabled_per_job` lists Create's Mint but not step 4's
  consent ticks, which D24-E1 added to §4.2.1's "every input that starts a job" list;
  `create_consent_tick_is_a_mint` (c) checks the tick against a Run only. The lock
  refuses the second job anyway (fails closed). Add "Create's Mint and step 4's consent
  ticks".
- M-3 [pre-existing] `check_2_not_reachable` has no case for the 10-second connect
  timeout passing (check 2 lists it beside refused and closed); `connect_timeout_is_10s`
  asserts the value only, so a timeout classified as Node error passes. Fails closed.
- M-4 [pre-existing] Where both "not Synced" and "a job runs" apply (a Retry's Connect
  running from Node not reachable), §8.3 Gating and §12.1's Check text give two
  disabled texts and no order; `create_step4_mint_disabled` and `check_waits_for_synced`
  test each alone. Text only.
- M-5 [pre-existing] `receive_addresses_disagree` covers a differing address only;
  §12.2 item 4's "no value with code 0" (Addresses disagree) has no case, so a build
  showing it as code 2 passes. No address either way.
- M-6 [refold] `elapsed_display_text` has no case for a new run after E6 (Try again /
  Retry / Check again): a display that keeps the first run's start passes. Local text
  only.
- M-7 [refold] `send_disabled_states` asserts Balance's text (the doubt text among
  them) but not the elapsed-time lines §12.1 says §12.3 shows under it ("§12.2 and §12.3
  show the same two lines").
- M-8 [refold] `run_e02_open_step_during_job_disabled`'s cases open steps 1 and 3
  only; E2's Event lists steps 1 to 4 and two ways (the rail, the flow's Back), and the
  table's own rule asks one case per alternative.
- M-9 [pre-existing] The seed rule is tested on the guard alone (D23-1) and on
  Create's key fields; no row asserts that Restore's card, plate and seat-check fields,
  Send's fields (§12.3 "Every field takes §4.6.1's seed rule") and the Node screen's
  fields use the guard (Pay to would send seed words to `validateaddress`).
  Secret-handling class: never C or I.

## Nit

- N-1 [refold] `no_timer_in_node_or_models`' pattern list misses `Condvar::wait_timeout`
  and `thread::park_timeout`; `no_call_without_a_job`'s real 6-second wait catches only
  short ones.

## Case table (rules in this slice; coverage table already links every row id)

| Rule | Cases | Pinned by | Uncovered |
|---|---|---|---|
| Checks 1-9, Node error | each check failing; 2's refused / closed / 503 / timeout; 7 at 2 h and 2 h + 1 s; 6 by IBD and by headers > blocks; order | `check_*`, `checks_stop_at_first_failure`, `check_node_error_at_connect` | 2's timeout (M-3) |
| U1-U7 texts | each reason at Connect and after | `check_*`, `reply_r*` | none |
| R1-R4, R6, R8-R14, first match | each row; R8's five messages; R10 per job; R14 per job × check; precedence | `reply_*`, `reply_first_matching_row` | none |
| N1-N7, Not connected | each row; R6/R8-R11/R14 and edits leave Synced | `node_states_table`, `node_screen_*` | none |
| Jobs table, lock, job end | 7 × 7 refusals; lines; end by last call or row | `one_core_job_at_a_time`, `job_ends_at_its_last_call_or_its_row`, per-screen disabled rows | consent ticks in the per-input list (M-2) |
| No background watching (S1) | no call between jobs; no re-run; no timer | node and model rows | `mr-gui` timers (I-2) |
| Timeouts | 10 s connect; no read timeout | `connect_timeout_is_10s`, `no_read_timeout` | any read timeout > 12 s (I-3) |
| Which values a job uses; cookie default | live edits; latest Connect; per-OS default and re-resolve | `job_values_latest_connect`, `default_cookie_paths` | none |
| Session tip, signet challenge | Connect/Mint/Check tips; 290000 / 280400 | `session_tip_latest_job`, `signet_challenge_shown_not_compared` | none |
| §8.3 steps 1-5, Gating, keys after a change | per step; per change kind | `create_*` | none |
| Mint job, MR-1 tick, MR-2 | tip read; R14/R10 on first Mint, tick, re-Mint; tick during a Run | `create_step4_request_tip`, `create_mint_tip_read_fails`, `create_consent_tick_is_a_mint`, `create_remint_failure_keeps_card` | re-Mint code 1/2 (I-4); tick not Synced (M-1) |
| §12.1 fields, step 5 table S5-1..5 | per field; each state | `restore_*`, `check_*` | none |
| Step 6 items 1-8, 5a, item 7 cookie | per item | `watch_*` | none |
| E1-E34 | per alternative and a violated case | `run_e*` | E2's steps 2, 4 and Back (M-8) |
| One setup per session, facts | set at item 4; never cleared; Mint free | `watch_item4_sets_session_setup`, `run_facts_session`, `run_one_setup_mint_free`, `run_e29_other_setup` | none |
| Elapsed-time display | text, rounding, start/stop, redraw, no call | `elapsed_display_text`, `elapsed_display_redraw_no_call` | redraw seam (I-1); new run (M-6) |
| §12.2 What Balance shows 1-8, Reads, Receive 1-4 | each item, precedence, read gating | `balance_*`, `receive_*` | code 0 no value (M-5) |
| §12.3 fields, Build order, change, call, Review, Save | per field; per call; E18 | `send_*` | elapsed lines (M-7) |

## Advice lens

Followed literally: R14's "press <button>" (Mint, Check, Refresh, Build PSBT each
re-runs its own job, which re-reads the tip); the check-again text (Check, then "Watch
this setup", reaches Watching through item 5a when "scanned" was cleared); the
one-setup text (a new session has no session's setup); Scanning's "Press Check again"
(E6, item 5 re-reads); Balance item 6's "Press Refresh"; U1-U5's "Press Retry" (a
Connect). None gives a wrong card, binding or an unrunnable command. U5 after another
datadir's cookie stays the deferred d24 r1 node-restore M-1.

## Run what you print

No row pins text alone where the rule is behaviour, except as already deferred
(`receive_open_rows_never` is vacuous while Receive hands out slot 0 only: gui-plan-d23
r3 tests N-2, still open).

## Re-grade of deferred minors whose text the re-fold or Mint fold changed

Re-read: `gui-plan-d23-r{1,2,3}-deferred-minors` items with `[d24: …]` or `[settled by
draft 24 …]` tags (r1/r2 tests M-1, M-2, M-5, M-6, M-8, M-10, M-11, M-12, M-13, N-2;
r3 tests M-1 to M-12, N-1), and the re-owned `ui-spec-d23-*` / `ui-spec-d24-*` items in
"D23 follow-up reconciliation" (including d24 r1 create-balance-send M-5, N-4 and d24
r2 node-restore M-7, settled by MR-1/MR-2). Each settlement holds against draft 24's
text. None is now C or I. The two Mint-fold gaps are graded above (I-4, M-1).

## Design concern (ungraded)

The slim plan puts S1's guarantee and the elapsed redraw in model tests while the
plan places every timer in `mr-gui`; the screen layer needs at least one row per
guarantee whose mutant lives there (I-1, I-2 are this one gap seen twice).
