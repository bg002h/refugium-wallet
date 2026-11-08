**⚠ STOP: one product point the spec leaves open (Q-2). The plan builds around it; G4's GREEN waits for a ruling.**

# Report: Preset multi-role plan author

Plan `design/PLAN_preset_multi_role.md`, coverage `design/PLAN_preset_multi_role-coverage.tsv`, gate
`scripts/plan-preset-gate.sh` (checker `scripts/plan-preset-check.py`). Branch `plan/preset-multi-role`,
draft PR 82 "plan: Preset multi-role" (it edits `ci/run-decision.sh` and both `ci.yml` filters; says so).

## Machine results

- `scripts/plan-preset-gate.sh static`: 0 failures. Plan checks (19 index rows = 14 spec rows plus 5 own;
  CHANGE lines equal PM-10's 17 existing tests plus 18 compile-forced `CHANGE+`; 76 coverage units all
  mapped; 32 FOLLOWUPS lines dispositioned, 2 closing lines; 8 QUOTE lines), the spec gate (106 ok) and its
  `--self-test`, and 11 red proofs of the checker (each broken copy fails with the named text).
- `bash ci/code-docs-check.sh`: ok. `bash ci/run-decision-test.sh`: 82 passed.
- Gate RED once on unmodified code (`nix develop .# -c scripts/plan-preset-gate.sh build`, this tree has
  neither S5 nor the build): `FAIL S5 has not landed` and `FAIL FILTER G1..G7 lists 0 of n`. The gui
  listing needs a cold mr-gui test build (over 9 minutes with an empty target dir; my 580 s `timeout`
  cut the run after those FAIL lines). The view CHANGE names list 24 of 24 (create_round) and 7 of 7
  (create_menu) by the gate's own count method.
- Base: the spec is not on main, so the branch carries `origin/spec/preset-multi-role` at 9779987 (the
  worker's r3 minors are in); PR 82 therefore shows those commits until the spec lands.

## Decisions the plan made (the controller may overrule; only the named group changes)

- D-1 SPEC_ui is additive (G1): the spec's cites quote the old SPEC_ui sentences as what is replaced, so
  replacing them turns `preset-spec-gate.sh` red. G1 adds one block before §8.4 and edits only the mr
  quote (r3 N-1). Alternative: replace, and rewrite the spec's cites.
- D-2 API names (PM-10 left them to the plan): `roles`, `tick_row_role`, `role_disabled`,
  `kit_letters(id, role)`, `toggle_kit_letter(id, role, letter)`, `letter_disabled_reason`, `set_label`,
  `executors_for`, `RowNotices { card, sets }`; text constants and bridge callbacks named in the plan.
- D-3 Group order: texts, S4 Minors, model, gate, request, kits (needs S6's constant), mr-gui, housekeeping.
- `slot_table_notice_legs` and `gate_limit_legs` (PM-10 names) are helpers, not tests; `VIA` lines run
  them through `s4_remove_person_removes_paths` and `s4_refuges_gate_order`.

## STOP and questions

- **Q-2 (STOP, spec r3 M-2).** Does item 9's amber notice also show for a row with Creator and Heir ticked
  (item 5 already refuses it)? Options: A, no notice for a row that also has Creator ticked (reviewer's
  sentence); B, the notice over the union of all the row's sets. Recommendation: A (one notice, the one the
  holder can act on). Not chosen; no index row asserts it; `pmp_creator_heir_notice` is added after the
  ruling.
- Q-3 `s4-picker-reason-lines` needs a spec ruling (the type pills' reason lines name no pill; Primary and
  Secondary heir print one line twice). Parked to "Create polish after Preset". Recommendation: rule it in
  the next S4 erratum fold.
- Q-4 Two park owners are not scheduled phases: "Create polish after Preset" (4 lines) and "Preset spec
  erratum" (9 lines). Recommendation: name them and add them to the roadmap, or fold the erratum lines into
  one spec fold before G3.
- r3 M-1 (item 9 advice when the seeds sit in the Co-signer set) and r3 M-3 (mr's raw text at step 3) are
  design questions, parked as the brief says; the build follows the spec text.
- S6 timing: G6 needs `KIT_TITLE_WITH_ROLE` on main; the plan schedules G6 last, no choice made.
- `s4-spec-gate-citeless-file-failures`: applied as message only (G8), exit status unchanged.

## Catalog row for `coordinator/scripts/catalog/refugium-wallet.tsv` (tab-separated)

refugium-wallet	plan-preset-gate.sh	scripts/plan-preset-gate.sh	Gate of the Preset multi-role build plan (PLAN_preset_multi_role.md): static runs the plan checker, the spec gate and its self-test and red proofs on broken copies; build checks S5 landed, the pin and counts each FILTER, KILL and CHANGE name with nextest list; red <G> shows a group RED; green-group <G> and green add the group runs and the full CI list. Full CI plus the mutation gate is the build's gate. Does not cover layout, xvfb, regtest or Windows jobs, planted mutants and kill-row mutants, the wording review, the parked follow-ups, or S6's constant before G6.	nix develop .# -c scripts/plan-preset-gate.sh static|build|red <G>|green-group <G>|green

## Does not cover (as the gate states)

What a row's expected text means beyond the QUOTE lines; layout, spoken text, styling; xvfb, regtest and
Windows CI jobs; the planted-mutant and kill-row mutant runs (the build report lists them); parked
follow-ups; the wording review; mr and toolkit repositories; S6's constant before G6.

0 C / 0 I / 1 STOP (Q-2) / 3 questions (Q-3, Q-4, S6 timing)
