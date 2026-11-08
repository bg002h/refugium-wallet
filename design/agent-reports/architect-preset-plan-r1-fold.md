**⚠ One point needs Brian (I-6b, `s6-emergency-key-own-kit` owner). Options and a recommendation are below; it is not ruled here. Nothing else blocks the fold.**

architect preset-plan-r1-fold: 16 answered; 0 prior rulings changed

Input: design/agent-reports/review-preset-plan-r1.md (0C/7I/5M/2N + 2 Owed) on plan/preset-multi-role fad5436.
Binding: architect-preset-plan-stops, architect-preset-spec-stops, the Preset spec, memories
minimize-user-work and s5-direction-2026-11-07. Presets are frozen (W71). Every text below is in Appendix A,
which is generated from the exact source lines at fad5436, applied, and gated (results after the appendix).

## Importants (the reviewer's grades are settled; only the texts are ruled here)

- **I-1 accepted.** The Preset callbacks become `tick-row-role(row, role-index, on)` and
  `toggle-row-letter(row, role-index, letter)`. Build my own's `tick-role` is untouched. role-index order is
  Creator, Co-signer, Heir, Executor (Edit 12).
- **Owed, FOLLOWUPS default: accepted exactly.** The gate and the checker exit 2 when FOLLOWUPS is unset.
  Every printed command reads `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh <mode>`
  (Edits 15, 16, 46, 63, 64, 69, 70).
  The usage row in the coordinator's scripts catalog is outside this repo; the controller updates it (open question 2).
- **I-2 accepted and extended.** G0 adds `CHANGE+ view create_menu s5p_too_many_seeds G2`. The grep now
  also hits `can be the Creator: pick another role` and `For one heir: tick one person`, which A16 and A15
  change, and part (4) adds the two S6 DISP lines when S6 is already on main at G0 (Edit 3).
- **I-3 accepted, and all ten lines are ruled.** No line parks to "Preset plan r1 fold"; nine become
  `apply`. The checker refuses a line parked to the r1 fold (Edit 72). The gate gains a red proof that plants
  one such line (Edits 65, 66). The lines:
  - `s4-picker-reason-lines`: apply G2, rendered by G7 (Owed picker, below).
  - `s4-close-wd-m1` and `s4-close-wd-m2`: apply G7 as two new kill rows,
    `pmp_gui_path_call_seat_step_only` and `pmp_gui_mint_worker_clock`. Each has an index row, a KILL entry
    and a leg naming its planted mutant (Edits 20, 24, 31).
  - `r1-m1`: apply G4. Item 4 reads "Only one person can be the Creator: untick Creator for <row title>."
    in both entries (new §PM-13 A16, an S4 erratum, PROVISIONAL for the wording review). The old advice left
    Creator ticked, so the gate item still applied. `ONLY_ONE_CREATOR` is shared, so this also changes
    `s4_people_gate_order` (G4) and `create_step2_gate_on_screen` (G7), each with a CHANGE line and a PM-10 row.
  - `r1-m2`: apply G4. Item 6 is keyed by ticked-role count with Executor included, so a
    Co-signer+Executor row gets PT-4 (spec 178-179, 544, 560).
  - `r1-n1`, `r2-m1` and `r2-n1`: apply G8 close. This fold makes their spec and S4 edits now (Edits 47, 62, 55).
  - `r3-m1`: apply G4. Item 9's notice sits under the row's first set, in the order Co-signer then Heir,
    that holds a seed of a seat it names (spec 199, 545). In the reviewer's Bob example, it sits under his
    Co-signer set. Why: the notice belongs where the offending seed is shown.
  - `r3-m3`: park to "the next phase that changes the Preset entry (W71 lifts)". It is ruled there as a step 2
    gate item. Meanwhile mr's step 3 refusal fails closed (D24-E33 (8)). This is basic-first: a new gate item
    is Preset-entry text, and W71 freezes that. No such phase exists yet (open question 1).
- **I-4 accepted.** G3's port is stated: item 9 reads the Heir set, and `inputs` sends one role per row,
  the first ticked one. `pm_row_title_lists` moves to G3, where its RED is real (Edits 6, 8, 9, 18, 19, 22, 23).
- **I-5 ruled: build it in G6.** A Preset heir's no-card line takes S6's `NO_CARD_LINE_EXECUTOR_KIT` when the
  Executor row has more than one kit. Otherwise it names a kit title that no card has, which is a wrong
  instruction to an heir. The spec's 266 exception covers it; the `pm_kit_titles_and_notes` leg on PM-08's rows
  gives both texts exactly. DISP apply G6 (Edits 10, 30, 38, 51).
