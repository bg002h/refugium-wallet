**⚠ I-1 (Important, pre-existing): ci/code-docs-check.sh fails at c199404 (the plan gate names design/FOLLOWUPS.md). Nothing needs Brian.**

architect preset-plan-stops: 5 answered; 0 prior rulings changed

# Architect: Preset multi-role plan, author STOP and questions

Brief: coordinator `briefs/architect-preset-plan-stops.md`. Inputs read at plan head c199404 (branch
`plan/preset-multi-role`, draft PR 82): `design/agent-reports/plan-preset-author.md` (Decisions, STOP and
questions), `design/PLAN_preset_multi_role.md`, `design/SPEC_preset_multi_role.md`, review r3 (M-2),
the FOLLOWUPS entries the plan parks, coordinator `agent-reports/architect-walk-2of3.md` Q4, memories
`minimize-user-work`, `s5-direction-2026-11-07`, `ruling-needs-erratum`. Nothing needs Brian.

## Q-2 (STOP): Creator-and-Heir row and item 9's notice. Ruled A, worded as "item 9 skips the row".

**Answer.** Item 9 judges only Heir-ticked rows with Creator **not** ticked. A Creator-and-Heir row gets
item 5 (bar and notice under its card) and no heir notice. The next Heir-only row that fails §PM-4
still gets item 9's notice under its Heir set.

