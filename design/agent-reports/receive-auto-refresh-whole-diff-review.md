# Whole-diff adversarial review: Receive read holds a moved d, o and tip (8dcb1b0)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-28. Scope: `git diff 0d7ce83 8dcb1b0` on branch
`claude/project-thread-xmm60t` (refugium-wallet). Read-only review; the tree was mutated only temporarily
for lens 5, then restored with `git checkout --` (git status clean afterwards, HEAD 8dcb1b0).

Intent under review (Brian's ruling 2026-11-28): when a Receive read finds that mr's d(k), asked at the
read's own tip, is not the held d(k), it also asks o(k) at that tip and replaces refuge k's held d, o and
tip the way Continue does (`replace_epochs`). Refusals never mix old and new values. An unmoved d changes
nothing.

**Result: 0 Critical, 0 Important, 7 Minor.**

## What was checked mechanically

- `cargo test --locked -p refugium-view --test receive --test screens_plan` (line-tables-only debug):
  baseline 20 + 116 pass.
- Six planted mutants, each run once (`--no-fail-fast`), results in the lens 5 table.
- `cargo check --locked -p mr-gui` (the `receive_ended` wiring compiles) and
  `cargo check --locked -p refugium-view --tests --features test-regtest` (`regtest_balance.rs`'s new call
  compiles; that test itself needs Core and was not run).
- `scripts/plan-screens-check.py` on the old (0d7ce83) and new design files: the FAIL set is identical
  (251 FAIL lines both sides, all pre-existing drift). The diff adds no FAIL; the new coverage line's quote
  is found on its recorded line 117.
- The test executables `target/debug/deps/receive-*` and `screens_plan-*` were deleted afterwards.

## Lens 1: correctness of the new path

`receive.rs` `calls` (lines ~361-382): d is asked at the read's tip; if `call.held != Some(&d)`, o is asked
at the same `tip` with `min_lead` 0 and `(d, o, tip)` is stored; then the existing `d == e` gate decides
the hand-out. The hand-out condition is unchanged and independent of `held`, so the new code can only
add an o call and a held-value replacement, never an address.

`begin_receive_wallet` (mod.rs ~992) captures `held` from `epoch_values` before `begin_job_as`; under the
node's job lock no other job (Balance read, Continue, Build) can change the held read before
`finish_receive`, so comparing in the worker against the begin-time snapshot is sound. In the Recheck
balance chain, `read_ended` calls `finish_read` before `start_receive_wallet`, so `held` is the chain's
fresh read (as `scpp_recheck_receive_epoch_moved` exercises).

`finish_receive` (mod.rs ~1014-1030): `node.finish_job` first (an N6 reply bumps `results_epoch`, so the
stamp no longer matches and the values are dropped: fail closed), then `replace_epochs` only when the
current watch stamp equals the read's stamp; `replace_epochs` itself also requires amounts Watching and
the held read's stamp. Values gathered before a later `Stop::Reply` (only reachable on the moved-back-to-e
path, after d) are still a consistent (d, o, tip) triple from one `getblockchaininfo`, so replacing them
is right.

Equality semantics: `FirstEpoch::None` vs held `Some(None)` compares equal (unmoved, correct).
`Refused(line)` compares by text, so a refusal whose line differs from the held one (mr lines may carry
heights) counts as moved and replaces; harmless and consistent. A held refusal with the same text counts
as unmoved (o and tip stay old), as the ruling says.

mr-gui `receive_ended` (balance_round.rs 1305-1315) mirrors `finish_continue`'s wiring at line 555
(`restore.with_model` then `node.with`); compiles; no double borrow.

No defect found.

## Lens 2: the shared tip next to other refuges' older d/o

`EpochValues` holds one `blocks`/`mediantime` for all refuges, one `limit` vector computed at the Recheck
tip, and per-refuge d/o. After a Receive read on refuge k replaces the tip, refuge j != k keeps d(j), o(j)
from the Recheck tip beside the new tip, and every refuge (k included) keeps the Recheck read's coin
`confirmations` and `limit`. This is exactly what Continue's `replace_epochs` already does
(action/mod.rs 540); the diff makes it reachable from one more job. What it can show:

