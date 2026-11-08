# Report: slim build plan W14S2 S6 (author)

PR: https://github.com/bg002h/refugium-wallet/pull/78 (draft, branch plan/w14s2-s6, head after the report commit).
Files: design/PLAN_w14s2_s6.md, design/PLAN_w14s2_s6-coverage.tsv (80 lines, 47 spec units),
scripts/plan-w14s2-s6-check.py, scripts/plan-w14s2-s6-gate.sh; ci/run-decision.sh and
.github/workflows/ci.yml list the plan and the coverage map (the gate names them).

## Machine results
- Static gate: 0 failures (plan check 8 rows, 4 CHANGE, 47 units, 80 coverage lines, 28 follow-ups; spec gate
  49 ok lines, self-test ok; 8 red proofs of the checker each fail as expected).
- Build mode on unmodified main (base 59710c0 plus the plan): RED, "RESULT: 8 failure(s)": `filter G0..G7 lists 0 of 1`
  (the 8 s6_ tests do not exist); the 4 CHANGE tests list, the list-count red proofs pass. Output:
  /scratch/cache/w14s2-s6-out/build.txt.
- `bash ci/code-docs-check.sh`: ok (241 code files, 407 docs files, 28 listed as code); `ci/run-decision-test.sh`: 82 passed.
- Not run: `red <group>` and `green` modes (they need the build); the E1-E6 post-edit check (needs S0).

## Catalog row (controller adds to coordinator/scripts/catalog/refugium-wallet.tsv; tab-separated)
refugium-wallet	plan-w14s2-s6-gate	scripts/plan-w14s2-s6-gate.sh	Gate of the W14S2 S6 build plan: plan/coverage checks, spec gate, nextest counts, group RED/GREEN runs, full CI	nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md SPEC_UI=design/SPEC_ui_refugium_wallet.md scripts/plan-w14s2-s6-gate.sh static|build|red <G0..G7>|green

## Does not cover
Whether a row's text means what the spec means beyond quoted texts; layout, spoken text, styling; the xvfb, regtest and
Windows jobs; planted-mutant runs at each GREEN and the controller's mutation gate (MUTATION_GATE_JOBS=2); parked
follow-ups; the Preset flow beyond existing tests; the E3 cite (no "(at", not read by the spec gate); spec sentences
the coverage author did not list.

## Plan-decided names (not in the spec; code names, flag for the review)
S6GATE_KEEP (T1 env var); KitCard fields role/multi/emergency_line; Minted fields creator_letters/kit_saved; constants
BMO_INTRO_6, SAVED_AGAIN_WHOLE, SAVE_KIT_NOTES, SAVED_AGAIN_KIT, KITS_CLOSING_LINE, KIT_EMERGENCY_LINE,
KIT_TITLE_WITH_ROLE, NO_CARD_LINE_EXECUTOR_KIT; model methods save_label, kit_save_*; Step5.closing_line; SaveTarget.
Fixture names F-M01/F-M09/F-M04/F-M08 are the plan's labels for the spec's mr-row setups.

## Dispositions
Applied: r1-n1 (E1), r1-n2 (leg), r3-m1 (E2), r3-m2 (F1, G2), r3-m3 (E5), r3-m4 (E3), r3-m8, r3-m9 (E4), r3-n3 (E6),
gate-tmp-leak (T1). Moot: r3-n2. Closed at GREEN: spec-ui-pointer and spec-ui-files-written (G8), no-card-line-executor-kit (G2).
Parked with owner: the rest (DISP lines in the plan); r3-m7 to WORDING_REVIEW S6-W6 (not chosen).

## Questions for the controller (no STOP; the plan takes the recommendation)
1. Base: the spec PR 77 is still open, so PR 78 is based on the commit holding the spec (59710c0, not in main). Recommend
   merging 77 first, then `gh pr update-branch` here.
2. The plan's pointer check fails the build (STOP) if S5's SPEC_ui pointer is absent; S5 owes it. Recommend keeping.
3. The r2-m1 case (the Executor's own kit as a plain card) is a STOP in the plan; the spec has no line for it. Recommend a
   spec fold if the controller wants it decided before the build.

Counts: 0 Critical, 0 Important, 0 STOP, 3 questions.
