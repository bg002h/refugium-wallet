# UI spec draft 23, review r8 fold: record

Author: Opus 5.5 (medium, Brian approved 2026-10-19), per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r8-fold.md`, with Brian's
rulings (A) to (D) of 2026-10-19. Branch `spec/ui-create-restore`, base e5949fc, fold
commit 433e583. Review folded: `ui-spec-d23-r8-restore.md` (0C/2I/3M/0N). Not
re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore I1 [pre-existing] (a Reconnecting started by a call other than the Rescan's never ends the Rescan) | Row E18: Before "not Reconnecting: a run in progress, a Rescan running, or neither"; Event "a reply of row R1, R2, R3 or R4 to any call (a run's or a Rescan's, check 10's, or any other screen's)"; After ends any run or Rescan with no result. New row R0 (first in "Replies after Connect"): a reply to a call in flight when Reconnecting started is dropped, whenever it arrives; R11's exception deleted; Reconnecting item 1 uses or classifies no reply to a call in flight but by R0. New rows E16 (checks pass), E17 (Give-up), E26 (R11 to a poll or other non-run call), E27 (late reply), E28 (Give-up's Retry), per ruling (C) | Reviewer's E18 text taken, widened by ruling (B) (facts and results cleared). Reviewer's §4.2.1 sentence for "One step 6 run at a time" not used: that paragraph is replaced by "One Core job at a time" (rulings A, B), which points to the table instead of restating run state |
| restore I2 [fold] (N's facts survive a Connect to another node) | New row E25: Connect, or the Retry of a Connect state, clears every wallet's two facts and steps 5 and 6's results; R0 also drops replies to calls in flight at Connect; Connect's own checks are classified by the checks table (the "Replies after Connect" intro now excepts a Connect's checks 1 to 9, which it previously routed to R4/Reconnecting). E2's Event covers step 1 (Port, Sign in with, its fields, Connect and Retry disabled); E3's Before "unless the step is 5 or 6". Terms: facts hold "since the latest Connect or Reconnecting". Journey row "1 / connects to another node mid-session" added | Widened by ruling (B): Reconnecting clears as well (the reviewer's text said it does not). Consequences of (B), my text: (1) kept results are always cleared at Reconnecting, so R1's last column and Reconnecting items 3-4's step 6 run are deleted, E16/E17's old content (run from kept results) is gone, E8 loses its Reconnecting clause; (2) §12.2 Balance needs kept results: new "check-again text" "Refugium needs this setup checked and watched again: press Check (Restore, step 5), then 'Watch this setup'." for §12.2/§12.3 without kept results (also after E1 and E8); (3) 5a's amber text said "set up in an earlier session", false after an in-session Reconnecting; it now reads "set up before Refugium last connected to Bitcoin Core … before 'Watching' was shown"; (4) 5b's parenthesis drops "Bitcoin Core stopped" (that now clears the fact); (5) a Check whose mr calls are still running at E18 or E25 gives no result, so a late Check cannot refill the results (B) cleared |
| restore M1 (E15 lacks "no Rescan running") | Not fixed as a Minor; closed by ruling (A): E15's Before is "no run in progress, no Rescan running and not Reconnecting" | none; FOLLOWUPS line says so, next review confirms |
| restore M2 (§12.2's export after E4) | Deferred: FOLLOWUPS `ui-spec-d23-r8-deferred-minors` | none |
| restore M3 (E4 lacks "no Rescan running") | Closed by ruling (A): Check is an input that starts Core calls, disabled during a run, Rescan or Reconnecting (E3's screen cell, E4's Before) | none; also closes r7 M3 (step 1 during a run, now E2), marked in FOLLOWUPS |
| Status block | One paragraph for the r8 fold, naming rulings (A) and (B) | none |

Reading of ruling (B), flagged for Brian (not a STOP: no new mechanism needed):
"the next run for any N is a full rescan with the amber warning" is read as item 5's
existing rule with the facts cleared, i.e. 5a: "Watching, earlier scan" with the amber
text, whose Rescan checks the whole chain (the reviewer's I2 text: "item 5 gives 5a
until an import or Rescan on that node ends"). The other reading, an automatic
`rescanblockchain` on the next run (5b-like, hours on every Core restart), would need
item 5's rule changed; not done. Missing descriptors are imported as before.

## (D) matrix: each row against an overlapping run, Rescan, poll reply, Reconnecting

"run" = the row's event happens while a step 6 run is in progress; "Rescan" = while a
Rescan runs; "poll" = a check 10 (or §12.2/§12.3) reply arrives overlapping the row's
state; "Reconnecting" = while Reconnecting runs. (A) = excluded by ruling (A).

| Row | run | Rescan | poll | Reconnecting |
|---|---|---|---|---|
| E1 input change | (A): inputs disabled (E2) | (A): inputs disabled (E2) | reply is its own row (E18/E24/E26/E27); E1 still clears results | E1: clears (nothing left to clear) |
| E2 open step 1-4 | E2, run unchanged | E2, Rescan unchanged | excluded during a run (polls paused); during a Rescan reply is E18/E24/E26 | not reachable: E18 ended run and Rescan; E3 applies |
| E3 open a step | steps 1-4: E2; 5, 6: E3 with Check/buttons disabled | same as run | reply is its own row | E3, Connect/Retry/fields disabled, Check waits |
| E4 Check | (A) | (A) | Check's tip read: R11 E26; R1-R4 E18 (Check gives no result) | (A) (Check waits) |
| E5 Watch | (A) | (A) | in-flight poll reply: E26/E24, or E18 ends the new run | (A); also no step 5 results (E18) |
| E6 Try again/Retry | (A) | (A) | as E5 | (A); no kept results |
| E7 Create the wallet | the run itself | excluded: no run during a Rescan (A) | polls paused during a run; in-flight: E26/E24/E18 | excluded: E18 ended the run |
| E8 Back | the run ends | excluded (A) | as E7 | excluded: E18 ended the run |
| E9-E12 item 4/5 | the run's own step | excluded (A) | as E7 | excluded: run ended, replies R0 (E27) |
| E13 import/5b/Rescan ends | run ends Watching | Rescan ends Watching | Rescan: poll reply E26/E24/E18 (E18 first ends it, then E13 cannot fire: R0) | excluded: E18 ended it; its reply is R0 (E27) |
| E14 success false | Import failed | excluded (A) | as E7 | excluded (E27) |
| E15 Rescan press | (A) | (A) | in-flight reply: E26/E24, or E18 ends the new Rescan | (A) |
| E16 checks pass | excluded: no run during Reconnecting | excluded: none | excluded: polls paused, in-flight R0 | Reconnecting ends, no run |
| E17 Give-up | excluded | excluded | excluded | Reconnecting ends in Give-up |
| E18 R1-R4 to any call | run ends, facts/results cleared, Reconnecting | Rescan ends, same | the poll's reply is the trigger; other in-flight replies R0 | excluded: no reply reaches the table (item 1, R0; its checks use the checks table) |
| E19, E20 R5/R6 | run's own | excluded (A) | as E7 | excluded (E27) |
| E21 R7 | run: Scanning then item 2 | Rescan ends, run starts at item 2 with kept results | poll reply its own row | excluded (E27) |
| E22 R8 | run ends Core refused | Rescan ends Core refused | as E21 | excluded (E27) |
| E23 R11 own call | next item | next pass or E13 | as E21 | excluded: R0 first (E27) |
| E24 R9/R10 | unchanged; Node error on §12.2's screens, run goes on | unchanged, Rescan goes on | the poll's R10 is this row | excluded (R0) |
| E25 Connect | (A) | (A) | in-flight replies R0 (E27) | (A) |
| E26 R11 non-run | unchanged | unchanged (amounts if `scanning` false) | is this row | excluded (R0) |
| E27 R0 reply | dropped | dropped | dropped | dropped |
| E28 Give-up Retry | excluded: Give-up has no run | excluded | excluded: no polls in Give-up | Give-up is not Reconnecting; Retry starts it |

Every cell has one outcome; no cell needs a second row.

## Core checks run

None needed: the fold adds no Core RPC fact (no error code, field, argument,
amount form or address prefix). Core 31.1 was not fetched.

## Other machine checks (at 433e583)

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`):
  `mr citations: 53, misses: 0`, `rpc misses: 0`.
- Table shape: 28 E rows, each 7 cells; 12 R rows (R0-R11), each 6 cells; every
  `E<n>` in §4.2.1-§12.3 within E1..E28.
- `cargo nextest run --locked -p refugium-view`: `92 tests run: 92 passed`.
- `git diff --check` clean.

## STOPs

None. One reading of ruling (B) flagged above (5a, not an automatic rescan).

## Not covered

- No re-review of this fold. The next review should check E18's widening, R0, E25
  (and that a Connect's checks go to the checks table), the new check-again text, the
  reworded 5a amber text, and the (D) matrix.
- R10's Retry runs checks 1 to 10 during a Rescan or a run without being a Core job
  under (A); its replies are rows E18, E24 and E26. Not disabled; a reviewer may
  confirm.
- Re-grade note: the fold touched §4.2.1 (Replies intro, R0, R1, R11, Reconnecting,
  One Core job at a time), §12.1 (intro, 5a, 5b, Terms, E1-E8, E10, E13, E15-E28,
  journeys), §12.2 Balance and Rescan, §12.3's Reconnecting line and journey row;
  near deferred r7 M1 (E13's screen), r7 M2 (5b), r2 M2 (5b) and r8 M2 (§12.2).