- Relative-lock arithmetic stays self-consistent: open heights are `blocks - confirmations + 1`, so both
  sides shift by the same delta and "due" (`wallet_open <= blocks`) gives the old answer; "blocks left"
  stays the old count next to a newer tip (overstated by the delta). Not worse than before for "due";
  the count was stale before too.
- Absolute checks (`FromHeight(h) <= blocks`, `epoch_date <= blocks`, `days_to_date`, `date_passed` via
  `mediantime`) now use the newer tip while the kind still comes from refuge j's older o. Every branch
  that reads `date_passed` or `height_reached` is gated on `kind == Open`, and Open at an older tip stays
  Open at a newer one, so no false "open to heirs" appears for a forward tip. See M1 for the one visible
  artifact (a lead note vanishing).
- `limit` is not recomputed (M2): for a forward tip the stale limit is lower than the truth, so a Move
  target can be hidden (fails closed); for a tip that went back it is higher than the truth.
- Picker rows: enabling depends on d(j) only, unchanged; the dated sentence uses the newer tip.

Nothing unsafe: Receive re-asks d at its own tip before any hand-out, Continue and Build read their own
tips, and mr's guards apply there. The diff does not make any of this worse than Continue already made
it; it makes it more often reachable (once per epoch boundary per refuge, on the first Receive after it).

## Lens 3: "moved" is measured against held d(k), not e

The hand-out gate is `d == e` at the read's own tip, evaluated after and independently of the held
comparison. Enumerated:

- held 5, e 4 (stale screen, Show next), new d 5: unmoved, nothing replaced, NotDepositEpoch. Refused.
- held 4, e 4, new d 5: moved, replaced, NotDepositEpoch, card off with T-WS-17 to Epoch 5.
- held 5, e 4, new d 4 (tip back): moved, replaced, address handed out for 4, which is the deposit epoch
  at the read's tip (row `receive_epoch_moved_then_back_to_e_hands_out_and_holds`).
- held 4, e 4, new d Refused/None: moved, replaced, refusal shown, card off.

No scenario hands out an address for an epoch that is not d at the read's tip, and no refusal is skipped:
the held comparison never short-circuits the `match d`. See M5 for o refused in the moved-back case.

## Lens 4: stale-read races

- Wallet changed during the read: the stamp check in `finish_receive` and the stamp filter inside
  `replace_epochs` both drop the values. Under the job lock the first is redundant (M3).
- Recheck balance read concurrently: impossible; `begin_job_as` refuses while the Receive job holds the
  lock, which is released only in `finish_job` inside `finish_receive`. A ReceiveDone cannot sit in
  `recv_rx` behind a newer Balance read for the same reason.
- Node not reachable at the end: `finish_job` bumps `results_epoch` before the stamp check, so nothing is
  replaced and amounts hide.
- Result kept vs values: leaving the wallet screen drops the Receive result (`keep_receive_for`) but the
  replaced values stay; they are true values at a newer tip, which is the intent.

No defect found.

## Lens 5: do the tests fail if the behaviour is removed?

| mutant | change | receive.rs failures | screens_plan.rs failures |
|---|---|---|---|
| noval | never store `values` | card_follows_at_once, refusals_hold_one_tip, then_back_to_e | epoch_values_until_next_recheck, recheck_receive_epoch_moved, receive_refuge_1_epoch_moved |
| always | `if true` (ignore held) | unmoved_changes_nothing_held, first_epoch_asked_at_the_reads_tip | epoch_values_until_next_recheck |
| o_is_d | hold (d, d, tip), no real o | refusals_hold_one_tip | epoch_values_until_next_recheck |
| olead | o asked at `LEAD_DAYS` not 0 | card_follows_at_once, refusals_hold_one_tip | epoch_values_until_next_recheck, recheck_receive_epoch_moved, receive_refuge_1_epoch_moved |
| heldnone | `held` always `None` | unmoved_changes_nothing_held, first_epoch_asked_at_the_reads_tip | epoch_values_until_next_recheck |
| nostamp | drop `watch_stamp == stamp` in `finish_receive` | none | none |

Every behavioural mutant is killed. `nostamp` survives because it is equivalent under the job lock (M3).
The mr-gui wiring has no behaviour test (M6).

## Lens 6: do the text edits say what the code does?

