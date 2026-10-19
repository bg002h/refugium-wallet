# UI spec draft 23, review r9 fold: record

Author: Opus 5.5 (medium, Brian approved 2026-10-19), per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r9-fold.md`, under Brian's
ruling of 2026-10-19: fix r9 restore I1 under ruling (A), "a Check (its mr worker
calls) IS a job". Branch `spec/ui-create-restore`, base dd6cf58, fold commit baa0a0a.
Review folded: `ui-spec-d23-r9-restore.md` (0C/1I/4M/0N). Not re-reviewed. Draft 23
otherwise unchanged (frozen).

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore I1 [pre-existing] (a Check still running when an input changes gives its result afterwards) | §4.2.1 "One Core job at a time": a Core job now includes "a Check (§12.1 step 5: its tip read and its mr worker calls `api::verify` and `api::export`)"; while a Check runs, every input that could start another job is disabled, and Restore steps 2 to 4's fields are disabled as during a run or a Rescan (row E2); "A Check still running when Reconnecting starts gives no result (§12.1 row E18)"; the table pointer adds "a Check" and row E1. §12.1 Terms: new "A **Check** is **running** from its press (row E4) until its `api::verify` and, when verify's code is 0, its `api::export` have ended, or until row E18 ends it with no result; it is a Core job …, not a run." Rows: E1, E3, E4, E5, E6, E15, E25 Before add "no Check running"; E2 Before "run in progress, a Rescan running, or a Check running", After names Check, and a third line "mr is checking this setup. The card, plates and seat checks can change when it ends."; E3's Before routes steps 1-4 to E2 during a Check, its screen shows a running Check's "mr is working. This can take a minute." on step 5 and lists Check among the jobs that disable the inputs; E4's After: a Check running until its calls end, step 5's results replaced "when it ends", plus "Rows E1 and E25 cannot happen while it runs (their inputs are disabled); if row E18 happens before this Check ends, it gives no result and step 5 keeps the state row E18 leaves"; E18 Before "a run in progress, a Rescan running, a Check running, or none of these" (its After already said "a Check still running gives none"); the step-1 journey row ("connects to another node mid-session") lists a Check among what disables Connect. FOLLOWUPS `ui-spec-d23-r9-must-decide` status `closed — closed by the r9 fold (Brian ruling: Check is a job under (A))`. | Reviewer's E1 After text ("a Check still running gives no result") not added: under ruling (A) E1 cannot happen during a Check (steps 2-4 fields disabled, its Before says "no Check running"). Reviewer's E4 sentence kept for E18 only, since E1 and E25 are now unreachable during a Check; the sentence says so. Try again, step 6's Retry and step 1's Retry and fields are disabled during a Check although Brian's list names only steps 2-4, Connect, Check, Watch and Rescan: his "exactly as for a run, a Rescan or Reconnecting" and (A)'s "every input that could start another is disabled" give that list. E25's After clause "a Check still running gives no result" left as is (now unreachable; Brian's ruling cites it). The new E2 line text is mine, built on the two existing E2 lines. |
| restore M1-M4 | Not fixed; already filed as `ui-spec-d23-r9-deferred-minors` | none; no entry added |

## (D) matrix: each row against an overlapping run, Rescan, poll reply, Reconnecting, Check

Columns run, Rescan, poll and Reconnecting are the r8 fold record's, unchanged (the
fold adds no run, Rescan, poll or Reconnecting behaviour). New column "Check": the
row's event happens while a Check runs (row E4 to its end). (A) = excluded by ruling
(A): the input is disabled while a Check runs.

| Row | Check running |
|---|---|
| E1 input change | (A): steps 2-4 fields disabled (E2); E1's Before excludes it |
| E2 open step 1-4 | E2: Check unchanged, fields and buttons disabled, line "mr is checking this setup. …" |
| E3 open a step | steps 1-4: E2; step 5: "mr is working…", Check disabled; step 6: its state, Watch/Try again/Retry disabled |
| E4 Check | (A): Check disabled; E4's Before excludes it |
| E5 Watch | (A): disabled; also step 5 is not Checked until the Check ends |
| E6 Try again/Retry | (A): disabled |
| E7-E14 run rows | excluded: no run can start during a Check (E5, E6 disabled) and no Check during a run (E4's Before) |
| E15 Rescan press | (A): disabled |
| E16, E17 | excluded: row E18 ended any Check when Reconnecting started, and Check waits during Reconnecting (§4.2.1 Reconnecting item 1) |
| E18 R1-R4 to any call | the Check ends with no result (Terms, E4); results cleared; Reconnecting; step 5 waits for Check when it ends (E16) |
| E19-E23 replies to a run's or Rescan's calls | excluded: neither overlaps a Check |
| E24 R9/R10 | unchanged, the Check goes on (R10's Retry's replies are E18, E24, E26; E18 ends the Check) |
| E25 Connect / Retry | (A): disabled; E25's Before excludes it |
| E26 R11 non-run | Check's own tip read: used by the Check; a poll's: used by its screen, the Check goes on |
| E27 R0 reply | dropped, the Check goes on (a Check running now started after the Reconnecting or Connect that made the reply R0) |
| E28 Give-up Retry | excluded: Check needs node Synced (E4), and it waits from Reconnecting item 1 into Give-up |

Every cell has one outcome; no cell needs a second row.

## Core checks run

None needed: the fold adds no Core RPC fact (no error code, field, argument, amount
form or address prefix). Core 31.1 was not fetched.

## Other machine checks (at baa0a0a)

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`):
  `mr citations: 53, misses: 0`, `rpc misses: 0`.
- Table shape: 28 E rows, each 7 cells; 12 R rows, each 6 cells.
- `cargo nextest run --locked -p refugium-view`: `92 tests run: 92 passed, 0 skipped`.
- `git diff --check` clean.

## STOPs

None.

## Not covered

- No re-review of this fold.
- A Check ended by row E18 still has its mr worker running (§4.1.1: no Cancel, a
  call runs to its end); its end gives no result (Terms). After Reconnecting ends the
  holder can press Check again while that worker still runs, so two mr workers can
  overlap; only the newer one's result is used. Not walked further; a reviewer may
  confirm.
- check 10 and §12.2's refresh still run during a Check (the ruling did not pause
  them); their replies are rows E18, E24 and E26.