**Why.** The spec does not settle it. Item 9 is "the first Heir-ticked row in order that ... refuses"
(SPEC L186), and notices are "one per item that fails" (L197). PM-4 only says the row "is refused by
item 5 first" (L205-206). Note the plan's L51 quote "The spec says 'Two amber notices versus one is an
implementer choice'" is the r3 reviewer's sentence, not the spec's: `grep -c "implementer choice"
SPEC_preset_multi_role.md` = 0.
- Option B (a notice over the union of all sets) would fire on every Creator-and-Heir `owner-heir` row
  whose Creator set holds the Owner letter, which is a Creator's normal seed. That is a wrong notice.
- The literal reading (C: item 9 judged on the Co-signer and Heir sets, notice shown) gives two notices
  for one fault. The heir notice says "Untick some of them", which is wasted work: item 5's fix (untick
  Heir, or untick Creator) changes or discards that set anyway (`minimize-user-work`: the fewest steps).
- The reviewer's sentence (A as worded) leaves a gap. Because item 9 gives one notice for the *first*
  failing row, putting no notice on a Creator row that comes first would hide the notice of a later
  Heir-only row that also fails. Skipping the row at item 9's selection closes that gap.
- Item 5 always refuses such a row, so skipping it at item 9 cannot open the gate. The spec's
  "refuses everything mr's per-kit check refuses" (L465-466) stays true with item 5 named.

**Changes.** Spec erratum (line-preserving, so the coverage TSV and cites keep their numbers): L186 and
L466 (Edits 1-2). The justification is in the plan's G4 text (Edit 5), per `ruling-needs-erratum`.
Plan changes:
- The STOP bullet is removed (Edit 3).
- `pm_gate_items` gains the two-row leg (Edit 7), not a new `pmp_creator_heir_notice` row. That was a
  tie, and the smaller index won.
- A planted mutant is added (Edit 8).
- The DISP line becomes `apply G4` (Edit 10).
No new holder text.

## Q-3: `s4-picker-reason-lines`. It is already ruled; it stays in this build, through the r1 fold.

**Answer.** It does not need a new ruling. Architect walk-2of3 Q4 N-2 (coordinator
`agent-reports/architect-walk-2of3.md` L86-110) gives the exact S4 erratum: L290-291 old/new, L294
"Tick one person, an heir." (PROVISIONAL, already for the wording review), and the row. It also names
the owner: "the next mr-gui Create build (the Preset multi-role phase)". That ruling binds and has no
C-class defect.

The plan cannot simply add it, though. It changes the expectations of two existing tests:
- view `create_menu::s4_picker_type_gating` (main `tests/create_menu.rs`:647, asserts "For one heir:
  tick one person." at :652);
- gui `create_menu_behaviour::s4_editor_on_screen` (:224, the reason line at :300).

The checker requires CHANGE lines to equal spec PM-10's table (`plan-preset-check.py` §2), and the
gate's build/green loops list only three binaries (`plan-preset-gate.sh` L106, L141; no
`create_menu_behaviour`).

So the **Preset plan r1 fold** carries it (the owner from Q-4):
- the S4 spec erratum text from walk-2of3;
- the two tests added to spec PM-10's existing-tests table;
- a view row in G2 and the gui draw in G7;
- `gui:create_menu_behaviour` added to the gate's two loops.

S5 does not touch S4 L286-298 (its diff hunks against main start at L59, 73, 112, 122, 132, 176, 556,
566, 574, 584), so the erratum does not conflict. Changes now: the DISP line only (Edit 9). It is
folded in r1.

## Q-4: real owners for the two unscheduled parks

**Answer.** One owner, **"Preset plan r1 fold"**, for every line parked to "Create polish after Preset"
or "Preset spec erratum", with two exceptions:
- `s4-close-wd-n1` → `apply G8` close, no change. Its Owed text says the tree order "holds, and mutant
  B proves the rows are not vacuous"; nothing is owed.
- `preset-s4-date-not-before-lead` → **S3 spec**. It is an epoch warning before Mint ("the holder is
  only not told before Mint"), the same kind as `s4-spec-r1-m6-epoch-move-no-warning`, which the plan
  already parks to S3 spec. Brian 11-07 deferred warnings until after a functioning wallet.

The r1 round's single architect pass (lessons 2026-11-07 ii) rules each erratum line's text, and the
r1 fold writes it into the spec and the rows into the plan, so this build carries them.

**Why.** The build cannot start until S5 merges, and S5 is still building (continuity (A)). Ruling now
costs no calendar time before a testable mr-gui. The lines are texts this build is about to implement:
- item 4's advice (r1-m1);
- item 6's "remove them", which also removes the Executor (r1-m2);
- item 9's notice placement (r3-m1);
- step 3's raw mr text (r3-m3).

Ruling them after the build means building and testing the same texts twice, and meanwhile showing
advice that does not clear the refusal (holder steps). `s4-close-wd-m1` and `-m2` are test-only kill
rows the FOLLOWUPS already owns to this phase. The r1 fold writes them as G7 kill rows (wd-m1's BMO
half needs the same new `create_menu_behaviour` binary in the gate as Q-3).

Not the roadmap: `ROADMAP.md` is big-picture only (its L3-4). Changes: Edits 9-12 and 14. Fold needed: yes (r1).

## S6 timing (G6 last): confirmed, with two sequencing fixes

**Answer.** Keep G6 last when S6 has not merged by G5's GREEN. G7 (mr-gui) needs no S6 constant
(plan L95-96), so the order gives a testable mr-gui soonest. Two fixes:
1. Protocol step 5 runs the full gate "at the end of G8" (plan L199). With G6 after G8, that leaves
   G6 outside the full gate, the mutation gate and the review. It becomes "at the end of the last
   group".
2. G8 writes the FOLLOWUPS lines. When G6 runs after G8, G6's GREEN must also close its own lines, and
   the build must merge main (S6) before G6's RED. The plan's "S6 changes ... `create/mod.rs`,
   `create_round.rs`" (L45-46) makes that merge a real step.

Changes: Edits 4 and 6. Fold: no.

## D-1 "SPEC_ui additive": confirmed

**Answer.** Additive block before §8.4. The spec's cites anchor old SPEC_ui text (plan L65-67 list the
lines, all below 5184, the §8.4 heading). Replacing them would turn `preset-spec-gate.sh` red and force
a rewrite of a closed (r3) spec's cites. The additive block also meets PM-12 item 1 literally ("SPEC_ui
§8.3 takes ..."), and `create_texts_are_the_specs` only needs presence. Additive is the smaller spec
change, and it is correct because the block's first line says what it supersedes. Change: Edit 13
marks it confirmed. Fold: no.

## Wording review

No new holder-visible wording from this pass. "Tick one person, an heir." (Q-3) is already PROVISIONAL
on walk-2of3's list.

## Machine results

The applied copy is a git-archive of c199404 (plus `git init`) at
`/scratch/cache/arch-preset-plan-stops-dry`. The changed files are in
`design/agent-reports/arch-preset-plan-stops-final/design/` (the PLAN and SPEC only).
- `apply-architect-appendix.py --dry-run`: "14 edits would apply, 0 prose", exit 0. The real apply:
  "14 edits applied", exit 0. Diff stat: PLAN 34+/32-, SPEC 2 lines changed (L186, L466), so the
  spec's line count is unchanged.
- `nix develop .# -c scripts/plan-preset-gate.sh static`: exit 0. Log
  `/scratch/cache/arch-preset-plan-stops-static.log`. Checker: index 19 rows / 14 spec; CHANGE 17 + 18
  CHANGE+; FILTER/KILL 19; coverage 76 units; FOLLOWUPS 32 dispositioned, 2 closing; E1 ok; 8 QUOTE;
  "RESULT: 0 failure(s)". Spec gate "106 ok lines"; self-test ok; 11 red proofs ok; "RESULT: 0
  failure(s)".
