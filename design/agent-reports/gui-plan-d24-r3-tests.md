r3-tests: 0C/1I/2M/1N

# GUI plan draft 10 (lane D23 on UI spec draft 24), review r3 (last), slice `tests`

Reviewer: Opus, medium effort. Read-only on `plan/ui-create-restore` at 0bf0551 (base
`origin/main` b11fae88). Scope: lane D23's RED rows and coverage table against draft
24's §4.2.1 (checks, U1 to U7, replies R1 to R4/R6/R8 to R14, N1 to N7, jobs table),
§12.1 (step 6, item 5a, E1 to E34, One setup per session, the elapsed-time display),
§12.2, §12.3 and §8.3 steps 1 to 5 with MR-1 to MR-3 (errata D24-E1, D24-E2).

## What was run

- `CARGO_TARGET_DIR=/scratch/code/shibboleth/review-gui-plan-d24-r3-tests-target nix
  develop .# -c cargo build --locked`: exit 0 (1 min 40 s); target dir removed.
- `nix develop .# -c cargo nextest run --help`: `--run-ignored <WHICH>`, `--no-tests
  <ACTION>`, `--no-fail-fast` present (the forms the plan's commands print).
- `python3 scripts/plan-d23-coverage.py … --check`: ok, 272 tests.
  `scripts/plan-d23-mutants.py`: 121 rows, 173 mutants, 0 problems.
  `scripts/plan-d23-timers.py`: `child.rs` 5, `launcher.rs` 4, 0 problems.
- `git grep` of the timer patterns at b11fae88 (child.rs:12 `use slint::{…, Timer}`,
  four `Timer::single_shot`, one `thread::sleep`; launcher.rs two `recv_timeout`, two
  `thread::sleep`).
- Locked crates: `i_slint_backend_testing::mock_elapsed_time` is public at 1.18.1;
  `arboard` 3.6.1 has `exclude_from_history` on Linux, macOS and Windows.
- The f64 values the rows cite (Python `math.trunc(v * scale)`): 1.001 → 1000, 2.01 →
  2009, 0.29 → 28,999,999, 1.15 → 114,999,999, 0.00000029 → 28. All as the rows say.
  (`20999999.97690000` is exact through f64, so that one case cannot catch f64. The
  other cases in the row do.)
- r2 I-3's deviation (reason U3 added): checked against `/scratch/code/bitcoin` at
  v31.1. `bitcoind.cpp` L286-287 calls `Interrupt` and then `Shutdown`.
  `InterruptHTTPServer` installs `http_reject_request_cb` (HTTP 503) before `StopRPC`
  runs (`init.cpp` L305). `RescanFromTime`'s scan ends `USER_ABORT` on a shutdown
  request (`wallet.cpp` L1997-1999). `importdescriptors` throws "Rescan aborted by
  user." only on `IsAbortingRescan()` (`fAbortRescan`, set by `abortrescan`). So the
  stop does not give R8, and the row's set (R4 with U2 or U3, R12, R13) is complete.

## Earlier Importants: status

- r1 tests I-1 to I-4 (fold 3714000): present as the record says (the
  `MonotonicClock` seam; `round_no_call_on_mock_time` with its frozen-count scan;
  `no_read_timeout` asserting `Ok(None)`; MR-3 cases (e) and (f), and *Known open
  points*). Confirmed as r2 confirmed them.
- r2 tests I-1 (fold fc2c944): fixed. `watch_item6_no_percentage` and
  `elapsed_display_redraw_no_call` now have three cases each (import, 5a, item 7
  pass). `round_no_call_on_mock_time` lists every job in progress and the at-rest
  states. Widening (3) is right: an Elapsed line moving from "0 h 00 min" to "1 h 01
  min" after 61 minutes is the only change, which fits a first long call sent at test
  clock 0.
- r2 tests I-2: fixed. Case (a) rests on §12.3 Build's condition list, which names no
  Review, and on JS-12. Read as right.
- r2 tests I-3: fixed. U3 is right, as shown above. Dropping the Catches clause is
  right too: item 6 and E25 both clear "scanned", so that clause could not fail this
  row. `run_e18_node_not_reachable` (from "scanned" held, the reply at item 2) and
  `run_journey_seat_checks_then_restart` pin it.
- The r2 sweep's 12 rows: each Before now holds the thing its row asserts is removed.
  One row of the same class was missed (I-1 below).
- Re-fold (`gui-plan-d24-refold.md`): plan r3 build I-1 and tests I-1 and I-4 are
  folded as stated (Test seams; `send_fee_field` 1.001 and 2.01; the change-chain
  outputs in `send_from_list`, `send_everything`, `send_call_arguments` and
  `regtest_send_psbt_member_inputs_only`). Tests I-2 (Rescan) and I-3 (Reconnecting,
  give-up) are truly settled by S2 and S1: draft 24 has neither a Rescan button nor
  Reconnecting.

## Important

### I-1 [refold] `receive_shown_only_when` never starts with an address on screen, so "an address only while Balance shows amounts" cannot fail for a Receive that keeps its latest address

Location: D23-6, `crates/refugium-view/tests/receive.rs`, row `receive_shown_only_when`.
Its mutant model (`scripts/plan-d23-mutants.py` L881, `recv_gate`) has no "address
already held" input.

Rule: §12.2 Receive says "It shows an address only while Balance shows amounts, and
Balance's text in its place otherwise". §12.1 item 5a and row E11 say: "§12.2 and §12.3
show the doubt text in place of every amount and address meanwhile". The same section
also says "The address stays on screen until the next Receive read" (RCV-7). A build
can take that sentence alone: it holds the latest read's address and shows it whenever
the node is Synced, clearing it only on a new read or on row E18 (whose text names
"every amount and address").

Failure scenario: Receive at Address ready, then one of these. (1) JR-17: the holder
types another card (row E1) and Checks it. Receive still shows setup A's address
while the holder thinks they are working on setup B. (2) JR-23: the holder Connects
to another node or datadir (row E25, Synced). (3) JR-18: the holder adds seat checks,
then presses Check and "Watch this setup"; during the run, or while item 5a rescans
after an E25, the doubt text should replace the address. In each case the build
shows the old address where §12.2 shows text, and a payer can be given it.

Why no row fails it:
- `receive_shown_only_when`'s cases have no Before, so with no earlier read there is
  nothing to keep.
- `balance_node_not_reachable` starts from Address ready, but only for rows R1 to R4,
  R12 and R13. That is E18, which this build handles.
- `receive_same_until_payment` asserts that the address stays.

The tool does not fail closed (it shows an address), so the likelihood test does not
apply. This is an unfailable test for a behaviour rule, the same class (B) the r2
sweep fixed in 12 other rows.

Fix text (`receive_shown_only_when`, Expected). Replace "in each case of
`balance_shown_only_when` where Balance shows no amounts (items 1 to 8, each named),
Receive shows that same text in place of the address" with:

> each case starts from Receive at Address ready (a Receive read made while Balance
> showed amounts, its address on screen) and reaches one case of
> `balance_shown_only_when` where Balance shows no amounts, by the event named, each
> case named:
> - item 1: the Node screen's Connect giving Node not reachable (check 2, row N3);
> - item 2: a seat check changed (row E1), and separately the Node screen's Connect
>   giving Synced (row E25);
> - item 3: a Connect giving Synced, then Check and "Watch this setup", with item 5a's
>   first `rescanblockchain` held open;
> - item 4: Check and "Watch this setup" with the same inputs, the run's item 4
>   `getwalletinfo` held open;
> - item 5: that run ended by row E22 (a reply of row R8 to its `listwallets`);
> - item 6: Balance's Refresh finding `scanning` `{"progress": 0.4567}`;
> - item 7: Balance's Refresh ended by row R10, and separately by row R14 (check 6);
> - item 8: Check and "Watch this setup" with the same inputs reaching Watching by row
>   E12.
>
> In each case Receive shows that same text in place of the address, and the earlier
> address is not on screen

Then keep the rest of the cell ("and the scripted Core receives no …").

Catches, append: "; and a Receive that keeps its latest read's address until its next
read or row E18 (`receive_same_until_payment`'s rule read alone: the earlier address
still shown after E1, E25 or during a run, which a case with no address before it
cannot see)".

Mutant model: give `recv_gate` a held-address input, so the named mutant fails under
the new Before and passes under the old one, as the r2 fold did for its sweep rows.

## Minor

- M-1 [refold] `send_disabled_states` has no case that starts with Send enabled
  (From chosen). A Send whose enabled state is worked out once, when the screen
  first opens, passes every listed case. `send_node_not_reachable_drops_unsaved`
  covers item 1 only. Likelihood test:
  (1) Build's own calls still pass row R14 and, with the kept results gone, Build
  ends at its reads or Core refuses. That is not quite fail-closed, but it gives no
  wrong PSBT. (2) No printed command fails.
  (3) Conditions: a build that does not re-bind Send's enabled state to the model,
  and the holder going from Send to Restore and back without a re-open re-evaluating
  it.
  Fix: give the row the same Before as I-1 ("from Send open and enabled, From chosen")
  for the events I-1 lists.
- M-2 [refold] §8.3 consents: unticking a ticked consent on a Minted card is
  undecided. So is going from Advanced to Guided on a `wsh` preset, where PMD-7i
  drops the ticks with no step 1 change. Either the card clears (a change, §8.3
  Gating "Any change after Minted"), or it stays ("only a change to steps 1 to 3
  clears it"), or the untick runs a Mint (D24-E1 names only the tick). No row asserts
  any of these.
  No wrong card: the kept card is what mr minted under a consent the holder gave, and
  its kit notes print mr's same-seed text.
  Conditions: Advanced; a setup that needs a consent (one seed on two seats); and an
  untick after Minted followed by a Save.
  Owner D23-3: a STOP if the build meets it.

## Nit

- N-1 [fold] `round_no_call_on_mock_time` advances 61 minutes, so a timer with a
  longer period (a 2-hour re-check, say) fires in no case. Neither does a Slint
  `changed` callback on an `animate`d property, which is not a `Timer {` element.
  Neither form is a plausible reading of draft 23 or 24. The FOLLOWUPS M-4 family
  holds the rest of the scan's blind spots.

## The brief's timer-scan attack (r1 I-2 deviation)

- A pattern outside the four: the r2 M-4 forms escape (a `Timer` field, `TimerMode`,
  `use std::thread::{self, sleep}`, `park_timeout`, `wait_timeout`). One sharper case:
  a real-time thread in `mr-gui` that calls `sleep(…)` after a bare import escapes
  both parts. The scan misses it, and the mock time does not drive real threads.
  Still Minor (r2 M-4 names the form). An implementer would have to write a poll S1
  forbids, in a form outside the conventional ones.
- A call from an existing launch timer: a count-preserving edit inside `child.rs`'s
  `Timer::single_shot` closures escapes. The in-process tests never run `child.rs`,
  and `xvfb_round_restore_window` does not advance time. Still Minor (r2 M-4).
- A `.slint` animation: N-1.
- No case now lets a `slint::Timer` in `round_timers.rs` call Core in a listed state:
  the r2 fold's state list covers every job in progress and every resting state the
  spec names.

## Known gaps graded (from the brief)

- The consent tick while the node is not Synced: **Minor** (already
  `gui-plan-d24-r1-deferred-minors` tests M-1, with a planned D23-3 STOP). Both
  options fail closed: a job other than a Connect runs only while Synced (§4.2.1
  "Which values a job uses"). Conditions: Advanced; a consent refusal on screen; the
  node leaving Synced before the tick (another job's R1 to R4, R12 or R13 reply, or
  a failed Connect).
- A re-Mint ending in mr code 1 or 2: decided by MR-3 and pinned by cases (e) and (f).
  The residue is `gui-plan-d24-r2-deferred-minors` M-3 (code 0 with `None`).
- MR-3 does not say when the "This Mint was refused" panel goes: **Minor** (already
  `gui-plan-d24-r2-deferred-minors` M-1). (1) No wrong card: Save writes the kept
  card's lines, pinned by (e) and (f); a panel left under a later fresh card is
  misleading text only, and a re-Mint gives the same card. (2) No printed command.
  (3) Conditions: a re-Mint that mr refuses on unchanged inputs (only a later tip can
  cause one; no fixture at 922027fe does), then a further Mint or a change to steps
  1 to 3.

## Case table (rules in this slice; only cases with no pin, or with a weak one)

| Rule | Case | Pinned by |
|---|---|---|
| §12.2 Receive "only while Balance shows amounts" | an address on screen, then E1, E25 or a new run | none (I-1) |
| §12.3 "Send enabled only while Balance shows amounts" | Send enabled, then E1, E25 or a run | none (M-1) |
| §8.3 consents | an untick, or Advanced to Guided on `wsh`, after Minted | none, undecided (M-2) |
| §8.3 consents (D24-E1) | a tick while not Synced | none, undecided (known; Minor) |
| D24-E2 | the refusal panel's lifetime | none, undecided (known; Minor) |
| D24-E2 | a re-Mint shown as code 2 (code 0 `None`, code 3) | none (r2 M-3) |
| §12.2 Receive | its Refresh while Receive shows item 8's text | none (r2 M-5) |
| §4.2.1 check 2 | the 10-second connect timeout passing | configured value only (r1 M-3) |
| §12.1 elapsed display on §12.3 | the two lines under Send's text | none (r1 M-7) |
| §12.1 E6 | a new run's elapsed start | none (r1 M-6) |
| §12.1 "each session at the current tip" | a different tip in session 2 | no failing value (r2 N-1) |

The other rows of the checks table, U1 to U7, R1 to R14, N1 to N7, the jobs table, E1
to E34, FACTS, ONE-1, ELAP-1, BAL-1 to BAL-6, RCV-0 to RCV-8, SND-1 to SND-14 and
§8.3 steps 1 to 5 each have a row whose values a wrong build fails, as far as read.
"D23 rows removed by draft 24" drops nothing draft 24 still has. Each dropped id
(CHK-10, R0, R5, R7, E10, E15, E16, E17, E19, E21, E27, E28, SND-2) is absent from
draft 24's tables. Each "none" replacement (`reply_r10_retry_states_by_checks_table`,
`watch_poll_replies`, `run_e15_rescan`, `run_e27_r0_dropped`) pins a rule that S1, S2
or MD24-9 deleted.

## Advice lens

Each piece of advice was followed literally:
- R14's "press <button>" for Check, Mint (the tick's Mint included: case (b) mints
  with the consent kept), Refresh and Build PSBT: each button is enabled again.
