r2-tests: 0C/3I/5M/1N

# GUI plan draft 10 (lane D23 on UI spec draft 24), review r2, slice `tests`

Reviewer: Opus, medium effort. Read-only on `plan/ui-create-restore` at 9a6d633 (base
`origin/main` b11fae88). Scope: lane D23's RED rows and coverage table against draft
24's §4.2.1 (checks, U1 to U7, R1 to R4/R6/R8 to R14, N1 to N7, jobs table), §12.1
(step 6, item 5a, the run-state table E1 to E34, One setup per session, the
elapsed-time display), §12.2, §12.3 and §8.3 steps 1 to 5 with MR-1 to MR-3 (errata
D24-E1, D24-E2).

## What was run

- `CARGO_TARGET_DIR=/scratch/code/shibboleth/review-gui-plan-d24-r2-tests-target nix
  develop .# -c cargo build --locked`: exit 0 (1 min 26 s); target dir removed.
- `python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md
  --check`: ok, 272 tests (D23-0 7, D23-1 17, D23-2 52, D23-3 53, D23-4 25, D23-5 55,
  D23-6 23, D23-7 33, D23-8 7).
- `python3 scripts/plan-d23-timers.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md`: at
  b11fae88 `child.rs` 5, `launcher.rs` 4; 0 problems.
- `git grep` of the four timer patterns, and of `\bTimer\b`, over `crates/mr-gui/src`:
  `child.rs:12` is `use slint::{ComponentHandle, RenderingState, Timer};`, a line the
  four patterns do not count (see M-4).
- "D23 rows removed by draft 24" against the draft 9 lane (21fd767): every draft 9 row
  name is either in draft 10's tables or in the removal table, and no removed name is
  still in draft 10's tables (a `comm` of the extracted names: both lists empty).
- `i_slint_backend_testing::mock_elapsed_time(ms)` at 1.18.1 (the lock's version): it
  is public from the crate root, advances the animation tick and fires due timers;
  `i-slint-backend-testing` is already a dev-dependency of `mr-gui`. nextest 0.9.140
  takes `--run-ignored` and `--no-tests`.

## r1 Importants: fixed as the record says

- I-1: "Test seams", *Clocks* now gives `mr-gui` a `MonotonicClock` passed to
  `shell::install`; `elapsed_display_redraw_no_call` advances the test clock, then the
  mock time, and Catches the `Instant` reader. Fixed.
- I-2: `round_no_call_on_mock_time` exists (mock-time part and the frozen-count scan).
  Fixed as recorded; attacked below (I-1 of this round, M-4).
- I-3: `no_read_timeout` asserts the configured value (`read_timeout()` is `Ok(None)`).
  Fixed.
- I-4: ruling MR-3, erratum D24-E2 and cases (e) and (f) of
  `create_remint_failure_keeps_card`; *Known open points* names the consent-tick
  point. Fixed.

## Important

### I-1 [refold] No row pins "no call" while item 5a's rescan runs, the state where draft 23 polled

Location: D23-5 `watch_item5a_rescan_by_itself`, `elapsed_display_text`,
`watch_item6_no_percentage`, `elapsed_display_redraw_no_call`; D23-8
`round_no_call_on_mock_time`.

Failure: §4.2.1 "No background watching" (ruling S1) and §12.1 item 5a/MD24-2: while
5a's `rescanblockchain` runs, step 6 shows the doubt text and the elapsed-time display,
and nothing is read from Core. Every "no call meanwhile" assertion covers the import
only: `watch_item6_no_percentage` holds `importdescriptors` open, and
`elapsed_display_redraw_no_call` runs "during a run's import". `round_no_call_on_mock_time`
lists only resting states (step 6 at Watching, Scanning, Core refused, Import failed),
no run in progress. So a `slint::Timer` in `round_timers.rs` (the one file where new
timers are allowed, and where the elapsed redraw already lives) that reads
`getwalletinfo`'s `scanning.progress` while 5a rescans, which is draft 23's
`watch_5b_progress` (PMD-7n, superseded by S1), passes every row: the scan allows the
file, and no mock-time case is in that state. S1 is a guarantee, not a refusal, so the
likelihood test does not apply.

Fix text:
- `watch_item6_no_percentage` Expected, append: "and, separately, while item 5a's first
  `rescanblockchain` runs (the scripted Core holds its reply open for 6 seconds), the
  screen shows the doubt text and the elapsed-time display, and the scripted Core
  receives no other call meanwhile"; Catches append: "and draft 23's progress poll
  during 5b's rescan (PMD-7n: a call during item 5a)".
- `elapsed_display_redraw_no_call` Expected: "during a run's import, and separately
  during item 5a's rescan (a ScriptedCore holding `importdescriptors`, or
  `rescanblockchain`, open; each a case)".
