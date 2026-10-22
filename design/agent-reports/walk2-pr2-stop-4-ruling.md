# walk-2 PR 2 build: STOP 4 ruling

Ruled by an Opus decision agent (high effort), under Brian's 2026-10-21 autonomy grant.
Inputs: `design/agent-reports/walk2-pr2-stop-4.md` (head b9362ba), the S7 GREEN candidate
(`refs/wip/walk2-pr2-s7-green`, f8539cfe, the same tree as the worktree's uncommitted diff;
neither touched), `design/PLAN_walk2_pr2.md` (S1, S5's `create_action_bar_keyboard` row,
S6, S7, S8, "Names", "Existing tests it contradicts", the witness rule, "Implementer
protocol"), `design/PLAN_walk2_pr2-witnesses.tsv`, spec §8.3 "Step 2's page" (item 2),
"Step 2's rows", D24-E23, D24-E32 (7), D24-E33 (13), (14).

**Spec text needed: no.** The spec gives the holder the right result: the letter table is
under "Show the letter table", "closed when Refugium starts" (§8.3 "Step 2's page", item
2). `create_screens_render_model`'s step 2 part predates that and the plan did not list it
for S7: a plan defect. No erratum, no FOLLOWUPS line.

## Machine checks run for this ruling

In a throwaway worktree `/scratch/code/shibboleth/rw-probe-stop4` (detached at f8539cfe,
own target dir; removed afterwards).

- **Candidate + the three changes of section 2** (the press, the count, the slot-table
  `PillRow`): `cargo nextest run --locked --workspace`: **638 run, 638 passed**, 9
  skipped. `nix develop .# -c cargo clippy --locked -p mr-gui --tests -- -D warnings`:
  exit 0. `rustfmt --edition 2024 --check` on both test files: exit 0.
- **Option (a) alone**: `create_screens_render_model`, `create_step2_letter_table_disclosure`,
  `create_action_bar_keyboard`: 3 run, 3 passed.
- **Table mutants** against option (a), each alone:
  - T1, the header line dropped (`create_round.rs` `set_texts`:
    `b.set_letter_table(strings(&create::letter_table()[1..]))`):
    `create_screens_render_model` fails at create_round_behaviour.rs:260:5,
    `assertion failed: common::shows_line(&app, "seed letters (a seed's letter is its word 1's block of 128 in the English list):")`.
  - T2, the table not drawn when open (`LetterTableDisclosure`:
    `if CreateBridge.letter-table-open && false: VerticalLayout {`): fails at the same
    line, 260:5.
- **Bar-reason mutant** (B1: `ActionBar`'s `beside := Text {…}` made a `SelectableText`
  with `in-page: false`), on the step 2 part of `create_action_bar_keyboard` alone (its
  Minted part skipped in the probe, since B1 already fails there at
  round_screens.rs:6915:5, the Tab order): the reason's stops counted **2** (1 at the
  candidate) and `in_bar` **1** (0 at the candidate); the candidate's `in_bar` assertion
  fails at round_screens.rs:6985:5. Both checks catch B1.
- **Slot-table `PillRow`** (section 4, D-7): `create_step1_pills_on_screen`,
  `create_step1_cards_on_screen`, `create_step1_cards_per_row`,
  `stop_8_inputs_disabled_during_mint`, `round_screens_keyboard`,
  `walk1_n8_every_screen_fits_minimum_window`: 6 run, 6 passed.
- **Plan checker**: `scripts/plan-walk2-pr2-check.py`'s "existing" part reads only the
  `- grep` lines and the hit table, so the bullets of section 3 do not change it. No
  witness line quotes a fragment section 3 replaces: the S7 witnesses (lines 112, 115)
  quote "each of Ann's role pills lies inside her card's 16 px padding, the four take two
  lines or more" and "pressing "B · Ann" on Owner's block again leaves it chosen"; S5's
  (lines 46, 49, 50, 51) quote neither "the reason is no Tab stop" nor S7's "360 x 560".
  The checker was not re-run on an amended plan (the brief forbids changing it here); the
  builder runs it after pasting section 3.

## 1. The ruling