- U1 to U7's "Press Retry": Retry runs a Connect, then E25, then the check-again text,
  which names Check and "Watch this setup" (both enabled once Synced), then item 5a,
  then Watching.
- Scanning's "Press Check again": a run from item 2, which reaches 5a.
- The one-setup text: a restart is the only way out, as the text says.
- Balance item 5's "Open step 6 to go on." for Wallet unusable leads to a step with
  no action of its own (E6 lists no button for it). That is already
  `ui-spec-d24-r1-node-restore-deferred-minors` M-3, and it fails closed.

No advice gives a wrong card, a wrong binding or an unrunnable command.

## Run what you print

Only I-1 and M-1 are rows that pin a rule they cannot fail on. Every other behaviour
row in the slice asserts a call record, a state or a value. This slice prints no mr
invocation. The nextest flag forms were checked above.

## Re-grade of deferred minors whose text the r1 or r2 fold changed

- `gui-plan-d24-r2-deferred-minors` M-1, M-3, M-4 and M-5: still Minor (above; M-4
  widened by the attack section, not raised).
- `gui-plan-d24-r1-deferred-minors` tests M-1 (the tick while not Synced) and M-2
  (`run_inputs_disabled_per_job` lacks the ticks): still Minor. The `JobLock` refuses
  a second job anyway (`one_core_job_at_a_time`), and case (c) covers a Run.
  Tests N-1: still Minor (part of M-4).
