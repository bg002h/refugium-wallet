**⚠ Important: `ci/code-docs-check.sh` fails on the spec head (and so on PR 69's policy job), and the spec's S4-12 omits one existing test that changes.**

# Report: S4 slim plan author

Plan: `design/PLAN_w14s2_s4.md`, branch plan/w14s2-s4, draft PR 70. Also `design/PLAN_w14s2_s4-coverage.tsv`, `scripts/plan-w14s2-s4-check.py`, `scripts/plan-w14s2-s4-gate.sh`, three `s4-build-*` FOLLOWUPS lines.

## Findings

- **Important 1.** `bash ci/code-docs-check.sh` exits 1 at fb22bb90: `scripts/s4-spec-gate.sh` names the spec file, which `CODE_DOCS` in `ci/run-decision.sh` does not list. PR 69's policy job is probably red. Fix (plan step P): list the spec in `CODE_DOCS` and re-include it in `ci.yml` path filters; the second edit is in `.github/`, which my brief did not allow. My own gate names no docs file, so it adds no failure.
- **Important 2.** S4-12's existing-tests list omits `wizard_texts::spec_texts_are_verbatim`. It verifies `PAGE_INTROS[0]` against SPEC_ui §8.3 row 1, so G1's GREEN must edit SPEC_ui in the same commit (plan G1 states this; the pointer line stays G9).
- Minor: the S4-12 list is otherwise machine-equal to the plan (12 existing, 31 new); the plan adds 16 `s4p_` rows for spec sentences no S4-12 row quotes.

## Machine-verified

- Pin bump alone (probe worktree): 699 passed, 15 skipped, `Cargo.lock` one line.
- Spec gate against installed mr 93643997: 24 cites, 16 W, 12 U, 32 mr rows, 0 failures.
- Plan gate `static`: 0 failures, 25 ok lines, five red proofs of the checker. `build` on the unmodified head: RED, 11 failures (pin d954848b; 0 of 47 rows listed per filter).
- Coverage: 300 units, each mapped; every quote occurs on its line.
- Manual: the toolkit mr page already holds W-LOUD and `--hot-cold-seed`; no lockstep.

## Not covered

Full CI (`green` mode) was not run: nothing is built. Row expectations beyond the spec's quoted texts, layout, xvfb/regtest/Windows jobs, planted-mutant runs at each GREEN, and the parked follow-ups.

## Decisions to flag (spec-derived, not new product choices)

- E5, E7 and E11 place the follow-up fix text at the anchors in the spec (E7 at the end of gate item 4; E11 is "drop it" from the follow-up, giving the shown text).
- Parked as undecided (gate item 10 remedy, 455-day refusal text, hide-or-disable of Classic, others): the build must not decide them; if a row needs one it is a STOP.

Counts: Critical 0, Important 2, Minor 1, Nit 0.
