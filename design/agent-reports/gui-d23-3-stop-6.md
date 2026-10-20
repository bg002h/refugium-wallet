# GUI D23-3 STOP 6: tokens after a participant row is removed

Raised by the D23-3 implementer (Opus). FOLLOWUPS
`gui-plan-d23-r3-deferred-minors` tests M-3 ("§8.3 Tokens after a row is
removed: whether later tokens renumber"). The build meets it: step 2 removes
rows ("adding or removing a participant clears every key field").

## Question

Rows heir1 and heir2 exist; the holder removes heir1's row. Is the remaining
heir `heir1` or `heir2`?

## Where the spec is silent

§8.3 "Tokens, not names": "mr gets a token: `creator`; `cosigner1`,
`cosigner2`, …; `heir1`, `heir2`, …; `helper1`, … (numbered in the order the
rows were added)." It does not say whether a removed row's number is reused.

## Options

- **A.** Renumber: each role's rows are numbered 1, 2, … in the order the
  remaining rows were added (heir2 becomes heir1).
- **B.** Keep: a row's number is fixed when it is added and never reused
  (heir2 stays heir2; tokens can have gaps).

## Recommendation

A: tokens stay gapless and match the order step 5 lists the rows in; either
way every key field is cleared by the removal and mr gets one consistent set.

## Provisional build (replaced by the ruling)

A: `CreateModel::token` numbers each role's current rows in the order they
were added. Switch to B: store the number in the row when `set_role` first
gives it that role.

No row asserts either option. Every other row continues.