- `round_no_call_on_mock_time` states, add: "Restore step 6 while an import runs and
  while item 5a's rescan runs (the ScriptedCore holding the call open), and Balance
  showing item 3's doubt text".

### I-2 [refold] `send_node_not_reachable_drops_unsaved`: the setup removes the PSBT before the reply, so "the unsaved PSBT dropped" cannot fail

Location: D23-7 `crates/refugium-view/tests/send.rs`, row
`send_node_not_reachable_drops_unsaved` ("a PSBT built and not saved, the fields
changed back to the same values and Build pressed again: a reply of row R1, R4, R12
or R13 … the unsaved PSBT dropped").

Failure: §12.3 Build: "Any later change to From, Pay to, Amount, 'Send everything' or
Fee rate removes the Review block and the PSBT (a PSBT not yet saved is dropped)", and
`send_change_drops_psbt` pins it. Changing the fields and back is two changes, so when
the R-row reply arrives no PSBT is on screen. A build in which row E18 never drops an
unsaved PSBT ("Send's fields stay as typed and a PSBT not yet saved is dropped", §12.1
E18; JS-12) passes this row; nothing else asserts E18's drop (`run_e18_node_not_reachable`
asserts results, "scanned", the setup and a Minted card, not Send's PSBT). The row's
own Catches ("a Node not reachable that keeps the unsaved PSBT and its Save") is the
build it cannot see. The mutant model (`plan-d23-mutants.py` line 858) maps the reply
straight to "no PSBT", so the gate does not notice.

Fix text (Expected): "a PSBT built and not saved, its Review and 'Save unsigned PSBT…'
on screen; then, with no field change, (a) Build pressed again and (b) Balance's
Refresh pressed (a Balance read), each a case: a reply of row R1, R4, R12 or R13 (each
a case) to that job's first call gives Node not reachable: Send disabled with its
text, the fields kept as typed, the Review and 'Save unsigned PSBT…' gone and no PSBT
held; after Retry gives Synced, the check-again text until Check and 'Watch this
setup' reach Watching again". (Pressing Build is not a field change, so §12.3 keeps
the Review while it runs; E18 then drops it.)

### I-3 [refold] `regtest_restart_during_import` expects row R4 where the spec says the import returns

Location: D23-5 `crates/refugium-view/tests/regtest_restore.rs`, row
`regtest_restart_during_import` ("Core stopped during the import: the import's call gets
no reply (R4): Node not reachable, 'scanned' cleared").

Failure: draft 24 says the opposite of the row's premise. §4.2.1 "The node at each
job's start", Why: "at v31.1 a shutdown ends `importdescriptors`' scan as `USER_ABORT`,
which `RescanFromTime` ignores, so the call returns `success` true"; §12.1 item 7, Why:
"a shutdown during the scan can let the import return `success` true and item 7's
read be served". On a real Core 31.1 a correct build then meets row R12 (the cookie
file is gone, `DeleteAuthCookie` from `StopRPC`) before item 7's next request or at
the cookie read after item 7, not R4. The row either fails on a correct build (a STOP
in D23-5's regtest gate, on Brian's machine or CI) or, if the reply happens to be lost,
passes by timing. Its value is also misplaced: this is the only real-Core test of the
I-2 rule (the cookie read after item 7 that keeps "scanned" from being set after a
shutdown), and as written it asserts the reply the rule does not depend on.

