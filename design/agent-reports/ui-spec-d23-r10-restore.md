r10-restore: 0C/1I/1M/1N

# UI spec draft 23, review r10, slice restore (narrow: the r9 fold only)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at f89afda.
Scope per the brief's NARROW r10 section: `git diff dd6cf58 baa0a0a`, every §12.1
row that names Check or lists ruling (A)'s jobs, and the fold record's (D) matrix
Check column, cell by cell. Nothing built; Core not run (the fold adds no Core RPC
fact; the one Core call this finding turns on, the tip's `getblockchaininfo`, is
pre-existing §4.2.1 text and its reply classes are rows R0 to R11, unchanged).

## Does treating Check as a Core job close r9 I1?

Yes. r9 I1's path (inputs of steps 2 to 4 change while a Check's mr worker runs,
then the Check's result lands on the changed screen) is closed: §4.2.1 disables steps
2 to 4's fields while a Check runs, E2 now covers steps 1 to 4 during a Check, E1's
Before excludes a running Check, and E5, E6, E15, E25 (the inputs that would start
another job) are disabled. E18 (Reconnecting) is the only row that can end a Check
early, and it ends it with no result. Walked: X typed, Check pressed, holder opens
step 3: E2, fields disabled, line "mr is checking this setup. …"; Check ends: E4
replaces step 5's results with X's, which are the inputs on screen. No wrong set id
or watched set on this path.

## Important

### I1 [fold] A Check whose tip read gets row R10 never ends: every Restore input and the Node screen's Connect stay disabled, and step 5 has no decided state

**Where:** §12.1 Terms, the fold's new bullet "A **Check** is **running** from its
press (row E4) until its `api::verify` and, when verify's code is 0, its
`api::export` have ended, or until row E18 ends it with no result"; §4.2.1 "One Core
job at a time" (fold: Check is a job, its tip read included); row E24 (and the fold
record's (D) cell "E24 R9/R10: unchanged, the Check goes on").

**Failure.** Step 5 runs `api::export` with "the node's tip", and §4.2.1 says the tip
is `getblockchaininfo`'s `blocks` and `mediantime`, "read when the call starts". So a
Check reads the tip after verify passes and before export. Any reply to that read
other than R0 to R4 and R11 (an RPC error that is not -28/-18, or an HTTP reply whose
body is not JSON-RPC, e.g. Core's HTTP 503 "Work queue depth exceeded") is row R10:
"every other call" (row R10's parenthesis lists no Check, but "every other call"
takes it). R10 gives Node error with Retry (checks 1 to 10) and row E24 leaves
everything "unchanged". Export cannot start without `height` and `time` (§4.1.1: a
request the GUI cannot fill is not sent), so the Terms' end condition, "its
`api::export` have ended", is never met, and nothing but E18 ends a Check. The Check
then stays running: by the fold's (A) rule, steps 2 to 4's fields, Check, "Watch
this setup", Try again, Retry, Rescan and the Node screen's Connect, Retry and fields
stay disabled, and step 5 shows "mr is working" (E3) with no result. R10's own Retry
re-runs checks 1 to 10; when they pass (rows E24, E26) the Check is still running.
The holder's only escape is a Core restart (an R1 to R4 reply) or quitting the app.
Before the fold, step 5's table already had no state for a failed tip read
(pre-existing gap), but nothing locked; the fold's Terms and (A) turn it into a
stuck session, and an implementer must invent when the Check ends and what step 5
shows. Likelihood test: no wrong address or balance, but the path needs only one
unusual condition (an error reply to one `getblockchaininfo`), and no single outcome
is decided, so it stays Important.

**Fix text.**
- §12.1 Terms, Check bullet, replace with: "A **Check** is **running** from its press
  (row E4) until its `api::verify` and, when verify's code is 0, its tip read and its
  `api::export` have ended; until its tip read gets a reply of row R10 (row E24); or
  until row E18 ends it. A Check ended by row E24 or E18 gives no result. It is a Core
  job (§4.2.1 \"One Core job at a time\"), not a run."
- Row E24, After: append "; a reply of row R10 to a running Check's tip read ends that
  Check with no result: step 5 shows verify's panel, then row R10's Node error text,
  and its state before Check (steps 5 and 6's results unchanged); Check is enabled
  again once the node is Synced".
- Row R10, "Calls it applies to": "every other call (check 10, Restore's Check's tip
  read, §12.2's Balance and Receive calls, §12.3's calls other than
  `walletcreatefundedpsbt`)".

## Minor

- M1 [fold] After E18 ends a Check whose mr worker still runs (§4.1.1: a call runs to
  its end), §4.1.1 says the screen shows "mr is working" while a call runs, but the
  fold's E3 shows that text only for a *running* Check and E16 says "step 5 waits for
  Check"; and a Check re-pressed after E16 overlaps the old worker (only the new one's
  result is used, which Terms decides). Display only; fails closed.

## Nit

- N1 [fold] Fold record (D) matrix, E5 cell: "step 5 is not Checked until the Check
  ends" is not what E4 says (step 5 keeps an earlier Check's results until this one
  ends); harmless, since Watch is disabled while a Check runs.

## (D) matrix Check column, cell by cell

E1, E2, E3, E4, E6, E7-E14, E15, E16-E17, E18, E19-E23, E25, E26, E27, E28: each
matches the spec at baa0a0a with one outcome. E5: N1. E24: wrong for a Check's own
tip read (I1); right for R9/R10 to other calls.

## Deferred minors re-graded

The fold touched E1-E6, E15, E18, E25, the Terms and §4.2.1 "One Core job at a
time". No `ui-spec-d23-r{1..9}-deferred-minors` item in that text is now C or I.

Design concern (ungraded): "The card, plates and seat checks can change when it
ends" reads oddly for a Check, whose end changes results, not inputs.
