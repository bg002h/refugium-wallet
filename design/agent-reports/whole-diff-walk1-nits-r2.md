wd-walk1-nits-r2: 0C/0I/2M/0N

# PR #41 walk1 nits, review r2 (fold-scoped): fold 326bb3c..60591ab, merge 5d8dd91, ratify e1ef1f1

Reviewer: Opus, medium effort, independent. Head e1ef1f1. Scratch copy (git archive of e1ef1f1) at
/scratch/code/shibboleth/review-walk1-nits-copy, target /scratch/code/shibboleth/review-walk1-nits-target.

## Answer

The fold closes I-1 and I-2. Neither the fold nor the merge introduces a wrong result, and neither
loses behaviour from either side of the merge. No new row is a test that cannot fail: 3 of my 4
mutants were killed, and the survivor is a coverage gap on mirrored code (M-1).

## Checks

1. **I-1.** `to-step-top` runs from `init`, `changed step` and `changed narrow`. The `changed step-top`
   follow, guarded by `placed-top`, places the step's first line at the page's top on first open and
   on each crossing of 960 px, in both directions, on both screens. A page the holder has scrolled stays
   where it is. The GuardedField focus report keeps the frame and its ring inside the page.
   `in-page: false` is set on the only two GuardedFields inside a Modal (Create save, Send save). On the
   Node route, a field's report has no RoundPage listening and does nothing (only one route's screen
   exists at a time, shell.slint:293-372). Baseline: walk1_n1 and walk1_n2 pass on e1ef1f1.
2. **I-2.** The brief's check reads "no reason line while any job runs". That inverts r1. r1's I-2 and
   §12.2 ("Refresh is disabled with that job's line") require the job's line to SHOW while a job runs,
   once, except where it equals the in-place text. The code does that (balance_round.rs:639, 657;
   balance.slint RefreshRow), and the fold's held-job case pins it. When the job ends, Refresh is enabled
   with no reason, so no line shows. The I-2 fold is test-only, which is correct for a test-gap finding.
3. **Merge 5d8dd91.** Nine files were touched by both sides. For each, I compared the -U0 change set of
   each side against the merge's diff from the other parent. All match, except the spec's intro line
   "D24-E1 to D24-E9" (main had E6, the branch E9), which is resolved correctly. Both sides are present:
   PR 39's offer note on Balance, Receive and Send; Step6 `primary` at s6-kind 4; the scan record,
   lock and pending-line code (files only main touched come through unchanged). PR 41's N-1..N-8 and the
   fold are also present. FOLLOWUPS keeps both sides' sections. The errata run E1..E9 in number order,
   E6 = PR 39 rescan ruling. Each id is marked in the body (E5 827/3958, E7 2896, E8 3732, E9 826/827).
   Code comments cite D24-E6 for the rescan only, and D24-E9 in job.rs and round_screens.rs only.
4. **Ratify e1ef1f1.** Only E8's and E9's PROVISIONAL markers flip, in the spec errata and in job.rs's
   comments. PR 39's PROVISIONAL wordings (texts.rs:112, 123, 135) are untouched. No stale "The card,
   plates and seat checks" text remains in code; the spec's remaining instance is D24-E5's quoted old text.
5. **Mutations** (scratch copy; walk1_n1 and walk1_n2 run by exact name; logs
   /scratch/code/shibboleth/review-walk1-nits-mut/):

   | Mutant | Result |
   |---|---|
   | A: restore.slint without `changed narrow` | KILLED (Restore narrowed: 0 headings in view) |
   | B: RefreshRow hides the reason while Refresh is disabled (`&& root.enabled`) | KILLED (Balance and Receive held job: reason line 0 times) |
   | C: GuardedField reports `frame.height - 14px` | KILLED (walk1_n1) |
   | D: restore.slint follow without the scrolled guard (`if (true)`) | SURVIVED (M-1) |

6. **Advice lens.** The fold changes no user-facing text. The merged E9 lines name real controls:
   RUN_WAITS_LINE's "'Create the wallet' or 'Back'" (texts.rs:89) and E8's "first panel below" are
   unchanged since r1. PR 39's texts are its own, provisional and out of scope.

## Minor

- M-1 (fold): the "stays scrolled when resizing within narrow" case covers Create only. Removing
  Restore's scrolled guard survives (mutant D). If it regressed, a Restore page the holder had scrolled
  would jump to the step's top on a narrow resize. It fails safe and needs no data. Add the same case
  with `checked_restore_set()` and "Check".
- M-2 (fold, process): the brief's I-2 check ("no reason line while any job runs") is the opposite of
  r1's I-2 and §12.2. The code and the fold follow the spec. Recorded so a later brief does not
  "fix" it the wrong way.