Plan B2 prose and its row `scpp_epoch_values_until_next_recheck`, spec SP-7's new sentence, the coverage
TSV line and both FOLLOWUPS edits match the code: o asked only when d moved, at the same tip; a refusal of
either held beside the other value of that read; an unmoved d asks no o and replaces nothing. Gaps are
in M1 (the "tip" is the shared one, unstated) and M7 (FOLLOWUPS cites "the commit after 0d7ce83").

## Findings

### M1 (Minor) The replaced tip is shared; other refuges' d/o now sit next to it

`crates/refugium-view/src/balance/mod.rs:668-676` (`replace_epochs` writes `c.epochs.blocks`/`mediantime`
for every refuge). Scenario: two refuges on aligned schedules; the tip crosses refuge j's epoch-e height
deadline between the Recheck read and a Receive read on refuge k whose d moved. Refuge j's wallet (j, e)
still has kind InsideLead (old o(j)), but `days_to_date(h, blocks)` at the new `blocks >= h` returns
`None`, so the InsideLead note (wallet/screen.rs ~276-280) disappears rather than turning into the Open
note. Refuge j's picker row still says Deposits go to Epoch e next to refuge k's e+1. Nothing is handed out
wrongly (Receive on j re-asks d(j) and fails closed, and now also replaces j). Same behaviour as Continue
since ruling R3; this diff only makes it reachable from Receive. Spec SP-7 and plan B2 say "refuge k's d,
o and tip", which reads as a per-refuge tip; the tip is the one all refuges share. Suggest saying so in
SP-7, or keeping a per-refuge tip (as a later change for both Continue and Receive).

### M2 (Minor) `limit` is not recomputed with the new tip

`mod.rs:704`, `mod.rs:835`, `dashboard/grid.rs:293` read `v.limit`, computed by `hand_out_limits` at the
Recheck tip (`balance/read.rs:422`). After a replacement with a forward tip the stale limit is at most the
true one, so a Move target can show off or not pending when mr would hand it out (fails closed). After a
tip that went back (the moved-back case) the stale limit can exceed the truth at the new tip; Continue and
mr's own guard still refuse there. Pre-existing for Continue; worth a FOLLOWUP line next to M1.

### M3 (Minor) The new stamp check in `finish_receive` is untested and redundant

`mod.rs:1026-1030`. Removing `restore.watch_stamp(node) == Some(stamp)` changes no test result: under the
node's job lock no read with the new stamp can exist when the Receive ends, so `replace_epochs`'s own
filter already drops the values. Harmless belt-and-braces; either keep it with a comment that it is
redundant by the lock, or add a row that changes the wallet during the read.

### M4 (Minor) `replace_epochs` writes the tip before checking k is in range

`mod.rs:668-676`. If `held` is `None` because k is past the read's `d` vector (kept export listing a
refuge the read did not count), every Receive read counts as moved, asks o, and replaces only the shared
tip with no d/o for k. Not reachable with a normal card (d has one entry per refuge); shared with
Continue. Guard `blocks`/`mediantime` on `k < d.len()`.

### M5 (Minor) Moved back to e with o refused: address next to an epoch shown Open

`receive.rs:369-373` with `epoch.rs:25-36` (`kind_of` treats refused o as every epoch open). Scenario:
held d = 1, tip went back, Receive for e = 0: d = 0 = e, o refused. The address is handed out (correct,
mr's hand-out guard passed at that tip) and Receive stays on (actions depend on d only), but the wallet
screen now calls epoch 0 Open with the open note. That is the existing meaning of a refused o, newly
reachable from Receive; no row covers this combination (`receive_epoch_moved_refusals_hold_one_tip`
refuses o only with d != e).

### M6 (Minor) Wiring and docs left behind

The module doc at the head of `crates/refugium-view/src/balance/receive.rs:1-9` lists the read's calls and
does not mention the second `first_receivable_epoch` (o, `min_lead` 0) asked when d moved. The mr-gui
`receive_ended` change (balance_round.rs:1310-1312) has no behaviour test; it is a compile-checked
one-liner mirroring `finish_continue`.

### M7 (Minor) FOLLOWUPS cites the commit by position

`design/FOLLOWUPS.md:5864` says "built on the same branch (the commit after `0d7ce83`)"; the commit is
`8dcb1b0`, which can now be named.
