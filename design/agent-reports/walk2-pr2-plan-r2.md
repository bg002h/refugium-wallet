r2: 0C/0I/0M/0N

# Walk-2 PR 2 plan review r2 (refugium-wallet PR #52, head ad21457)

- Reviewer: Opus, medium effort. Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr2-r2`
  (detached ad21457). Brief: coordinator `briefs/walk2-pr2-plan-r2.md` with
  `review-brief-template.md`.
- Artifact: `design/PLAN_walk2_pr2.md`, its coverage and witness maps, spec erratum
  D24-E33 (1) to (18). Extra care on the r1 fold `git diff 29a0193..4b1cfb1` (fold
  author: Opus, high).
- Gate re-run once: `bash scripts/plan-gate-walk2-pr2.sh` exit 0; "plan-walk2-pr2-check:
  89 passed, 0 failed"; "plan-gate-walk2-pr2: 37 passed, 0 failed"; filters S1 to S8
  parse (S7 matches 3 rewritten rows). As the authors said.

## Fold accounting

No finding this round, so none comes from 4b1cfb1 (Opus, high).

## r1 Importants: each closed

- **I-1 closed.** Checked against `crates/refugium-view/tests/create_round.rs` L502-511
  and L669-725 and `CreateModel::set_level` / `step_open` (mod.rs L487-511, L897-905).
  `create_step2_seat_map`: Advanced, then B and F in the start row's kit and P in an
  Heir row's, then B, B, F, P: every letter is held and Advanced allows B twice, so
  `seat_map` "B,B,F,P". `create_step3_path_line`: `set_level(Advanced)` from Guided only
  sets the level (no `step1_changed`), so the first call count is unchanged wherever it
  is placed before the step 1 change; with the Co-signer (F) added before the loop, every
  `choose_seat_seed` is true, and step 2's gate passes (every ticked letter fills a
  seat; Ben's P fills only the Heir seat; Advanced lifts Guided's one-seed rule), so step
  3 opens and "typed @3" holds.
- **I-2 closed.** `ShownValue` stays for Address; `node-signin := VerticalLayout`
  holding `signin-value := SelectableText` with literal `font-family: Theme.body`,
  `font-size: Theme.body-size`, `color: Theme.text`, which is what `look_of` reads
  (round_screens.rs L2631-2664). `round_screens_selectable_blocks` compares texts
  (`check_blocks` L2952), so "Cookie file" still matches the `node-signin` entry
  (L2748).
- **I-3 closed.** Names, the PROVISIONAL row (3), grep G18 (3 hits), the LOOKS
  expectation (`create-card` today `Theme.body-min`, L3152-3161), the build mutant and
  its witness line agree on `Theme.body-size` (15 px, theme.slint L71), matching
  `round_type_roles`' 15 px.
- **I-4 closed.** The check mark (`TickBox`, create.slint L216-223: `on-frost` #05213F
  on `ice`, 14 px, no family so Plex Sans) is listed; transparent texts are skipped;
  the S4 skip of "Create step 2" is the tour's only step 2 window (`tour`, L491-625, one
  visit "Create step 2"); S7 RED re-includes it and catches (token-shown); S7's filter
  is 11 rows and the gate matches it.
- **I-5 closed.** §12.1 (spec L4655-4660) puts 26 px under step 1's "Node". The
  `NodeForm` head layout (8 px spacing, 6 px `padding-bottom` only with a kicker) inside
  `NodeColumn`'s 20 px gives 26 px on Restore step 1 and 20 px on the Node screen; the
  row and the build mutant name both.

## D24-E33 (18): consistency and wrong results

(18) matches the code it keeps (the `ice` box, `on-frost` mark, 14 px) and §5.2's 14 px
minimum. Its §5.2 sentence, header line, FOLLOWUPS line R1-1 and the plan's PROVISIONAL
row and "Open points" intro say the same. It changes nothing a holder sees, so it cannot
give a wrong card, seat binding or command.

## Deferred minors in touched text, re-graded

- r1 M-3 (R-4 predates D24-E33 (15)): the fold rewrote R-4 and still says "only the
  title changes, plus the two texts". Names ("`MrPanel`'s title becomes a `SectionTitle`
  on every screen") and `round_type_roles` (Balance, Receive, Send) decide it
  explicitly, so the implementer makes no choice. Stays Minor.
- r1 M-7 (create.slint's 17 px `Heading`s never named as `SectionTitle`s): the fold
  changed `round_type_roles`' text. The row pins the four titles' look exactly and
  `SectionTitle` exists; "Correct what mr names …" (the same `Heading`, L430/L436) is
  drawn on no tour window, so the whitelist does not meet it. Stays Minor.
- r1 M-1, M-2, M-4, M-5, M-6, M-8 and N-1: text not changed by the fold; stay deferred.

## Critical / Important

None.

## Minor / Nit

None new.
