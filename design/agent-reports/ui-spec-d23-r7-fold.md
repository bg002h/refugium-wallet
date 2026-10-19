# UI spec draft 23, review r7 fold: record

Author: Opus 5.5 (medium, Brian approved 2026-10-19), per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r7-fold.md`. Branch
`spec/ui-create-restore`, base ea97692, fold commit 883b9ab. Review folded:
`ui-spec-d23-r7-restore.md` (0C/2I/3M/0N). Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore I1 [pre-existing] (scan completion is per descriptor; a second import into the same N, cut off, leaves N Watching with no amber) | Terms: "N import unfinished: an import into N (item 6) has started in this session, and no import (items 6 and 7), item 5b pass or Rescan on N has ended without an error since" replaces "N import failed". Item 6: "Before its first call, Refugium sets 'N import unfinished'." Items 5a, 5b, 5c and rows E10, E11, E12, E13 renamed; 5b's parenthesis is the reviewer's text; E14's facts cell reads "'N import unfinished' stays set; 'N scanned' unchanged". Rows E18, E21 and E22 during an import leave the fact set (their facts cell is already "unchanged"), so the next run's item 5 gives 5b. Closes deferred r2 M3 and r4 M3 (marked closed in FOLLOWUPS) | One addition: the Terms said the facts are "set and cleared only by the rows below", which item 6's new setting contradicted; the sentence now adds "and by item 6, which sets 'N import unfinished' before its first call". Otherwise the reviewer's text |
| restore I2 [fold] (a step 6 run can start during a Rescan) | Row E1's Before "no run in progress and no Rescan running" (its parenthesis deleted); E5's Before "no run in progress and no Rescan running; step 5 …"; E2's Before "run in progress, or a Rescan running", screen cell adds the reviewer's rescanning line; §4.2.1 "One step 6 run at a time" adds "while a Rescan runs, 'Watch this setup', Try again, step 6's Retry and §12.1's inputs are disabled the same way (rows E1, E2, E3, E5 and E6)" | Two deviations, both to keep every row to one outcome. (1) E3's Before is "no run in progress, and no Rescan running unless the step is 1, 5 or 6 (during a Rescan, steps 2 to 4 are row E2)", not the reviewer's "no Rescan running": E2 covers only steps 2 to 4, so the reviewer's text would leave opening step 1, 5 or 6 during a Rescan in no row (a hole the fold would have made). (2) Row E6 (Try again / Retry) also gets "no Rescan running", and §4.2.1 lists Try again and step 6's Retry: otherwise a run on B that ended Core refused could be retried while A's Rescan runs, the same overlap the finding reports. Check 10 still runs during a Rescan (§12.2 needs it), so §4.2.1's "check 10 and refresh do not run" is not extended |
| restore M1, M2, M3 | Not fixed: FOLLOWUPS `ui-spec-d23-r7-deferred-minors` (status `deferred-minor`, owning phase "GUI plan update (create/restore)") | none |
| Status block | One paragraph for the r7 fold, as for r1-r6 | none |

Re-walk (brief item 2), with no run able to start during a Rescan and the inputs
fixed for its length:

- E13: a run's import or 5b pass ends: that run ends, one outcome. A Rescan ends:
  no run can be in progress (E1, E5, E6 blocked; E16 needs Reconnecting, which a
  reply to the Rescan's own call ends via E18), so "no run" ends nothing else.
- E21: R7 to a Rescan starts a run from item 2 with the kept results. These cannot
  change during the Rescan (E1, E5 blocked); E15 needs step 6 Watching or "Watching,
  earlier scan" on N, which only a run with N's kept results gives (E1 clears step 6's
  results, E8 leaves "Watch this setup"), so the run is N's. One outcome, no second run.
- E22: R8 to a Rescan: no run, Core refused, Retry (E6) with N's kept results, as
  above. One outcome.

MD23-1..18 not reopened. §8.3, §8.4, §12.3 not touched.

## Core checks run

None needed: the fold adds no Core RPC fact (no error code, field, argument or
address form). The new texts are UI states and one screen line. Core 31.1 was not
fetched.

## Other machine checks (at 883b9ab)

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`):
  `mr citations: 53, misses: 0`, `rpc misses: 0`.
- Table shape: 24 rows, each with 7 cells; every `E<n>` in §12.1-§12.2 within E1..E24.
- "N import failed" appears only in the status block's description of the rename;
  "N import unfinished" 11 times.
- `cargo nextest run --locked -p refugium-view`: `92 tests run: 92 passed`.
- `git diff --check` clean.

## STOPs

None.

## Not covered

- No re-review of this fold. The next review should check E3's split Before and E6's
  addition, and that 5b's parenthesis covers every way "N import unfinished" stays set.
- A reply of R1 to R4 to a call other than the Rescan's own (check 10 runs during a
  Rescan) starts Reconnecting while the Rescan's call is in flight; R11's exception
  drops that call's late result, so E13 does not fire for it. Pre-existing, not
  changed; a reviewer may confirm the Rescan counts as ended there.
- Re-grade note: the fold touched rows E1-E3, E5, E6, E10-E14, item 5's 5a-5c, item 6
  and §4.2.1 "One step 6 run at a time" (near r6 restore M1 on E22 and r2 M2 on 5b).