**Option (a): the test presses "Show the letter table" before reading the table; every
assertion unchanged.** Reason: it is the spec's own way to the table, the smallest change,
and every line it read before is still read on screen, so a wrong or missing table still
fails (T1, T2 measured). (b) moves the content check out of this test; (c) leaves S7 red,
which the gates forbid.

## 2. The exact change

**`create_screens_render_model`** (`crates/mr-gui/tests/create_round_behaviour.rs`), one
line after `fill_steps_1_and_2(&app);` in the step 2 part:

```rust
    // Step 2: the letter table, verbatim, and its hint.
    fill_steps_1_and_2(&app);
    press(&app, "Show the letter table");
    assert!(common::shows_line(
        &app,
        "seed letters (a seed's letter is its word 1's block of 128 in the English list):"
    ));
```

New Expected of its step 2 part: once steps 1 and 2 are filled and "Show the letter
table" is pressed, the header line, "  A: abandon … avocado", "  P: useless … zoo",
`create::LETTER_HELP` and the tick "No other mr1 or md1 card of mine is on these paths"
are each shown; the rest of the test unchanged. The table stays open for the rest of this
window (R-10); nothing later in the test reads step 2.

Mutant it still catches: the table's lines not drawn when open, or drawn without the
header (T1, T2: create_round_behaviour.rs:260:5). Witness line: none needed. The plan's
witness rule binds a mutant named in a Catches cell or a "Build mutants" list; this is a
rewrite bullet in "Existing tests it contradicts" (as STOP 1 to 3's are), not a step row,
so S7's filter keeps its 11 rows.

**`create_action_bar_keyboard`** (`crates/mr-gui/tests/round_screens.rs`, D-6 below): the
candidate's step 2 rewrite (the `in_bar` walk and its assertion) is kept, and one
assertion is added after the `in_bar` assertion, so the Tab walk itself still measures it:

```rust
    assert_eq!(
        seen.iter().filter(|l| *l == reason).count(),
        1,
        "the reason's Tab stops (the gate notice's alone): {seen:?}"
    );
```

**Commit.** Both test changes go in one commit after 72d8d30 and before `GREEN(S7)`,
holding these two test files only: `RED(S7): create_screens_render_model opens the letter
table; create_action_bar_keyboard counts the reason's stops (STOP 4)`. At that commit
`create_screens_render_model` fails ("no button \"Show the letter table\""; the S6 code
has none) and `create_action_bar_keyboard` is expected to fail on its count (no gate
notice is drawn before GREEN(S7): count 0); the message quotes both lines. Both pass at
`GREEN(S7)`. The GREEN(S7) commit then holds the code only, with D-7's change.

## 3. Plan addendum (paste verbatim)

Under "Existing tests it contradicts", after the STOP 3 bullets and before F-5:

```
- **STOP 4, `create_screens_render_model`** (`create_round_behaviour.rs`; its own commit
  `RED(S7): create_screens_render_model opens the letter table; create_action_bar_keyboard
  counts the reason's stops (STOP 4)`, after `RED(S7): step 2's page` and its row fix,
  before `GREEN(S7)`). Its step 2 part presses "Show the letter table"
  (`press(&app, "Show the letter table")`) after `fill_steps_1_and_2(&app)` and before
  reading the table: the table is closed when Refugium starts (§8.3 "Step 2's page", item
  2; R-10). Every assertion and its order unchanged. It fails at that commit (no such
  button) and passes at `GREEN(S7)`. It is not a step row (S7's filter keeps its 11
  rows); the table's mutants (the table not drawn when open, its header line dropped)
  fail its header line.
- **STOP 4, `create_action_bar_keyboard`** (`round_screens.rs`, in the same commit). Its
  step 2 part keeps "the reason is no Tab stop" for the bar's reason alone: no element
  inside `ActionBar` labelled with the reason has an `INTERACTIVE` role or is a
  `TextInput`, and the reason's text is exactly one stop of the Tab walk (step 2's gate
  notice under Creator's ticks, an amber block and so a stop, D24-E32 (7)). Every other
  assertion and its order unchanged. It fails at that commit on its count (no gate notice
  is drawn before GREEN: 0) and passes at `GREEN(S7)`.
```

In S5's table, row `create_action_bar_keyboard`, Expected: replace "the reason is no Tab
stop" with "the bar's reason is no Tab stop (from S7, step 2's gate notice with the same
text is one stop in the page, STOP 4)".

