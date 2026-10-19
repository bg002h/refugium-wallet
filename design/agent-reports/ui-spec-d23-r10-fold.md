# UI spec draft 23, review r10 fold: record

Author: Opus 5.5 (medium, Brian approved 2026-10-19), per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r10-fold.md`. Branch
`spec/ui-create-restore`, base 2ec3d1a, fold commit bc07c34. Review folded:
`ui-spec-d23-r10-restore.md` (0C/1I/1M/1N). Not re-reviewed. Draft 23 otherwise
unchanged (frozen).

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| restore I1 [fold] (a Check whose tip read gets row R10 never ends; everything stays disabled) | §12.1 Terms, Check bullet replaced with the reviewer's text: running until verify and, when its code is 0, the tip read and `api::export` have ended; until its tip read gets a reply of row R10 (row E24); or until row E18 ends it; a Check ended by E24 or E18 gives no result. Row E24's After appends the reviewer's clause: an R10 reply to a running Check's tip read ends that Check with no result; step 5 shows verify's panel, then R10's Node error text, and its state before Check (steps 5 and 6's results unchanged); Check enabled again once the node is Synced. Row R10's "Calls it applies to" adds "Restore's Check's tip read". | None: the reviewer's fix text verbatim, as Brian approved. |
| restore M1, N1 | Not fixed; FOLLOWUPS `ui-spec-d23-r10-deferred-minors` (deferred-minor, owning phase GUI plan update (create/restore)), one line each | none |

## (D) matrix: correction to the r9 record's Check column

The r9 record (`ui-spec-d23-r9-fold.md`, not edited) said for E24: "unchanged, the
Check goes on". Replaced by:

| Row | Check running |
|---|---|
| E24 R9/R10 | R10 to the Check's own tip read: the Check ends with no result (Terms, E24); step 5 shows verify's panel, R10's Node error text and its state before Check; no job left running, so nothing stays disabled; Check enabled again once Synced (R10's Retry, checks 1 to 10). R10 to another call (check 10, §12.2's calls): unchanged, the Check goes on and ends by its own calls. R9: only `walletcreatefundedpsbt` (Send), never a Check's call; the Check goes on. |

Every other cell of the r9 Check column is unchanged.

## Walk: every reply to a Check's calls ends or continues it with one outcome

A Check's calls: `api::verify` and `api::export` (mr workers, not Core calls) and the
tip read (`getblockchaininfo`, read when export starts, so only after verify's code 0).

| Reply / end | Outcome | Anything left disabled with no job? |
|---|---|---|
| verify ends, code 1 or 2 | Check ends; step 5's table row "not run" (refusal/usage state) | no |
| verify code 0, tip read R11 (E26) | result used; export starts; Check continues | no (Check still running) |
| export ends, any code | Check ends; step 5's table gives exactly one state | no |
| tip read R0 | only for a call in flight when Reconnecting or Connect started; Connect is disabled during a Check, and Reconnecting means E18 already ended it: dropped, the Check is already over | no (Reconnecting, if any, is itself a job) |
| tip read R1-R4 (E18) | Check ends with no result; Reconnecting starts | no: Reconnecting is a running job; when it ends (E16) inputs are enabled, step 5 waits for Check |
| tip read R5-R9 | not reachable: rows R5-R7 list `loadwallet`, step 6's and Rescan's calls; R8 step 6's and Rescan's; R9 `walletcreatefundedpsbt` | n/a |
| tip read R10 (E24) | Check ends with no result (this fold) | no |

Every reachable reply has exactly one outcome; after each end no Core job is running
unless Reconnecting is, so no input stays disabled with no job running.

## Core checks run

None needed: the fold adds no Core RPC fact (it routes an existing reply class, row
R10, to an existing call, the tip's `getblockchaininfo` of §4.2.1). Core 31.1 was
not fetched.

## Other machine checks (at bc07c34)

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`):
  `mr citations: 53, misses: 0`, `rpc misses: 0`.
- Table shape: 28 E rows, each 7 cells; 12 R rows, each 6 cells.
- `git diff --check` clean.

## STOPs

None.

## Not covered

- No re-review of this fold.
- Row E4's After still says "step 5's results replaced by this Check's when it ends"
  and names only row E18 as ending a Check with no result; the Terms (one place) now
  say a Check ended by E24 also gives none. Left as is: the brief limits the fold to
  the Terms bullet, E24 and R10. A reviewer may judge whether E4 needs the same clause.
- An R10 reply to check 10 during a Check shows Node error with Retry while the Check
  goes on; whether that Retry is enabled during a Check is not decided by this fold
  (pre-existing; r9 deferred minor M4 is about R10's Retry).
