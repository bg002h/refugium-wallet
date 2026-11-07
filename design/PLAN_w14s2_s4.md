# PLAN: W-14 Stage 2 S4, the Create wizard's "Build my own" entry and the spending-path menu (slim)

**What this is.** The build plan for `design/SPEC_w14s2_s4_create.md` (spec signed off after
r4 and its controller-checked fold, head fb22bb90; landing on main as PR 69 with identical
text). It is a **slim plan**: the spec holds every decision, text, refusal and case; this plan
holds order, rows, gates, commit shapes and the names the implementer would otherwise choose.
Where plan and spec disagree the spec wins and the plan is the defect. Any point neither
decides is a STOP (list below). The S4-14 questions are settled by the architect rulings folded
into the spec; they are not reopened.

**Starts from.** refugium-wallet branch `spec/w14s2-s4` at fb22bb90 (PR 69). Slint 1.18.1,
Rust 1.92.0. mr-codec is pinned at d954848b today. The pin bump alone was probed in a scratch
worktree: `Cargo.lock` changes one line, `cargo nextest run --locked --workspace --all-targets
--no-fail-fast -j 8` gives 699 passed, 0 failed, 15 skipped. The installed `mr` is
`mr 0.1.0-alpha.1 (93643997)`; `scripts/s4-spec-gate.sh` ran against it: 24 cites, 16 W, 12 U,
34 mr rows, 0 failures.

**Who builds it.** One implementer, one git worktree off `/tmp`, test first: each group's RED
commit (tests seen to fail), then its GREEN commit. Follow `coordinator/RULES.md` and "Implementer
protocol" below.

**What the build changes** (and nothing else): `Cargo.toml` and `Cargo.lock` (the pin);
`crates/refugium-view` (a new `create/menu/` module family, `CreateModel`'s entry switch, the
rail and bar, `PAGE_INTROS[0]`); `crates/mr-gui` (the fourth step 1 card, the Build my own pages
in a new `ui/wizard/menu.slint`, the bridge in `src/create_round.rs`); this repo's `design/`
(`SPEC_w14s2_s4_create.md` text edits, `SPEC_ui_refugium_wallet.md` §8.3, `FOLLOWUPS.md`);
`ci/run-decision.sh` and `.github/workflows/ci.yml` only if step P (below) is taken. **Not
touched:** mnemonic-refugium (mr and mr-codec), mnemonic-toolkit.

**Toolkit manual (S4-13 item 3), confirmed.** The build prints no new `mr` or `md-cli` flag or
text: mr's texts come from mr-codec at the new pin, and mr's creator-warning FIX shipped its own
manual lockstep (toolkit `docs/manual/src/40-cli-reference/45-mr.md` already holds the W-LOUD
line and `--hot-cold-seed`; the gate greps both). No manual change is planned. If the build
changes any `mr`/`md-cli` text it is a STOP.

## STOP and report (do not choose) when

