**⚠ One Important found under STOP-P5: the A8 CHANGE line leaves out `slp1_draft_fields_accounted`.**

architect claude-opus-5-5: 3 answered; 1 prior rulings changed (STOP-P1: the plan's recommendation (a) is replaced by (b))

Author: Claude Opus 5.5 (model id `claude-opus-5-5`), architect mode, 2026-11-17.
Inputs: refugium-wallet `plan/w2-mr-gui-sitting` @ 7150a93. Plan `design/PLAN_w2_mr_gui_sitting.md` @ b641a38 (the file is unchanged at 7150a93).
Spec `design/SPEC_w2_mr_gui_sitting.md`. Author report `design/agent-reports/plan-w2-author.md` L44-64.
Scope: STOP-P1, STOP-P4 and STOP-P5 only. STOP-P2 and STOP-P3 are product points that Brian rules, so they are not ruled here.

## Runs (scratch copy `git archive 7150a93` at /scratch/cache/arch-w2-stops; toolchain cargo 1.92.0 = pin)
- R1, the loader reads a missing top-level key as the model's default and refuses a wrong-typed key. Scratch test
  `crates/refugium-view/tests/zz_missing_key.rs` (7 keys removed one at a time; `slot: 7`). Unmodified code:
  `2 tests run: 2 passed`. Plant: `if let Some(x) = top.get("letters") {` changed to `{ let x = top.get("letters")?;`
  (draft.rs L386). Result: `missing_key_reads_as_default ... FAILED`, `1 passed, 1 failed`. The plant was reverted.
  Logs: /scratch/cache/arch-w2-stops.log, /scratch/cache/arch-w2-stops-plant.log.
- R2, the save_file tests that change at A8. Plant: `SCHEMA` = 2, and `to_draft` writes `"sitting": {}` for every
  draft, which is the shape STOP-P5 (a) gives. `cargo nextest run --locked -p refugium-view --test save_file --no-fail-fast`:
  `177 tests run: 173 passed, 4 failed`. The 4 failures are `slp1_draft_schema_refusals`, `slp1_draft_fields_accounted`,
  `slp1_draft_roundtrip` and `slp1_t14_no_create_draft`. `fields_accounted` fails at save_file.rs:2090 because the
  left side has `"sitting"` and the right side does not. Log: /scratch/cache/arch-w2-stops-a.log.

## STOP-P1: does a schema-2 draft written before phase B carry `hot`? RULED (b)
Phase A does not write `hot`. From B1 on, the loader reads a missing `sitting.hot` as the phase-B model's defaults.
Why:
1. The spec gives `hot` as "phase B: an object …" (SPEC_w2_mr_gui_sitting.md@7150a93:L528). Read literally, a
   phase-A file has no `hot`.
2. A missing key read as its default is already the loader's rule for all 15 top-level keys, each loaded with
   `if let Some(x) = top.get(..)` (crates/refugium-view/src/create/draft.rs@7150a93:L333-L442). Run R1 shows this
   rule holds and that the test can fail. So (b) adds no new tolerance rule, and the reason the plan gives for (a)
   does not hold.
3. Option (a) as the plan writes it gives a wrong result. "`on` false, the rest null or false" (plan L60) writes
   `plate: false`, but the tick is "on by default (STOP-7)" (spec@7150a93:L404). It also writes `words: null`,
   but `words` is "12 or 24" with 24 as the default (spec@7150a93:L401-402, L528). In phase B, a phase-A draft
   loaded under (a) would turn the plate tick off without the holder doing anything, and I1 would then say
   `hot-plate no`. Under (b) the defaults live in one place, the B1 model.

Plan lines that change:
- L58, old: `### STOP-P1: the draft's \`hot\` object before phase B (undecided; blocks only B1's schema leg)`
  new: `### STOP-P1: the draft's \`hot\` object before phase B (RULED (b), architect 2026-11-17)`
- L59-63, old (the five lines from `Spec W2-15 gives schema 2 a \`hot\` object "phase B"` through
  `row \`w2_draft_schema2\` (phase A part) asserts the phase A keys only and says nothing on \`hot\`.`)
  new:
  `Spec W2-15 gives schema 2 a \`hot\` object "phase B". Ruled (b): phase A writes no \`hot\`; from B1 a draft whose`
  `\`sitting\` has no \`hot\` loads with the phase-B defaults (\`on\` false, \`holder\` and \`parent\` null, \`words\` 24,`
  `\`plate\` true, \`declined\` false, \`closing\`, \`use\` and \`account\` null), as every other missing draft key loads`
  `as its default (draft.rs L333-442). Row \`w2_draft_schema2\` (phase A part) asserts that a phase-A draft has no \`hot\`.`
- L203, old: `| w2_draft_schema2 | A8: the phase A keys (see STOP-P1) | B1: the \`hot\` object |`
  new: `| w2_draft_schema2 | A8: the phase A keys, no \`hot\` (STOP-P1 (b)) | B1: the \`hot\` object written and restored; a schema-2 draft with no \`hot\` loads with \`on\` false, \`words\` 24, \`plate\` true |`
- L325, old: `| w2_draft_schema2 | base writes \`"schema": 1\` | schema stays 1; a schema-1 draft refused, or its letters dropped (A); the \`sitting\` plan or hand-back not restored |`
  new: `| w2_draft_schema2 | base writes \`"schema": 1\` | schema stays 1; a schema-1 draft refused, or its letters dropped (A); the \`sitting\` plan or hand-back not restored; (B1) a draft with no \`hot\` refused or loaded with \`plate\` false or \`words\` 12 |`

The B1 leg could not be run, because its model does not exist until B1. Its RED is the B1 RED commit's job.
R1 shows the loader rule it relies on.

## STOP-P4: who applies errata E-W2-1..8? RULED (a), as the plan is written
Why:
1. Option (b), "one docs commit at the end of phase A" (plan L83-84), would assert E-W2-8 before it is true.
   E-W2-8 is phase-B behaviour, applied at B1 (plan@b641a38:L427). It would also assert E-W2-6, the S4R superseded
   note, which phase D makes true and which W2-23 item 4 already places at D4 (plan L425, spec@7150a93:L495-512).
   So (b) puts false text into shipped specs for a whole phase, or it needs extra commits anyway.
2. Option (a) matches the spec's rule that each build item "is closed by its GREEN commit" (spec@7150a93:L839, the W2-23 heading).
3. Editing a shipped spec early cannot break the W2 spec gate, which reads every cite and quote at its pinned
   commit with `git show` (scripts/spec-gate-w2.sh@7150a93:L4, L12, L84).

No plan line changes. The heading at L81 can gain `(RULED (a), architect 2026-11-17)`.

## STOP-P5: does a Preset draft carry `sitting` at schema 2? RULED (a), as the plan is written
Why:
1. The spec makes `sitting` "absent only in a draft loaded from schema 1" (spec@7150a93:L516-517). A Preset draft
   is not that exception.
2. Today's writer emits one key set for every entry: Preset drafts already carry `letters`, `keys` and `key_ids`
   (draft.rs@7150a93:L280-298).
3. `slp1_draft_fields_accounted` checks that one key set against both `example()` (Preset) and `bmo_full()`
   (crates/refugium-view/tests/save_file.rs@7150a93:L2088-2090). Under (a) the change is the one string `"sitting"`
   added to `top`. Under (b) the test would need a separate key set for each entry.
4. "W2 changes Build my own only" (spec L1058) concerns behaviour and tests, not the draft's shape. A Preset test
   that does not inspect the draft's keys is unaffected (R2: no Preset-only test failed).

**Finding, Important (a missing case in the plan; the fix is mechanical).** Two plan claims are false, and run R2
shows it:
- "the three `save_file.rs` tests that change are the same either way" (plan L91), and
- `CHANGE A8 refugium-view save_file 3 …` (plan L519).

Four tests fail at A8 under either option. `slp1_draft_fields_accounted` is left out, and under the plan's own rule
an unlisted RED failure makes the build STOP.
- L519, old: `CHANGE A8 refugium-view save_file 3 slp1_draft_roundtrip slp1_draft_schema_refusals slp1_t14_no_create_draft`
  new: `CHANGE A8 refugium-view save_file 4 slp1_draft_roundtrip slp1_draft_schema_refusals slp1_t14_no_create_draft slp1_draft_fields_accounted`
- L91, old: `after the ruling; the three \`save_file.rs\` tests that change (below) are the same either way.`
  new: `after the ruling (RULED (a), architect 2026-11-17); four \`save_file.rs\` tests change (below), \`slp1_draft_fields_accounted\` gaining \`"sitting"\` in its one key set.`
- L386-387 (`Rewritten at A8: …`) should name all four. I did not quote replacement text for it, because the
  sentence leaves the naming to the implementer's RED run.

After this fold, re-run `scripts/plan-w2-gate.sh`/`plan-w2-check.py`, which I did not run against the folded text.

## Open questions for Brian
None from these three. STOP-P2 and STOP-P3 remain his.

Essential files:
- design/PLAN_w2_mr_gui_sitting.md:L58-91, L203, L325, L386-387, L413-428, L519
- design/SPEC_w2_mr_gui_sitting.md:L398-406, L514-536, L995-1032
- crates/refugium-view/src/create/draft.rs:L19-20, L280-298, L320-445
- crates/refugium-view/tests/save_file.rs:L2045-2125

Counts: Critical 0, Important 1, Minor 0, Nit 0. 3 STOPs ruled: P1 (b), P4 (a), P5 (a). 1 prior recommendation changed.
