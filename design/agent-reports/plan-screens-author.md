**STOP: five rulings owed (R1 to R5, below); no step before the one that waits on each is blocked.**

# Report: screens-plan build plan, author (Claude Sonnet 5.5, claude-sonnet-5-5; 2026-11-19)

Brief: coordinator `briefs/plan-screens-author.md` (435ff25e5). Worktree `/scratch/cache/wt-rw-screens-plan`, branch
`plan/screens-plan`, based on `origin/spec/lock-kind-erratum` (rw#140 head e8476ef42). rw#140 merged while I was
working, after my first plan commit; I reset my own unpushed branch, amended the plan commit (it had missed three
lock-kind Minors that the merge brought in) and merged origin/main after it (not before, as the brief says; no
conflict). Plan commit c84a448473a08bae7003b905b90135f930da1e7d, merge bbc49766a2d7bafc7d2e4ff9fd7f17dca292816e
(pushed to `plan/screens-plan`). Coordinator catalog commit d9a7b7c71 (pushed to `coordinator`).

## What was written

- `design/PLAN_screens_plan.md`: slim plan, no code fence. Phases 0 (pin, waits on mr#201), A (shell and the walk),
  B (epoch rules, wallet screen), C (Receive), D (Send in the new shell), E (Refresh the wait, Move forward), F (saved-PSBT
  notes, waits on the notes erratum), G (regtest rows and the whole walk). 21 steps, 104 rows (38 spec rows, 66 plan rows
  `scpp_*`), each with expected output, why its RED fails and the wrong implementation it catches; plan legs for the
  refuge-1 gap (C2, D2).
- `design/PLAN_screens_plan-coverage.tsv`: 471 lines (one per sentence of SP-2 to SP-13 and SP-23, one per SP-14 text id (157),
  SP-17 erratum (12), SP-19 row (20) and SP-20 row (38)).
- `scripts/plan-screens-gate.sh` and `scripts/plan-screens-check.py`.
- Coordinator repo: two catalog rows (`scripts/catalog/refugium-wallet.tsv`) and the regenerated
  `scripts/README.md` and `scripts/INDEX.md`.

## Order (Brian's goal: a holder-testable slice first)

A needs no pin and no mr work, and its last step A4 is milestone M1: Restore, "Open your Refugium", the dashboard with its
read, the five-item rail, every unbuilt page, a wallet frame reached through a **stub grid** (one plain button per
wallet), Send (built) and Back. The seam the grid plan replaces is named in the plan ("The grid seam"): the dashboard
model's list of wallets, an open-wallet entry, a focus-row entry, and the stub cells. B to E also need no pin: they sit
on a typed seam for `first_receivable_epoch` (a sibling method of the built `AddressApi` trait) that fakes answer; the
live adapter before phase 0 maps any refusal to "refused" (fails closed). Phase 0 (pin to mr master's merge of mr#201,
then the typed adapter) is done whenever #201 lands and is the only thing G waits on.

## Funds-path (class B), expected

P2 (typed none feeds Send's change), C2 (Receive's hand-out), D2, D3 (Send change and fallback), E2, E3 (Refresh the wait
and Move forward). F1 touches the save format (controller decides). A, B, C1, D1, E1, G are not.

## Rulings owed (STOP-class, each with options and a recommendation; the plan marks the step that waits)

- R1 (A4): the stub cell's label. SP-14 has no text for a cell and the grid replaces it. Options: `<W>` of SP-2
  (recommended; dev-only stand-in), or a fixed word. Recommend `<W>`.
- R2 (B3a, row `scpp_days_to_date`): `<DAYS TO DATE>` when H equals `blocks` (FOLLOWUPS `screens-plan-r1-m4`: mr's
  `blocks_wait_text` is defined for 1 or more). Options: the spec says "at least 1" (a spec edit), or mr's "0" text
  (an mr edit), or the build asserts H is above `blocks` whenever the inside-the-lead note shows. Recommend the
  assertion, since mr calls an epoch whose deadline is reached "already past" (M-01), and a STOP on a counterexample.
- R3 (E2): Continue finds the action now off (d moved to none or refused after step 1). The spec draws step 1 again
  only for a changed kind or target. Options: stay on step 1 with T-AC-33 (an off action has no step 1); leave to the
  wallet screen with the action off and T-AC-33's text beside it (`screens-plan-r2-m7`). Recommend the second.
- R4 (G1): the four `lock-kind-*` lines say "on signet coins"; an agent has no signet node. Options: regtest rows on Core
  31.1 (recommended; `testmempoolaccept` at any height; `scripts/regtest.sh` EXPECT raised), a signet walk by Brian.
- R5: every `screens-plan-*` FOLLOWUPS entry is `deferred-minor` while the brief calls them owed-to-build and the brief also
  says deferred-minors are listed, not planned. I listed all 27 with the step each most naturally meets and planned none
  (the owed-to-build four `lock-kind-*` lines are planned at G1). If they are to be closed, say so and the table gets
  GREEN steps.

Also noted, not STOPs: the `lock-kind-relative-due-off-by-one` Minor (owner screens-plan spec) is not in this branch; the
time-axis text gaps (`screens-plan-m2`, `-r1-m13`) are probably closed by the calendar-date texts, and row
`scpp_label_reading_is_total` proves it at B1 (a label fitting no case is a build-time STOP).

## Machine checks run

(see the plan commit message for the pasted output)

After the merge: `scripts/plan-screens-gate.sh static` -> spec gate PASS, spec gate self-test ok, plan-screens-check.py
`RESULT ok` (38 TRACE rows, 157 text ids, 66 plan rows, every row in exactly one FILTER (104), coverage 471 lines, 29
FOLLOWUPS entries checked against the plan), `ci/code-docs-check.sh` ok, `RESULT ok (static)`. Red-proof (8 plants, each
exit 1 with its failure line) and the gate itself on a plan with a code fence (exit 1, `RESULT FAIL (static): 1`) are
pasted in the plan commit message. `built` mode was run for STEPS=P1 before the merge: the seven refugium-view CHANGE
lines matched 14 of 14 tests; the FILTER line failed because the `screens_plan` test target does not exist yet (the
intended RED state of a plan with no build). The mr-gui CHANGE lines of P1 finished later (below); `built` mode has not been run with the `lock-kind-*` check after the merge (static covers the
FOLLOWUPS names).

## What the gate does NOT cover (put in the review brief)

Whether a row's expected output is what the spec means beyond the quotes; the planted-mutant runs (each GREEN commit
message carries them); layout, colours, the spoken form; a real node or display (xvfb and regtest on the head); the
toolkit manual (none expected); a spec sentence the coverage author did not list; that the coverage map assigns rows
per spec bullet and per text id, not per clause (the sentence quotes are per sentence, the row sets per bullet); whether
a regtest row's Core behaviour is right; `.github`.

## Rulings vs spec

No ruling of this brief contradicts spec text. No spec edit.

0 Critical, 0 Important, 5 STOP (R1 to R5), 0 Minor, 0 Nit.

## P1 built-mode result (added after the mr-gui compile finished; run was `STEPS=P1`, run before the merge of origin/main)

All 11 CHANGE lines matched: dashboard_format 2 of 2, dashboard_model 2 of 2, create_menu 3 of 3, create_round 4 of 4,
wizard_texts 1 of 1, balance_title 1 of 1, balance_plain 1 of 1, mr-gui dashboard_behaviour 2 of 2,
create_round_behaviour 1 of 1, screenshots 3 of 3 (22 tests in all). Cargo.lock agrees with the pin; no docs/manual path
in the diff; the four `lock-kind-*` FOLLOWUPS lines are present. `RESULT FAIL (built): 2`, both the intended pre-build
state: the FILTER line (no `screens_plan` test target yet) and the pin check (still f2ec1a65; P1 moves it).

Coordinator message: R3 is ruled by Brian (back to the wallet screen, action off, T-AC-33 beside it), which is this
plan's recommendation; the plan already says so in the report, not yet in the plan text. R1, R2, R4, R5 go to an
architect; the plan is unchanged for them, as instructed.