Fix text (Pins and Expected): Pins "E18, E25, E11, R4, R12; item 7 (the cookie read
after its last reply)". Expected: "Core stopped during the import: the import call
returns or gets no reply, whichever the stop gives (§12.1 item 7, Why); the run ends
by row R4, R12 or R13 (the reason U2, U1 or U7, the one seen named in the assertion
message), never Watching: Node not reachable, 'scanned' not set, steps 5 and 6's
results cleared; restarted, Retry, Check and 'Watch this setup': item 5a rescans by
itself, then Watching". Catches: "a restart that keeps 'scanned', and a run that sets
'scanned' on the import's `success` true after a shutdown (Watching with no rescan)".
Coverage: add the row to R12's links (the script regenerates it).

## Minor

- M-1 [fold] (the known gap, graded) MR-3 does not say when the "This Mint was
  refused" panel goes: at the next Mint's start or result, or at the change to steps
  1 to 3 that clears the card (which would leave the panel with no card above it).
  No row asserts it, so an implementer must STOP or choose. Minor by the likelihood
  test: (1) no wrong card or data ("Save as text file…" writes the kept card's lines,
  pinned by (e) and (f)); (2) no printed command; (3) conditions: a re-Mint that mr
  refuses on unchanged inputs (only a later tip can do it; no fixture at 922027fe
  does, build M-3) and then a further Mint or a steps 1 to 3 change. Suggested
  ruling text for Brian: "the refusal panel goes when the next Mint job starts, and
  when a change to steps 1 to 3 clears the card"; then add a case (g) to
  `create_remint_failure_keeps_card`. Not filed in FOLLOWUPS yet (the r1 fold record
  §4 names it only).
- M-2 [fold] Advice lens, case (f) of `create_remint_failure_keeps_card`: §4.1.1's
  code-2 text "… This is a bug in Refugium; nothing was saved." shows directly under
  a kept card the holder has saved. Read literally, it tells the holder their
  kit-notes file was not saved. Wrong action: an extra save (harmless). Spec text
  (frozen); FOLLOWUPS.
- M-3 [fold] D24-E2 covers "code 1, code 2, or a result shown as code 2"; (e) and (f)
  test codes 1 and 2 only. No case for a re-Mint returning code 0 with `None` or code
  3 (both shown as code 2), so a build that sends those to the first-Mint path (the
  card replaced) passes. Add a case (g): "a constructed code-0 `Outcome` with `None`:
  as (f)".