- `bash ci/code-docs-check.sh`: **exit 1, 1 failure**: "FAIL design/FOLLOWUPS.md is named here, but
  ci/run-decision.sh's CODE_DOCS does not list it: scripts/plan-preset-check.py:50 ...,
  scripts/plan-preset-gate.sh:31 ...". The failure is **pre-existing**. The unmodified worktree at
  c199404 gives the same single FAIL (run in `/scratch/cache/wt-rw-preset-plan`, exit 1), so the
  author's "code-docs-check: ok" (plan-preset-author.md L16) is false at c199404. See finding I-1.

## Finding outside the questions

**I-1 (Important: a red CI job on PR 82; the author's report claims a pass).** The plan's gate names
`design/FOLLOWUPS.md` as a default path. `ci/code-docs-check.sh` (the policy job) fails on it at c199404.
Decision: do not list FOLLOWUPS.md in CODE_DOCS. That would make every FOLLOWUPS-only commit run full
CI, and that file changes most often. Instead:
- `plan-preset-gate.sh` and `plan-preset-check.py` stop defaulting `FOLLOWUPS`: an unset FOLLOWUPS
  exits 2 with a usage line;
- the plan's Gates section, the Implementer protocol's gate commands and the catalog row's usage
  prefix `FOLLOWUPS=design/FOLLOWUPS.md`;
- re-run `ci/code-docs-check.sh` to confirm it passes.

This matches the existing pattern: lessons 2026-11-07 (ip) say a gate run without FOLLOWUPS/SPEC_UI
"exited 2". Owner: the controller before plan r1 (or the r1 fold). Not in Appendix A, because it is
not one of this brief's rulings.

## Appendix A: ordered edits

Against refugium-wallet c199404. Every old block was checked by `--dry-run` to occur exactly once.

### Edit 1: design/SPEC_preset_multi_role.md

~~~~text
9. The heir item: the first Heir-ticked row in order that "An heir's seeds" refuses,
~~~~

~~~~text
9. The heir item: the first Heir-ticked row in order, Creator not ticked, that "An heir's seeds" refuses,
~~~~

### Edit 2: design/SPEC_preset_multi_role.md

~~~~text
  union of the row's sets and so refuses everything mr's per-kit check refuses;
~~~~

~~~~text
  union of the row's sets and so, with item 5 for a row with Creator ticked, refuses everything mr's per-kit check refuses;
~~~~

### Edit 3: design/PLAN_preset_multi_role.md

~~~~text
- **Q-2 (open, spec r3 M-2).** Whether item 9's amber notice also shows for a row with Creator and Heir
  ticked (item 5 already refuses it first). The spec says "Two amber notices versus one is an implementer
  choice; the gate is closed either way"; the plan does not choose. Options: (A) no notice for a row that
  also has Creator ticked (the reviewer's sentence: "item 9 judges only a row's Co-signer and Heir sets
  and shows no notice for a row that also has Creator ticked."); (B) the notice shows over the union of
  all of the row's sets. Recommendation: A (one notice, the one that tells the holder what to fix). The
  row `pmp_creator_heir_notice` is **not in the index** until the ruling; no other row asserts this case,
  and G4's GREEN may be built without it. The build STOPs at G4 if it is still unruled.
~~~~

New: nothing. Delete the old lines with their line ends.

### Edit 4: design/PLAN_preset_multi_role.md

~~~~text
G6 waits for S6's constant; if S6's build has not merged when G5 is green, the build does G7 and G8
first and G6 last. G7 (mr-gui) draws the kit-less Preset step 2 and does not need G6.
~~~~

~~~~text
G6 waits for S6's constant; if S6's build has not merged when G5 is green, the build does G7 and G8
first and G6 last. G7 (mr-gui) draws the kit-less Preset step 2 and does not need G6. When G6 runs
last, merge main (with S6) into the build branch before G6's RED commit, and G6's GREEN commit also
writes the FOLLOWUPS lines of G6 (`s4-wd-s1-m1-kit-notes-disclosure`) that G8 would have written.
~~~~

### Edit 5: design/PLAN_preset_multi_role.md

~~~~text
Heir set). Q-2 must be ruled before this GREEN. `create/mod.rs` comment edit (`s4-close-fix-r1-n3`): the
~~~~

~~~~text
Heir set); item 9 passes over a row with Creator ticked (spec PM-3 item 9; architect Q-2: item 5
already refuses that row and names its fix, so a second notice would only advise unticking seeds the
fix changes anyway). `create/mod.rs` comment edit (`s4-close-fix-r1-n3`): the
~~~~