- `gui-plan-d24-r1-deferred-minors` build M-4 (no wall clock for `mr-gui`'s screen
  tests): still Minor. Check 7 reads the tip's `time`, and the jobs use `mediantime`,
  so a ScriptedCore can serve `time` near now while `mediantime` stays at the
  fixture's 1,790,985,704 (2026-10-03).
- `gui-plan-d23-r1-deferred-minors` tests M-8 (race-dependent regtest rows): still
  Minor. The r2 fold made `regtest_restart_during_import` accept every stop outcome,
  but a stop that lands after the cookie read that follows item 7 still gives
  Watching and fails a correct build. That failure is loud (a red regtest job, no
  wrong product behaviour). A fixture that holds the import open (a chain long
  enough for a timestamp-0 scan to take seconds) is the fix the item already names.
- `ui-spec-d24-r1-create-balance-send-deferred-minors` M-8 (Review and Save after E1
  and E25): still Minor. A PSBT saved there was built from the session's one setup.
- `ui-spec-d24-r1-node-restore-deferred-minors` M-5 (step 6 Watching after E25):
  still Minor (Continue opens Balance's check-again text).

None is now C or I.

Design concern (ungraded): the plan holds three "only while Balance shows amounts"
rows (Balance, Receive, Send), each of which repeats `balance_shown_only_when`'s case
list. A shared Before ("from amounts, an address and an enabled Send on screen") for
all three would stop the class in I-1 from recurring row by row.
