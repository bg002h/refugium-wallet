# walk-2 PR 2 build: STOP 4 (S7 GREEN: create_screens_render_model reads the letter table with its disclosure closed)

**Where.** Branch `build/walk2-pr2`, after `RED(S7): step 2's page` (aceafba) and its row fix
(the 360 px rows on a tall window; the new window its own script). Before them: S5 and S6
closed green (GREEN(S5) f70f5df, GREEN(S6) 93ec18c, each with its gate: S6's nextest
631/631, xvfb 9/9, every other job exit 0). The S7 GREEN candidate is uncommitted: the
worktree's diff and the local ref `refs/wip/walk2-pr2-s7-green` (f8539cfe, not pushed).

**State of the candidate.** S7's filter: 11 rows run, 11 passed. Whole suite: 638 run, 637
passed, 1 failed (below). S7's 12 build mutants, each alone in a scratch copy, all fail
their rows (lines at the end).

## 1. `create_screens_render_model` (step 2's part not in "Existing tests it contradicts")

```
panicked at crates/mr-gui/tests/create_round_behaviour.rs:259:5:
assertion failed: common::shows_line(&app,
    "seed letters (a seed's letter is its word 1's block of 128 in the English list):")
```

The test's step 2 part ("the letter table, verbatim, and its hint") reads mr's seed-letter
table on step 2 as soon as steps 1 and 2 are filled. S7 puts the table under its
disclosure, "Show the letter table", "closed when Refugium starts" (§8.3 "Step 2's page",
item 2 [D24-E23]; R-10), so at that point no table line is drawn. The plan names this test
for S1 (LETTER_HELP), S6 (step 1's titles) and S8 (step 3's texts), not for this S7 part.

Options seen (not chosen):
- (a) The test presses "Show the letter table" before reading the table's lines; every
  assertion unchanged. (This is the spec's way to see the table.)
- (b) The test reads the table from the bridge (`letter-table`) and checks only that the
  disclosure is on screen (the table's look and content are
  `create_step2_letter_table_disclosure`'s).
- (c) Leave it to S8's rewrite of the test (S7 would close red).

## 2. Build details the decider may want (not STOPs)

- **Step 2's ticks placed by index.** `walk1_m1_pick_keeps_focus` (expected unchanged) lost
  the focus on a ticked letter at the candidate's first form: the ticks sat in a repeater
  over `ceil(letters.length / per-row)` lines inside `PersonCard`, and a toggle from the
  keyboard or the pointer (not from the accessibility action or the bridge, measured) made
  Slint 1.18.1 rebuild every tick. The candidate draws one repeater over the 16 letters,
  each tick at x `mod(i, per-row) * 60px`, y `floor(i / per-row) * 52px` (the same 60 px
  cells and 8 px line gap as before), so a tick keeps its element and the focus. The test
  passes unchanged.
- **The row and seat models kept in place.** `sync_rows` keeps a row's `card-notices` and
  `tick-notices` models and `sync_seats` a seat's `choices` and `disabled-reasons`, as the
  roles, letters and modes already were (walk1 M-1: a fresh model made the row differ and
  Slint drew it again).
- **`PillRow` in a plain rectangle.** As "Names" writes it (a `FlexboxLayout`), the pills'
  width limit narrowed the whole page (the page column 225 px wide in
  `create_action_bar_on_screen`), as `PageIntro`'s 680 px did at S4. The candidate's
  `PillRow` is a `Rectangle` holding the `FlexboxLayout` (spacing 8 px, alignment start) at
  its width.
- **`PersonCard`'s property is `person`**: `row` is a reserved name for a layout cell in
  Slint 1.18.1 ("Cannot override property 'row'").
- **Row code fixes** (each in a commit or in the candidate, Expected unchanged):
  `create_step2_rows_on_screen` and `create_step2_seat_pickers_on_screen` measure the wrap
  at 360 px wide on a 40000 px window (at 560 px high the testing backend finds no element
  the page clips); `stop_8_inputs_disabled_during_mint` finds the seed pill labelled
  "B · Ann" by its spoken label "Seed B, kept by Ann" (the accessible label is the spoken
  one, §8.3); S5's `create_action_bar_keyboard` now checks that the bar's own reason is no
  Tab stop (step 2's gate notice with the same text is a selectable block in the page, a
  stop by D24-E32 (7)).
- **Step 2's other-cards tick** stays at step 2 until S8, as the plan says.

## S7's build mutants at the candidate (each alone; failing line)

- `GlanceCard` below the seat blocks: create_step2_page_order "the glance (Some(1769.7))
  not above the people (Some(331.7))"
- the glance cells as `SelectableText`: create_step2_glance_on_screen "a text input in the
  card"
- the columns equal quarters: "the Seed column 364.5 px wide"
- the row's token `Text` kept: create_step2_rows_on_screen "the token \"creator\" shown"
- the ticks on an Executor row: "ticks on Eve's card"
- Remove an `IceButton`: "Remove Ann not quiet: … border_width: 1.0 …"
- the role pills in a `HorizontalLayout`: "the four pills on 1 line"
- Sealed chosen when no Executor matches: "Eve a Co-signer: Ben's modes [(\"Sealed\",
  true), (\"Open\", false)]"
- `letter-table-open` a property of the disclosure: create_step2_letter_table_disclosure
  "closed after Back to start"
- the old letter field kept: create_step2_seat_pickers_on_screen "the letter field still
  there"
- the seat notices under the row cards: create_step2_gate_on_screen "the seat notice: …"
- the notice drawn only by `Step2`: create_cleared_notice_on_screen "step 1: no notice
  under the intro"