### Edit 6: design/PLAN_preset_multi_role.md

~~~~text
5. Full gate once to a file at the end of G8 (`plan-preset-gate.sh green`), then the mutation gate
~~~~

~~~~text
5. Full gate once to a file at the end of the last group (G8, or G6 when G6 runs last;
   `plan-preset-gate.sh green`), then the mutation gate
~~~~

### Edit 7: design/PLAN_preset_multi_role.md

~~~~text
  row is PT-5 with "Co-signer"; notices placement per PM-3. The Creator-and-Heir row's item 9 notice is
  not asserted (Q-2). Catches the S4 one-set text on a two-set row.
~~~~

~~~~text
  row is PT-5 with "Co-signer"; notices placement per PM-3. A row with Creator and Heir ticked whose
  Heir set fails §PM-4, above an Heir-only row that also fails it: the bar is item 5; the first row
  shows item 5's notice under its card and no WT-HEIR; the second row shows WT-HEIR under its Heir set.
  Catches the S4 one-set text on a two-set row, a heir notice on the Creator's row, and an item 9 that
  stops at the Creator's row.
~~~~

### Edit 8: design/PLAN_preset_multi_role.md

~~~~text
uniqueness check across rows; G4 item 9 judging only the Heir set; G5 `role` values using the Heir
~~~~

~~~~text
uniqueness check across rows; G4 item 9 judging only the Heir set, and item 9 not passing over a row
with Creator ticked; G5 `role` values using the Heir
~~~~

### Edit 9: design/PLAN_preset_multi_role.md

~~~~text
DISP s4-picker-reason-lines park Create polish after Preset (needs a spec ruling, Q-3)
DISP s4-close-wd-m1 park Create polish after Preset
DISP s4-close-wd-m2 park Create polish after Preset
DISP s4-close-wd-m3 park wording review (WORDING_REVIEW, same as r1-n4)
DISP s4-close-wd-n1 park Create polish after Preset
~~~~

~~~~text
DISP s4-picker-reason-lines park Preset plan r1 fold (ruled: architect walk-2of3 Q4 N-2 text; the fold adds the S4 erratum, the two tests to spec PM-10, a G2 row and the G7 draw)
DISP s4-close-wd-m1 park Preset plan r1 fold (a G7 kill row)
DISP s4-close-wd-m2 park Preset plan r1 fold (a G7 kill row)
DISP s4-close-wd-m3 park wording review (WORDING_REVIEW, same as r1-n4)
DISP s4-close-wd-n1 apply G8 close: the tree order holds and mutant B proves the rows, no change
~~~~

### Edit 14: design/PLAN_preset_multi_role.md

~~~~text
DISP preset-s4-date-not-before-lead park Preset spec erratum (a hint text needs a decision)
~~~~