- A test or text the spec does not decide turns up (a name, a wording, an order, an edge case).
- An existing test NOT on the "tests that change" list fails at a GREEN.
- The pin bump changes a test outside the list.
- Any parked follow-up (table "Deferred minors") would have to be decided to make a row pass.
- Today's UTC date: the plan reads it from the computer's clock passed into the model (as the
  existing tests' `NOW`), never from the tip. If a row cannot be written that way, STOP.

## Phases and step order

Each group is a RED commit (stubs of the group's public items, with `unimplemented!()` bodies,
plus the tests, plus any rewrites of existing tests the group changes) and a GREEN commit
(bodies, the Slint or text edits the group needs, the FOLLOWUPS lines it closes). A RED commit
must show every named row failing, and nothing else newly failing, with the printed command.
Commit shapes: `RED <id>: <title>` and `GREEN <id>: <title>`.

| Id | Step | Rows built |
|---|---|---|
| P | optional policy commit (see below) | none |
| S0 | pin bump: `mr-codec` rev to 93643997723a42eff286ae28d7022a8ab4c6cee2 | gate part "pin" |
| S1 | spec text edits E1 to E11 (table below) and FOLLOWUPS dispositions | gate part "spec edits" |
| G1 | entry, rail, bar, intros, step 1 card | 3 view rows, 6 existing view tests, 2 existing gui tests |
| G2 | people and roles | 3 view rows |
| G3a | refuge containers and names | 1 view row |
| G3b | paths: picker, types, defaults, editor, summaries | 10 view rows |
| G3c | bands, offers, refuge cap | 3 view rows |
| G4 | derivation: seeds, seats, templates, shapes file, request, consents | 6 view rows |
| G5 | step 3 warnings and gate | 6 view rows |
| G6 | step 4 page | 3 view rows |
| G7 | step 5: Mint and Minted | 7 view rows |
| G8 | mr-gui pages for Build my own | 5 gui rows |
| G9 | SPEC_ui pointer line, FOLLOWUPS closure, full CI (the controller then runs `coordinator/scripts/mutation-gate.sh <worktree> origin/master` before review, per RULES-main "Mutation gate and risk class"; not an implementer step) | gate green |

Order is fixed: S0, S1, G1 to G9. Each row sits after everything it asserts on: s4_plane_bands_and_offers
(G3c) opens the picker and takes defaults from G3b; the gate's items 10 to 12 (G5) need seeds and
templates from G4; the page rows of G6 need G4's request; G7's what-Mint-makes needs G6's seat names.

**Step P (optional, coordinator decides).** `ci/code-docs-check.sh` fails on this tree today
(run: `bash ci/code-docs-check.sh`): `scripts/s4-spec-gate.sh` names
`design/SPEC_w14s2_s4_create.md`, which is not on `CODE_DOCS` in `ci/run-decision.sh`. PR 69
carries it. The fix is two edits: list the spec in `CODE_DOCS` and re-include it in `ci.yml`'s
path filters. The second is in `.github/`, which this plan's brief does not let the author
touch; a normally reviewed build PR may include it and must say so in its description. This plan's
own gate names no design file (paths come from environment variables), so it adds nothing to the
list. The S0-first build PR takes step P if PR 69 has not already.

## Implementer protocol

- `$HOME/.cargo/bin` first in PATH outside the devShell (inside it, the gate keeps the devShell's own
  1.92.0 cargo first: mr-gui test binaries linked by `$HOME/.cargo/bin`'s cargo inside the devShell
  cannot load libfontconfig); `cargo --version` is 1.92.0. Always `--locked`; never
  `--release`. Capture the gate once, from the worktree root: `mkdir -p /scratch/cache/w14s2-s4-build-out && nix develop .# -c env PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-w14s2-s4-gate.sh green > /scratch/cache/w14s2-s4-build-out/gate.txt 2>&1`,
  then grep it. The gate runs with its own target directory: add `CARGO_TARGET_DIR=/scratch/cache/w14s2-s4-build-out/target` to the `env` words (the devShell's toolchain differs from the outside one, and a shared `target/` recompiles). Every gate mode in this plan runs in this form (`nix develop .# -c env PLAN=... FOLLOWUPS=...`), with `green` replaced by the mode.
- A RED commit's proof is its printed command run before the GREEN: the output is pasted in the
  build report. A row is "seen to fail" only for the reason its entry gives.
- Each RED row names the wrong implementation it catches. At each GREEN the implementer plants
  that mutant in a scratch copy, runs the printed command and sees the row fail, then reverts;
  the report lists them. Numeric mutants are also shown by the gate (part "mutants").
- Test seams. Tests in `crates/refugium-view/tests/create_menu.rs` (new) and
  `crates/mr-gui/tests/create_menu_behaviour.rs` (new). Rows that only read the model use no
  API. Rows that need mr's truth call `mr_codec::api::create` in-process through
  `RealApi` with in-memory I/O (the same call `mr create` makes), never the `mr` binary and never
  a node, cookie or network. Rows that need a refusal to be seen at Mint use the file's `Recorder`
  style fake `CreateApi` (as `tests/create_round.rs` does). Key records come from one support
  file `crates/refugium-view/tests/support/menu_records.rs`: a table of (word, j, record) for
  bacon, flag, gas, slice, summer, they and zebra at `m/270028'/1'/<j>'` for j = 0 to 14, derived
  as the spec gate derives them (`mnemonic convert`, signet), each entry written
  `("<word>", <j>, "@<j>=[<fp>/270028'/1'/<j>']<tpub>")`, 105 entries; the gate's part 4
  recomputes each and fails on any difference, a missing entry or an extra one. The tip is
  324,700 / 1,790,985,704; "now" for dates is a fixed clock passed in, 1,790,986,000 (as
  `tests/create_round.rs`'s `NOW`) unless a row gives its own. The records file is mounted by `create_menu.rs` alone, directly under its crate header: `#[allow(dead_code)]`, then `#[path = "support/menu_records.rs"]`, then `mod menu_records;`. `support/mod.rs` is not edited; `create_menu.rs` also mounts `support` as `#[allow(dead_code)]` then `mod support;`, as `create_round.rs` does (architect s4-build-choices-13 Q2).
- File layout the plan decides (names only): `create/menu/{mod,people,plane,path,warn,gate,seeds,derive,consent,mint}.rs`
  in refugium-view; `ui/wizard/menu.slint` and bridge properties in mr-gui. `CreateModel` gets an
  `entry` (Preset or Build my own) and holds the menu state; the Preset code path is not edited
  beyond the rail, bar and intro switches.
- TRACE rows: the S4-12 table's Asserts cell and the plan legs below are binding. A plan leg is
  a case the spec decides on a sentence a spec row quotes; a case the spec does not decide is a STOP.
- Intermediate commits are not releasable (Build my own is reachable from G1 but its pages
  arrive by G8); the PR merges as a whole.

## Spec text edits (step S1): deferred-minor follow-ups the build applies

One commit "spec: apply s4-spec minors with exact fix text". Each edit changes the spec text
only where the FOLLOWUPS line gives the exact fix; the gate (part "spec edits") greps that the
old text is gone and the new text occurs once. After S1 the spec gate is re-run.

| Edit | Follow-up | Old text -> new text |
|---|---|---|
| E1 | s4-spec-r1-m1-same-utc-day (first sentence only) | "past any Mint on the next UTC day" -> "past any Mint on the same UTC day" |
| E2 | s4-spec-r2-m1-dominated-earlier | "dominated by an earlier path i of the same" -> "dominated by another path i of the same" |
| E3 | s4-spec-r4-1 (closes s4-spec-r1-n2-letter-order-contradiction) | "The letters are, in letter order, the person's main seed's letter followed by their emergency seed's, e.g." -> "The letters are the person's main seed's letter (when they have a main seed) followed by their emergency seed's, whatever their order; e.g." |
| E4 | s4-spec-r2-m2-emergency-only-letters | after "each value of one person lists the same letters." add "A person with no main seed seat lists only their emergency seed's letter." |
| E5 | s4-spec-r2-m4-row2-dead-end | row 2's lead: after "...that holds that seat's own seed." add "If one seed is meant to serve both, make a second seed and pick its letter at step 4." (the lead's "Correct it at step 4, then press Mint again." stays after it) |
| E6 | s4-spec-r2-n1-no-other-heir | "tick an heir instead." -> "tick an heir instead, or add one at step 2." |
| E7 | s4-spec-r3-1 | gate item 4: at its end (after "...on every such path)") add "; when several fields of one path refuse, the first in the editor's order (keys, decay wait, wait after each deposit, Not before)" |
| E8 | s4-spec-r3-4 | delete "or of roles at step 2" from "a change of ticks, or of roles at step 2" ("When the chosen pill becomes disabled (a change of ticks)") |
| E9 | s4-spec-r4-4 | "so <n> spending path(s) were removed" -> "so <n> spending path(s) <was|were> removed", "was" for n = 1 |
| E10 | s4-spec-r4-5 | "no control character, no space at its start or end" -> "no control character (Rust's `char::is_control`), no space at its start or end (Rust's `str::trim` must leave the name unchanged)" |
| E11 | s4-spec-r1-m9-creator-remove-advice | gate item 9: for the Creator's row the text is "<row title> is on no spending path: add them to one." |

Legs these edits add (each lives in the row named): E3 and E4 in `s4_request_fields`; E5 in
`s4_mint_leads_step_four`; E6 in `s4_picker_type_gating`; E7, E11 in `s4_refuges_gate_order`; E9
in `s4_remove_person_removes_paths`; E10 in `s4_refuge_name_refusals` (the refusals) and
`s4_shapes_file` (the names mr accepts). E1, E2, E8 add no row.

## Deferred minors: disposition (every `s4-spec-*` deferred-minor)

Applied: the eleven rows E1 to E11 above, and as plan legs with no spec edit s4-spec-r2-n3-creator-heir-tests (rows `s4_picker_type_gating`, `s4_refuges_gate_order`). Closed because the spec already says it (grep names
the sentence; the gate checks it): s4-spec-r1-m3-no-path-notice-n0 ("Nothing shows when n = 0"),
s4-spec-r1-m4-pill-and-field-undecided (pill half: "When the chosen pill becomes disabled"),
s4-spec-r1-m8-decay-wait-counts ("For this path the wait tested is the second phase's"),
s4-spec-r1-n7-decay-wait-format ("written as `<wait>` is"), s4-spec-r3-6 (covered by the
I-7 fold at the removal notice). Parked, with the owning phase "next S4 spec fold" unless noted;
the build neither decides nor tests them, and no row may depend on them:

| Follow-up | Why parked |
|---|---|
| s4-spec-r1-m2-classic-needs-lock, s4-spec-r4-2 | hide or disable, and the reason text, are not decided |
| s4-spec-r1-m4 (Not before unit switch half) | keep or empty the field is not decided |
| s4-spec-r1-m5-not-before-low-blocks-hint, s4-spec-r1-m6-epoch-move-no-warning | new hint or warning text not given |
| s4-spec-r1-m7-ui-spec-lists | the SPEC_ui sentences to write are not given; S4-13 item 1 as written is what G1 and G9 do |
| s4-spec-r1-n1-singular-days-blocks | the singular wording is not given |
| s4-spec-r1-n3-vault-refuge-number, s4-spec-r1-n4-who-is-who-join, s4-spec-r1-n5-secondary-heir-range-2038, s4-spec-r1-n6-step2-intro-executors | example or wording not given |
| s4-spec-r2-m3-gate10-remedy and s4-spec-r4-3 | two different texts for gate item 10; the next fold picks one |
| s4-spec-r2-n2-letter-help-wording | where "First check that both letters are right." goes is not given |
| s4-spec-r3-2 and s4-spec-r4-6 | two candidate texts for the 455-day refusal ("455 days and 2 hours" is itself short of 455.1 days) |
| s4-spec-r3-3 (owner: S3 wording), s4-spec-r3-5 | wording only; undecided intent |

Until a fold decides gate item 10, the row `s4_refuges_gate_order` uses the spec's current text.

## Rows

TRACE rows: the Rule cell (S4-12's Asserts) and its plan legs are binding. Names starting
`s4_` are S4-12's; names starting `s4p_` are this plan's, for spec sentences no S4-12 row quotes.
All view rows are in `crates/refugium-view/tests/create_menu.rs`, gui rows in
`crates/mr-gui/tests/create_menu_behaviour.rs`. Every row: RED means the named reason, from the
`unimplemented!()` stub of the group's items (panic "not implemented") unless stated.

**Row index** (machine-read by the gate; one line per row: row, crate, group):

| Row | Crate | Group |
|---|---|---|
| `s4_build_my_own_card` | view | G1 |
| `s4_rail_ten_steps` | view | G1 |
| `s4_action_bar_texts` | view | G1 |
| `s4p_entry_and_step1_rules` | view | G2 |
| `s4p_page_intros_and_statuses` | view | G5 |
| `s4_people_gate_order` | view | G2 |
| `s4_role_ticks` | view | G2 |
| `s4_remove_person_removes_paths` | view | G3b |
| `s4p_people_rows` | view | G3b |
| `s4_refuge_name_refusals` | view | G3a |
| `s4p_plane_card_parts` | view | G3c |
| `s4_picker_type_gating` | view | G3b |
| `s4_type_defaults` | view | G3b |
| `s4_editor_field_refusals` | view | G3b |
| `s4_days_encoding` | view | G3b |
| `s4_unit_switch_empties_waits` | view | G3b |
| `s4_path_summaries` | view | G3b |
| `s4p_picker_parts` | view | G3b |
| `s4p_editor_model` | view | G3b |
| `s4_plane_bands_and_offers` | view | G3c |
| `s4_eight_refuges_cap` | view | G3c |
| `s4_seed_letters` | view | G4 |
| `s4_seat_derivation` | view | G4 |
| `s4_templates` | view | G4 |
| `s4_shapes_file` | view | G4 |
| `s4_request_fields` | view | G4 |
| `s4_hot_cold_consent` | view | G4 |
| `s4_dominated_path_warning` | view | G5 |
| `s4p_domination_phases` | view | G5 |
| `s4_short_heir_wait_warning` | view | G5 |
| `s4_creator_never_spends_warning` | view | G5 |
| `s4_refuges_gate_order` | view | G5 |
| `s4p_seat_blocks` | view | G6 |
| `s4p_key_fields_after_change` | view | G6 |
| `s4p_inherited_texts` | view | G7 |
| `s4p_keyless_path_call` | view | G6 |
| `s4_secondary_date_mint_refusal` | view | G7 |
| `s4_mint_leads_step_four` | view | G7 |
| `s4_what_mint_makes` | view | G7 |
| `s4_minted_who_can_spend` | view | G7 |
| `s4p_who_is_who` | view | G7 |
| `s4p_mr_warnings_shown` | view | G7 |
| `s4_plane_on_screen` | gui | G8 |
| `s4_editor_on_screen` | gui | G8 |
| `s4p_people_on_screen` | gui | G8 |
| `s4p_seeds_on_screen` | gui | G8 |
| `s4p_mint_on_screen` | gui | G8 |

Printed filters (machine-read; `FILTER <group> <crate> <binary> <names>`; the gate lists each with
`cargo nextest list` and expects exactly the number of names):

FILTER G1 view create_menu s4_build_my_own_card s4_rail_ten_steps s4_action_bar_texts
FILTER G2 view create_menu s4_people_gate_order s4_role_ticks s4p_entry_and_step1_rules
FILTER G3a view create_menu s4_refuge_name_refusals
FILTER G3b view create_menu s4_picker_type_gating s4_type_defaults s4_editor_field_refusals s4_days_encoding s4_unit_switch_empties_waits s4_path_summaries s4p_picker_parts s4p_editor_model s4_remove_person_removes_paths s4p_people_rows
FILTER G3c view create_menu s4_plane_bands_and_offers s4_eight_refuges_cap s4p_plane_card_parts
FILTER G4 view create_menu s4_seed_letters s4_seat_derivation s4_templates s4_shapes_file s4_request_fields s4_hot_cold_consent
FILTER G5 view create_menu s4_dominated_path_warning s4p_domination_phases s4_short_heir_wait_warning s4_creator_never_spends_warning s4_refuges_gate_order s4p_page_intros_and_statuses
FILTER G6 view create_menu s4p_seat_blocks s4p_key_fields_after_change s4p_keyless_path_call
FILTER G7 view create_menu s4_secondary_date_mint_refusal s4_mint_leads_step_four s4_what_mint_makes s4_minted_who_can_spend s4p_who_is_who s4p_mr_warnings_shown s4p_inherited_texts
FILTER G8 gui create_menu_behaviour s4_plane_on_screen s4_editor_on_screen s4p_people_on_screen s4p_seeds_on_screen s4p_mint_on_screen

The command for a group's RED and GREEN is `cargo nextest run --locked -p <refugium-view|mr-gui> --test <binary> -E 'test(=<name>) | test(=<name>) ...'`
over that group's names. RED expects `<n> tests run: 0 passed, <n> failed`; GREEN expects
`<n> tests run: <n> passed`; for the one-row group G3a nextest prints `1 test run:` (singular) in both. The whole file at the end: 42 view rows, 5 gui rows.

### G1: entry, rail, bar, intros, step 1 (spec S4-1, S4-2)

Tests that change, rewritten in G1's RED commit (RED = the rewritten assertion fails on the
unmodified code): view `create_round::create_step1_guided_presets` (four cards in Guided),
`create_step1_advanced_choices` (the fourth card after the `-tr` forms), `step1_preset_cards`
(the Build my own card's lines), `create_step1_change_clears_shown` and
`create_keys_cleared_on_step1_change` (an entry switch clears key fields; Preset to Build my own
with a pasted key, then back), `create_page_heads` (step 1's new shared intro); gui
`create_round_behaviour::create_step1_cards_on_screen` (four cards drawn, each a radio button)
and `create_step1_cards_per_row` (four cards wrap by the same rule). The stand-in wizard
(`WizardBridge`, `Route::CreateWizard`) gets no fourth card, so
`wizard_behaviour::picking_a_preset_selects_it_and_shows_its_own_notes` does not change. No
golden draws the Create round (the `SHOTS` lists of `src/screenshot.rs`, `src/wizard.rs` and
`src/dashboard.rs` open no `Route::CreateSetup`), so the goldens do not change. After GREEN G1,
`cargo nextest run --locked -p mr-gui --test screenshots -j 8` must give `3 tests run: 3 passed`
and `git status --short crates/mr-gui/tests/goldens` must list nothing. A golden failure or
any listed file is a STOP.
`create_round::create_texts_are_the_specs` (not `wizard_texts::spec_texts_are_verbatim`, which
never reads `PAGE_INTROS`) is not on S4-12's list but checks every `create::WALK2_SPEC` text
against SPEC_ui: the new `PAGE_INTROS[0]` must be in SPEC_ui in the same GREEN, and no new S4
constant is added to `WALK2_SPEC`, so G1's GREEN replaces SPEC_ui §8.3's
table row 1 intro with S4-1's text (S4-13 item 1, first half; the grep before is 1 hit of the old
text, after is 1 hit of the new), then runs `cargo nextest run --locked -p refugium-view -j 8 -E 'test(=create_texts_are_the_specs)'`,
which gives `1 test run: 1 passed`. The pointer line is G9's: G9's GREEN inserts, after SPEC_ui's
line `### 8.3 Create this round (draft 23, signet; node rules as draft 24)`, one blank line and the
line "The Build my own entry (step 1's fourth card) is specified in design/SPEC_w14s2_s4_create.md.",
and in the same commit runs `perl -pi -e 's{(design/SPEC_ui_refugium_wallet\.md:)(\d+)}{$1.($2 > 4291 ? $2 + 2 : $2)}ge' design/SPEC_w14s2_s4_create.md`
(4291 is that title's line; the 16 cites past it move by 2, anchors unchanged). Any GREEN that
moves a line a spec cite names (e.g. `crates/refugium-view/src/create/mod.rs:1006 "fn token"`)
re-points that cite in the same commit. Each such GREEN runs `scripts/s4-spec-gate.sh`, expecting
`failures 0`.

- `s4_build_my_own_card`. Setup: new model, Guided then Advanced. Expect: four cards, the fourth
  "Build my own" with the two body lines and no Details; Advanced puts it after the `-tr` forms;
  choosing it sets the entry; with a key typed, a switch to a preset clears every key field.
  RED: stub. Mutant: appends the card to the preset list so Guided shows it among the presets
  (card count or position wrong), or a switch that keeps key fields.
- `s4_rail_ten_steps`. Expect S4-2's ten titles and page titles, kicker "STEP III OF X" and
  spoken "Step 3 of 10", steps 7 to 10 disabled with today's reason. Mutant: reuses the nine-step
  preset rail ("OF IX").
- `s4_action_bar_texts`. Expect the four Continue texts and five Back texts. Mutant: the preset
  rail's titles.

### G2: people and roles (S4-3)

- `s4_people_gate_order`. Items 1 to 6 in order with 5's text; duplicates "Alice" twice and "Alice"
  and "alice" (the capitals text names the earlier then the later row title). Plan leg
  (architect s4-build-choices-1 Q2, owed-to-build): rows "Alice", "Bob", "bob", "alice" name
  "Bob" and "bob", with the notice under "bob" only. Mutant: case-sensitive compare (the
  "alice" case passes); items 5 and 6 swapped; pairs scanned by earlier row (names "Alice"
  and "alice").
- `s4_role_ticks`. Four checkboxes; Co-signer, Heir and Executor together on one row; no
  "Executor: <row title>" pill on the row's own heir card; title fallback of the first role.
  Mutant: the pill offered for the row itself.
- `s4p_entry_and_step1_rules` (S4-1 "Picking it makes the setup's entry", "keeps each entry's
  inputs separately", "Pick a shape for this setup first." while no card is chosen, no Details).
  Setup: choose a preset, change a slot table, switch to Build my own, add a person, switch back.
  Expect: each entry's inputs are as left; the reason text shows with no card. Mutant: one shared
  state (the person or the slot table leaks across).

### G3a: refuge containers (S4-4)

- `s4_refuge_name_refusals`. The five texts in order. Plan leg (E10): "a<U+0085>b" and "a\tb" give
  item 4; a name with an outer U+00A0 gives item 3 (not 4); "a<U+200B>b" and "a<U+2028>b" are
  accepted (that mr mints them is `s4_shapes_file`'s leg); a 41-character name gives item 2.
  Mutant: `trim_matches(' ')` only (outer NBSP slips through) or `char::is_ascii_control` (U+0085 slips).

### G3b: paths (S4-5)

- `s4_picker_type_gating`. Each pill's enable rule and reason; a chosen pill that becomes disabled
  is unchosen and Add is disabled (M2, Creator unticked). Plan legs: (s4-spec-r2-n3) the Creator
  ticked alone: Primary heir reason "<Creator> is the Creator, who cannot also be an heir: tick
  an heir instead, or add one at step 2." (E6); a non-Creator non-heir: "<row title> is not an
  heir: tick Heir for them at step 2.". Mutant: the chosen pill stays chosen.
- `s4_type_defaults`. Each type's defaults; majority for n = 1 to 6 is 1, 2, 2, 3, 3, 4. Mutant:
  ceil(n/2) (gives 1, 1, 2, 2, 3, 3); Decaying second phase 1 key.
- `s4_editor_field_refusals`. Each range, refusal, hint; 525,600 accepted and 525,601 refused; on
  a Secondary heir 65,534 refused with its text, empty refused; Secondary heir Not before box
  ticked and unticking does nothing, other types untick (s4-spec-r3-i1). Mutant: unticking
  allowed on a Secondary heir; range 65,535 for all types. Plan leg (architect s4-build-choices-2
  Q1, owed-to-build): "1,5", "13,14", ",26280", "26280,", "26,,280" and "2,6,2,8,0" are refused
  with the field's refusal, in Blocks and in Days; "26,280" and Not before "105,120" are accepted.
  Mutant: every comma stripped (the G3b parse).
- `s4_days_encoding`. d = 1, 91, 180, 388 give 4194473, 4209661, 4224679, 4259779. Mutant: floor
  or round instead of ceil (d = 1 gives 4194472; d = 91 gives 4209660).
- `s4_unit_switch_empties_waits`. The switch empties both waits, each refused until filled.
  Plan leg (architect s4-build-choices-2 Q3, proved by its mutant): choosing the Date pill empties
  Not before, refused until filled, and choosing Blocks again empties it too. Mutant: the switch
  converts the value; the pill switch keeps the field's text.
- `s4_path_summaries`. The four Vault examples verbatim, decaying and k-of-n forms. Plan leg
  (s4-spec-r3-i2): a Decaying multisig whose own wait is longer than the decay wait names the
  larger as `<w1>`. Plan leg (architect s4-build-choices-2 Q4, owed-to-build): a Primary heir
  with its wait emptied reads "Bob alone, any time"; a Decaying multisig switched to Days
  reads "... any time, then 1 of them after the wait", and with its wait 30 days and the decay
  wait empty, "... 30 days after each deposit, then 1 of them after the wait". Mutant: always
  the decay wait; `<w1>` from the wait alone when the decay wait refuses.
- `s4p_picker_parts` (S4-5 picker parts and hints, "Add this path" reason, Cancel, no tick or pill
  at open, info texts verbatim). Mutant: pre-ticks the Creator outside M2/M3.
- `s4p_editor_model` (editor parts in order, Keys steppers 1 to n and 2 to n then 1 to (first
  minus 1), lowering the first lowers the second, whole numbers with or without commas, Δ fixed,
  "To change who signs..." hint, Done, one editor open at a time). Mutant: stepper range 0 to n.
- `s4_remove_person_removes_paths`. Setup: paths added with the G3b editor. Expect notice text, singular and plural,
  and leaving Executor as a row's only role removes its paths. Plan legs: n = 0 shows nothing;
  two removals in a row stack their notices in order, all cleared at the next change at step 3
  (s4-spec-r3-i7); n = 1 on the executor-only text reads "was removed", n = 2 "were removed" (E9).
  Plan leg (architect s4-build-choices-2 Q6, proved by its mutant): a person on one path of a
  Vault and two of a Middle refuge added after it gives "..., from Middle, Vault.". Mutant:
  shows the notice for n = 0; "were" for n = 1; names in the order refuges were added, or one
  name per path. Plan leg (architect s4-build-choices-5 Q3, owed-to-build): in Advanced the Slot
  table pill (a change at step 3) clears the notices; Advanced to Guided, which sets a classic
  refuge to none, keeps them. Mutant: the pill keeps them; the switch clears them.
- `s4p_people_rows` (S4-3 page changes, A new Create starts with one Creator row, "Add a person"
  adds a row with no role, amber notices under rows for items 2, 4, 5, 6 (6 under the later row),
  a name change renames everywhere, any other role change keeps the paths). Mutant: a role change
  drops paths. Plan leg (architect s4-build-choices-8 Q1, owed-to-build): step 2's page texts as
  constants, `menu::BMO_PEOPLE_INSTRUCTION` "Add each person who will hold a key, starting with
  yourself. Tick their roles and type their name.", `menu::ROLES_LABEL` "Roles" and
  `menu::ADD_PERSON` "Add a person", each asserted verbatim. RED: `error[E0425]: cannot find
  value `BMO_PEOPLE_INSTRUCTION` in module `refugium_view::create::menu`` (and the other two).
  Mutant: a constant holding today's text (`PEOPLE_INSTRUCTION`, "Role", "Add a participant").

### G3c: bands, offers, cap

- `s4_plane_bands_and_offers`. Band captions, axis lines, offers; M2 and M3 open the picker with
  the Creator ticked and Multisig chosen; M3's Multisig gets 13,140 blocks; Cancel on that picker
  removes the offer's refuge. Plan leg (architect s4-build-choices-2 Q5): with M2's picker open,
  opening the picker in another refuge removes M2's refuge and opens there with nothing ticked;
  opening it again in the refuge it is open in keeps its ticks and pill. Mutant: Cancel leaves
  an empty refuge; opening elsewhere leaves the offer's refuge; reopening resets the ticks.
  Plan leg (architect s4-build-choices-3 Q5, owed-to-build): with M2's picker open, pressing M3
  removes M2's refuge and opens M3's picker with the Creator ticked (one refuge more, not two);
  with a plain picker open, pressing M2 keeps that picker's refuge; pressing Everyday with M2's
  picker open adds its refuge and path and leaves M2's picker open. Mutant: an offer replaces the
  picker without its Cancel.
- `s4_eight_refuges_cap`. The ninth refused with its reason once under the first band. Mutant:
  cap of 9 or the reason shown per offer.
- `s4p_plane_card_parts` (S4-4 refuge card parts in order, "Add the first spending path"/"Add a
  spending path", "Remove refuge" spoken "Remove <refuge name>", W22 once, plane order, default
  names). Plan leg (s4-spec-r3-i6, owed-to-build): the default is the first of "<band>", "<band> 2",
  "<band> 3" no refuge is named; with Vault, Vault 2, Vault 3 and then Vault 2 removed, the next
  add is "Vault 2", not "Vault 4". Mutant: a counter of refuges ever added. Plan leg (architect
  s4-build-choices-3 Q4, owed-to-build): removing a refuge with the editor open on one of its
  paths closes the editor, and with the picker open in another refuge keeps that picker; removing
  the refuge the picker is open in closes it. Mutant: removal leaves the editor open; removal
  closes every picker.

### G4: derivation (S4-7 seeds, S4-8)

- `s4_seed_letters`. Seed order, default letters, taken letter disabled with its reason, the help.
  Plan leg (s4-spec-r3-i3): a seed that has a letter keeps it when others appear; a new seed takes
  the first free letter from A. Mutant: the default of the seed's index.
- `s4_seat_derivation`. B,F,G,P for the Vault; a seed shared across refuges is one seat; a second
  seat within one refuge. Mutant: a new seat per path.
- `s4_templates`. The Vault template at tip 324,700; decaying with two timers; each lock form.
  Mutant: Δ or the tip added wrongly (`after(429820)`).
- `s4_shapes_file`. Block text, delta lines per lock kind, classic. Plan leg (E10, from
  `s4_refuge_name_refusals`): refuges named "a<U+200B>b" and "a<U+2028>b" each mint through
  `api::create` (mr accepts both names). Mutant: both deltas always. Plan leg (architect
  s4-build-choices-4 Q3, owed-to-build): a classic refuge, after Advanced to Guided and back,
  writes `slots none` and its pill reads none (the switch clearing a Minted card is
  `s4p_inherited_texts`'s leg, architect s4-build-choices-5 Q1). Mutant: the classic value kept.
- `s4_request_fields`. As S4-12. Plan legs: (E3) a Creator with main letter P and emergency
  letter F gives `creator=creator:P,F`; (E4) a Creator whose only path is an Emergency key gives
  `creator=creator:F`. Mutant: sorted letters; the main letter always listed.
- `s4_hot_cold_consent`. As S4-12 with the grid, run against `api::create` with the consent (the
  seeds named by mr's warning lines equal the seeds in the tick label). Plan leg
  (s4-spec-r3-i5): the label with two or more seeds uses "can each spend alone ... and each is
  also one key of a multisig." Mutant: "no lock" only (the 2,016 and 15-day cases fail).

### G5: warnings and gate (S4-6)

- `s4_dominated_path_warning`. As S4-12. Mutant: decided by people not seeds (the emergency-seed
  non-case fails); both of two equal paths warned.
- `s4p_domination_phases` (S4-6 Warning A's phase rules: a Decaying multisig has two phases, w is
  the larger of the wait and the decay wait, units must match, Not before kinds must match; the
  warning names the lowest dominating path). Mutant: compares days against blocks.
- `s4_short_heir_wait_warning`. 13,139 warns, 13,140 does not, 90 days warns (91 does not). Plan
  legs: the three "lets an Heir spend alone" forms; one warning per (heir, path) in step 2 order;
  a path with a Not before has none. Mutant: `<=` 13,140. Plan legs (architect
  s4-build-choices-4 Q3, owed-to-build): a 1-day wait reads "1 day after each deposit"; a refuge
  with a Warning A and a Warning B lists A's first. Mutant: "1 days"; B before A.
- `s4_creator_never_spends_warning`. Shown for a refuge whose paths all lack the Creator, not when
  an Emergency key path has them; Continue stays enabled. Plan leg (architect s4-build-choices-3
  Q2, owed-to-build): the warned refuge's parts are Name, Paths, Warnings, the add button and
  Remove, in that order; a refuge with no warning has no Warnings part. Mutant: Warnings after
  the add button.
- `s4_refuges_gate_order`. As S4-12. Plan legs: (E7) a path with a refusing wait and a refusing
  Not before reports the wait; (E11) item 9 for the Creator row has no "or remove them at step 2";
  (s4-spec-r2-n3) item 5's Creator variant text; (s4-spec-r3-i8) item 7 names the first such heir
  in step 2 order when two heirs can spend alone; item 12 agrees with `api::create` over n = 2 to
  12 at every k0 and k1 (the check is the exact text "more than 4,096 spending paths") and for two
  Decaying multisigs in one refuge; item 11 not for slot tables none against classic; (erratum
  S4-E1) item 13 with n = 33 for row S4-M22's refuge (one refuge, the seven people in step 2 order
  on Multisig paths of 7, 7, 7, 7 and 5 people, built at step 3), shown at the top of the plane,
  and not for row S4-M22b's (the last path of 4 people, 32 seats), nor for two refuges each with
  row S4-M22b's first four paths, the second with path 2's wait 4,321 blocks (28 seats on the
  card, as a seed fills one seat across refuges). Mutant: item 12 never fires; item 10 off by one (16
  seeds refused); item 13 at `>= 32` seats; item 13 counting seats per refuge and adding them (56).
  Plan legs (architect s4-build-choices-4 Q1): the item 12 oracle passes one key record per seat
  (the i-th seed in order of first appearance is wallet i mod 7) and fails the row on any refusal
  but the path line, "equal master fingerprints need one letter" or "alone spends after"; item 12
  for Decaying multisigs (8, 7, 1) and (7, 7, 1) of 8 people in one refuge (15 seats) and not for
  two (7, 7, 1) of 7 people (14 seats); item 12 for (8, 8, 1) with a Blocks after Mint Not before
  of 100 and not for (8, 7, 1) with it, each against `api::create` at the tip. Mutant: item 12
  checks each path alone. Plan leg (architect s4-build-choices-5 Q3, owed-to-build): the model
  says where each item shows (S4-6): items 9, 10, 11 and 13 at the top of the plane, items 2 to 8
  and 12 under the refuge or path they name; item 11 at the top although it names a refuge.
  Mutant: placement read from the item's refuge (item 11 under its refuge). Plan leg (architect
  s4-build-choices-6 Q1): with no refuge, item 1 names no refuge or path, is the bar's reason
  and is not at the top (it shows only in the bar). Mutant (proved by it): item 1 at the top.
- `s4p_page_intros_and_statuses` (S4-2 intros, Step 5's "steps 1 to 4", step 4 no gate, statuses).
  Expect step 2 and 3 intro texts verbatim; step 5 intro reads "steps 1 to 4"; rail statuses:
  step 1 done with a card, step 2 done while the people gate passes, step 3 while the refuges gate
  passes. Mutant: statuses one step off.

### G6: step 4 page (S4-7)

- `s4p_seat_blocks`. First line "<seat name> · seed <L> · <holder>", "<seed title>, key <m>", the
  Spends line "Signs: <refuge> path <j>, ...". Mutant: seat numbered globally.
- `s4p_key_fields_after_change`. Kept while index, seed and letter are the same; cleared with
  today's text otherwise; adding or removing a person clears every field. Mutant: clears on a
  name change.
- `s4p_keyless_path_call`. The request of S4-8 with no keys returns code 1 and "mr: create needs a
  key for every seat: ..." naming every seat's path (mr row S4-M12), through `RealApi`. Mutant:
  sends the preset request.

### G7: step 5 (S4-9)

- `s4_secondary_date_mint_refusal`. Fixture (this row only): the clock is 1,788,264,000
  (2026-09-01 12:00:00 UTC), so step 3's Secondary heir Date field takes dates from 2027-12-02;
  one refuge "Vault": path 1 the Creator alone, path 2 a Secondary heir path for heir1 with Date
  2028-01-01, which step 3 accepts and S4-8 writes `after(1830297600)`; keys from the support
  records. Mint runs with the `Recorder` style fake at tip height 324,700, the node's
  `getblockchaininfo` `time` equal to the clock (check 7) and its `mediantime` (the tip's time)
  one of: 1,790,976,600 (39,321,000 s before the date): accepted, the fake gets one `create`
  call; 1,790,976,601 (39,320,999 s): refused before the call (the fake gets none) with "Spending
  path 2 of Vault: its date must be at least 455 days after the current block's time. Pick a
  later date at step 3."; 1,790,982,600 (39,315,000 s): refused the same way. Mutant: 455 x
  86,400 = 39,312,000 s (accepts 1,790,982,600); `>` for `>=` (refuses 1,790,976,600).
- `s4_mint_leads_step_four`. Rows 1 to 3's leads, each with "Correct it at step 4, then press Mint
  again."; a row 4 or 5 line gets §4.1.1's reason. Plan leg (E5): row 2's lead ends with the E5
  sentence before the correction. Mutant: "step 3" in row 1.
- `s4_what_mint_makes`. As S4-12 (s4-spec-r3-i9). Mutant: the preset's title or "3 kits".
- `s4_minted_who_can_spend`. As S4-12, from mr's output for row S4-M01. Mutant: re-words mr's line.
  Plan leg (architect s4-build-choices-7 Q1, owed-to-build, GREEN on arrival): a Vault with
  Alice alone, then 1 of Alice and Carol with Not before 70000, 1 of Alice and Bob with 70000,
  1 of Alice and Carol with 71000, minted by mr: exactly two W84 sentences, Bob's then Carol's.
  Mutant (proved by it): one sentence per path and heir, in path order (Carol, Bob, Carol).
  Plan leg (architect s4-build-choices-12 Q1, owed-to-build; FOLLOWUPS
  `s4-build-choices12-code`): the same Minted example's `step5()` (step 6's kit cards) has the
  titles ["Alice's kit", "Bob's kit", "Carol's kit"] and the total "Plates to engrave: 15".
  RED at af2415c (architect scratch run): `["Creator's kit", "Kit", "Kit"]`, since the titles
  come from the preset's rows (a preset row named "Ann" before Build my own is chosen gives
  "Ann's kit"). Fix: for Build my own, `KitContext.titles` pairs each person's role token
  (`menu::derive::token`) with their row title, as `bmo_who_is_who` does. Mutant: only the
  creator's token paired (`["Alice's kit", "Kit", "Kit"]`).
- `s4p_who_is_who` (S4-9 "In mr's lines: ..." line, example for the Vault). Mutant: names instead
  of tokens.
- `s4p_mr_warnings_shown` (Warning C and the closing S4-9 paragraph: mr's warnings, including the
  W-LOUD line from row S4-M16 and the alone line from row S4-M10, show above the fold verbatim).
  Mutant: drops mr warnings for this entry. GREEN on arrival (`take_result` already showed mr's
  `warning: ` lines for every entry), so the row is proved by that mutant, not by a RED
  (architect s4-build-choices-7 Q2): the W-LOUD line is S4-M16's line in full, once among the
  card's warnings and a line of mr's panel; no assert compares `menu::mint::warnings` with the
  card, whose lines it gives.
- `s4p_inherited_texts` (s4-spec-r3-i4). The cleared-keys notice says "at step 4" in both texts
  and shows at steps 1, 2, 3 until step 4 opens; Mint's gate reason "Mint waits for your answer
  about other cards (step 4)."; a change at steps 1 to 4 clears a Minted card, one at steps 1 to 3
  also a code 1 or 2 result (S4-7). Mutant: "step 3" left in either text. Plan leg (architect s4-build-choices-5 Q1,
  owed-to-build): in Advanced, a Build my own card with a classic refuge, Minted through a fake
  `CreateApi`; Advanced to Guided leaves no Minted card and step 5's rail status Attention
  (Check and mint; architect s4-build-choices-7 Q1), a key field edit keeps a code 1 result, and
  the same switch after a code 1 result leaves no result; the same card with no classic refuge
  stays Minted after the switch. Mutant (proved by it): `set_level` without its `changed(true)`;
  `set_level` calling `changed(true)` always. Plan leg (architect s4-build-choices-6 Q2,
  owed-to-build, RED at f110193): the example with every key filled, Carol's seed given a new
  letter (the notice names "Carol's seed"), then Carol's path removed (3 seats): no notice.
  Mutant: the notice keeps a seat no longer on the card (it reads "key record of  at").

### G8: mr-gui pages (S4-4, S4-5 drawn)

- `s4_plane_on_screen`, `s4_editor_on_screen` as S4-12. `s4p_people_on_screen`,
  `s4p_seeds_on_screen`, `s4p_mint_on_screen`: the step's page draws what the model returns (row
  checkboxes and notices; seed blocks and letter pills; refuge names and rows in the summary). All
  use the Slint testing backend as `create_round_behaviour` does. Mutant: a property left unbound
  (the text is empty).
- Twin rule (architect s4-build-choices-8 Q1): each row feeds its plain `CreateModel` exactly the
  calls the screen gets, in the same order, and `all_shown` fails on an empty expected text
  (`has_label(app, "")` is true on any screen). A button with a spoken name is found by that name
  (`QuietButton`'s Text has `accessible-role: none`, so its visible text is no label).
- `s4p_people_on_screen` (architect s4-build-choices-8 Q1): step 2 draws `menu::BMO_INTRO_2`,
  `menu::BMO_PEOPLE_INSTRUCTION`, `menu::ROLES_LABEL` and `menu::ADD_PERSON`, and neither
  `PEOPLE_INSTRUCTION` nor `ADD_PARTICIPANT`. After `add-person` alone: the row title "New
  participant" and its notice "Pick a role for New participant." are drawn and `bar-reason` is
  that reason; each `Role::ALL` label has two checkboxes (two rows). After the new row's Heir box
  (the second checkbox labelled "Heir", top to bottom) is pressed by its default action, so the
  page itself sends `tick-role(id, 2, true)` (role 0 to 3 in `Role::ALL` order): "Heir 1" and
  "How this heir's card is kept" are drawn, `bar-reason` is "", and the Heir boxes read
  [unchecked, checked]. RED:
  `the screen does not show "Add each person who will hold a key, starting with yourself. Tick
  their roles and type their name."`. Mutants: `add-person` ticking Heir; today's instruction.
  Page legs (architect s4-build-choices-9 Q2, owed-to-build): every press is made on the
  screen's own control by its accessible default action, never by invoking a bridge callback
  ("Add a person" by its label too). Then the row's "Open" pill (`person_heir_pills`,
  `HeirCard::Open`): selected, and `OPEN_LINE` drawn; "Dana" set on the row's Name field (the
  second `TextInput` labelled "Name"): title "Dana" drawn, "Heir 1" not; "Remove Dana" pressed:
  "Dana" gone, one Heir box left, `bar-reason` the twin's gate reason (or ""). GREEN on the WIP
  page once `tick-role` is wired (architect scratch run: the row passed). Mutants, each seen
  failing this row: the box sending role `i + 1`; Name's `edited` unwired; the heir pill's
  `picked` unwired; "Remove" unwired; "Add a person" unwired.
- `s4_editor_on_screen` (architect s4-build-choices-8 Q1): each part's label from S4-5 (People:
  the model's people line; Keys: "Keys needed", or for a Decaying multisig "Keys needed at first"
  then "Keys needed after the wait"; "Waits counted in"; "Wait before fewer keys are needed";
  "Wait after each deposit"; "Not before"), each drawn below the one before, for Everyday's path
  (with `EDITOR_PEOPLE_HINT` and "Done") and for a Secondary heir path added through the Vault's
  "Add a refuge here", "Add the first spending path", the Heir's box, the "Secondary heir" pill
  and "Add this path": `NB_LOCKED_HINT` drawn and the "Not before" checkbox checked, disabled and
  still checked after its default action. RED: `the screen does not show "People: Creator"`. The
  not-allowed cursor is not read (the testing backend has no cursor getter). Mutants: two parts
  swapped; the box enabled.
- Plane legs (architect s4-build-choices-11 Q1, Q2, owed-to-build; FOLLOWUPS
  `s4-build-choices11-code`). Focus: a helper Tabs until the one visible focus ring
  (`common::focus_rings`) encloses the `TextInput` labelled with the field's label, presses "1"
  then "2" (`common::press`), and asserts the field's accessible value is "12" with the message
  `typing in "<label>" lost the focus`. Tab focus selects the field's text, so "12" replaces it;
  the twin gets the two texts the field sends, "1" then "12". `s4_plane_on_screen` runs it on
  "Refuge name" after Everyday's press (twin `set_refuge_name(r, ..)`); `s4_editor_on_screen`
  on Everyday's open editor after its `in_order` check, once its "Wait after each deposit"
  checkbox is pressed by its default action (twin `set_wait_on(p, true)`; Everyday has no
  wait), on "Wait after each deposit (number)" (twin `set_field(p, Field::Wait, ..)`). RED at
  2847b5d (architect scratch run): the value is "1" on both fields and the ring is gone after the
  first key. Fix: the bands reach the page as one `VecModel` the controller holds, set once at
  install as `people` is, and synced by a `sync_bands` as `sync_people` syncs step 2's rows:
  bands by index (offers kept), refuges by id (paths, warnings and the picker's people and kinds
  kept), paths by id (parts kept), parts by kind and id (pills kept). Mutants, each seen failing
  in the architect's scratch run: the refuges not kept (both fields "1"); the parts not kept
  (the wait field "1").
  Info buttons (S4-5 "The types"): in the picker opened from the Vault's "Add the first spending
  path" with Heir 1 ticked, before the "Secondary heir" pill is pressed: "About <label>" shown
  for each `PathKind::ALL` label (RED: `the screen does not show "About Primary heir"`), and
  none of the five `PathKind::info()` texts; "About Secondary heir" pressed: its info text shown
  and the other four not; "About Multisig": its text, and Secondary heir's not; "About Emergency
  key" (its pill disabled): its text; pressed again: none of the five. The text comes from a
  `CrPickKind.info` set from `PathKind::info()`; which one shows is `MenuPicker`'s own state, so
  it closes with the picker. Mutants: the text of kind `k + 1`; a press that leaves the other
  text shown; the button disabled with its pill. Then, with "About Emergency key" open, its
  text is IBM Plex Sans 15 px (S4-5 "Info texts", body role; read by `common::text_items`) and
  its top is above the top of "Tick at least two people." (Decaying multisig's reason): the text
  stands directly under the pill row (architect s4-build-choices-13 Q1, owed-to-build; FOLLOWUPS
  `s4-build-choices13-code`). RED at 8c77f40 (architect scratch run):
  `left: (Some("IBM Plex Mono"), Some(14.0))`; with the face alone set,
  `the info text (1709) is below a pill's reason (1682)`. Fix: the info text sets
  `font-family: Theme.body` and `font-size: Theme.body-size`, in its own `for` over the kinds,
  above the reasons' `for`. Mutants: the face unset; the info text back in the reasons' `for`.
  Field label: once the Secondary heir path's "Date (UTC)" pill is pressed (twin
  `set_nb_mode(s, NbMode::Date)`), "Not before (date)" is shown and "Not before (number)" is
  not. The label comes from a `CrEdPart.field-label` set in `editor_parts`: "<label> (number)",
  or "Not before (date)" under Date (UTC). Mutant: "(number)" kept under Date (UTC).
- `s4p_seeds_on_screen` (architect s4-build-choices-9 Q1): two seeds, built on the screen as
  `s4_editor_on_screen` builds its Secondary heir path (Heir 1 added and its Heir box pressed at
  step 2; Everyday by `press-offer(0)`; the Vault's Secondary heir path for Heir 1 through the
  picker), so `build_seeds` is ["Creator's seed", "Heir 1's seed"] at A and B. Step 4 then
  draws, checked by one helper: each seed title, top to bottom in seed order; "Letter" and the
  help `LETTER_HELP` once per seed; "Show the letter table" exactly once, below the first title
  and above the second; for each of A to P, one pill per seed (role tab, label the letter alone,
  top to bottom in seed order), selected exactly when it is that seed's letter, enabled exactly
  when `seed_letter_refusal` is `None`, its accessible description that refusal (or "");
  each `seat_blocks` line, Spends line and `key_spoken` (not `KEY_RECORD_LABEL`: the
  `GuardedField` label Text has `accessible-role: none`, so the field is found by its spoken
  name). Then the second "C" pill is pressed by its default action, the twin gets
  `set_seed_letter(seed 2, 'C')`, and the helper passes again (the first block's C disabled,
  "C is Heir 1's seed's letter."; the seat line "Heir 1's seed · seed C · Heir 1"). The step 5
  first-word check is dropped from this row (`s4p_mint_on_screen` reads step 5). RED on
  bfb7971 plus `tick-role`: `no element 2 labelled "Add a refuge here"` (the plane page is not
  built). Mutants: the pill sending seed 1 whatever its block; `chosen` unbound; a disabled
  pill's reason not passed; the disclosure drawn in every block.
- Bridge convention (architect s4-build-choices-9 Q2): Build my own's callbacks keep the
  builder's forms, `remove-person(int)`, `set-person-name(int, string)`,
  `set-person-heir-card(int, string)` ("sealed", "open", "executor:<row id>"),
  `set-seed-letter(int, string)` (seed k from 1 in `build_seeds` order, a letter "A" to "P";
  any other k or text changes nothing), and `bmo`. `toggle-person-role(int, string)` is the
  same action as choices-8's `tick-role(int, int, bool)` and is replaced by it, not kept beside
  it: the box sends its row's id, its index in `Role::ALL` and `!selected`; a role index
  outside 0 to 3 changes nothing. Step 2's texts reach the page as bridge properties set from
  the menu consts, as `people-instruction` and `add-person-label` are: `roles-label` from
  `menu::ROLES_LABEL` (architect s4-build-choices-10 Q1). Step 3's callbacks keep the
  builder's forms (architect s4-build-choices-11 Q2): rows by their ids, offers, bands and kinds
  by their index in `Offer::ALL`, `Band::ALL` and `PathKind::ALL`, `open-path-editor(k, j)` from
  1; a coded int outside its range changes nothing (`set-path-keys`' 0 at first or 1 after the
  wait, `set-path-unit`'s 0 blocks or 1 days, `set-nb-mode`'s 0 blocks or 1 date,
  `set-path-field`'s 0 to 2). Its texts reach the page as bridge properties: `axis-above`, `axis-below` and
  `w22-warning` from the menu consts, `cap-reason` and `plane-notices` from the model. The Keys
  stepper is a "−" and a "+" quiet button spoken "Fewer keys" and "More keys"; the path rows'
  "Edit" and "Remove" have no spoken name (FOLLOWUPS `s4-build-choices11-a11y`).
- `s4_plane_on_screen`: "Remove refuge" is found by its spoken name, `remove_refuge_spoken`
  ("Remove Everyday"), not by "Remove refuge" (architect s4-build-choices-8 Q1).

## Coverage map

`design/PLAN_w14s2_s4-coverage.tsv`: one line per spec unit of S4-1 to S4-10 (a bullet, numbered
item, table row or paragraph): start line, end line, a quote that occurs on the start line, the
row (or `NOT:<owner>`). The gate checks every unit has a line, every quote occurs, every row is in
the row index or is `existing:` followed by a name from S4-12's existing-tests table. Every
S4-12 test (new and existing) is in this plan's index or the G1 list; the gate checks the sets are
equal. Not this plan's: S4-9 "The reminder" (S3 owns it); S4-10 §5.4 and §10.2 (no change: the
preset rows stay green).

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| Follow-up | Closed by |
|---|---|
| s4-spec-r3-i1 | GREEN G3b (`s4_editor_field_refusals`) |
| s4-spec-r3-i2 | GREEN G3b (`s4_path_summaries`) |
| s4-spec-r3-i3 | GREEN G4 (`s4_seed_letters`) |
| s4-spec-r3-i4 | GREEN G7 (`s4p_inherited_texts`) |
| s4-spec-r3-i5 | GREEN G4 (`s4_hot_cold_consent`) |
| s4-spec-r3-i6 | GREEN G3c (`s4p_plane_card_parts`) |
| s4-spec-r3-i7 | GREEN G3b (`s4_remove_person_removes_paths`) |
| s4-spec-r3-i8 | GREEN G5 (`s4_refuges_gate_order`) |
| s4-spec-r3-i9 | GREEN G7 (`s4_what_mint_makes`) |
| s4-spec-r4-i1 | GREEN G4 (`s4_hot_cold_consent`) |
| s4-spec-r4-i2 | GREEN G5 (`s4_refuges_gate_order`, row S4-M20) |
| s4-spec-r4-i3 | GREEN G5 (`s4_refuges_gate_order`, row S4-M21) |
| s4-build-spec-ui-8-3 (S4-13 item 1) | G1 GREEN (row 1 intro) and G9 (pointer line) |
| s4-build-pin-bump (S4-13 item 2) | S0 commit, then the spec gate re-run in S1 and G9 |
| s4-build-toolkit-manual-none (S4-13 item 3) | G9: the gate's manual grep, no manual change |

The last three lines are added to `design/FOLLOWUPS.md` by this plan (status owed-to-build). Each
closing GREEN sets `Status: closed (GREEN <id>)` on its lines.

## Gates

`scripts/plan-w14s2-s4-gate.sh` (header lists its environment). Run it from the worktree root inside
the devShell (cargo-deny and MinGW-w64 come only from it):
`nix develop .# -c env PLAN=design/PLAN_w14s2_s4.md SPEC=design/SPEC_w14s2_s4_create.md COV=design/PLAN_w14s2_s4-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-w14s2-s4-gate.sh <mode>`
(the script names no docs file itself, so `ci/code-docs-check.sh` is not tripped by it).
Shown RED on this plan's head (pin d954848b, nothing built): `build` in that form gives
12 failures (the pin; every FILTER lists 0 of its rows; the support records file is missing)
while `static` gives 0.
`red <group>` (the group's rows exist and all fail), `green` (everything, below). Parts:

1. Plan checks (`scripts/plan-w14s2-s4-check.py`): row index equals S4-12's new tests plus the
   `s4p_` rows, no row twice; the 8 existing tests equal S4-12's table; FILTER counts; the
   coverage map is complete; every `s4-spec-*` follow-up has a disposition here; the three
   `s4-build-*` lines exist; the E1 to E11 old and new texts (before S1: old present; after: new
   present once, old gone); the mutant models on the numeric rows.
2. The spec gate: `scripts/s4-spec-gate.sh` and its `--self-test`, against the installed `mr`
   (which must be 93643997 or later).
3. Red proofs: the checker on broken copies (a deleted coverage line, a wrong row name, a bad
   quote, a removed disposition) each exits 1 with its failure line; the records check passes 84
   records derived with `mnemonic convert` and fails them with one record changed or one deleted.
4. Build state: `Cargo.lock` mr-codec is 93643997 or a descendant; `cargo nextest list -T human`
   for each FILTER gives its count (the count is shown on the built `create_round` binary: 2 of 2
   existing names, and 1 when one name is missing); the support records equal `mnemonic convert`;
   the manual grep.
5. Run (green mode): each group's filter passes, 42 and 5; the 8 existing tests pass; full CI as
   RULES "Builds and tests" says: `cargo fmt --all --check`; `cargo nextest run --locked
   --workspace --all-targets --no-fail-fast -j 8`; `cargo test --locked --workspace --doc`;
   `cargo clippy --locked --workspace --all-targets -- -D warnings` and with `--target
   x86_64-pc-windows-gnu`; the policy job's `scripts/deny.sh --self-test`, `scripts/codec-check.sh`
   and `--self-test`, `scripts/check-unwrap-deny.sh`, `ci/run-decision-test.sh`,
   `ci/code-docs-check.sh`; the mutation self-tests are those `--self-test` runs plus the spec
   gate's `--self-test`.

**Does not cover:** whether a row's expected text is what the spec means beyond the quoted
texts; screen layout, wording as drawn, spoken text and styling (only the build's reviewer; no
golden draws the Create round); the xvfb job and the real-window tests (`scripts/xvfb-tests.sh` needs Xvfb; run on
CI), the regtest job and the Windows job (CI on the head); the planted-mutant runs at each GREEN
(the report lists them; the gate shows only the numeric models); the parked follow-ups; the
Preset flow beyond the existing tests.
