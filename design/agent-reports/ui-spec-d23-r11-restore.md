r11-restore: 0C/0I/2M/1N

# UI spec draft 23, review r11, slice restore (narrow: the r10 fold only)

Reviewer: Opus 5.5, medium. Read-only on `spec/ui-create-restore` at bf980c0.
Scope per the brief's NARROW r11 section: `git diff 2ec3d1a bc07c34`, every §12.1
row that names Check or lists ruling (A)'s jobs, and the r10 fold record's corrected
(D) matrix Check column, cell by cell. Nothing built; Core not run (the fold adds no
Core RPC fact: it routes reply class R10, already defined, to the tip's
`getblockchaininfo` of §4.2.1).

## Does the r10 fold close r10 I1?

Yes. The fold applies the r10 fix text verbatim in three places: the Terms' Check
bullet (a Check now also ends when its tip read gets a row R10 reply, with no result),
row R10's "Calls it applies to" (adds "Restore's Check's tip read") and row E24's
After (the Check ends; step 5 shows verify's panel, R10's Node error text and its
state before Check; results unchanged; Check enabled again once Synced).

Walk: verify code 0, tip read gets HTTP 503 or an RPC error other than -28/-18. Row
R10 matches first (R5 to R9 list no Check call; R0 needs Connect or Reconnecting in
between, and Connect is disabled during a Check). E24: the Check ends; verify has
already ended and export never started, so no mr worker is left running (unlike
r10 M1's E18 path). No Core job runs, so ruling (A) disables nothing: steps 2 to 4,
Watch (if step 5 results exist), Try again, Retry, Rescan and Connect return to
their usual rules. Check itself waits for Synced (refusal row 5); R10's Retry runs
checks 1 to 10, and when 1 to 9 pass, Check is enabled. The holder is no longer
stuck. Each reply to a Check's calls has one outcome (fold record's walk table,
re-checked: R0, R1-R4/E18, R10/E24, R11/E26; R5-R9 unreachable).

No new path gives a wrong address, balance or verdict: E24 leaves steps 5 and 6's
results unchanged, and any results that exist were made from the same inputs (E1,
E18 and E25 clear them on any input change, Connect or Reconnecting).

## Critical / Important

None.

## Minor

- M1 [fold] Row E4's After still says "step 5's results replaced by this Check's when
  it ends" and names only E18 as giving no result, while E24 says the results stay
  unchanged; and E24's "its state before Check" can read as E1's unchecked state or
  as step 5's state before this press (Checked, from an earlier Check on the same
  inputs), so whether "Watch this setup" is enabled after E24 is undecided. Both
  readings are safe (earlier results match the inputs; or the holder presses Check
  again). Conditions: an earlier Check on unchanged inputs, a re-press, and an R10
  reply to the tip read. Fix: in E4 add "or row E24", and in E24 say "step 5's state
  and results before this Check was pressed".
- M2 [fold] E24's "Check is enabled again once the node is Synced": §4.2.1 defines
  Synced as "checks 1 to 9 passed", and R10 sets Node error without saying Synced is
  lost, so a literal reading enables Check at once while Node error shows. Harmless:
  a re-press reads the tip again and gets R10 (E24 again) or R11 (a fresh tip).
  Fix: "once R10's Retry has passed checks 1 to 9".

## Nit

- N1 [fold] E24 does not say whether step 5's "Set id" and "Card digest" lines (from
  verify's stdout) are shown with verify's panel; display only.

## (D) matrix Check column, cell by cell (r9 record as corrected by the r10 record)

E1, E2, E3, E4, E6, E7-E14, E15, E16-E17, E18, E19-E23, E25, E26, E27, E28 match the
spec at bc07c34, one outcome each. E5: r10 N1 (record text, already deferred). E24
(corrected): matches the new E24 After for the Check's own tip read; R10 to another
call leaves the Check running, as E24's "unchanged" says; R9 never reaches a Check's
call (row R9 lists only `walletcreatefundedpsbt`). Correct.

## Deferred minors re-graded

The fold touched the Terms' Check bullet, row R10's call list and row E24. Re-graded
the items whose text that changed reaches: r9 restore M4 (R10's Retry with checks 5
to 7 failing): Check now waits on that Retry, but it stays disabled with "Check
waits for a synced node (Node: <state>)", which fails closed: still Minor. r5 restore M3 (HTTP 503 in Core's shutdown window classed R8/R10, not R4): on a Check's
tip read it now ends the Check with Node error instead of Reconnecting; the Retry
then fails at a check and names it, fails closed: still Minor. r8 restore M2 (§12.2
using kept results after E4): unaffected (E24 changes no results). None is now C or I.

Design concern (ungraded): none.