- **I-6 (a) accepted.** The checker counts status `deferred` (Edit 71). The prose is replaced with the two
  ruled lines (Edit 44), which the commit that brings S6 in writes:
  - `s6-preset-kit-save`: park to the next Preset-entry phase. This build keeps the whole-file Save:
    per-kit save is new step 5 work on a frozen entry, and the gain (an heir not holding other kits' notes)
    is not a funds rule.
  - `s6-emergency-key-own-kit`: **only Brian can decide (I-6b).** Walk Q1 ruled that the Creator holds no
    other role, and mr refuses a second creator role today (row S4-M14). Options:
    (a) re-home it to mr's FOLLOWUPS, since it needs an mr change first. **Recommended**: it keeps a live owner
    and does not reopen the Preset walk.
    (b) keep this closed phase as its owner (an orphan).
    (c) close it as declined by walk Q1.
    The plan's line names "Brian's word" as the owner until he rules, and CLOSE row 5 says so (Edit 45).
- **I-7 accepted, with M-3's sentence.** The merge before G6's RED is its own commit. It re-points the cites
  until the spec gate and its `--self-test` pass, and adds the two S6 DISP lines. Then green-group G7 runs,
  plus a full nextest run, and any failure outside G6's CHANGE tests is a STOP. G6's GREEN also writes the
  FOLLOWUPS lines for `preset-spec-r1-m3-k2-nocard-kit-title` (Edit 2).
- **Owed, `s4-picker-reason-lines`: accepted.** These are the reviewer's eight edits:
  - S4 290-291 and 295.
  - Spec A15.
  - Two PM-10 changed-test rows and the `pm_s4_picker_reason_lines` row.
  - The plan's model API.
  - G7's Slint text.
  - The gate's `gui:create_menu_behaviour` kind.
  - The coverage renumber, which is Step T.
  
  The G2 prose cites mod.rs:1247 "at this plan's base" (on S5 it is 1274).

## Minors and Nits (folded as exact text; none deferred)

- M-1/M-2: G1 does not touch the retired `SUMMARY_KITS`; G5 deletes it, its `WALK2_PR3_SPEC` entry and its
  name in `create_pr3_texts_are_the_specs`'s list. New finding while folding: that test is in no CHANGE line.
  It is added as `CHANGE+ view create_round create_pr3_texts_are_the_specs G5` (Edits 4, 9, 26).
- M-3: the G6-last sentence (Edit 2).
- M-4: `DISP preset-architect-walk-cites apply G8 close: nothing reads the report's numbers, no edit` (Edit 35).
- M-5: G8 states the FOLLOWUPS writes: apply gives `- Status: closed (GREEN <G> <sha>)`, and park sets
  `- Owning phase:` (Edit 13).
- N-1: "a worktree under /scratch/cache (never /tmp)" (Edits 1, 14).
- N-2: a plain `if not fails:` block (Edit 73).

## Wording-review list (PROVISIONAL, §PM-11 extended by Edit 57)

- A15: the heir pills' reason, "Tick one person, an heir.". This is the reviewer's text; I cannot ground a better one.
- A16: item 4, "Only one person can be the Creator: untick Creator for <row title>.".

## Open questions (for the controller; not product points I can rule)

1. No phase named "the next phase that changes the Preset entry (W71 lifts)" exists yet. `r3-m3` and
   `s6-preset-kit-save` park there. Two ways to make it real: name it in the roadmap, or accept the text as the
   FOLLOWUPS owner.
2. The scripts catalog row for `plan-preset-gate.sh` (coordinator repo) should show `FOLLOWUPS=` as required.

## Appendix A: ordered edits

### Edit 1: design/PLAN_preset_multi_role.md (N-1)

~~~~text
**Who builds it.** One implementer, one git worktree off `/tmp`, test first: each group's RED commit
~~~~

~~~~text
**Who builds it.** One implementer, one git worktree under /scratch/cache (never /tmp), test first: each group's RED commit
~~~~

### Edit 2: design/PLAN_preset_multi_role.md (I-7, M-3)

~~~~text
last, merge main (with S6) into the build branch before G6's RED commit, and G6's GREEN commit also
writes the FOLLOWUPS lines of G6 (`s4-wd-s1-m1-kit-notes-disclosure`) that G8 would have written.
~~~~

~~~~text
last, merge main (with S6) into the build branch as its own commit before G6's RED: resolve conflicts
keeping both sides (S6's kit step, this build's rows), re-point the Preset spec's cites as G0 (1) does
until `scripts/preset-spec-gate.sh` and its `--self-test` pass, add the two S6 DISP lines ("Dispositions"),
then run `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green-group G7`
and `cargo nextest run --locked --workspace --all-targets -j 8` (in the devShell); any failure other than a
G6 CHANGE or CHANGE+ test is a STOP. G6's GREEN commit also writes the FOLLOWUPS lines of G6
(`s4-wd-s1-m1-kit-notes-disclosure`, `preset-spec-r1-m3-k2-nocard-kit-title`) that G8 would have written.
Before that merge, `green-group G7` (and G8's run) include G6's CHANGE tests `create_disclosures_state` and
`step5_kit_cards_executor` in their pre-G6 form: G3 to G5 change neither the disclosure key nor the kit
titles, so they pass, and a failure of either there is a STOP.
~~~~

### Edit 3: design/PLAN_preset_multi_role.md (I-2, I-6)

~~~~text
Co-signer (§PM-2)." Re-run the spec gate. No rows.
~~~~

~~~~text
Co-signer (§PM-2)." Re-run the spec gate. No rows. (3) Add the line `CHANGE+ view create_menu s5p_too_many_seeds G2`
under the CHANGE+ lines: S5's test asserts gate item 10's old text, which A12 changes (it exists only once
S5 has landed, so the plan cannot carry the line earlier). Then run `grep -n -e 'remove a person at step 2'
-e '455 days after the current' -e 'Add everyone who will hold a key' -e 'can be the Creator: pick another role'
-e 'For one heir: tick one person' crates/refugium-view/tests/create_menu.rs
crates/mr-gui/tests/create_menu_behaviour.rs`: every function it hits must be a CHANGE or CHANGE+ name (or a
helper on a VIA line); any other is a STOP. (4) When S6 is on main at the start, this commit also adds the
two S6 DISP lines ("Dispositions").
~~~~

### Edit 4: design/PLAN_preset_multi_role.md (M-1, M-2, A16)

~~~~text
`create_texts_are_the_specs`: its table gains PT-1 to PT-6 and AT-ITEM4 (read from `menu::mint`'s existing
`SUMMARY_KITS`) and loses the retired item 4 text (`texts.rs` `SUMMARY_KITS`, still used by
`summary.rs` until G5).
~~~~

~~~~text
`create_texts_are_the_specs`: its table gains PT-1 to PT-6 and AT-ITEM4 (read from `menu::mint`'s existing
`SUMMARY_KITS`). The block also carries §PM-13 A16's item 4 text (G4 changes `ONLY_ONE_CREATOR` to it).
G1 does not touch the retired item 4 text (`texts.rs` `SUMMARY_KITS`, in `WALK2_PR3_SPEC`); G5 deletes it.
~~~~

### Edit 5: design/PLAN_preset_multi_role.md (Owed picker 5)

~~~~text
Wording choices are listed for the wording review (G8), not reworded.
~~~~

~~~~text
Wording choices are listed for the wording review (G8), not reworded.
`CreateModel::picker_reason_lines() -> Vec<String>` groups the disabled pills by equal `picker_pill_reason`
text, in `PathKind::ALL` order, each line `<labels joined>: <reason>`; the heir pills' text in `pill_reason`
(mod.rs:1247 at this plan's base) becomes "Tick one person, an heir." (§PM-13 A15).
~~~~

### Edit 6: design/PLAN_preset_multi_role.md (I-4)

~~~~text
(first ticked role) and numbers (one per ticked role). `inputs` and `mint_summary` compile against the new
API (their values change in G5). The retired `role`, `set_role` and the single-set `kit_letters` /
~~~~

~~~~text
(first ticked role) and numbers (one per ticked role); the row-title lists name each row once with no
role. `step2_gate`, `inputs` and `mint_summary` compile against the new API as a port of today's
single-role code: item 9 reads the row's Heir set only, and `inputs` sends one `role` value per row, for
its first ticked role with that role's set (the multi-role values are G4's and G5's, whose RED rows fail
on this port). The retired `role`, `set_role` and the single-set `kit_letters` /
~~~~

### Edit 7: design/PLAN_preset_multi_role.md (r1-m1, r1-m2, r3-m1)

~~~~text
RED: `pm_gate_items`, `pm_heir_union` and the two changed gate tests. GREEN: `step2_gate` has the nine
items of PM-3 in order (new item 5; items 6 and 8 per role, PT-4 and PT-5 for rows with two or more sets
or roles, the unchanged one-set texts otherwise; item 8's role of the set holding the letter); item 9
judges the union of a row's Co-signer and Heir sets; `row_notices` returns the card notices (items 2, 4,
5) and per-set notes (PT-2 hints first, then notices in the order seeds, letter, heir; item 9 under the
Heir set); item 9 passes over a row with Creator ticked (spec PM-3 item 9; architect Q-2: item 5
~~~~

~~~~text
RED: `pm_gate_items`, `pm_heir_union` and the three changed gate tests (`step2_gate_order`,
`step2_gate_notices`, `s4_people_gate_order`). GREEN: `step2_gate` has the nine items of PM-3 in order
(new item 5; items 6 and 8 per role, PT-4 and PT-5 for rows with two or more ticked roles, Executor
included, the unchanged one-role texts otherwise; item 8's role of the set holding the letter); item 4
reads §PM-13 A16's text in both entries (`texts.rs` `ONLY_ONE_CREATOR`); item 9
judges the union of a row's Co-signer and Heir sets; `row_notices` returns the card notices (items 2, 4,
5) and per-set notes (PT-2 hints first, then notices in the order seeds, letter, heir; item 9 under the
row's first set, in the order Co-signer, Heir, that holds a seed of a seat it names); item 9 passes over
a row with Creator ticked (spec PM-3 item 9; architect Q-2: item 5
~~~~

### Edit 8: design/PLAN_preset_multi_role.md (I-4)

~~~~text
RED: `pm_request_values`, `pm_item4_role_count`, `pm_row_title_lists` and the three changed tests.
~~~~

~~~~text
RED: `pm_request_values`, `pm_item4_role_count` and the three changed tests.
~~~~

### Edit 9: design/PLAN_preset_multi_role.md (I-4, M-1)

~~~~text
`<k>` the number of `role` values ("1 kit" at one); item 3 unchanged; the row-title lists name each row
once with no role. The retired `texts.rs` `SUMMARY_KITS` and its table entry are deleted here.
~~~~

~~~~text
`<k>` the number of `role` values ("1 kit" at one); item 3 unchanged. The retired `texts.rs`
`SUMMARY_KITS`, its `WALK2_PR3_SPEC` entry and its name in `create_pr3_texts_are_the_specs`'s list are
deleted here.
~~~~

### Edit 10: design/PLAN_preset_multi_role.md (I-5)

~~~~text
kit (kit key = token plus role word), not per token. This plan changes none of the kit step's text.
~~~~

~~~~text
kit (kit key = token plus role word), not per token. The kit step's one text change: a Preset heir's
no-card line (`NO_CARD_LINE`) is S6's `NO_CARD_LINE_EXECUTOR_KIT` when the Executor row its mode names
has more than one kit (spec PM-6 "Kit titles"); no kit-step text is added or reworded.
~~~~

### Edit 11: design/PLAN_preset_multi_role.md (kill rows)

~~~~text
RED: `pm_step2_multi_role_on_screen`, the three changed mr-gui tests, and the two kill rows (which pass
~~~~

~~~~text
RED: `pm_step2_multi_role_on_screen`, the changed mr-gui tests (G7's CHANGE and CHANGE+ lines), and the four kill rows (which pass
~~~~

### Edit 12: design/PLAN_preset_multi_role.md (I-1, Owed picker 5, A16)

~~~~text
reason, hints, notices); callbacks `tick-role(row, role-index, on)` replaces `set-role`, and
`toggle-letter(row, role-index, letter)` replaces `toggle-letter(row, letter)`; the heir pills come from
`executors_for`. Build my own's `CrPerson` and its callbacks are untouched. `s4c_redraw_reads_the_clock`
reads the shown bar text (`s4-close-fix-r1-n5`).
~~~~

~~~~text
reason, hints, notices); callbacks `tick-row-role(row, role-index, on)` replaces `set-role` (role-index 0
Creator, 1 Co-signer, 2 Heir, 3 Executor, the order of `roles`), and `toggle-row-letter(row, role-index,
letter)` replaces `toggle-letter(row, letter)`; Build my own's `tick-role` and its handler are untouched;
the heir pills come from `executors_for`. Build my own's `CrPerson` and its callbacks are untouched.
`s4c_redraw_reads_the_clock` reads the shown bar text (`s4-close-fix-r1-n5`). CrPicker gains
`reason-lines: [string]`, filled from `picker_reason_lines()` in create_round.rs `picker()`; create.slint's
`for k in root.picker.kinds: VerticalLayout { if !k.enabled: Muted { text: k.reason; } }` becomes
`for line in root.picker.reason-lines: Muted { text: line; }`, and `CrPickKind.reason` stays for the
accessible description. `s4_editor_on_screen`'s `top(&app, "Tick at least two people.")` becomes
`top(&app, "Decaying multisig: Tick at least two people.")`. `create_step2_gate_on_screen` asserts item
4's §PM-13 A16 text.
~~~~

### Edit 13: design/PLAN_preset_multi_role.md (M-5)

~~~~text
Named text edits and the FOLLOWUPS lines of "Dispositions" and "Closing commits"; the wording handover
~~~~

~~~~text
Named text edits and the FOLLOWUPS lines of "Dispositions" and "Closing commits" (an `apply` line's
entry gets `- Status: closed (GREEN <G> <sha>)`, <G> its group and <sha> that GREEN commit, G8's own for
`apply G8`; a `park` line's entry keeps its status and its `- Owning phase:` becomes the owner named); the
wording handover
~~~~

### Edit 14: design/PLAN_preset_multi_role.md (N-1)

~~~~text
1. Worktree off `/tmp`; branch `build/preset-multi-role` from main after S5 (and S6 for G6).
~~~~

~~~~text
1. A worktree under /scratch/cache (never /tmp); branch `build/preset-multi-role` from main after S5 (and S6 for G6).
~~~~

### Edit 15: design/PLAN_preset_multi_role.md (Owed FOLLOWUPS)

~~~~text
   `unimplemented!()`, make the CHANGE tests of the group compile, run `scripts/plan-preset-gate.sh red
   <G>`; it must print "RED <G>: n rows run, all fail". Commit `RED <G>: <title>`. Then implement, run
   `scripts/plan-preset-gate.sh green-group <G>`; commit `GREEN <G>: <title>`.
~~~~

~~~~text
   `unimplemented!()`, make the CHANGE tests of the group compile, run
   `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh red <G>`; it must
   print "RED <G>: n rows run, all fail". Commit `RED <G>: <title>`. Then implement, run
   `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green-group <G>`;
   commit `GREEN <G>: <title>`.
~~~~

### Edit 16: design/PLAN_preset_multi_role.md (Owed FOLLOWUPS)

~~~~text
   `plan-preset-gate.sh green`), then the mutation gate
~~~~

~~~~text
   `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green`), then the mutation gate
~~~~

### Edit 17: design/PLAN_preset_multi_role.md (Owed picker 5)

~~~~text
| `pm_s4_classic_needs_lock` | view | create_menu | G2 | red |
~~~~

~~~~text
| `pm_s4_classic_needs_lock` | view | create_menu | G2 | red |
| `pm_s4_picker_reason_lines` | view | create_menu | G2 | red |
~~~~

### Edit 18: design/PLAN_preset_multi_role.md (I-4)

~~~~text
| `pmp_tick_keeps_keys` | view | create_round | G3 | red |
~~~~

~~~~text
| `pmp_tick_keeps_keys` | view | create_round | G3 | red |
| `pm_row_title_lists` | view | create_round | G3 | red |
~~~~

### Edit 19: design/PLAN_preset_multi_role.md (I-4)

~~~~text
| `pm_row_title_lists` | view | create_round | G5 | red |
~~~~

New: nothing. Delete the old lines with their line ends.

### Edit 20: design/PLAN_preset_multi_role.md (wd-m1, wd-m2)

~~~~text
| `pmp_gui_sync_people_identity` | gui | create_round_behaviour | G7 | kill |
~~~~

~~~~text
| `pmp_gui_sync_people_identity` | gui | create_round_behaviour | G7 | kill |
| `pmp_gui_path_call_seat_step_only` | gui | create_round_behaviour | G7 | kill |
| `pmp_gui_mint_worker_clock` | gui | create_round_behaviour | G7 | kill |
~~~~

### Edit 21: design/PLAN_preset_multi_role.md (Owed picker 5)

~~~~text
FILTER G2 view create_menu pm_s4_classic_needs_lock
~~~~

~~~~text
FILTER G2 view create_menu pm_s4_classic_needs_lock pm_s4_picker_reason_lines
~~~~

### Edit 22: design/PLAN_preset_multi_role.md (I-4)

~~~~text
FILTER G3 view create_round pm_roles_checkboxes pm_cosigner_disabled_on_owner_heir pm_preset_change_unticks_cosigner pm_letter_one_set_per_row pm_untick_role_clears_its_set pm_titles_tokens_numbers pmp_heir_pills pmp_tick_keeps_keys
~~~~

~~~~text
FILTER G3 view create_round pm_roles_checkboxes pm_cosigner_disabled_on_owner_heir pm_preset_change_unticks_cosigner pm_letter_one_set_per_row pm_untick_role_clears_its_set pm_titles_tokens_numbers pmp_heir_pills pmp_tick_keeps_keys pm_row_title_lists
~~~~

### Edit 23: design/PLAN_preset_multi_role.md (I-4)

~~~~text
FILTER G5 view create_round pm_request_values pm_item4_role_count pm_row_title_lists
~~~~

~~~~text
FILTER G5 view create_round pm_request_values pm_item4_role_count
~~~~

### Edit 24: design/PLAN_preset_multi_role.md (wd-m1, wd-m2)

~~~~text
KILL G7 gui create_round_behaviour pmp_gui_sync_bands_identity pmp_gui_sync_people_identity
~~~~

~~~~text
KILL G7 gui create_round_behaviour pmp_gui_sync_bands_identity pmp_gui_sync_people_identity pmp_gui_path_call_seat_step_only pmp_gui_mint_worker_clock
~~~~

### Edit 25: design/PLAN_preset_multi_role.md (Owed picker 5, A16)

~~~~text
CHANGE view create_menu gate_limit_legs G2
~~~~

~~~~text
CHANGE view create_menu gate_limit_legs G2
CHANGE view create_menu s4_picker_type_gating G2
CHANGE view create_menu s4_people_gate_order G4
CHANGE gui create_menu_behaviour s4_editor_on_screen G7
CHANGE gui create_round_behaviour create_step2_gate_on_screen G7
~~~~

### Edit 26: design/PLAN_preset_multi_role.md (M-1)

~~~~text
CHANGE+ gui create_round_behaviour s4c_redraw_reads_the_clock G7
~~~~

~~~~text
CHANGE+ gui create_round_behaviour s4c_redraw_reads_the_clock G7
CHANGE+ view create_round create_pr3_texts_are_the_specs G5
~~~~

### Edit 27: design/PLAN_preset_multi_role.md (r1-m2, A16)

~~~~text
- **`pm_gate_items`** (G4). Legs: each text exactly (QUOTE lines); item 8 for a Co-signer-and-Executor
  row is PT-5 with "Co-signer"; notices placement per PM-3. A row with Creator and Heir ticked whose
~~~~

~~~~text
- **`pm_gate_items`** (G4). Legs: each text exactly (QUOTE lines); items 6 and 8 for a
  Co-signer-and-Executor row are PT-4 and PT-5 with "Co-signer"; item 4 is §PM-13 A16's text; notices
  placement per PM-3. A row with Creator and Heir ticked whose
~~~~

### Edit 28: design/PLAN_preset_multi_role.md (r1-m2)

~~~~text
  Catches the S4 one-set text on a two-set row, a heir notice on the Creator's row, and an item 9 that
~~~~

~~~~text
  Catches the S4 one-role text on a two-role row (Executor included), a heir notice on the Creator's row, and an item 9 that
~~~~

### Edit 29: design/PLAN_preset_multi_role.md (r3-m1)

~~~~text
- **`pm_heir_union`** (G4). Legs as the spec cell. Catches an Heir-set-only rule (Co-signer M,F + Heir G
~~~~

~~~~text
- **`pm_heir_union`** (G4). Legs as the spec cell; WT-HEIR stands under Bob's Co-signer set.
  Catches an Heir-set-only rule (Co-signer M,F + Heir G
~~~~

### Edit 30: design/PLAN_preset_multi_role.md (I-5)

~~~~text
- **`pm_kit_titles_and_notes`** (G6). Legs as the spec cell; titles come from S6's constant. Catches a
  notes disclosure keyed by token.
~~~~

~~~~text
- **`pm_kit_titles_and_notes`** (G6). Legs as the spec cell; titles come from S6's constant. On row
  PM-08's rows (Alice Creator; Bob Heir and Executor; Carol Heir, card kept by Bob) Carol's no-card line
  is "The card and this heir's key plates are in Bob's kit (Executor)."; with Heir unticked on Bob (one
  kit) it is "The card and this heir's key plates are in Bob's kit.". Catches a notes disclosure keyed by
  token, and a no-card line naming a kit title no card has.
~~~~

### Edit 31: design/PLAN_preset_multi_role.md (wd-m1, wd-m2)

~~~~text
  four runs.
~~~~

~~~~text
  four runs.
- **`pmp_gui_path_call_seat_step_only`** (G7, kill; `s4-close-wd-m1`). A `CreateApi` that counts
  `create` calls and passes each to `RealApi`, installed with `CreateHandle::set_api`; on the Guided
  (Preset) entry whose step 2 passes its gate, each count read after `settle`: opening step 1, then step
  2, makes 0 calls; opening step 3 makes 1. Planted mutant: create_round.rs `on_open_step`'s `ok && n ==`
  with `||`; the row fails.
- **`pmp_gui_mint_worker_clock`** (G7, kill; `s4-close-wd-m2`). A `MovedClock` set one day before `now()`
  from the start (installed with `set_clock`, as `bmo_at_step5` does), the script's Mint tip read at that
  clock's time (the Connect's tip at the shell clock's, as `script()` gives): pressing Mint makes one
  `create` call. Planted mutant: `start_mint`'s worker passes `&SystemClock` for `clock.as_ref()`; the
  tip is then more than `TIP_AGE_LIMIT_SECS` old, no call is made, and the row fails.
~~~~

### Edit 32: design/PLAN_preset_multi_role.md (s4-picker-reason-lines)

~~~~text
DISP s4-picker-reason-lines park Preset plan r1 fold (ruled: architect walk-2of3 Q4 N-2 text; the fold adds the S4 erratum, the two tests to spec PM-10, a G2 row and the G7 draw)
~~~~

~~~~text
DISP s4-picker-reason-lines apply G2 reason lines (§PM-13 A15); G7 draws them
~~~~

### Edit 33: design/PLAN_preset_multi_role.md (s4-close-wd-m1)

~~~~text
DISP s4-close-wd-m1 park Preset plan r1 fold (a G7 kill row)
~~~~

~~~~text
DISP s4-close-wd-m1 apply G7 kill row pmp_gui_path_call_seat_step_only
~~~~

### Edit 34: design/PLAN_preset_multi_role.md (s4-close-wd-m2)

~~~~text
DISP s4-close-wd-m2 park Preset plan r1 fold (a G7 kill row)
~~~~

~~~~text
DISP s4-close-wd-m2 apply G7 kill row pmp_gui_mint_worker_clock
~~~~

### Edit 35: design/PLAN_preset_multi_role.md (preset-architect-walk-cites)

~~~~text
DISP preset-architect-walk-cites park none: nothing reads the report's numbers; close at Preset close
~~~~

~~~~text
DISP preset-architect-walk-cites apply G8 close: nothing reads the report's numbers, no edit
~~~~

### Edit 36: design/PLAN_preset_multi_role.md (preset-spec-r1-m1-creator-item4-advice)

~~~~text
DISP preset-spec-r1-m1-creator-item4-advice park Preset plan r1 fold (its architect pass rules the text)
~~~~

~~~~text
DISP preset-spec-r1-m1-creator-item4-advice apply G4 item 4 reads "untick Creator for <row title>" in both entries (§PM-13 A16)
~~~~

### Edit 37: design/PLAN_preset_multi_role.md (preset-spec-r1-m2-item6-one-set-text)

~~~~text
DISP preset-spec-r1-m2-item6-one-set-text park Preset plan r1 fold (its architect pass rules the text)
~~~~

~~~~text
DISP preset-spec-r1-m2-item6-one-set-text apply G4 item 6 takes PT-4 on a row with two or more ticked roles (§PM-3 item 6)
~~~~

### Edit 38: design/PLAN_preset_multi_role.md (preset-spec-r1-m3-k2-nocard-kit-title)

~~~~text
DISP preset-spec-r1-m3-k2-nocard-kit-title park S6 build (the kit step owns NO_CARD_LINE)
~~~~

~~~~text
DISP preset-spec-r1-m3-k2-nocard-kit-title apply G6 the Preset no-card line takes NO_CARD_LINE_EXECUTOR_KIT when the Executor row has more than one kit (§PM-6)
~~~~

### Edit 39: design/PLAN_preset_multi_role.md (preset-spec-r1-n1-pm01-kit-count-cite)

~~~~text
DISP preset-spec-r1-n1-pm01-kit-count-cite park Preset plan r1 fold
~~~~

~~~~text
DISP preset-spec-r1-n1-pm01-kit-count-cite apply G8 close: the plan r1 fold cites PM-01's four kit lines in the spec's Example
~~~~

### Edit 40: design/PLAN_preset_multi_role.md (preset-spec-r2-m1-s4-type-change-unreachable)

~~~~text
DISP preset-spec-r2-m1-s4-type-change-unreachable park Preset plan r1 fold (S4 spec line; its architect pass rules the text)
~~~~

~~~~text
DISP preset-spec-r2-m1-s4-type-change-unreachable apply G8 close: the plan r1 fold dropped the clause from the S4 spec's A2 line
~~~~

### Edit 41: design/PLAN_preset_multi_role.md (preset-spec-r2-n1-last-lock-wording)

~~~~text
DISP preset-spec-r2-n1-last-lock-wording park Preset plan r1 fold
~~~~

~~~~text
DISP preset-spec-r2-n1-last-lock-wording apply G8 close: the plan r1 fold reworded PM-10's pm_s4_classic_needs_lock cell
~~~~

### Edit 42: design/PLAN_preset_multi_role.md (preset-spec-r3-m1-pm3-notice-seat-set)

~~~~text
DISP preset-spec-r3-m1-pm3-notice-seat-set park Preset plan r1 fold (its architect pass rules the placement)
~~~~

~~~~text
DISP preset-spec-r3-m1-pm3-notice-seat-set apply G4 item 9's notice under the row's first set, Co-signer then Heir, holding a seed of a named seat (§PM-3 Notices)
~~~~

### Edit 43: design/PLAN_preset_multi_role.md (preset-spec-r3-m3-untick-executor-mr-text)

~~~~text
DISP preset-spec-r3-m3-untick-executor-mr-text park Preset plan r1 fold (its architect pass rules a step 2 gate item or a lead text)
~~~~

~~~~text
DISP preset-spec-r3-m3-untick-executor-mr-text park the next phase that changes the Preset entry (W71 lifts); ruled there as a step 2 gate item; mr's step 3 refusal fails closed meanwhile
~~~~

### Edit 44: design/PLAN_preset_multi_role.md (I-3, I-6)

~~~~text
`s6-emergency-key-own-kit` is not this plan's (spec PM-12 item 5; its line is on branch `spec/w14s2-s6`).
"Preset plan r1 fold" (architect-preset-plan-stops Q-4) is this plan's r1 round: its one architect pass
rules each such line's text, and the r1 fold writes it into the spec and into this plan's groups, so
this build carries it. "S3 spec" is the deferred S3 stage's spec.
~~~~

~~~~text
`s6-preset-kit-save` and `s6-emergency-key-own-kit` land with S6 (status deferred, owner this phase). The
commit that brings S6 in (G0 when S6 is on main at the start, else the merge before G6's RED) adds these
two lines here, as ruled (architect-preset-plan-r1-fold I-6): `DISP s6-preset-kit-save park the next phase
that changes the Preset entry (W71 lifts); this build keeps the whole-file Save` and `DISP
s6-emergency-key-own-kit park Brian's word (architect-preset-multi-role-redo O7; walk Q1 ruled the Creator
holds no other role)`, each on its own line. No line parks to this plan's own r1 fold (the checker refuses
one). "S3 spec" is the deferred S3 stage's spec.
~~~~

### Edit 45: design/PLAN_preset_multi_role.md (I-6)

~~~~text
| 5 `s6-emergency-key-own-kit` | not this plan's |
~~~~

~~~~text
| 5 `s6-emergency-key-own-kit` | parked to Brian's word (Dispositions) |
~~~~

### Edit 46: design/PLAN_preset_multi_role.md (Owed FOLLOWUPS)

~~~~text
`scripts/plan-preset-gate.sh` (environment defaults to this repo's files):
~~~~

~~~~text
`scripts/plan-preset-gate.sh` (environment: PLAN, SPEC, COV default to this repo's files; FOLLOWUPS must be set,
so every command prints `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh <mode>`):
~~~~

### Edit 47: design/SPEC_preset_multi_role.md (r1-n1)

~~~~text
PM-01: four kits). Item 4 reads "Mint makes one card (mr1) and the kit notes of each
~~~~

~~~~text
PM-01's four `kit` lines: four kits). Item 4 reads "Mint makes one card (mr1) and the kit notes of each
~~~~

### Edit 48: design/SPEC_preset_multi_role.md (r1-m1)

~~~~text
4. "Only one person can be the Creator: pick another role for <row title>." (the
   second row in order with Creator ticked; unchanged)
~~~~

~~~~text
4. "Only one person can be the Creator: untick Creator for <row title>." (the
   second row in order with Creator ticked; text of §PM-13 A16)
~~~~

### Edit 49: design/SPEC_preset_multi_role.md (r1-m2)

~~~~text
   Co-signer, Heir. A row with one set: "Tick the seeds <row title> keeps, or remove
   them." (unchanged). A row with two or more sets: PT-4, <Role> the role.
~~~~

~~~~text
   Co-signer, Heir. A row with one ticked role: "Tick the seeds <row title> keeps, or remove
   them." (unchanged). A row with two or more ticked roles, Executor included: PT-4, <Role> the role.
~~~~

### Edit 50: design/SPEC_preset_multi_role.md (r3-m1)

~~~~text
item 8 under the set that holds <L>; item 9 under the row's Heir set; item 7 under the
~~~~

~~~~text
item 8 under the set that holds <L>; item 9 under the row's first set, in the order Co-signer, Heir, that holds a seed of a seat it names; item 7 under the
~~~~

### Edit 51: design/SPEC_preset_multi_role.md (I-5)

~~~~text
  owns the kit step's text; this file changes none of it.
~~~~

~~~~text
  owns the kit step's text; this file changes none of it, except that a Preset heir's no-card line is S6's two-kit form "The card and this heir's key plates are in <the Executor row's title>'s kit (Executor)." (`NO_CARD_LINE_EXECUTOR_KIT`, S6-E7) when the Executor row its mode names has more than one kit.
~~~~

### Edit 52: design/SPEC_preset_multi_role.md (Owed picker 3, A16)

~~~~text
| refugium-view create_menu::gate_limit_legs | §PM-13 A12: items 10 and 13 read "remove people who hold a key" / "a person who holds a key" |
~~~~

~~~~text
| refugium-view create_menu::gate_limit_legs | §PM-13 A12: items 10 and 13 read "remove people who hold a key" / "a person who holds a key" |
| refugium-view create_menu::s4_picker_type_gating | §PM-13 A15: the heir pills' none-or-several reason reads "Tick one person, an heir." |
| mr-gui create_menu_behaviour::s4_editor_on_screen | §PM-13 A15: the reason line under the pills reads "Decaying multisig: Tick at least two people." |
| refugium-view create_menu::s4_people_gate_order | §PM-13 A16: Build my own's item 4 reads "Only one person can be the Creator: untick Creator for Bob." |
| mr-gui create_round_behaviour::create_step2_gate_on_screen | §PM-13 A16: the bar and notice of item 4 read "Only one person can be the Creator: untick Creator for Cy." |
~~~~

### Edit 53: design/SPEC_preset_multi_role.md (r1-m2, A16)

~~~~text
| pm_gate_items | §PM-3: each of items 5, 6 (both texts), 8 (both texts, a Co-signer-and-Executor row gives PT-5) in order, with notices placed as stated |
~~~~

~~~~text
| pm_gate_items | §PM-3: each of items 4 (§PM-13 A16's text), 5, 6 (both texts, a Co-signer-and-Executor row gives PT-4), 8 (both texts, a Co-signer-and-Executor row gives PT-5) in order, with notices placed as stated |
~~~~

### Edit 54: design/SPEC_preset_multi_role.md (r3-m1)

~~~~text
| pm_heir_union | §PM-4: Bob Co-signer M,F and Heir G on `2of3-heir` and `2of3-heir-tr` refused with the Example's WT-HEIR text under the Heir set; Co-signer M and Heir G passes; `3of5-2heirs` Co-signer M,F,N and Heir G refused, M,F and G passes |
~~~~

~~~~text
| pm_heir_union | §PM-4: Bob Co-signer M,F and Heir G on `2of3-heir` and `2of3-heir-tr` refused with the Example's WT-HEIR text under his Co-signer set; Co-signer M and Heir G passes; `3of5-2heirs` Co-signer M,F,N and Heir G refused, M,F and G passes |
~~~~

### Edit 55: design/SPEC_preset_multi_role.md (r2-n1, Owed picker 4)

~~~~text
| create_menu pm_s4_classic_needs_lock | §PM-13 A2: Build my own, Advanced: a refuge with no wait, Not before or decay wait shows classic disabled with A2's reason; adding a wait enables it; with classic chosen, removing the last lock makes the pill none and counts as a step 3 change; switching Waits counted in, or emptying the wait field, keeps classic |
~~~~

~~~~text
| create_menu pm_s4_classic_needs_lock | §PM-13 A2: Build my own, Advanced: a refuge none of whose paths is a Decaying multisig or has its wait or Not before box ticked shows classic disabled with A2's reason; ticking a wait box enables it; with classic chosen, unticking the last wait or Not before box makes the pill none and counts as a step 3 change; switching Waits counted in, or emptying the wait field, keeps classic |
| create_menu pm_s4_picker_reason_lines | §PM-13 A15: with one heir ticked `picker_reason_lines()` is exactly ["Decaying multisig: Tick at least two people.", "Emergency key: For you alone: tick only Alice."]; with none ticked it is exactly ["Primary heir and Secondary heir: Tick one person, an heir.", "Multisig: Tick at least one person.", "Decaying multisig: Tick at least two people.", "Emergency key: For you alone: tick only Alice."]; `picker_pill_reason(PrimaryHeir)` stays "Tick one person, an heir." |
~~~~

### Edit 56: design/SPEC_preset_multi_role.md (r1-m2)

~~~~text
- `PT-4` the seeds item for a row with two or more sets.
~~~~

~~~~text
- `PT-4` the seeds item for a row with two or more ticked roles.
~~~~

### Edit 57: design/SPEC_preset_multi_role.md (A15, A16)

~~~~text
  A12's items 10 and 13), and A1's "456 days". They have no PT id; the wording review
~~~~

~~~~text
  A12's items 10 and 13, A15's heir pills' reason, A16's item 4), and A1's "456 days". They have no PT id; the wording review
~~~~

### Edit 58: design/SPEC_preset_multi_role.md (Owed picker 2, A16)

~~~~text
  - A14 (`s4-spec-r3-5`): ratified, no change; the spec states the letters (at design/SPEC_w14s2_s4_create.md:646 "A person with no main seed seat lists only their emergency seed's letter").
~~~~

~~~~text
  - A14 (`s4-spec-r3-5`): ratified, no change; the spec states the letters (at design/SPEC_w14s2_s4_create.md:646 "A person with no main seed seat lists only their emergency seed's letter").
  - A15 (`s4-picker-reason-lines`, architect walk-2of3 Q3 and Q4): the disabled type pills' reasons
    stand under the pills one line per distinct reason, in pill order, each led by the names of the
    pills it disables (erratum (at design/SPEC_w14s2_s4_create.md:290 "one line per distinct")); a pill's spoken description
    stays its reason alone; the heir pills' none-or-several reason reads "Tick one person, an heir."
    (PROVISIONAL, §PM-11). The model gives the lines as `CreateModel::picker_reason_lines() -> Vec<String>`.
  - A16 (`preset-spec-r1-m1-creator-item4-advice`, both entries): step 2's gate item 4 reads "Only one
    person can be the Creator: untick Creator for <row title>." (PROVISIONAL, §PM-11; erratum (at design/SPEC_w14s2_s4_create.md:166 "untick Creator for <row title>")).
    "Pick another role" left Creator ticked, so item 4 still applied. `ONLY_ONE_CREATOR` is shared, so
    Build my own's gate takes the text too.
~~~~

### Edit 59: design/SPEC_w14s2_s4_create.md (A16)

~~~~text
4. "Only one person can be the Creator: pick another role for <row title>." (unchanged)
~~~~

~~~~text
4. "Only one person can be the Creator: untick Creator for <row title>." (erratum: Preset spec §PM-13 A16)
~~~~

### Edit 60: design/SPEC_w14s2_s4_create.md (Owed picker 1)

~~~~text
the people ticked, and a disabled pill shows its reason under the pills, spoken as its
description.
~~~~

~~~~text
the people ticked, and the disabled pills' reasons stand under the pills, one line per distinct reason, in pill order: "<the names of the pills it disables, joined by ', ' with ' and ' before the last>: <reason>".
Each pill's spoken description stays its reason alone.
~~~~

### Edit 61: design/SPEC_w14s2_s4_create.md (Owed picker 1)

~~~~text
none ticked or several: "For one heir: tick one person."; one non-heir: "<row title> is not an heir: tick Heir for them at step 2.", or, when they are the Creator, "<row title> is the Creator, who cannot also be an heir: tick an heir instead, or add one at step 2." |
~~~~

~~~~text
none ticked or several: "Tick one person, an heir." (PROVISIONAL); one non-heir: "<row title> is not an heir: tick Heir for them at step 2.", or, when they are the Creator, "<row title> is the Creator, who cannot also be an heir: tick an heir instead, or add one at step 2." |
~~~~

### Edit 62: design/SPEC_w14s2_s4_create.md (r2-m1)

~~~~text
is unticked, its last such path is removed, or its last Decaying multisig changes type, the pill becomes none, a step 3 change. Why: mr refuses classic on a refuge with no lock (§PM-13 A2). Advanced to Guided sets every refuge's Slot table to none, a step 3 change when one was classic, as step 1's slot table becomes none (architect s4-build-choices-4 Q3). The switch is not made at step 3, so step 2's notices on the plane stay; the Slot table pill is made at step 3 and clears them (architect s4-build-choices-5 Q3).
~~~~

~~~~text
is unticked or its last such path is removed, the pill becomes none, a step 3 change. Why: mr refuses classic on a refuge with no lock (§PM-13 A2). Advanced to Guided sets every refuge's Slot table to none, a step 3 change when one was classic, as step 1's slot table becomes none (architect s4-build-choices-4 Q3). The switch is not made at step 3, so step 2's notices on the plane stay; the Slot table pill is made at step 3 and clears them (architect s4-build-choices-5 Q3).
~~~~

### Edit 63: scripts/plan-preset-gate.sh (Owed FOLLOWUPS)

~~~~text
# Environment (defaults: this repository's files): PLAN SPEC COV FOLLOWUPS.
~~~~

~~~~text
# Environment: PLAN SPEC COV (defaults: this repository's files); FOLLOWUPS is required (exit 2 when unset).
~~~~

### Edit 64: scripts/plan-preset-gate.sh (Owed FOLLOWUPS)

~~~~text
export FOLLOWUPS=${FOLLOWUPS:-design/FOLLOWUPS.md}
~~~~

~~~~text
[ -n "${FOLLOWUPS:-}" ] || { echo "usage: FOLLOWUPS=<the follow-ups file> $0 static|build|red <group>|green-group <group>|green"; exit 2; }
export FOLLOWUPS
~~~~

### Edit 65: scripts/plan-preset-gate.sh (I-3 red proof)

~~~~text
  sed 's/^QUOTE PT-1 .*/QUOTE PT-1 This setup has keys for co-signers./' "$PLAN" > "$w/plan-quote"
~~~~

~~~~text
  sed 's/^QUOTE PT-1 .*/QUOTE PT-1 This setup has keys for co-signers./' "$PLAN" > "$w/plan-quote"
  sed 's/^DISP s4-close-fix-r1-n4 park .*/DISP s4-close-fix-r1-n4 park Preset plan r1 fold/' "$PLAN" > "$w/plan-park"
~~~~

### Edit 66: scripts/plan-preset-gate.sh (I-3 red proof)

~~~~text
  prove "QUOTE not in the spec" "not in the spec" PLAN="$w/plan-quote"
~~~~

~~~~text
  prove "QUOTE not in the spec" "not in the spec" PLAN="$w/plan-quote"
  prove "DISP parked to the r1 fold" "parked to the plan's own r1 fold" PLAN="$w/plan-park"
~~~~

### Edit 67: scripts/plan-preset-gate.sh (Owed picker 7)

~~~~text
  for k in view:create_round view:create_menu gui:create_round_behaviour; do
    c=${k%%:*}; b=${k##*:}
~~~~

~~~~text
  for k in view:create_round view:create_menu gui:create_round_behaviour gui:create_menu_behaviour; do
    c=${k%%:*}; b=${k##*:}
~~~~

### Edit 68: scripts/plan-preset-gate.sh (Owed picker 7)

~~~~text
    for k in view:create_round view:create_menu gui:create_round_behaviour; do
      c=${k%%:*}; b=${k##*:}
~~~~

~~~~text
    for k in view:create_round view:create_menu gui:create_round_behaviour gui:create_menu_behaviour; do
      c=${k%%:*}; b=${k##*:}
~~~~

### Edit 69: scripts/plan-preset-check.py (Owed FOLLOWUPS)

~~~~text
Reads (paths from environment; defaults are this repository's files):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, FOLLOWUPS.
~~~~

~~~~text
Reads (paths from environment; PLAN, SPEC, COV default to this repository's files; FOLLOWUPS is required,
exit 2 when unset):
  PLAN, SPEC, COV, FOLLOWUPS   the plan, the spec, the coverage TSV, the follow-ups file.
~~~~

### Edit 70: scripts/plan-preset-check.py (Owed FOLLOWUPS)

~~~~text
fu = open(env("FOLLOWUPS", "design/FOLLOWUPS.md"), encoding="utf-8").read()
~~~~

~~~~text
if not os.environ.get("FOLLOWUPS"):
    print("usage: FOLLOWUPS=<the follow-ups file> plan-preset-check.py [--want-post-edits]")
    sys.exit(2)
fu = open(os.environ["FOLLOWUPS"], encoding="utf-8").read()
~~~~

### Edit 71: scripts/plan-preset-check.py (I-6)

~~~~text
need = [n for n, (st, ow) in entries.items() if re.search("preset", ow, re.I) and st in ("deferred-minor", "owed-to-build", "open")]
~~~~

~~~~text
need = [n for n, (st, ow) in entries.items() if re.search("preset", ow, re.I) and st in ("deferred-minor", "deferred", "owed-to-build", "open")]
~~~~

### Edit 72: scripts/plan-preset-check.py (I-3)

~~~~text
if not fails:
    ok("FOLLOWUPS: %d entries dispositioned, %d closing lines" % (len(need), len(close)))
~~~~

~~~~text
for n, (k, w) in disp.items():
    if k == "park" and w.startswith("Preset plan r1 fold"):
        fail("DISP %s is parked to the plan's own r1 fold: the fold writes it as apply <group>" % n)
if not fails:
    ok("FOLLOWUPS: %d entries dispositioned, %d closing lines" % (len(need), len(close)))
~~~~

### Edit 73: scripts/plan-preset-check.py (N-2)

~~~~text
ok("%d QUOTE lines checked" % nq) if not fails else None
~~~~

~~~~text
if not fails:
    ok("%d QUOTE lines checked" % nq)
~~~~

### Step T: coverage TSV renumber and the A15, A16 rows (runs in the root, last)

~~~~sh
f=design/PLAN_preset_multi_role-coverage.tsv
awk -F'\t' 'BEGIN{OFS="\t"} $1+0>=528{$1+=5;$2+=5} {print}' "$f" > "$f.new" && mv "$f.new" "$f"
printf '%s\t%s\t%s\t%s\n' 645 649 '- A15 (`s4-picker-reason-lines`, archit' 'pm_s4_picker_reason_lines,existing:s4_picker_type_gating' >> "$f"
printf '%s\t%s\t%s\t%s\n' 650 653 '- A16 (`preset-spec-r1-m1-creator-item4' 'existing:s4_people_gate_order,existing:step2_gate_order' >> "$f"
~~~~


## Gate results (run on the applied copy, 2026-11-07)

Applier: `--dry-run` printed "73 edits would apply, 0 prose" and "Step T: not simulated", rc 0. The real apply
printed "step T" and "73 edits applied", rc 0, on /scratch/cache/arch-preset-plan-r1-final.

`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh static`, rc 0:

    ok   index: 22 rows, 15 spec rows, crates and binaries agree
    ok   CHANGE lines equal PM-10's existing table (21) plus 19 CHANGE+
    ok   FILTER and KILL lines cover the 22 rows
    ok   coverage: 78 units, every one mapped
    ok   FOLLOWUPS: 32 entries dispositioned, 2 closing lines
    ok   E1: old or new text present
    ok   8 QUOTE lines checked
    RESULT: 0 failure(s)
    ok   spec gate: 112 ok lines
    ok   spec gate self-test
    (12 red proofs ok, the new one included:)
    ok   red proof: DISP parked to the r1 fold fails (parked to the plan's own r1 fold)
    RESULT: 0 failure(s)

`bash scripts/preset-spec-gate.sh`, rc 0: `cites 69, walk texts 4, tests 21, mr rows 12, texts 6, failures 0`.
No `@origin/main` cite failed, so nothing needed git.

`bash ci/code-docs-check.sh` needs git (`git rev-parse --show-toplevel`). On the archive copy it stopped
with "fatal: not a git repository", rc 1, and checked nothing. The run that counts was on a `git init` +
commit snapshot of the applied copy (/scratch/cache/arch-preset-plan-r1-git): "code-docs check: ok (245 code
files, 419 docs files, 28 listed as code)", rc 0. The same snapshot of unmodified fad5436
(/scratch/cache/arch-preset-plan-r1-base) gives rc 1, with the Owed item's two lines
(`plan-preset-check.py:50`, `plan-preset-gate.sh:31`) and "1 failure(s)". The fold fixes it.

Other runs:
- With FOLLOWUPS unset, the gate's `static` mode and the checker both exit 2. The checker prints its usage line.
- `scripts/s4-spec-gate.sh` gives rc 1, "failures 13". The output is byte-identical on fad5436 and on the
  applied copy: a staging file outside the repo is unreadable. The fold adds no S4 gate failure.
- I-6 lines vs S6's FOLLOWUPS (origin/plan/w14s2-s6, older than this plan's base, so 42 failures are
  unrelated noise): the applied checker gives 44 FAILs, two of them for `s6-emergency-key-own-kit` and
  `s6-preset-kit-save`. With the two ruled DISP lines added to the plan it gives 42, so exactly those two go.
- Fresh copy: /scratch/cache/arch-preset-plan-r1-check, a git-archive of fad5436, re-applied with
  "73 edits applied". `cmp` against the first copy gives "same" for all six changed files (plan, spec, S4 spec,
  coverage TSV, gate, checker). `diff -rq` against fad5436 lists exactly those six files.

Not run: build/red/green modes (they need the build's tests), and the mutation self-tests of the
build gate (no production Rust changes in this fold).

## Essential files

- /scratch/cache/arch-preset-plan-r1-final/design/PLAN_preset_multi_role.md:86-117 (G6-last merge, G0 (3)-(4)), 160-171 (G4), 196-210 (G7), 290-306 (index, FILTER/KILL), 406-431 (legs, kill rows), 437-480 (Dispositions)
- /scratch/cache/arch-preset-plan-r1-final/design/SPEC_preset_multi_role.md:171-179, 199, 266, 527-531, 549-556, 641-653
- /scratch/cache/arch-preset-plan-r1-final/design/SPEC_w14s2_s4_create.md:166, 290-295, 623
- /scratch/cache/arch-preset-plan-r1-final/scripts/plan-preset-check.py:1-8, 48-56, 250-276
- /scratch/cache/wt-rw-preset-plan/design/agent-reports/review-preset-plan-r1.md:10-125

Counts: 16 answered (7 I, 2 Owed, 5 M, 2 N), 0 prior rulings changed, 1 point for Brian (I-6b), 2 open questions, 2 wording-review items, 1 new defect folded (`create_pr3_texts_are_the_specs` CHANGE+), 73 edits + Step T, all gates green on the applied copy.