In S7's table: row `create_step2_rows_on_screen`, replace "at 360 x 560 (D24-E33 (14))"
with "at 360 px wide (a 360 x 40000 window, so the testing backend finds every card; the
wrap depends on the width alone, D24-E33 (14))"; row `create_step2_seat_pickers_on_screen`,
replace "at 360 x 560 each seed pill inside its block (D24-E33 (14))" with "at 360 px wide
(a 360 x 40000 window) each seed pill inside its block (D24-E33 (14))"; row
`stop_8_inputs_disabled_during_mint`, replace "the `Tab` "B · Ann" (in place of "Seat
@0's seed letter")" with "the `Tab` shown "B · Ann", found by its accessible label "Seed
B, kept by Ann" (in place of "Seat @0's seed letter")".

In "Names", replace "New `PillRow` (a `FlexboxLayout`, `spacing: 8px`, `alignment:
start`;" (in the plan it breaks after "`alignment:`") with "New `PillRow` (a `Rectangle` holding a `FlexboxLayout` at its width,
`spacing: 8px`, `alignment: start`, the `Rectangle`'s `min-height` the layout's preferred
height;".

## 4. The report's build details, and one it did not list

- **D-1, step 2's ticks placed by index** (one repeater over the 16 letters, x
  `mod(i, per-row) * 60px`, y `floor(i / per-row) * 52px`): **accepted.** The spec asks
  for the A to P ticks wrapping as walk 1 N-8 (same 60 px cells and 8 px line gap); the
  plan names no tick layout. `walk1_m1_pick_keeps_focus` passes unchanged.
- **D-2, row and seat models kept in place** (`sync_rows`, `sync_seats`): **accepted**
  (walk 1 M-1's rule extended to the new fields).
- **D-3, `PillRow` a `Rectangle` holding the `FlexboxLayout`**: **accepted**; the plan's
  "Names" wording changes (section 3). D24-E33 (14)'s wrap, spacing and alignment hold
  (`create_step2_rows_on_screen`, `create_step2_seat_pickers_on_screen` pass; the
  `HorizontalLayout` mutant fails "the four pills on 1 line").
- **D-4, `PersonCard`'s property `person`**: **accepted.** The plan names the component,
  not its property; `row` is reserved in Slint 1.18.1.
- **D-5, the row code fixes in 72d8d30**: **accepted.** The 360 x 40000 window: spec
  §8.3 and D24-E33 (14) tie the wrap to the width alone, and `RoundPage` is a plain
  `Flickable` (no scroll bar gutter), so the column at 360 px is the same at any height;
  the plan's "360 x 560" changes (section 3). The disclosure row's new window with its
  own `script()`: a harness fix, Expected unchanged.
- **D-6, `stop_8_inputs_disabled_during_mint` by the spoken label**: **accepted**; §8.3
  makes the spoken text the pill's accessible label. Plan wording changes (section 3).
  **`create_action_bar_keyboard`**: an S5 row outside the contradicts list was rewritten
  inside the GREEN candidate; under "Implementer protocol" that was a STOP, and the report
  did disclose it. **Accepted with the added count** (section 2), committed as a RED(S7)
  test change, not inside GREEN.
- **D-7 (not in the report), step 1's slot-table pills not in `PillRow`**: the candidate
  keeps them in a `HorizontalLayout`; the plan's "Names" puts "from S7, step 1's
  slot-table pills" in `PillRow`, and D24-E33 (14) lists them among the pills that wrap.
  **Change at `GREEN(S7)`**: in `Step1`'s `if CreateBridge.advanced` block of
  `ui/round/create.slint`, replace `HorizontalLayout { spacing: 8px; alignment: start;
  for s in CreateBridge.slot-tables: Pill {…} }` with `PillRow { for s in
  CreateBridge.slot-tables: Pill {…} }` (the `Pill` unchanged). Measured passing (section
  "Machine checks"). No row measures it (the two pills fit one line at 360 px); no row is
  added.
- **Step 2's other-cards tick stays at step 2 until S8**: as the plan says.

None of these needs spec text.
