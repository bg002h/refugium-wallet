# PLAN: Preset multi-role rows (slim)

**What this is.** The build plan for `design/SPEC_preset_multi_role.md` (closed at r3, 0C/0I/3M/1N).
It is a **slim plan**: the spec holds every decision, text, refusal and case; this plan holds order,
rows, gates, commit shapes and the names the implementer would otherwise choose. Where plan and spec
disagree the spec wins and the plan is the defect. Any point neither decides is a STOP (list below).

**Base assumption.** The build starts after the S5 build has merged to main (S5: Build my own step 4,
`design/PLAN_w14s2_s5.md`). The build branches from that main. It starts after the S6 build too, or
runs G6 last (see "Phases"). Slint 1.18.1, Rust 1.92.0. mr-codec's pin does not change; the installed
`mr` is `mr 0.1.0-alpha.1 (93643997)`. Machine-checked at plan time: `scripts/preset-spec-gate.sh` and
its `--self-test` pass on this branch (the gate script's static mode runs both).

**Who builds it.** One implementer, one git worktree under /scratch/cache (never /tmp), test first: each group's RED commit
(tests seen to fail), then its GREEN commit. Follow `coordinator/RULES.md` and "Implementer protocol".

**What the build changes** (and nothing else): `crates/refugium-view` (`create/mod.rs`'s Preset rows,
gate, notices, request and summary, and G6's kit notes key; `create/kits.rs`'s `notes_disclosure`, G6;
`create/texts.rs`; `create/summary.rs`; `create/run.rs`;
`create/menu/{path,checks,mod}.rs` for the PM-13 texts), `crates/mr-gui` (`src/create_round.rs`'s
`rows()`, `install` and the callbacks; `ui/round/create.slint`'s `CrRow`; the replaced callbacks' calls
in `tests/{create_round_behaviour,round_screens,node_screen,w38_xvfb}.rs` and `tests/common/mod.rs`'s
`role_index`, G7; `ui/round/create.slint`'s `toggle-kit-notes` callback and the kit card's notes
button, `src/create_round.rs`'s handler, `notes_open` and `disclosure()`, and the calls in
`tests/{create_menu_behaviour,round_screens}.rs`, G6), this repo's `design/`
(`SPEC_ui_refugium_wallet.md` §8.3 additive block, `SPEC_preset_multi_role.md` edit E1 and cite
re-points, `FIX_w14s2_s4_close.md`, `FOLLOWUPS.md`) and `scripts/s4-spec-gate.sh` (one message).
**Not touched:** mnemonic-refugium (mr, mr-codec), the toolkit manual (spec PM-12 item 3: no `mr` or
`md-cli` flag or printed text changes), the S6 kit step's texts, `.github/` (this plan's own PR lists
the plan files in the CI path filters; the build's PR edits no `ci/` or `.github/`).

## Files S5 changes that Preset steps also touch (names, so the merge is planned)

S5's build changes (diff stat against main): `crates/refugium-view/src/create/mod.rs`, `create/run.rs`,
`create/menu/{checks,consent,derive,mod,seeds}.rs`, new `create/menu/seedpage.rs`,
`crates/refugium-view/tests/create_menu.rs`, `crates/mr-gui/src/create_round.rs`,
`crates/mr-gui/ui/round/create.slint`, `crates/mr-gui/tests/create_menu_behaviour.rs`,
`design/SPEC_ui_refugium_wallet.md`, `design/SPEC_w14s2_s4_create.md`, `design/SPEC_w14s2_s5_seeds.md`,
`design/FOLLOWUPS.md`. Preset steps that touch the same files:

- G0: `SPEC_w14s2_s4_create.md` and `SPEC_ui_refugium_wallet.md` (the spec's cites point into both; S5
  shifts their lines, so G0 re-points).
- G1: `SPEC_ui_refugium_wallet.md` (additive block; S5 edited it by two lines), `crates/mr-gui/ui/round/create.slint` (the step 2 instruction literal, plan r3 I-1).
- G2: `create/run.rs`, `create/menu/checks.rs`, `create/menu/mod.rs`, `create/mod.rs`, `tests/create_menu.rs`.
- G3, G4, G5: `create/mod.rs`; G3 also `mr-gui/src/create_round.rs` only through the compile-forced
  callers (G7 owns the bridge).
- G7: `mr-gui/src/create_round.rs`, `ui/round/create.slint` (and mr-gui tests S5 does not touch).
- G8: `FOLLOWUPS.md`.

S6 (kits, plan `plan/w14s2-s6`) changes `create/kits.rs`, `texts.rs`, `menu/mod.rs`, `create/mod.rs`,
`create_round.rs` and `create.slint`, and adds `KIT_TITLE_WITH_ROLE`. G6 needs that constant on main.

## STOP and report (do not choose) when

- A test other than those named in the CHANGE lines fails at a GREEN.
- A spoken text, an exit code or an order the spec lacks is needed.
- `unimplemented!()` stubs cannot be written because a new item's signature is not in "Names".
- The S6 `KIT_TITLE_WITH_ROLE` is not on main when G6 is due (schedule G6 last; do not copy the text).

**Decisions the plan makes (not STOPs; the controller may overrule, only the named group changes).**

- **D-1 SPEC_ui is additive** (confirmed by architect-preset-plan-stops). PM-12 item 1 says SPEC_ui §8.3 "takes" PE-1..PE-7's texts. The spec's own
  cites quote the old SPEC_ui sentences (lines 4486, 4515-4516, 4526-4527, 4543-4545, 4588-4608, 4616,
  4768-4769, 4807, 5044, 5141) as what is replaced, and `preset-spec-gate.sh` checks that those lines
  still hold the old text. Replacing them would turn the spec gate red. So G1 adds **one new block**
  just before `### 8.4` (the §8.4 heading is at line 5184 today), headed "Preset multi-role rows",
  carrying the pointer sentence, PE-1 to PE-7 as rules, PT-1 to PT-6 and AT-ITEM4 as text blocks, and
  edits no old line **except** edit the mr quote at both places: at line 4546, replace `the executor names no helper role (the run declares no helper role)" (run at mr 922027fe)` by `the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" (run at mr 93643997)`; and at lines 766-767 replace `role (the run declares no helper role)", run at mr 922027fe)` by `role and no executor role without letters (the run declares no helper role and no executor role without letters)", run at mr 93643997)`. Insert no line (line numbers as on 3c8c1609; after G0's re-point find them by the quoted text) (r3 N-1, plan r3 I-2; the spec gate does not cite those lines). The old
  sentences stay as history under the block's first line "These supersede the sentences they name."
  If the controller rules replacement instead, only G1's block and the spec's cites change.
- **D-2 API names** (the spec leaves them to the plan, PM-10): see "Names".
- **D-3 Group order** puts the independent S4 Minors (G2) before the model (G3), the texts (G1) first.

## Phases and step order

Each group is a RED commit (`RED <group>: <title>`) then a GREEN commit (`GREEN <group>: <title>`);
G0 and G8 are single commits (text edits, no rows). One PR; the GREEN commits are the closing commits.

| Group | Title | Closes / spec |
|---|---|---|
| G0 | base, cite re-points, spec edit E1 | PM-0; `preset-spec-r1-m4-single-role-exceptions` |
| G1 | texts PT-1 to PT-6 and the SPEC_ui block | PM-12 1; PM-11; `preset-spec-ui-texts` |
| G2 | the S4 spec Minors' code (Build my own) | PM-13 A1, A2, A4, A7, A11, A12; PM-12 7 |
| G3 | Preset rows: roles, sets, titles, tokens, preset change | PM-1, PM-2, PM-13 mode |
| G4 | step 2's gate, notices and the heir union | PM-3, PM-4 |
| G5 | the request, item 4, row-title lists | PM-5, PM-6 |
| G6 | kit titles and per-kit notes disclosure (needs S6) | PM-6; `s4-wd-s1-m1-kit-notes-disclosure` |
| G7 | mr-gui bridge and Slint; focus-identity kill rows | PM-1 drawn; `s4-mut-gui-focus-survivors` |
| G8 | housekeeping: named text edits, FOLLOWUPS | PM-12 |

G6 waits for S6's constant; if S6's build has not merged when G5 is green, the build does G7 and G8
first and G6 last. G7 (mr-gui) draws the kit-less Preset step 2 and does not need G6. When G6 runs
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

### G0 Base, cites, E1

The first commit on the build branch. (1) Run `scripts/preset-spec-gate.sh` on the S5-landed main. It
fails where S5 shifted the cited lines in `SPEC_w14s2_s4_create.md`, `SPEC_w14s2_s5_seeds.md` and
`SPEC_ui_refugium_wallet.md`; re-point only the cite line numbers (never the anchors) until it passes
and its `--self-test` passes. (2) **E1** (`preset-spec-r1-m4`): in the spec's Scope paragraph, the
sentence "A row that holds one role sees and does exactly what it does today, except for the Roles
checkboxes (§PM-1), the instruction (§PM-1) and item 4's sentence (§PM-6)." becomes "... except for the
Roles checkboxes (§PM-1), the instruction (§PM-1), item 4's sentence (§PM-6), Co-signer's disabled
checkbox on `owner-heir` and `owner-heir-tr` (§PM-1) and a step 1 preset change that unticks a lone
Co-signer (§PM-2)." Re-run the spec gate. No rows. (3) Add the line `CHANGE+ view create_menu s5p_too_many_seeds G2`
under the CHANGE+ lines: S5's test asserts gate item 10's old text, which A12 changes (it exists only once
S5 has landed, so the plan cannot carry the line earlier). Then run `grep -n -e 'remove a person at step 2'
-e '455 days after the current' -e 'Add everyone who will hold a key' -e 'can be the Creator: pick another role'
-e 'For one heir: tick one person' crates/refugium-view/tests/create_menu.rs
crates/mr-gui/tests/create_menu_behaviour.rs`: every function it hits must be a CHANGE or CHANGE+ name (or a
helper on a VIA line); any other is a STOP. (4) When S6 is on main at the start, this commit also adds the
two S6 DISP lines ("Dispositions").

### G1 Texts and the SPEC_ui block

RED: `pmp_texts_in_spec_ui` and the changed `create_texts_are_the_specs`; stub the new constants as empty
strings. GREEN: add `texts.rs` constants for PT-1 to PT-5 (names in "Names"), change
`PEOPLE_INSTRUCTION`'s value to PT-6, add the block of D-1 to SPEC_ui, edit the mr quote at both places: at line 4546, replace `the executor names no helper role (the run declares no helper role)" (run at mr 922027fe)` by `the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" (run at mr 93643997)`; and at lines 766-767 replace `role (the run declares no helper role)", run at mr 922027fe)` by `role and no executor role without letters (the run declares no helper role and no executor role without letters)", run at mr 93643997)`. Insert no line (line numbers as on 3c8c1609; after G0's re-point find them by the quoted text); `pmp_texts_in_spec_ui`'s mr-quote leg asserts both places. Also in `crates/mr-gui/ui/round/create.slint` replace, in the Preset page's Text (the literal after `GlanceCard { }`), the words `Pick their role and type their name.` by `Tick their roles and type their name.` (a literal edit, same commit; `create_step2_page_order` is the test that proves it). At G1 GREEN run `green-group G1` plus `nextest -p mr-gui --test create_round_behaviour -E 'test(=create_step2_page_order)'` (plan r3 I-1).
`create_texts_are_the_specs`: its table gains PT-1 to PT-6 and AT-ITEM4 (read from `menu::mint`'s existing
`SUMMARY_KITS`). The block also carries §PM-13 A16's item 4 text (G4 changes `ONLY_ONE_CREATOR` to it).
G1 does not touch the retired item 4 text (`texts.rs` `SUMMARY_KITS`, in `WALK2_PR3_SPEC`); G5 deletes it.

### G2 The S4 Minors (PM-13 A1, A2, A4, A7, A11, A12)

RED: `pm_s4_classic_needs_lock` plus the seven changed `create_menu` tests (CHANGE lines, group G2).
GREEN: `run.rs`'s Mint refusal reads "456 days" (A1; the check and its 39,321,000 s stay); the classic
pill is disabled with the S4 reason "Classic needs a lock: give one of this refuge's spending paths a
wait or a Not before." on a refuge with no wait, Not before or decay wait, and a chosen classic with the
last lock removed becomes none and counts as a step 3 change; switching Waits counted in or emptying the
wait field keeps classic (A2); the Blocks after Mint hint gains its A4 sentence under 4,800 blocks; "1
block after Mint" and "1 day" singular (A7); step 2's Build my own intro names executors (A11); gate items
10 and 13 read "remove people who hold a key" and "a person who holds a key" (A12). The exact texts are
those of `SPEC_w14s2_s4_create.md` at the lines PM-13 cites; read them from there, never from memory.
Wording choices are listed for the wording review (G8), not reworded.
`CreateModel::picker_reason_lines() -> Vec<String>` groups the disabled pills by equal `picker_pill_reason`
text, in `PathKind::ALL` order, each line `<labels joined>: <reason>`; the heir pills' text in `pill_reason`
(mod.rs:1247 at this plan's base) becomes "Tick one person, an heir." (§PM-13 A15).

### G3 Preset rows

RED: stubs the "Names" items; rewrites the compile-forced tests (CHANGE+ lines, group G3) to the new API;
adds the nine G3 rows. GREEN: `Row` holds per-role ticks, per-role numbers and per-role letter sets;
Co-signer disabled on `owner-heir`, `owner-heir-tr` (PT-1); one letter one set per row (PT-2); ticking
adds an empty set or an Executor pill; unticking unticks the set's letters one by one with an untick's
effects and frees the number; a step 1 preset change unticks Co-signer on every row (clearing key
fields, showing the cleared-keys notice when one held text); choosing the same preset changes nothing;
the heir card mode survives an untick and a re-tick (only `set_heir_card` writes it); titles, tokens
(first ticked role) and numbers (one per ticked role); the row-title lists name each row once with no
role. `step2_gate`, `inputs` and `mint_summary` compile against the new API as a port of today's
single-role code: item 9 reads the row's Heir set only, and `inputs` sends one `role` value per row, for
its first ticked role with that role's set (the multi-role values are G4's and G5's, whose RED rows fail
on this port). The retired `role`, `set_role` and the single-set `kit_letters` /
`toggle_kit_letter` are deleted, not kept as shims.

### G4 Gate, notices, heir union

RED: `pm_gate_items`, `pm_heir_union` and the three changed gate tests (`step2_gate_order`,
`step2_gate_notices`, `s4_people_gate_order`). GREEN: `step2_gate` has the nine items of PM-3 in order
(new item 5; items 6 and 8 per role, PT-4 and PT-5 for rows with two or more ticked roles, Executor
included, the unchanged one-role texts otherwise; item 8's role of the set holding the letter); item 4
reads §PM-13 A16's text in both entries (`texts.rs` `ONLY_ONE_CREATOR`); item 9
judges the union of a row's Co-signer and Heir sets; `row_notices` returns the card notices (items 2, 4,
5) and per-set notes (PT-2 hints first, then notices in the order seeds, letter, heir; item 9 under the
row's first set, in the order Co-signer, Heir, that holds a seed of a seat it names); item 9 passes over
a row with Creator ticked (spec PM-3 item 9; architect Q-2: item 5
already refuses that row and names its fix, so a second notice would only advise unticking seeds the
fix changes anyway). `create/mod.rs` comment edit (`s4-close-fix-r1-n3`): the
comment at the R-7 line ("step 5's Save is step 4's ...", in `q` terms) is reworded to name the steps
by their titles.

### G5 Request, item 4, names

RED: `pm_request_values`, `pm_item4_role_count` and the three changed tests.
GREEN: `inputs` builds `role` values (one per ticked role, row order, within a row Creator, Co-signer,
Heir, Executor, all under the row's one token; `<token>=helper` for Executor) and `heir_card` values
(`executor:` empty when the named row no longer ticks Executor); `summary.rs` item 4 is AT-ITEM4 with
`<k>` the number of `role` values ("1 kit" at one); item 3 unchanged. The retired `texts.rs`
`SUMMARY_KITS`, its `WALK2_PR3_SPEC` entry and its name in `create_pr3_texts_are_the_specs`'s list are
deleted here.

### G6 Kit titles, per-kit disclosure (needs S6)

RED: `pm_kit_titles_and_notes` (panics `not implemented` at `toggle_kit_notes`'s stub), the changed
`create_disclosures_state` (passes at RED: it builds the key itself) and the G6 CHANGE+ calls. The RED
commit carries the G6 "Names" items (`notes_disclosure` and `toggle_kit_notes` stubbed `unimplemented!()`),
the enum change and the whole mr-gui change below, so the workspace compiles; mr-gui tests that draw
step 5 panic at the stub until GREEN. `red G6` prints `ok   RED G6: 1 rows run, all fail`.
GREEN: Preset kits with more than one kit title each "<row title>'s kit (<Role>)" through S6's
`KIT_TITLE_WITH_ROLE`, a one-kit row keeps "<row title>'s kit"; the notes disclosure state is keyed per
kit (kit key = token plus mr's role word, "Names"), not per token; a re-Mint keeps a kit's notes open
when the new step 5 has a kit of the same token and role word, and any other kit starts closed.
mr-gui: the kit card's "Show this kit's notes" `toggled` calls `CreateBridge.toggle-kit-notes(root.index)`
(was `CreateBridge.toggle-details("kit:" + root.kit.token)`); its handler `on_toggle_kit_notes`, beside
`on_open_kit_save`, turns the number with `usize::try_from` (a negative number does nothing), calls
`toggle_kit_notes` and redraws; `notes_open` reads `m.details_open(&k.notes_disclosure())`;
`disclosure()` loses its `kit:` arm (`_ => return None`) and its doc comment ends `"checklist" or "other".`.
No text a holder sees or hears changes. The `Disclosure` doc comment's "A kit's notes keep theirs by the
kit's token (R-1)." becomes "A kit's notes keep theirs by the kit's token and role word (§PM-6).", and
the variant's "Step 5: one kit's notes, by its token." becomes "Step 5: one kit's notes, by its token and
mr's role word.". Tests that change, and nothing else in them: `create_disclosures_state` (CHANGE):
`KitNotes("creator".to_owned())` becomes `KitNotes("creator".to_owned(), "creator".to_owned())`, each
`KitNotes("heir1".to_owned())` becomes `KitNotes("heir1".to_owned(), "heir".to_owned())`,
`KitNotes("helper1".to_owned())` becomes `KitNotes("helper1".to_owned(), "helper".to_owned())`, and the
comment "R-1: a kit's notes keep their state by the kit's token." becomes "A kit's notes keep their
state by the kit's token and role word (§PM-6)."; `s6_kit_page_on_screen` (CHANGE+):
`b.invoke_toggle_details("kit:cosigner1".into());` becomes `b.invoke_toggle_kit_notes(2);`; `tour`
(CHANGE+, VIA): `c.invoke_toggle_details("kit:creator".into());` becomes `c.invoke_toggle_kit_notes(0);`.
`step5_kit_cards_executor` needs no edit (one kit per row; S6 already gives its titles); its CHANGE+
line stays and the build report says "no edit". The kit step's one text change: a Preset heir's
no-card line (`NO_CARD_LINE`) is S6's `NO_CARD_LINE_EXECUTOR_KIT` when the Executor row its mode names
has more than one kit (spec PM-6 "Kit titles"); no kit-step text is added or reworded.

### G7 mr-gui

RED: `pm_step2_multi_role_on_screen`, the changed mr-gui tests (G7's CHANGE and CHANGE+ lines), and the four kill rows (which pass
on main; see "Kill rows"). GREEN: `rows()` and `install` read the new API; `CrRow` carries four role
boxes (label, on, enabled, reason) and one `CrSet` per set (role index, label, letters with enabled and
reason, hints, notices); callbacks `tick-row-role(row, role-index, on)` replaces `set-role` (role-index 0
Creator, 1 Co-signer, 2 Heir, 3 Executor, the order of `roles`), and `toggle-row-letter(row, role-index,
letter)` replaces `toggle-letter(row, letter)`; Build my own's `tick-role` and its handler are untouched;
the heir pills come from `executors_for`. Build my own's `CrPerson` and its callbacks are untouched.
`set-role` and `toggle-letter` are deleted, not kept as shims (as G3 deleted `set_role`). The existing
mr-gui tests that call them change their calls only, in G7's RED commit (CHANGE+ lines, group G7; a STOP
only if an expectation, not a call, changes), by this rule: `invoke_set_role(r, X)` becomes
`invoke_tick_row_role(r, common::role_index(X), true)` (at every such call row r holds no role or only X,
so the old bridge's untick of the other roles did nothing; a call where it holds another role is a STOP);
`invoke_toggle_letter(r, L)` becomes `invoke_toggle_row_letter(r, common::role_index(X), L)`, X the role
the test gave row r (the row's first ticked role other than Executor, the old bridge's choice). New in
`crates/mr-gui/tests/common/mod.rs`: `pub fn role_index(role: &str) -> i32`, `creator` 0, `cosigner` 1,
`heir` 2, `helper` 3 (mr's role words, the bridge's role-index order), panicking on any other word.
The helpers `fill_steps_1_and_2` and `step2_with` (create_round_behaviour.rs), `create_steps_1_and_2`
and `refused_remint_on` (round_screens.rs) and `walk_to_minted` (w38_xvfb.rs) change the same way;
they are not tests, and a test that reaches the callbacks only through them is no CHANGE+ line (any of
them failing at GREEN is a STOP). `w38_xvfb`'s tests are ignored outside CI's xvfb job, which runs them.
Two tests find the Heir role control as a pill (`AccessibleRole::Tab`); PM-1 item 2 makes it a checkbox, so
each changes that one role to `AccessibleRole::Checkbox`, label "Heir" kept, and nothing else:
`stop_8_inputs_disabled_during_mint`'s `disabled(AccessibleRole::Tab, "Heir")` and
`walk1_m1_pick_keeps_focus`'s `("Heir", AccessibleRole::Tab)` (Space now ticks Heir beside Creator; the
row's focus and next-stop legs are unchanged; its comment's "pick a role" becomes "tick a role").
`s4c_redraw_reads_the_clock` reads the shown bar text (`s4-close-fix-r1-n5`). CrPicker gains
`reason-lines: [string]`, filled from `picker_reason_lines()` in create_round.rs `picker()`; create.slint's
`for k in root.picker.kinds: VerticalLayout { if !k.enabled: Muted { text: k.reason; } }` becomes
`for line in root.picker.reason-lines: Muted { text: line; }`, and `CrPickKind.reason` stays for the
accessible description. `s4_editor_on_screen`'s `top(&app, "Tick at least two people.")` becomes
`top(&app, "Decaying multisig: Tick at least two people.")`. `create_step2_gate_on_screen` asserts item
4's §PM-13 A16 text.

### G8 Housekeeping (no rows)

Named text edits and the FOLLOWUPS lines of "Dispositions" and "Closing commits" (an `apply` line's
entry gets `- Status: closed (GREEN <G> <sha>)`, <G> its group and <sha> that GREEN commit; for `apply G8` (and for G6's lines when G6 runs last, whose GREEN commit writes them) a commit cannot name its own sha, so the entry reads `- Status: closed (GREEN <G>)`, as existing entries do; a `park` line's entry keeps its status and its `- Owning phase:` becomes the owner named); the
wording handover
(`preset-wording-review`): the GREEN-commit message of G8 lists PT-1 to PT-6 and the S4 texts of PM-13
for the controller to add to mnemonic-refugium `design/WORDING_REVIEW.md` (another repo; the build does
not edit it). G8's commit also carries `scripts/plan-preset-gate.sh`'s FOLLOWUPS-copy red proofs (architect-preset-g8 Q1).

## Implementer protocol

1. A worktree under /scratch/cache (never /tmp); branch `build/preset-multi-role` from main after S5 (and S6 for G6).
2. Per group: write the tests (names exactly as in the index), stub the group's new public items with
   `unimplemented!()`, make the CHANGE tests of the group compile, run
   `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh red <G>`; it must
   print "RED <G>: n rows run, all fail". Commit `RED <G>: <title>`. Then implement, run
   `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green-group <G>`;
   commit `GREEN <G>: <title>`.
3. No test function is renamed; a row's Rule cell (spec PM-10 Asserts) and the legs below are binding.
4. mr-gui tests run inside `nix develop .# -c` (its own 1.92.0 cargo first); the view tests run with
   `$HOME/.cargo/bin` first. `cargo nextest run --locked -j 8`, never `--release`.
5. Full gate once to a file at the end of the last group (G8, or G6 when G6 runs last;
   `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green`), then the mutation gate
   (`coordinator/scripts/mutation-gate.sh`), then the whole-diff review. The planted-mutant list in
   "Rows" is run at each GREEN and listed in the build report.
6. Stage with `git add` of named files. Commit trailers per the brief of the build.

## Names (D-2; the implementer uses these and chooses no other)

In `crates/refugium-view/src/create/mod.rs`, on `CreateModel` (Preset rows; Build my own's `person_*` and
`tick_role` are untouched):

- `roles(id) -> Vec<Role>` replaces `role(id)`: ticked roles in the order Creator, Cosigner, Heir, Helper
  (`Role::Helper` is the Executor).
- `tick_row_role(id, role, on) -> bool` replaces `set_role`; whether anything changed.
- `role_disabled(role) -> Option<String>`: PT-1 for Co-signer on `owner-heir` and `owner-heir-tr`, else None.
- `kit_letters(id, role) -> Vec<char>` and `toggle_kit_letter(id, role, letter)`: the set of that role
  (Creator, Cosigner or Heir; Helper has no set and the toggle does nothing).
- `letter_disabled_reason(id, role, letter) -> Option<String>`: PT-2 for a letter ticked in another set
  of the row.
- `set_label(id, role) -> String`: "Seeds this person keeps" for a row with one set, PT-3 otherwise.
- `executors_for(id) -> Vec<RowId>`: the other rows with Executor ticked, in row order.
- `RowNotices { card: Vec<String>, sets: Vec<SetNotes> }` replaces `ticks`; `SetNotes { role: Role,
  hints: Vec<String>, notices: Vec<String> }`.

For G2 (§PM-13 A2), on `CreateModel`: `refuge_classic_reason(r: RefugeId) -> Option<&'static str>`:
`Some(CLASSIC_NEEDS_LOCK)` for a refuge none of whose paths is a Decaying multisig or has its wait or Not
before box ticked, else None (None for an unknown id; the level is not read). `set_refuge_classic(r, true)`
while it is Some changes nothing (no step 3 change), as `picker_choose` ignores a disabled pill. In
`create/menu/mod.rs`, after `CAP_REASON`: `CLASSIC_NEEDS_LOCK`, QUOTE A2. Model only: mr-gui draws no
refuge Slot table pill yet (filed at G8, `s4-gui-refuge-slot-table-pill`).

For G6 (architect-preset-g6-kit-key): in `create/mod.rs`, `Disclosure::KitNotes(String, String)` replaces
`KitNotes(String)`: the kit's token and mr's header role word (`KitCard::role`: `creator`, `co-signer`,
`heir` or `helper`; never the display word), as S6's `kit_saved` key. In `create/kits.rs`,
`impl KitCard { pub fn notes_disclosure(&self) -> Disclosure }`, the only place the key is built. On
`CreateModel`, `toggle_kit_notes(&mut self, card: usize)`: toggles step 5's card `card`'s
`notes_disclosure()` (either entry; no such card, nothing), R-2 as `toggle_details`. In mr-gui,
`CreateBridge`'s `callback toggle-kit-notes(int);`, after `open-kit-save(int)`.

In `texts.rs`: `ROW_COSIGNER_DISABLED` (PT-1), `LETTER_IN_OTHER_SET` (PT-2), `SET_LABEL_ROLE` (PT-3),
`SEEDS_ITEM_ROLE` (PT-4), `LETTER_ITEM_ROLE` (PT-5); `PEOPLE_INSTRUCTION` takes the PT-6 text.

## Rows

TRACE rows: the Rule cell (spec PM-10 Asserts) and its plan legs are binding. Names starting `pm_` are
the spec's; names starting `pmp_` are this plan's. Binaries: view rows in
`crates/refugium-view/tests/create_round.rs` unless the index says `create_menu`; gui rows in
`crates/mr-gui/tests/create_round_behaviour.rs`. Every RED reason below is "panics `not implemented`
at the stub of the group's first new item" unless a row says otherwise.

**Row index** (machine-read: row, crate, binary, group, kind; a `kill` row passes before its group):

| Row | Crate | Binary | Group | Kind |
|---|---|---|---|---|
| `pmp_texts_in_spec_ui` | view | create_round | G1 | red |
| `pm_s4_classic_needs_lock` | view | create_menu | G2 | red |
| `pm_s4_picker_reason_lines` | view | create_menu | G2 | red |
| `pm_roles_checkboxes` | view | create_round | G3 | red |
| `pm_cosigner_disabled_on_owner_heir` | view | create_round | G3 | red |
| `pm_preset_change_unticks_cosigner` | view | create_round | G3 | red |
| `pm_letter_one_set_per_row` | view | create_round | G3 | red |
| `pm_untick_role_clears_its_set` | view | create_round | G3 | red |
| `pm_titles_tokens_numbers` | view | create_round | G3 | red |
| `pmp_heir_pills` | view | create_round | G3 | red |
| `pmp_tick_keeps_keys` | view | create_round | G3 | red |
| `pm_row_title_lists` | view | create_round | G3 | red |
| `pm_gate_items` | view | create_round | G4 | red |
| `pm_heir_union` | view | create_round | G4 | red |
| `pm_request_values` | view | create_round | G5 | red |
| `pm_item4_role_count` | view | create_round | G5 | red |
| `pm_kit_titles_and_notes` | view | create_round | G6 | red |
| `pm_step2_multi_role_on_screen` | gui | create_round_behaviour | G7 | red |
| `pmp_gui_sync_bands_identity` | gui | create_round_behaviour | G7 | kill |
| `pmp_gui_sync_people_identity` | gui | create_round_behaviour | G7 | kill |
| `pmp_gui_path_call_seat_step_only` | gui | create_round_behaviour | G7 | kill |
| `pmp_gui_mint_worker_clock` | gui | create_round_behaviour | G7 | kill |

**Filters** (machine-read: group, crate, binary, names; kill rows are in `KILL` lines):

FILTER G1 view create_round pmp_texts_in_spec_ui
FILTER G2 view create_menu pm_s4_classic_needs_lock pm_s4_picker_reason_lines
FILTER G3 view create_round pm_roles_checkboxes pm_cosigner_disabled_on_owner_heir pm_preset_change_unticks_cosigner pm_letter_one_set_per_row pm_untick_role_clears_its_set pm_titles_tokens_numbers pmp_heir_pills pmp_tick_keeps_keys pm_row_title_lists
FILTER G4 view create_round pm_gate_items pm_heir_union
FILTER G5 view create_round pm_request_values pm_item4_role_count
FILTER G6 view create_round pm_kit_titles_and_notes
FILTER G7 gui create_round_behaviour pm_step2_multi_role_on_screen
KILL G7 gui create_round_behaviour pmp_gui_sync_bands_identity pmp_gui_sync_people_identity pmp_gui_path_call_seat_step_only pmp_gui_mint_worker_clock

**Tests that change** (machine-read: the ones in spec PM-10 as `CHANGE`, the compile-forced others as
`CHANGE+`; group = the last group that edits the test; any other existing test failing at a GREEN is a
STOP):

CHANGE view create_round create_step2_role_values G5
CHANGE view create_round step2_gate_order G4
CHANGE view create_round step2_gate_notices G4
CHANGE view create_round step2_letter_loss G3
CHANGE view create_round mint_summary_example G5
CHANGE view create_round mint_summary_heir_modes G5
CHANGE view create_round create_disclosures_state G6
CHANGE view create_round create_texts_are_the_specs G1
CHANGE gui create_round_behaviour create_step2_rows_on_screen G7
CHANGE gui create_round_behaviour create_step4_summary_on_screen G7
CHANGE view create_menu s4_secondary_date_mint_refusal G2
CHANGE view create_menu s4_editor_field_refusals G2
CHANGE view create_menu s4_path_summaries G2
CHANGE view create_menu s4_shapes_file G2
CHANGE view create_menu slot_table_notice_legs G2
CHANGE view create_menu s4p_page_intros_and_statuses G2
CHANGE view create_menu gate_limit_legs G2
CHANGE view create_menu s4_picker_type_gating G2
CHANGE view create_menu s4_people_gate_order G4
CHANGE gui create_menu_behaviour s4_editor_on_screen G7
CHANGE gui create_round_behaviour create_step2_gate_on_screen G7
CHANGE+ view create_round create_step2_seat_map G3
CHANGE+ view create_round create_step2_heir_card G3
CHANGE+ view create_round step2_starts_with_one_creator G3
CHANGE+ view create_round step2_row_titles G3
CHANGE+ view create_round step2_seat_choices G3
CHANGE+ view create_round step2_cleared_notice G3
CHANGE+ view create_round step2_glance G3
CHANGE+ view create_round first_word_checks_rule G3
CHANGE+ view create_round create_rail_statuses G3
CHANGE+ view create_round create_step3_path_line G3
CHANGE+ view create_round create_key_cleared_on_letter_change G3
CHANGE+ view create_round create_keys_kept_on_other_step2_change G3
CHANGE+ view create_round create_cleared_text_lifetime G3
CHANGE+ view create_round create_change_after_minted G3
CHANGE+ view create_round step5_kit_cards_executor G6
CHANGE+ view create_round stop_6_tokens_keep_numbers G3
CHANGE+ gui create_round_behaviour create_step2_glance_on_screen G7
CHANGE+ gui create_round_behaviour s4c_redraw_reads_the_clock G7
CHANGE+ gui create_round_behaviour create_step2_page_order G7
CHANGE+ gui create_round_behaviour create_cleared_notice_on_screen G7
CHANGE+ gui create_round_behaviour create_step4_first_words_on_screen G7
CHANGE+ gui create_round_behaviour stop_2_save_waits_on_screen G7
CHANGE+ gui create_round_behaviour ratify_item_34_guided_consent_text G7
CHANGE+ gui create_round_behaviour ratify_item_34_save_dialog_waits_guided_text G7
CHANGE+ gui round_screens create_rail_on_screen G7
CHANGE+ gui round_screens create_step5_executor_on_screen G7
CHANGE+ gui node_screen node_states_6_7_9_reach_other_screens G7
CHANGE+ gui w38_xvfb w38_real_x11_shift_tab_on_minted G7
CHANGE+ gui create_round_behaviour stop_8_inputs_disabled_during_mint G7
CHANGE+ gui round_screens walk1_m1_pick_keeps_focus G7
CHANGE+ view create_round create_pr3_texts_are_the_specs G5
CHANGE+ view create_menu s5p_too_many_seeds G2
CHANGE+ gui create_menu_behaviour s6_kit_page_on_screen G6
CHANGE+ gui round_screens tour G6

`slot_table_notice_legs` and `gate_limit_legs` (named in spec PM-10) are helper functions, not tests; the
gate runs them through the test that calls each (machine-read `VIA` lines: crate, binary, helper, test):

VIA view create_menu slot_table_notice_legs s4_remove_person_removes_paths
VIA view create_menu gate_limit_legs s4_refuges_gate_order
VIA gui round_screens tour round_screens_min_target

The helpers `owner_heir`, `same_seed_fixture` and `build` in `tests/create_round.rs` and `create_example`
in `tests/watch_support/mod.rs` call the old API and change with G3 (they are not tests). Tests other
than those in the CHANGE lines that call a removed item are found by the compiler at G3's RED commit (G7's for the
mr-gui callbacks); each is added to a
`CHANGE+` line in the same commit with its group (a STOP only if its expectation, not its call, changes).

### Row legs (what each row asserts beyond the spec's Asserts cell, and the wrong build it catches)

- **`pmp_texts_in_spec_ui`** (G1). Reads SPEC_ui and asserts: the pointer sentence; each of PT-1 to
  PT-6 and AT-ITEM4 as a text block; the mr quote carrying "and no executor role without letters".
  RED: first assertion (pointer missing). Catches texts added to code but not to SPEC_ui, and a block
  that paraphrases.
- **`pm_s4_classic_needs_lock`** (G2). Legs as the spec cell, the reason equal to QUOTE A2, and
  `set_refuge_classic(r, true)` on the disabled pill leaving it none. RED: panics `not implemented` at the
  `refuge_classic_reason` stub (first assertion: a lock-less refuge's reason). Catches disabling classic by refuge kind instead of by lock, a chosen classic left
  chosen when the last lock goes, and emptying the wait field clearing classic.
- **`pm_roles_checkboxes`** (G3). Legs: `roles` order; one set labelled "Seeds this person keeps", two
  labelled with PT-3 for the set's role; Executor no set; `PEOPLE_INSTRUCTION` equals PT-6. Catches sets
  in tick order instead of role order.
- **`pm_cosigner_disabled_on_owner_heir`** (G3). Legs: `role_disabled(Cosigner)` is PT-1 on both
  presets and None on the other four; `tick_row_role` of it returns false and changes nothing; Creator,
  Heir, Executor never disabled. Catches disabling by row, and enabling Co-signer on `-tr` forms.
- **`pm_preset_change_unticks_cosigner`** (G3). Legs: the cleared-keys notice shows when a key held text;
  the same preset re-chosen unticks nothing and clears nothing. Catches a preset change that keeps
  Co-signer letters and one that resets Heir.
- **`pm_letter_one_set_per_row`** (G3). Legs: PT-2 text with <row title> and <Role> filled, hints in
  letter order; a letter in two rows' sets is allowed. Catches a per-model uniqueness check.
- **`pm_untick_role_clears_its_set`** (G3). Legs as the spec cell, plus: untick of Co-signer clears the
  key field of the seats that chose its letters only. Catches clearing every set, and a re-tick that
  resets the card mode to Sealed (§PM-13).
- **`pm_titles_tokens_numbers`** (G3). Legs: token is the first ticked role's; unticking Co-signer on
  Bob makes `heir1`. Catches a token that follows the last role.
- **`pmp_heir_pills`** (G3). Legs: `executors_for(id)` lists other Executor rows in row order and never
  `id`; unticking Executor removes the pill; an heir whose mode named it keeps `Executor(Some(row))`
  (PE-4). Catches a self pill.
- **`pmp_tick_keeps_keys`** (G3). Legs: ticking a role on a row with typed key fields clears none and
  shows no notice (PM-2 first bullet). Catches a tick that counts as a seat change.
- **`pm_gate_items`** (G4). Legs: each text exactly (QUOTE lines); items 6 and 8 for a
  Co-signer-and-Executor row are PT-4 and PT-5 with "Co-signer"; item 4 is §PM-13 A16's text; notices
  placement per PM-3. A row with Creator and Heir ticked whose
  Heir set fails §PM-4, above an Heir-only row that also fails it: the bar is item 5; the first row
  shows item 5's notice under its card and no WT-HEIR; the second row shows WT-HEIR under its Heir set.
  Catches the S4 one-role text on a two-role row (Executor included), a heir notice on the Creator's row, and an item 9 that
  stops at the Creator's row.
- **`pm_heir_union`** (G4). Legs as the spec cell; WT-HEIR stands under Bob's Co-signer set.
  Catches an Heir-set-only rule (Co-signer M,F + Heir G
  passes) and a per-set rule.
- **`pm_request_values`** (G5). Legs: PM-01's, PM-04's and PM-12's request lines equal the gated mr rows'
  `--role` and `--heir-card` values. Catches `<token>=heir:` letters from the wrong set.
- **`pm_item4_role_count`** (G5). Legs: AT-ITEM4 text exact; "1 kit" at one. Catches counting rows.
- **`pm_row_title_lists`** (G5). Catches a role suffix in the seat pills.
- **`pm_kit_titles_and_notes`** (G6). Legs as the spec cell; titles come from S6's constant. On row
  PM-08's rows (Alice Creator; Bob Heir and Executor; Carol Heir, card kept by Bob) Carol's no-card line
  is "The card and this heir's key plates are in Bob's kit (Executor)."; with Heir unticked on Bob (one
  kit) it is "The card and this heir's key plates are in Bob's kit.". Notes leg: `toggle_kit_notes(i)`, i
  Bob's Heir card; for every card j, `details_open(&s.cards[j].notes_disclosure())` is `j == i`. RED:
  panics `not implemented` at `toggle_kit_notes`. Catches a notes disclosure keyed by
  token, and a no-card line naming a kit title no card has.
- **`pm_step2_multi_role_on_screen`** (G7). Legs: checkboxes drawn and spoken; the disabled letter's
  hint stands above that set's seeds notice; the not-allowed cursor on the disabled Co-signer on
  `owner-heir`. Catches hints below notices.
- **Kill rows** (G7). `pmp_gui_sync_bands_identity` and `pmp_gui_sync_people_identity` pass on main; they
  assert that the nested models keep widget identity and focus across a redraw (a focused field stays
  focused after `sync_bands` and `sync_people`). Proof is the planted mutants of
  `s4-mut-gui-focus-survivors` (the three `sync_bands` mutants and the `sync_people` one, found by
  function name since the lines move): each must make exactly its row fail, except the `sync_bands`
  part closure's `&&` to `||`, which is equivalent (architect-preset-g8 Q2: only Units, kind 2 id 0, and
  Not before, kind 5 id 2, carry pills, and no other part shares kind 2, kind 5 or id 2, so the mutant
  changes only which empty or synced pills model a part holds, never what a drawn pill shows or where
  the focus is); the build report lists the four runs.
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

**Planted mutants at each GREEN** (the build report lists them): G3 a re-tick resets the card mode; a
uniqueness check across rows; G4 item 9 judging only the Heir set, and item 9 not passing over a row
with Creator ticked; G5 `role` values using the Heir
set's letters for the Co-signer value; G6 the disclosure key without the role word (`notes_disclosure`
building `KitNotes(self.token.clone(), String::new())`; `pm_kit_titles_and_notes` fails).

## Dispositions (every deferred-minor FOLLOWUPS line whose owning phase names Preset)

Machine-read: `DISP <name> apply <group> <what>` or `DISP <name> park <owner>`. A parked line keeps its
status; its owning-phase text is changed in G8 to the owner named here.

DISP s4-wd-s1-m1-kit-notes-disclosure apply G6 per-kit disclosure key
DISP s4-mut-gui-focus-survivors apply G7 kill rows
DISP s4-close-fix-r1-n1 apply G8 drop the duplicate definition line in FIX_w14s2_s4_close.md
DISP s4-close-fix-r1-n2 apply G8 close: the plan is historical, no edit
DISP s4-close-fix-r1-n3 apply G4 reword the R-7 comment
DISP s4-close-fix-r1-n4 park wording review (WORDING_REVIEW, spoken-name duplicates)
DISP s4-close-fix-r1-n5 apply G7 read the shown bar text
DISP s4-picker-reason-lines apply G2 reason lines (§PM-13 A15); G7 draws them
DISP s4-close-wd-m1 apply G7 kill row pmp_gui_path_call_seat_step_only
DISP s4-close-wd-m2 apply G7 kill row pmp_gui_mint_worker_clock
DISP s4-close-wd-m3 park wording review (WORDING_REVIEW, same as r1-n4)
DISP s4-close-wd-n1 apply G8 close: the tree order holds and mutant B proves the rows, no change
DISP preset-wording-review park wording review (handover list in G8's commit)
DISP preset-mr-heir-check-per-kit park mr repo FOLLOWUPS (the controller proposes it at landing)
DISP preset-spec-ui-executor-quote apply G1 the mr quote correction
DISP preset-architect-walk-cites apply G8 close: nothing reads the report's numbers, no edit
DISP preset-s4-date-not-before-lead park S3 spec (an epoch warning before Mint, as s4-spec-r1-m6)
DISP s4-spec-gate-citeless-file-failures apply G8 print "no cites" for a citeless file, exit status unchanged
DISP preset-spec-r1-m1-creator-item4-advice apply G4 item 4 reads "untick Creator for <row title>" in both entries (§PM-13 A16)
DISP preset-spec-r1-m2-item6-one-set-text apply G4 item 6 takes PT-4 on a row with two or more ticked roles (§PM-3 item 6)
DISP preset-spec-r1-m3-k2-nocard-kit-title apply G6 the Preset no-card line takes NO_CARD_LINE_EXECUTOR_KIT when the Executor row has more than one kit (§PM-6)
DISP preset-spec-r1-m4-single-role-exceptions apply G0 edit E1
DISP preset-spec-r1-n1-pm01-kit-count-cite apply G8 close: the plan r1 fold cites PM-01's four kit lines in the spec's Example
DISP preset-spec-r2-m1-s4-type-change-unreachable apply G8 close: the plan r1 fold dropped the clause from the S4 spec's A2 line
DISP preset-spec-r2-n1-last-lock-wording apply G8 close: the plan r1 fold reworded PM-10's pm_s4_classic_needs_lock cell
DISP preset-spec-r3-m1-pm3-notice-seat-set apply G4 item 9's notice under the row's first set, Co-signer then Heir, holding a seed of a named seat (§PM-3 Notices)
DISP preset-spec-r3-m2-pm4-creator-heir-notice apply G4 item 9 passes over a row with Creator ticked (spec PM-3 item 9, architect Q-2)
DISP preset-spec-r3-m3-untick-executor-mr-text park the next phase that changes the Preset entry (W71 lifts); ruled there as a step 2 gate item; mr's step 3 refusal fails closed meanwhile
DISP preset-spec-r3-n1-ui-quote-mr-text apply G1 same edit as preset-spec-ui-executor-quote
DISP s4-spec-r1-m6-epoch-move-no-warning park S3 spec
DISP preset-plan-r2-m1 apply G2 the FOLLOWUPS entry's corrected counts and group (the gate's FILTER/index is authoritative)
DISP preset-plan-r2-m2 apply G2 the FOLLOWUPS entry's leg for pm_s4_picker_reason_lines
DISP preset-plan-r2-m3 apply G8 the build report lists the six kill-row runs; the gate header counts six
DISP preset-plan-r2-m4 apply G1 G1 does not remove the retired item 4 text from the table; G5 deletes it from WALK2_PR3_SPEC
DISP preset-plan-r2-m5 apply G6 S6 code or tests calling a G3-deleted item are ported to the new API in the merge commit
DISP preset-plan-r2-n1 apply G8 close: heading omission only (G2 implements A15)
DISP preset-plan-r2-n2 apply G2 picker_reason_lines() with the picker closed returns an empty Vec
DISP preset-plan-r2-n3 apply G7 the FOLLOWUPS entry's script() variant and count-delta reading
DISP preset-plan-r3-m2 apply G4 G4 and G5 RED rows fail on the G3 port's assertions, not on a stub panic; any failure satisfies the gate
DISP preset-plan-r3-m3 apply G5 drop summary.rs kits_sentence's bmo argument and branch once both branches are the same text
DISP preset-plan-r3-m4 apply G2 picker_reason_lines joins labels with ", " and " and " before the last (S4 spec line 290)
DISP preset-plan-r3-m5 apply G3 set-role maps to tick_row_role; a row's role is its first ticked role
DISP preset-plan-r3-m6 apply G2 picker_reason_lines is stubbed from G2's text as if listed in Names
DISP s6-preset-kit-save park the next phase that changes the Preset entry (W71 lifts); this build keeps the whole-file Save
DISP s6-emergency-key-own-kit park Brian's word (architect-preset-multi-role-redo O7; walk Q1 ruled the Creator holds no other role)
DISP preset-wd-m1-360-slack park Preset follow-up (next phase touching create_round)
DISP preset-wd-m2-guard-assert park Preset follow-up (next phase touching create_round)
DISP preset-wd-m3-pm08-title park Preset follow-up (next phase touching create_round)
DISP preset-wd-s2m1-hints-sync park Preset follow-up (next phase touching create_round)
DISP preset-wd-s2m3-dead-write park Preset follow-up (next phase touching create_round)
DISP preset-wd-s2m4-cursor-pin park Preset follow-up (next phase touching create_round)
DISP preset-wd-s2n2-coverage-content park Preset follow-up (next phase touching create_round)
DISP preset-wd-s1n1-creator-wording park Preset follow-up (next phase touching create_round)
DISP preset-wd-s2n1-mint-wording park Preset follow-up (next phase touching create_round)

`s6-preset-kit-save` and `s6-emergency-key-own-kit` land with S6 (status deferred, owner this phase). The
S6 spec fold put both entries in FOLLOWUPS before S6 merged, so G8 added the two lines above (architect-preset-g8
Q3), as ruled (architect-preset-plan-r1-fold I-6): `DISP s6-preset-kit-save park the next phase
that changes the Preset entry (W71 lifts); this build keeps the whole-file Save` and `DISP
s6-emergency-key-own-kit park Brian's word (architect-preset-multi-role-redo O7; walk Q1 ruled the Creator
holds no other role)`, each on its own line. No line parks to this plan's own r1 fold (the checker refuses
one). "S3 spec" is the deferred S3 stage's spec.

## Closing commits (every `owed-to-build` FOLLOWUPS line and PM-12 item)

Machine-read: `CLOSE <name> <group>`; the closing GREEN commit's message names the line.

CLOSE preset-spec-ui-texts G1
CLOSE preset-plan-r3-i1-step2-literal G1
CLOSE preset-plan-r3-i2-mr-quote-both G1
CLOSE preset-s4-minors-build G2

| PM-12 item | Closed by |
|---|---|
| 1 `preset-spec-ui-texts` | GREEN G1 |
| 2 `s4-wd-s1-m1-kit-notes-disclosure` | GREEN G6 |
| 3 no manual change | no commit (checked: the build edits no `mr` text) |
| 4 `preset-mr-heir-check-per-kit` | parked to the mr repo (above) |
| 5 `s6-emergency-key-own-kit` | parked to Brian's word (Dispositions) |
| 6 group E nits, `s4-mut-gui-focus-survivors` | GREEN G4, G7, G8 and the parks above |
| 7 `preset-s4-minors-build` | GREEN G2 |

## Texts the rows quote (machine-read: each QUOTE must occur verbatim in the spec)

QUOTE PT-1 This setup has no keys for co-signers.
QUOTE PT-2 Seed <L> is already in <row title>'s kit (<Role>): each role keeps its own seed.
QUOTE PT-3 Seeds this person keeps as <Role>
QUOTE PT-4 Tick the seeds <row title> keeps as <Role>, or untick <Role>.
QUOTE PT-5 Seed <L> in <row title>'s kit (<Role>) fills no seat: choose it for a seat, or untick it.
QUOTE PT-6 Add each person who keeps a seed, starting with yourself. Tick their roles and type their name.
QUOTE AT-ITEM4 Mint makes one card (mr1) and the kit notes of each person at step 2, one kit per role: <k> kits.
QUOTE WT-K2 Bob's kit (Co-signer)
QUOTE A2 Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.

## Coverage map

`design/PLAN_preset_multi_role-coverage.tsv`: one line per normative unit of spec PM-1 to PM-7 and PM-13
(columns: first line, last line, a quote from the first line, row); a row is an index row,
`existing:<test fn>`, or `NOT:<owner>`. Every PM-10 new test is used by some line
(the checker proves it; it also proves every CHANGE name is a test fn). PM-8's mr rows and PM-14 are the spec gate's. PM-9's PE-1
to PE-7 are covered through G1's block (`pmp_texts_in_spec_ui`) and the rows of PM-1 to PM-6.

## Gates

`scripts/plan-preset-gate.sh` (environment: PLAN, SPEC, COV default to this repo's files; FOLLOWUPS must be set,
so every command prints `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh <mode>`):

- `static`: the plan checks (`scripts/plan-preset-check.py`), the spec gate and its `--self-test`, and the
  red proofs of the checker (broken copies of the coverage file and the plan must fail; the "removed
  disposition" and "removed closing line" proofs run against a copy of FOLLOWUPS that reopens their
  entry, so they still fail after G8 closes it, and a control shows the copy passes with the line in place).
- `build`: the S5-landed check (`create/menu/seedpage.rs` exists), the mr-codec pin, and for each FILTER
  and KILL line the count of names `cargo nextest list` shows, and for each CHANGE line the same. On a
  tree without the build this prints FAIL lines (the gate is RED on unmodified main).
- `red <G>`: the group's FILTER rows run and all fail.
- `green-group <G>`: the group's rows (and, for a kill group, its KILL rows) pass, and every CHANGE and
  CHANGE+ test of this group or an earlier one passes.
- `green`: static, build, every group, the `s4-spec-gate.sh` citeless check, and full CI
  (fmt, nextest `--workspace --all-targets -j 8`, doc tests, clippy and its Windows target, deny, codec
  check, unwrap deny, run-decision test, `ci/code-docs-check.sh`).

**Full CI plus the mutation gate is the build's gate.** This script is the plan's gate; passing it does
not replace the CI jobs of every touched repo or `coordinator/scripts/mutation-gate.sh` on the final
head, and the xvfb, regtest and Windows jobs run in CI only.

**Does not cover:** what a row's expected text means beyond the QUOTE lines; layout, spoken text and
styling; whether the RED rows' reasons are the stated ones (the RED commit's gate output shows the
panic); the planted-mutant runs (the build report lists them); the parked follow-ups; the wording
review; the mr and toolkit repositories; the xvfb, regtest and Windows CI jobs; the S6 constant's
presence before G6 (the build checks it).