- M-4 [fold] (re-grade of `gui-plan-d24-r1-deferred-minors` tests N-1, whose row the
  r1 fold wrote) The scan's four patterns also miss a `Timer` reached without
  `Timer::`: a `#[derive(Default)]` struct field of type `Timer`, `let t: Timer =
  Default::default();`, `use std::thread::{self, sleep}` then `sleep(…)`. The base
  already uses the braced import form (`child.rs:12`, uncounted). A count-preserving
  edit inside `child.rs`'s existing `Timer::single_shot` closures also passes, and the
  in-process tests do not run `child.rs` (the mutant model's own docstring says so).
  Stays Minor: the mock-time part catches any such timer in the states it lists (once
  I-1 adds the in-progress ones), so both a state outside the list and an escaping form
  are needed. Fix: scan `\bTimer\b|TimerMode|sleep\(|park_timeout|wait_timeout|recv_deadline`
  and recount the base with `scripts/plan-d23-timers.py`.
- M-5 [refold] Advice lens, `receive_shown_only_when`: Receive shows Balance's item 8
  text, "Press Refresh to read this setup's amounts.", in place of the address
  (for example after Balance was opened while a Mint ran, so it read nothing). No row
  decides whether Receive's own Refresh is enabled then. §12.2 gives two conditions
  ("the same conditions as Balance's read (Balance showing amounts)"), and they differ
  in that state. Fails closed (no address). Add a line to the row naming the state
  Receive's Refresh is in for each of items 1 to 8, or STOP on it.

## Nit

- N-1 [pre-existing] `watch_each_session_current_tip` ("a new session reruns steps 5
  and 6 at the current tip") has no value that a wrong build fails (empty Catches):
  give it the export's `height` as the new session's Check tip read (for example
  324,701 against 324,700).

## Known gaps graded (from the brief)

- The consent tick while the node is not Synced: Minor (already `gui-plan-d24-r1`
  tests M-1, and a planned D23-3 STOP). Both options fail closed (no Mint job can
  start unless Synced, §4.2.1 "Which values a job uses"). Conditions: Advanced, a
  consent refusal on screen, and the node leaving Synced before the tick.
- A re-Mint ending in mr code 1 or 2: decided (MR-3), pinned by (e) and (f); residue
  in M-1 and M-3.
- The MR-3 panel's lifetime: M-1.

## Case table (rules in this slice; gaps only, where a case has no pin)

| Rule | Case | Pinned by |
|---|---|---|
| S1 / item 5a | a call while 5a's rescan runs | none (I-1) |
| E18 (Send) | unsaved PSBT on screen when the R-row reply arrives | none: the row's setup removes it (I-2) |
| E18 / item 7 on real Core | a shutdown during the import that returns `success` true | none; the row expects R4 (I-3) |
| D24-E2 | re-Mint "shown as code 2" (code 0 `None`, code 3) | none (M-3) |
| D24-E2 | the refusal panel's lifetime | none, undecided (M-1) |
| §12.2 Receive | its Refresh while it shows item 8's text | none, undecided (M-5) |
| §4.2.1 check 2 | the 10-second connect timeout passing | configured value only (already r1 tests M-3) |
| §12.1 elapsed display on §12.3 | the two lines under Send's text | none (already r1 tests M-7) |

Every other row of the checks table, U1 to U7, the replies table, N1 to N7, the jobs
table, E1 to E34, FACTS, ONE-1, ELAP-1, BAL-1 to BAL-6, RCV-0 to RCV-8, SND-1 to
SND-14 and §8.3 steps 1 to 5 has a row whose values a wrong build fails, as far as
read; the coverage script confirms every id has at least one link.

## Advice lens

Followed literally: U1, U5, U6 and U7's "Press Retry when Bitcoin Core is running"
(Retry, a Connect, reads the new cookie; E25 then sends the holder to Check and
"Watch this setup"; 5a rescans): reaches Watching. R14's "press <button>" for Check,
Mint, Refresh and Build PSBT: each button is enabled again (pinned by
`create_mint_tip_read_fails`, `balance_node_not_reachable`, `send_fields_after_error`,
`run_e34_r14_tip_check`). Scanning's "Press Check again when it has finished": Check
again runs from item 2 and reaches 5a. The check-again text names Check and "Watch
this setup", both enabled once Synced. The one-setup text: a restart is the only way,
as stated. Findings: M-2, M-5. No advice gives a wrong card, binding or command.

## Run what you print

No row in this slice pins only text where the rule is behaviour, except I-2 (its drop
assertion cannot fail) and N-1. The plan prints no `mr` invocation in this slice; the
nextest and regtest commands belong to the build slice (clean at r1, not re-reviewed).

## Re-grade of deferred minors whose text the r1 fold changed

- `gui-plan-d24-r1-deferred-minors` tests N-1 (timer patterns): still Minor, widened
  as M-4.
- tests M-1 (consent tick not Synced): still Minor (above).
- tests M-2 (`run_inputs_disabled_per_job` lacks step 4's consent ticks): still Minor;
  `create_consent_tick_is_a_mint` (c) covers a Run only.
- build M-4 (no wall clock for `mr-gui`'s screen tests; the fixture tip is 17 days old):
  still Minor. The r1 fold added a monotonic clock to `shell::install` but no wall
  clock; a ScriptedCore can serve a fresh tip time, or the implementer STOPs.
- `ui-spec-d24-r1-create-balance-send` M-8 (Review and Save after E1 and E25): still
  Minor (Send disabled). I-2's fix covers E18 only.
None is now C or I.

Design concern (ungraded): the frozen-count source scan proves a file count, not that
no timer calls Core. The durable pin is the mock-time sweep, so its state list (now
hand-written in one row) is the thing to keep complete as screens are added.