~~~~text
DISP preset-s4-date-not-before-lead park S3 spec (an epoch warning before Mint, as s4-spec-r1-m6)
~~~~

### Edit 10: design/PLAN_preset_multi_role.md

~~~~text
DISP preset-spec-r1-m1-creator-item4-advice park Preset spec erratum (new text needs a ruling)
DISP preset-spec-r1-m2-item6-one-set-text park Preset spec erratum (new text needs a ruling)
~~~~

~~~~text
DISP preset-spec-r1-m1-creator-item4-advice park Preset plan r1 fold (its architect pass rules the text)
DISP preset-spec-r1-m2-item6-one-set-text park Preset plan r1 fold (its architect pass rules the text)
~~~~

### Edit 11: design/PLAN_preset_multi_role.md

~~~~text
DISP preset-spec-r1-n1-pm01-kit-count-cite park Preset spec erratum
DISP preset-spec-r2-m1-s4-type-change-unreachable park Preset spec erratum (S4 spec line, wording open)
DISP preset-spec-r2-n1-last-lock-wording park Preset spec erratum
DISP preset-spec-r3-m1-pm3-notice-seat-set park Preset spec erratum (design question; the build follows the spec text)
DISP preset-spec-r3-m2-pm4-creator-heir-notice park Q-2 ruling
DISP preset-spec-r3-m3-untick-executor-mr-text park Preset spec erratum (design question; the build follows PM-8)
~~~~

~~~~text
DISP preset-spec-r1-n1-pm01-kit-count-cite park Preset plan r1 fold
DISP preset-spec-r2-m1-s4-type-change-unreachable park Preset plan r1 fold (S4 spec line; its architect pass rules the text)
DISP preset-spec-r2-n1-last-lock-wording park Preset plan r1 fold
DISP preset-spec-r3-m1-pm3-notice-seat-set park Preset plan r1 fold (its architect pass rules the placement)
DISP preset-spec-r3-m2-pm4-creator-heir-notice apply G4 item 9 passes over a row with Creator ticked (spec PM-3 item 9, architect Q-2)
DISP preset-spec-r3-m3-untick-executor-mr-text park Preset plan r1 fold (its architect pass rules a step 2 gate item or a lead text)
~~~~

### Edit 12: design/PLAN_preset_multi_role.md

~~~~text
The park owners "Create polish after Preset" and "Preset spec erratum" are not yet scheduled phases; the
controller names them (report question Q-4).
~~~~

~~~~text
"Preset plan r1 fold" (architect-preset-plan-stops Q-4) is this plan's r1 round: its one architect pass
rules each such line's text, and the r1 fold writes it into the spec and into this plan's groups, so
this build carries it. "S3 spec" is the deferred S3 stage's spec.
~~~~

### Edit 13: design/PLAN_preset_multi_role.md

~~~~text
- **D-1 SPEC_ui is additive.** PM-12 item 1 says SPEC_ui §8.3 "takes" PE-1..PE-7's texts. The spec's own
~~~~

~~~~text
- **D-1 SPEC_ui is additive** (confirmed by architect-preset-plan-stops). PM-12 item 1 says SPEC_ui §8.3 "takes" PE-1..PE-7's texts. The spec's own
~~~~

## Essential files

- design/PLAN_preset_multi_role.md:48-70, 92-96, 145-155, 189-200, 346-372, 374-412 (applied copy in arch-preset-plan-stops-final/)
- design/SPEC_preset_multi_role.md:163-214, 463-466
- scripts/plan-preset-check.py:82-180; scripts/plan-preset-gate.sh:25-35, 100-115, 141
- coordinator agent-reports/architect-walk-2of3.md:86-110 (Q-3 text)
- design/FOLLOWUPS.md entries s4-picker-reason-lines, s4-close-wd-m1, s4-close-wd-m2, preset-spec-r1-*, -r2-*, -r3-*

0 C / 1 I (I-1, pre-existing) / 0 M / 0 N; 5 answered (Q-2, Q-3, Q-4, S6 timing, D-1); 0 prior rulings changed; 14 appendix edits; 0 for Brian
