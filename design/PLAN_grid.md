# PLAN: grid (the mr-gui dashboard's grid body) (slim)

Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-19. Spec: `design/SPEC_grid.md` (rw#139, branch `spec/grid`,
head 1181abf, final). Branch `plan/grid`. Rust 1.92.0, Slint 1.18.1. When rw#139 merges, merge origin/main into this
branch before the build starts.

**What this is.** A slim plan: the spec decides every behaviour, text, refusal and case; this plan decides phase and step
order, the RED rows with their command and the reason each fails, the spec-sentence to row map, the tests that change
and the gate. No code. Where plan and spec disagree the spec wins and the plan is the defect. TRACE rows: the Rule cell
and its plan legs are binding (no plan legs are added: every case below is a spec row or a `grp_` row).

**Who builds it.** One implementer (Sonnet) per phase, one worktree each, off `/tmp`, test first: each step is a RED
commit (stubs whose bodies return an empty value: no text, `None`, `false`, an empty list, never `unimplemented!()`; the
rows; the rewrites of the existing tests the step changes) then a GREEN commit (bodies, the FOLLOWUPS lines it closes,
the errata it applies, the planted-mutant runs of the step's rows in the commit message: each row's "catches" cell is the
mutant to plant). Rw build rules: `coordinator/briefs/xr-fix-rw-common.md:20-40` (cargo inside `nix develop .# -c ...`,
`--locked`, nextest `-j 8`, never `--release`, the worktree's own `target/`, push `HEAD:refs/heads/<branch>` only, stage
named files). Trailers: `Co-Authored-By: Claude <model name> <noreply@anthropic.com>`, `Model-Id: <model id>`,
`Claude-Session:` line. A point the spec and the rulings do not decide is a STOP, never a choice.

**What the build changes.** `crates/refugium-view`: new `src/dashboard/grid.rs` (layout, states, orders, texts, banner,
settings as pure functions of the read, GR-21 item 11) and a new test target `tests/grid.rs`; `crates/mr-gui`: new
`ui/dashboard/grid.slint` (the existing fixture dashboard files in that folder are untouched), the dashboard component
that holds the stub grid (screens plan A4) and `src/dashboard.rs`/`src/balance_round.rs` glue as needed, a new test
target `tests/grid_behaviour.rs`; `crates/refugium-view/tests/regtest_grid.rs` (a new `[[test]]` entry, `required-features
= ["test-regtest"]`) and `scripts/regtest.sh` (its count); `design/` (UI spec errata E-G1 to E-G9 and E-G11, the
parent's E-G7, `FOLLOWUPS.md`). **Not touched:** `.github/`, mnemonic-refugium, the toolkit manual (no `mr` flag or
printed text changes in rw; the gate's built mode checks the diff holds no `docs/manual` path), the fixture dashboard
(`Route::Overview`, `Route::Epochs`), anything of the wallet screen, variants, Plates, Signers, Settings or the tour
(GR-26).

## Dependency on the screens build, phases, funds-path

The grid sits on the screens build (`design/PLAN_screens_plan.md`, rw branch `plan/screens-plan`). **Grid phase 1
starts from the screens build head after its phase A** (A4's seam: the dashboard model's wallet list, the open-wallet
entry, the focus-row entry, the stub grid; ruling R1 of that plan gave the stub its label). Steps that need later
screens phases:

| grid step | needs | because |
|---|---|---|
| 1.1 | screens B1 (label reading: descriptor lookup, parts, N, H, calendar date, floors, `scpp_coin_open_height`) and B2 (o(k), d(k), the kinds) | the grid reads each wallet with SP-2's rules and never re-parses a label itself |
| 1.2 (T-GR-39 to T-GR-41, T-GR-109 rows: `grid_due_hover_by_target`, `grid_hover_card_texts`) | screens B3b (the Move forward on or off rule: "has a target" is `d(k)` an epoch and the kept export lists wallet (k, t) within the GR-5.4 horizon, t Move forward's target from e (SP-11); Send's reasons do not enter it) | GR-5.4 reads that rule |
| 1.2 (T-WS-07, T-WS-08, T-WS-09, T-WS-10 texts) | screens B3a (the wallet cards' text constants) | the hover card quotes the parent's texts, not copies |
| 1.5, 2.3, 4.2, 6.2 | screens A4's entries and Esc and crumb rows | cells call the entries; Esc and the crumb return to a cell |
| every phase | mr pin of screens phase 0 (mr#201, `hot::blocks_wait_text`) | `wait_text` of a block wait carries its day range: `grid_cell_short_reading_lines`, `grid_rule_line_texts`, `grid_scale_per_shortest_delta` print "52,560 blocks (328 to 402 days)" and "8,760 blocks (54 to 67 days)"; steps 1.2, 1.3 go after the pin lands |
| 6.1 | screens phase G's regtest harness use (not its rows) | the same Core 31.1 harness (`regtest_support`) |

Steps that need nothing past A4: 1.5, 1.6, 1.7 are built against the model of 1.1 to 1.4, which already needs B1 and
B2; so in time the order is screens A, B1, B2 (and the pin), then grid phase 1, with B3a and B3b before 1.2.

| phase | steps | holder can then | funds-path (class B) |
|---|---|---|---|
| 1 cells and the time line | 1.1 to 1.7 | **M-G1: the dashboard shows the grid (heading, axis row, rows, label cards, cells with tags, rings, rail marks, bars, amounts, variant marks, the hover card); a click, Enter or Space opens the wallet** | none (display only) |
| 2 wide grids | 2.1 to 2.3 | **M-G2: earlier epochs, sideways scroll, "more →", arrow keys between cells, Esc and the crumb return to the cell** | none |
| 3 order | 3.1 to 3.4 | **M-G3: the order button, the menu, right-click, arrows, drag; the order is kept on this computer** | none (3.1 writes a local settings file; not a save file) |
| 4 the arrival banners | 4.1 4.2 | **M-G4: the two amber banners, Main (Open and Dismiss) above variant (Dismiss)** | none |
| 5 footer and key | 5.1 5.2 | **M-G5: footer totals, the key, Tab order complete** | none |
| 6 owed rows, errata, the walk | 6.1 6.2 | regtest rows on a real node; goldens; the whole walk | tests only |

**No step is class B.** Steps that sum or print amounts (1.1, 1.2, 1.5, 5.1) touch the integer-satoshi invariant of
`CLAUDE.md` (sums are `u64` sats, shown through the built `sbtc`; never a float) and are display-only; the controller
reads their amount rows. Step 3.1 and 4.1 write the local `grid-settings` file: a convenience, failures silent (GR-21
item 6); it holds no key, no coin and no set id in clear (a hashed key), so it is not funds-path, but its row
`grid_order_remembered_hashed` is read as a privacy row.

## Test seams

- **Where new tests live.** Model rows: `crates/refugium-view/tests/grid.rs`. Screen rows (marked `(gui)`):
  `crates/mr-gui/tests/grid_behaviour.rs`, driven by the scripted core and clock of the existing behaviour tests
  (`test_hooks`, `tests/common`); nothing reaches a real node, cookie or network. Regtest rows (6.1):
  `crates/refugium-view/tests/regtest_grid.rs`, `#[ignore]`d.
- **The fake read.** The fixture of GR-23 (three refuges, tip `blocks` 1,302,560; a row's own H, o, d override) is built
  from typed labels in `crates/refugium-view/tests/fixtures/grid/` (one file per label the rows print, verbatim), so a
  row and its spec text cannot drift. The model takes the read, `blocks`, the tip's `mediantime`, the epoch answers
  (screens B2's typed seam) and the dismissed set as arguments: no clock, no file, no node.
- **Settings file.** `grid-settings` lives in the app-data folder the built `last-save-path` uses; tests give it a
  temporary directory through the same override; no test reads the user's real one.
- **mr's own functions.** `wait_text`, `Lead::from_days(180).blocks`, `height_band` come from mr-codec (the pin); no row
  hard-codes 25,920 as the source of S (a row may assert it equals the library's value).
- **Start-up side effects.** None added: the settings file is read when the dashboard opens and written on a choice,
  a move or a Dismiss.

## Rulings and the spec

STOP-P1 is RULED (Brian 2026-11-19, option (a) of C:agent-reports/architect-grid-plan-stops.md Q1, recorded in C:briefs/author-grid-variant-banner.md at coordinator 56ecb7ecb): an arrived coin that only a hidden variant (e, s > 0) of a cell holds still raises a banner, with a variant body (T-GR-117 to T-GR-119) and no Open button. Brian's later 2026-11-19 rulings (C:briefs/author-grid-two-banners.md at coordinator 2513b5a1a, the spec's Q-57 to Q-59) replace its mixed case: Main arrivals and variant arrivals are two stacked banners, the Main banner above, each judged over its own coins and dismissed on its own, and T-GR-119 is reworded; the spec applies them in GR-10, GR-12 and E-G12, and 4.1 and 4.2 carry their rows. GR-25 is otherwise all ruled. Three reading points of this plan (not product points; the
report lists them): (1) UI spec errata E-G1 to E-G6, E-G9, E-G11 and E-G8 are applied with the build in the UI spec
file as the screens plan applies its E1 to E12 (GR-20's heading: "applied with the build"; E-G8's "the UI spec file is
frozen and is not edited here" is read as the spec's own file, not the build's); E-G7 edits the parent spec file; E-G10
is already in GR-17.3 and E-G12 in GR-12. (2) `grid_one_refuge_no_order_controls` lands at 5.2 because it asserts the key's lines 6 and 7.
(3) The lock-kind regtest rows (6.1) assume a date in the past at creation and a height ahead, as the screens plan's R4.

**Five filed spec minors, ruled** (architect, Claude Opus 5.5, 2026-11-19, C:agent-reports/architect-grid-plan-stops.md
Q2 to Q6; the spec text is unchanged; they bind the build as GR-25's rulings do, each GREEN closing its FOLLOWUPS line):
(Q2, `grid-spec-r1-m10`, GR-6) when the first coins lie in two or more wallets with different N, the ring's N is the
smallest N among those wallets that have one (no arc only when none has one). (Q3, `grid-spec-r1-m12`, GR-10.6) back
from wallet (k, e) by Esc or "All refuges" when epoch e lies past the row's extent (GR-3.6; its coins were sent away),
focus is on the row's last cell under GR-3.6, by GR-10.6's same rule (scrolled into view; the earlier epochs shown when
it lies among them). (Q4, `grid-spec-r1-m15`, GR-9.6, GR-14.2) a press on a cell that moves more than 4 px pans the
track and does not open the wallet; a press on Move up or Move down (a disabled one too, as any press on the label card)
that moves more than 4 px picks the row up and does not move it a place; a release within 4 px is a click. (Q5,
`grid-spec-r2-m5`, GR-10.5) a read that ends with the order menu open closes it as Esc does (focus returning to where it
was), then GR-10.5's after-read rules apply to that element. (Q6, `grid-spec-r2-m7`, GR-8.1) when the pointer leaves the
cell and the card it showed while keyboard focus is on another cell, the focused cell's card shows, unless Esc closed
that card since focus came to its cell.

## Steps

Each step: its rows (name, expected, why the RED fails, the plausible wrong implementation each catches), the FILTER,
CHANGE and SEAM lines the gate counts, the tests that change, the errata and FOLLOWUPS it closes. Row tables: `| row |
step | expected | RED fails because | catches |`. A spec row's expected cell reads "TRACE" (the Rule and Expected
cells in GR-23, binding). Rows marked `(gui)` are in mr-gui's `grid_behaviour`, `grp_regtest_` rows in
refugium-view's `regtest_grid`, all others in refugium-view's `grid`. In a RED the stub returns an empty value, so the
first assertion fails with `left` the empty value and `right` the named text or number; no row fails by panic or compile
error. `SEAM` lines name tests that exist only after the screens build; the gate counts them in built mode only.

**Gate commands every step runs** (once to a file, then grep `^FAIL`, `^RESULT` and the nextest `Summary`):
`PLAN=design/PLAN_grid.md SPEC=design/SPEC_grid.md COV=design/PLAN_grid-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md STEPS="<step>" bash scripts/plan-grid-gate.sh built` (the script is not executable: run it with `bash`) for the counts; the step's RED command is its FILTER line as
`cargo nextest run --locked -p <pkg> --test <target> -E 'test(=a) | test(=b)'`, expected "N tests run, N failed".
Full gate at each phase's last step: see "The full gate". **Golden commit:** a step that changes pixels of a dashboard
golden ends with one extra commit that re-blesses only the goldens whose compare failed, named in its message (GR-22).

### Phase 1: cells and the time line

**1.1: the cell model.** GR-2's terms as pure functions in `dashboard/grid.rs`: cells and wallets, amounts (variants
counted), the coin's opening and F, L, due and soon, the opening path, time-lock and calendar cells and Hp, no-lock
refuge detection, the tag of a cell. Errata E-G2, E-G9 (first sentence only) and E-G11's wording are applied to the UI
spec at this step's GREEN.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_coin_opening_oldest | 1.1 | TRACE | F is none | taking the newest coin; the earliest lock of a part |
| grp_cell_amount_and_state | 1.1 | amount = sum of every counted output of every wallet of the cell (confirmed and unconfirmed, slots 0 and above) in `u64` sats; empty exactly when 0; <ROW TOTAL> = the sum over every epoch, drawn or not | the stub amount is 0 | counting only slot 0; summing only confirmed; a float sum |
| grp_first_coins_left_soon_due | 1.1 | F is the smallest opening over all coins of all wallets of the cell; first coins are those at F; L = F - blocks; due at L at most 0; soon at 0 < L < S where S equals the library's `Lead::from_days(180).blocks`; path date when F comes from an epoch date, wait otherwise, a tie date; no confirmed output: the opening of a coin confirmed at blocks + 1; an unconfirmed output of a wait member with no epoch date has none | F is none | S written as 26,000; a tie read as wait; due at L below 0 |
| grp_time_lock_and_no_lock_detection | 1.1 | a part `from 2031-01-01` with no `from height` makes a time-lock epoch date (the earliest of several parts; `<DATE>` as printed); a part with `from height` never; "from after the year 9999" is none; the axis is a time lock when wallet (k, 0) has one; a label whose every part ends ` any time` (`2 of @0, @1, @2 any time`) is a refuge with no lock, `@0 any time; @1 from height 1,260,000 (...)` is not | detection returns none | reading "any time" as the whole label; one part ending ` any time` deciding; reading a `from height` label as a calendar |
| grp_calendar_cell_hp | 1.1 | tip blocks 1,302,560, mediantime 1,893,456,000: `from 2031-01-01` gives Hp = tip + 52,560, `from 2033-01-01` tip + 157,824, `from 2030-03-01` tip + 8,496 (plain division, no rounding), `from 2029-12-22` tip - 1,440; with mediantime 1,893,456,300 (300 s later), `from 2031-01-01` gives tip + 52,559 (31,535,700 / 600 = 52,559.5, not rounded); a calendar cell has no F, L, ring, rail mark or leader and its opening path counts as date | Hp is none | rounding; using the date at noon; giving the cell an F from Hp |
| grp_tag_table | 1.1 | one tag at most, the first coins' state: Empty (empty), Open to heir (funded and epoch e open, or first coins due), Move soon (date path, e inside the lead), Refresh soon (wait path, first coins soon), Funded; a calendar cell by kind whatever its lock format (Open to heir when e is open, Move soon inside the lead, else Funded, Empty when empty); no tag with d(k) refused or with no opening; d(k) none follows SP-2 "Kinds when d(k) is none"; no second pill | every cell has no tag | a second pill "Move now"; a calendar cell untagged; a refused row tagged |

FILTER 1.1 refugium-view grid 6 grid_coin_opening_oldest grp_cell_amount_and_state grp_first_coins_left_soon_due grp_time_lock_and_no_lock_detection grp_calendar_cell_hp grp_tag_table

**1.2: cell texts.** Reading lines, second reading lines, hover-card lines, label rule lines and the accessible names, as
pure functions; `about_when` in `dashboard/format.rs` (GR-21 item 12). Errata E-G7 (the parent spec's SP-6 and T-DB-04
row) and E-G8 (UI §5.4) are applied at this step's GREEN. The T-GR texts live in one module; every text is plain. E-G7 edits text
`scripts/spec-gate-screens-plan.sh` checks (every T- id the parent names must be defined in its SP-14), so the parent names
no T-GR id. SP-6's line (parent :111) is written "in the grid cell the line reads the short form "opens about <Mon> <YYYY>
at the latest" (design/SPEC_grid.md GR-18), and the full T-DB-04 stays in the cell's hover card", so it still names T-DB-04
(a T-DB-04 named nowhere outside its table fails the gate); the T-DB-04 table row (parent :206) and its quote row keep
their text; the GREEN runs `bash scripts/spec-gate-screens-plan.sh design/SPEC_screens_plan.md` once to a file, last line
`spec-gate-screens-plan: PASS`.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_wait_cell_floor | 1.2 | TRACE | texts are empty | taking the earlier of h + N and the floor; a date floor ignored |
| grid_cell_both_dates | 1.2 | TRACE | the second line is empty | opening at the later of the two dates |
| grid_seconds_wait_cell_has_no_state | 1.2 | TRACE | reading line is empty | inventing a block wait from seconds |
| grid_refused_row | 1.2 | TRACE | T-GR-26 and T-GR-13 absent | tagging a refused row |
| grid_rule_line_texts | 1.2 | TRACE | rule line empty | "52,560 blocks" without its day range |
| grid_cell_short_reading_lines | 1.2 | TRACE | reading lines empty | the full T-DB-04 in the cell; the later bound's month |
| grid_calendar_cell_reading_line | 1.2 | TRACE | T-GR-100 absent | printing a month name or a height |
| grid_calendar_cell_past_date | 1.2 | TRACE | T-GR-104 absent | "opens" for a past date |
| grid_wait_cell_calendar_line | 1.2 | TRACE | second line empty | a calendar cell instead of a wait cell |
| grid_due_hover_by_target | 1.2 | TRACE | hover lines empty | T-GR-41 where a target exists; a second pill |
| grid_hover_card_texts | 1.2 | TRACE | card lines empty | T-WS-09 missing before T-GR-36 |
| grp_about_when | 1.2 | `about_when` of "2036-02-21" is "about Feb 2036"; an early edge past 9999 gives "after the year 9999" (reading line "opens after the year 9999"); no tip gives T-GR-96 "opens at block 1,312,560"; a stored tip gives the same short form | stub is empty | the later bound's month; converting a height itself |
| grp_gr18_texts_verbatim | 1.2 | every text of GR-18's table that the model or the screen shows is held once in the texts module and equals the spec's text with its placeholders; no text holds "card" or "hidden" | the module is empty | a reworded text; "card" in T-GR-61 or T-GR-84 |
| grp_a11y_names | 1.2 | T-GR-14, T-GR-56 (no tag part with d(k) refused), T-GR-52 to T-GR-55, T-GR-57, T-GR-58, T-GR-90 to T-GR-93 equal their texts with <R>, <EPOCH A11Y> (the built `epoch_a11y`), <TAG> and <n> of <K> | names empty | "Epoch 0" for Origin; the tag with a second pill |

FILTER 1.2 refugium-view grid 14 grid_wait_cell_floor grid_cell_both_dates grid_seconds_wait_cell_has_no_state grid_refused_row grid_rule_line_texts grid_cell_short_reading_lines grid_calendar_cell_reading_line grid_calendar_cell_past_date grid_wait_cell_calendar_line grid_due_hover_by_target grid_hover_card_texts grp_about_when grp_gr18_texts_verbatim grp_a11y_names

**1.3: the window, the scale, the placement and the footer sums.** GR-3 items 3 to 6, GR-5.1, GR-5.5 as numbers: left
edge, "earlier" count and button text, scale P, tau, tick step k, extent, ideal x and placement, leaders, rail marks, the
footer's epoch cells. Errata E-G3. FOLLOWUPS `grid-spec-r3-i1` closes here.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_window_starts_at_oldest_funded_epoch | 1.3 | TRACE | left edge is 0 | counting a due wait cell outside the window; remembering the choice |
| grid_no_funded_cell_subtitle | 1.3 | TRACE | T-GR-04 absent | edge at the tip |
| grid_window_shows_due_wait_cell | 1.3 | TRACE | cell x is 0 | placing the cell at F instead of its epoch date (STOP-G12) |
| grid_rows_draw_to_one_epoch_past | 1.3 | TRACE | extent is 0 | drawing to mr's last epoch; d(k) none read as an error |
| grid_scale_per_shortest_delta | 1.3 | TRACE | scale is 0 | a fixed 131 px per year; the longest delta |
| grid_tick_labels_thin | 1.3 | TRACE | k is 0 | measuring the label; k = 50 not reached |
| grid_scale_counts_time_lock_delta | 1.3 | TRACE | P is none | a time-lock refuge ignored in P |
| grid_calendar_date_placement_future | 1.3 | TRACE | x is 0 | placing by F; rounding Hp |
| grid_calendar_date_placement_past | 1.3 | TRACE | x is 0 | drawing a cell left of the edge |
| grid_empty_cell_ideal_x | 1.3 | TRACE | x is 0 | an empty wait cell at its F; a mark for a funded unconfirmed cell |
| grid_no_opening_cell | 1.3 | TRACE | placement is 0 | reading "any time" as a whole label; any part ending ` any time` deciding (the two mutants of `grid-spec-r3-i1`) |
| grid_footer_cells_131_wide | 1.3 | TRACE | widths are 0 | footer cells aligned to the time line |
| grp_cell_placement_and_leaders | 1.3 | cells in epoch order at the larger of ideal x minus 62 px and the previous right edge plus 8 px; a leader exactly when cell top-centre and rail mark differ by more than 1 px; track ends 16 px right of the rightmost cell; a yearly row has 7 px gaps | no placement | sorting cells by F; a leader for a 1 px offset |
| grp_rail_marks | 1.3 | amber X at F's x for Open to heir, Move soon, Refresh soon; ice dot for Funded; empty date cell a dim dot at its date's x; dashed dot at min(tip + N, H(d(k))) on an empty d(k) wait cell, tip + N without an epoch date, none with no d(k); no mark for a calendar cell, a no-opening cell, a refused row, a funded cell with no F | no marks | an X for Funded; a dashed dot on a funded cell |
| grp_axis_and_heading_texts | 1.3 | T-GR-02 or T-GR-04, T-GR-07 with T-GR-08 `block(blocks)`, T-GR-09 "+<n> yr" on the multiples of k, T-GR-10 "Total <TOTAL>"; the footer cell sums, their open-to-heir sums | texts empty | a "+1 yr" on every tick at 18.7 px |

FILTER 1.3 refugium-view grid 15 grid_window_starts_at_oldest_funded_epoch grid_no_funded_cell_subtitle grid_window_shows_due_wait_cell grid_rows_draw_to_one_epoch_past grid_scale_per_shortest_delta grid_tick_labels_thin grid_scale_counts_time_lock_delta grid_calendar_date_placement_future grid_calendar_date_placement_past grid_empty_cell_ideal_x grid_no_opening_cell grid_footer_cells_131_wide grp_cell_placement_and_leaders grp_rail_marks grp_axis_and_heading_texts

**1.4: the wait ring.** The arc as an angle and a colour. FOLLOWUPS none.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_ring_drains_from_twelve | 1.4 | TRACE | arc is 0 | the arc growing as time passes; ending at 12 o'clock |
| grid_ring_follows_date_path | 1.4 | TRACE | arc is 0 | the oldest wait coin's arc on the date path |
| grp_ring_cases | 1.4 | arc fraction L / N clamped to 0..1, none once due; amber while soon else ice-300; only unconfirmed wait coins: full arc, ice-300; empty wait cell: bezel and track, no arc; first-coins wallet with no N (seconds): no arc; d(k) refused and a calendar cell: no arc; first coins in a wallet with N 1,000 and a variant with N 500 (same F): the arc is L / 500 (Q2) | stub arc is 0 | an arc on a refused row; amber at L above S |

FILTER 1.4 refugium-view grid 3 grid_ring_drains_from_twelve grid_ring_follows_date_path grp_ring_cases

**1.5: the panel on screen (replaces the stub grid).** `ui/dashboard/grid.slint` draws, in the dashboard panel, the
heading row, axis row (corner, today line, ticks, chip), the rows (rail, label card, glyph, rule line, row total, cells
with faces, bars, rings, marks, leaders, tags), the past zone, the footer left empty of cells (5.1); a click, Enter or
Space on a cell calls the open-wallet entry of A4; the focus-row entry stays the crumb's and lands on that row's first drawn cell (`grid_crumb_row_focus`, which the SEAM row `scp_breadcrumb_and_esc` also asserts). The stub buttons are deleted.
Errata E-G1 and E-G5. FOLLOWUPS `mrgui-w3d-balance-to-grid` and `grid-amount-fit` (the line in
`grid-spec-faithfulness-deferred-minors`) close at this GREEN.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_cell_opens_wallet (gui) | 1.5 | TRACE | no cell | opening only funded cells |
| grid_rail_is_label_top_edge (gui) | 1.5 | TRACE | no rail | a top border on the card |
| grp_panel_replaces_stub (gui) | 1.5 | with a read with amounts the panel holds the heading T-GR-01, T-GR-02, the axis row, one row per refuge and the footer; with no read with amounts none of it and the SP-6 panel text stands; no stub button remains | the panel is empty | drawing the grid with no read |
| grp_label_card (gui) | 1.5 | the card 224 x 203 px, glyph by wait or date refuge, name, rule line (T-GR-11, T-GR-99, T-DB-05 or T-DB-06, T-GR-12, T-GR-13 in place), row total, accessible name T-GR-14, role `groupbox`; rows the tallest cell plus 32 px | no card | the date glyph on a wait refuge |
| grp_cell_faces (gui) | 1.5 | cell 124 x 236 px (the row's tallest height), instrument (calendar page or stopwatch with the ring and numeral, Origin's shield), reading line (wraps, never truncated), bar well (height = amount over the largest drawn cell times 58 px, at least 3 px; empty stub; gradient, solid, hatched by tag), amount in the built `sbtc` form, tag pill with its word and icon; rest, pointer, focus and selected looks; no move, refresh or bulk button | no cell faces | truncating the reading line; colour-only tags |
| grp_amount_fit (gui) | 1.5 | at scale 1, 1.5 and 2 the value "0.15000000" in 14 px Plex Mono fits the 112 px inside a cell, the unit wraps, the tag lines fit 124 px | cells are unmeasured | a value that breaks |
| grp_time_line_on_screen (gui) | 1.5 | past zone `surface-100` from the left edge to the today line, the today line 2 px at the tip's x, tick marks every 52,560 blocks; the track is 644 px at a 960 px window | nothing drawn | reduced opacity for the past |
| grid_crumb_row_focus (gui) | 1.5 | TRACE | no cell is named T-GR-56 | focusing the row's last cell; focusing the page |

FILTER 1.5 mr-gui grid_behaviour 8 grid_cell_opens_wallet grid_rail_is_label_top_edge grp_panel_replaces_stub grp_label_card grp_cell_faces grp_amount_fit grp_time_line_on_screen grid_crumb_row_focus

CHANGE 1.5 mr-gui round_screens 2 w38_every_screen_shift_tab_back_one_forward_one round_screens_contrast
SEAM 1.5 mr-gui screens_plan_behaviour 2 scpp_stub_grid_opens_wallet scp_breadcrumb_and_esc

SP-19-style change list for 1.5 (GR-22): `w38_every_screen_shift_tab_back_one_forward_one` and `round_screens_contrast`
gain the grid's elements and colours (rewritten in the RED commit); the three `screens_match_their_goldens_at_scale_*`
tests change pixels: the dashboard goldens are re-blessed in their own commit (the fixture `dashboard-overview-*`
goldens do not change: GR-21 item 11). The two SEAM rows keep their assertions and change their lookup from the stub's
`<W>` button to the cell's accessible name T-GR-56 (rewritten in the RED commit).

**1.6: the hover card.** Pointer and focus open the 320 px card below the cell (above in the last row), kept inside the
panel, accessible role `text` in Slint, not focusable; Esc closes, focus stays; the latest event wins; the selected look eases by pointer
over 180 ms (M10 recipe) and at once by focus.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_hover_card_opens_on_focus_and_esc_closes (gui) | 1.6 | TRACE | no card | closing on Esc by moving focus |
| grid_hover_card_above_in_last_row (gui) | 1.6 | TRACE | card has no position | always below |
| grid_hover_card_selected_look_eases_on_pointer (gui) | 1.6 | TRACE | no eased look | easing the focus path; animating the card |
| grid_hover_latest_event_wins (gui) | 1.6 | TRACE | no card | two cards at once |
| grp_hover_card_look_and_stays (gui) | 1.6 | a 320 px bubble, 12 px point on the cell's centre (kept when the card shifts), `surface-300`, accessible role `text` in Slint; stays open while the pointer is on the cell or the card, closes when the pointer leaves both, when focus leaves, and when a read ends; with focus on cell A, the pointer entering then leaving cell B shows A's card again, and after Esc on A it does not (Q6); no animation on the card | no card look | a card that closes when the pointer moves onto it |

FILTER 1.6 mr-gui grid_behaviour 5 grid_hover_card_opens_on_focus_and_esc_closes grid_hover_card_above_in_last_row grid_hover_card_selected_look_eases_on_pointer grid_hover_latest_event_wins grp_hover_card_look_and_stays

**1.7: variant marks.** The count chip and the two shelves (GR-17.3), painted under every cell, taking no placement space.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_variant_marks_geometry (gui) | 1.7 | TRACE | no marks | stack lines instead of shelves; the next cell moving |
| grid_variant_coins_lead_the_cell (gui) | 1.7 | TRACE | no chip | counting only slot 0 |

FILTER 1.7 mr-gui grid_behaviour 2 grid_variant_marks_geometry grid_variant_coins_lead_the_cell

**Phase 1 ends here: the holder-testable grid (M-G1).** Full gate, then the golden commit.

### Phase 2: wide grids

**2.1: earlier epochs, the scroll and the "more →" marker.**

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_more_marker_looks (gui) | 2.1 | TRACE | no marker | a new colour; the leftmost instead of the most urgent |
| grid_sticky_column_scrolls_sideways (gui) | 2.1 | TRACE | no scroll | scrolling the label column away |
| grp_earlier_button_on_screen (gui) | 2.1 | T-GR-03 (T-GR-27 for one) shows only when an epoch lies before the window; pressing it draws the cells and reads T-GR-05, pressing again hides them; the choice is forgotten at the next dashboard opening; the model's window numbers of 1.3 are the ones drawn | no button | remembering the choice |
| grp_scroll_inputs (gui) | 2.1 | Shift with the wheel, a sideways wheel and a drag on the track pan it; no scroll bar; the track, ticks, chip and footer cells move together while the corner, label column and "All refuges" stay; the scroll position is not remembered; a press on a cell moved more than 4 px pans the track and opens no wallet, moved 4 px or less it opens the wallet (Q4) | no scroll | a scroll bar |

FILTER 2.1 mr-gui grid_behaviour 4 grid_more_marker_looks grid_sticky_column_scrolls_sideways grp_earlier_button_on_screen grp_scroll_inputs

**2.2: keys on a focused cell (STOP-G13).**

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_left_right_move_focus_in_row (gui) | 2.2 | TRACE | keys do nothing | wrapping at the ends |
| grid_up_down_move_between_rows (gui) | 2.2 | TRACE | keys do nothing | reordering on Up and Down; ties going right |
| grp_paging_keys_page_the_page (gui) | 2.2 | the paging keys page the dashboard, never the grid sideways | keys scroll the grid | paging the track |

FILTER 2.2 mr-gui grid_behaviour 3 grid_left_right_move_focus_in_row grid_up_down_move_between_rows grp_paging_keys_page_the_page

**2.3: opening the grid.** (The crumb's refuge part is 1.5's; focus after a read is 3.2's.) Esc and
"All refuges" from a wallet land on its cell, scrolled in (earlier epochs shown if needed); any other opening: the
page, the window at its start.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_esc_from_wallet_focuses_its_cell (gui) | 2.3 | TRACE | focus is on the page | showing the window at its start after T-GR-03 |
| grp_back_past_row_end (gui) | 2.3 | with d(0) = 2 and wallet (0, 5) the row's only funded cell past epoch 2, wallet (0, 5) is opened, then a read finds it empty (its coins sent away); Esc back: focus is on cell (0, 3) (X + 1, GR-3.6), scrolled into view (Q3) | focus is on the page | focus on the page or the order button |

FILTER 2.3 mr-gui grid_behaviour 2 grid_esc_from_wallet_focuses_its_cell grp_back_past_row_end

### Phase 3: order

**3.1: orders and the settings file (model).** Errata E-G4 at this GREEN.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_sorts_and_ties | 3.1 | TRACE | order is empty | ties out of creation order |
| grid_sort_calendar_refuge_by_placement | 3.1 | TRACE | order is empty | a calendar refuge after every refuge with an F |
| grid_move_switches_to_your_order | 3.1 | TRACE | state is none | starting from the stored order |
| grid_new_refuge_joins_end | 3.1 | TRACE | order is empty | the new refuge first |
| grid_order_remembered_hashed | 3.1 | TRACE | no file | the set id or a refuge name in clear |
| grp_settings_file_robustness | 3.1 | written as `.tmp`, flush, rename; failures silent; a write keeps the other Refugia's records; a file that does not parse or has another `v` is absent and replaced at the next write; txid in the dismissed hash is hex; with the override pointing at a folder whose path runs through a regular file (so the `.tmp` create fails), a choice of order applies for the session, nothing is shown, nothing panics, and no file appears | no writer | overwriting other Refugia; an error shown or a panic on a failed write |

FILTER 3.1 refugium-view grid 6 grid_sorts_and_ties grid_sort_calendar_refuge_by_placement grid_move_switches_to_your_order grid_new_refuge_joins_end grid_order_remembered_hashed grp_settings_file_robustness

**3.2: the order button, the menu, right-click, Shift+F10.** The order button (here) and the handle strip (3.3) are drawn at every K; GR-9.9's K = 1 absence is built at 5.2, so
`grid_one_refuge_no_order_controls`'s RED fails on the order button being drawn.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_order_menu_items (gui) | 3.2 | TRACE | no menu | opening on a cell's right-click |
| grid_order_menu_up_down (gui) | 3.2 | TRACE | no menu | wrapping; Tab not closing |
| grid_shift_f10_opens_menu (gui) | 3.2 | TRACE | no menu | focus not returning |
| grp_order_button_and_menu_look (gui) | 3.2 | the button 224 x 44 px, name T-GR-50; the menu 196 px, heading T-GR-51 not an item, items 44 px, check column, role `list-item` with `accessible-checked`; choosing applies at once, closes, focus returns, the button's description T-GR-58 until the next focus change; a right-click in the first column (gaps and "All refuges" included) opens it at the pointer; Esc and a click outside close it | no button | the heading taking focus |
| grp_focus_after_read (gui) | 3.2 | after a read the focused element keeps focus when it still exists; a cell no longer drawn passes focus to the order button (to the row's first drawn cell when K = 1, which the 5.2 row `grid_one_refuge_no_order_controls` asserts with the button absent); a read without amounts while focus is in the panel moves focus to Recheck balance (T-RB-01); a read that ends with the menu open (opened by Shift+F10 on an arrow) closes it and focus is on that arrow (Q5) | focus is lost | losing focus to the page |

FILTER 3.2 mr-gui grid_behaviour 5 grid_order_menu_items grid_order_menu_up_down grid_shift_f10_opens_menu grp_order_button_and_menu_look grp_focus_after_read

**3.3: the handle strip and the arrows.**

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_arrows_focus_and_ends (gui) | 3.3 | TRACE | arrows do nothing | focus left on the disabled arrow |
| grp_handle_strip_and_disabled (gui) | 3.3 | the strip 44 px with Move up, the grip, Move down; names T-GR-52, T-GR-53; the top row's Move up and the bottom row's Move down at 0.5 opacity, no press, cursor `not-allowed`, descriptions T-GR-54, T-GR-55; nothing else on the grid is disabled | no strip | disabling the order button |

FILTER 3.3 mr-gui grid_behaviour 2 grid_arrows_focus_and_ends grp_handle_strip_and_disabled

**3.4: drag, the announcement, instant keys.**

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_drag_esc_puts_back (gui) | 3.4 | TRACE | no drag | a click picking the row up |
| grid_move_announcement (gui) | 3.4 | TRACE | no description | the description staying after the next focus change |
| grid_read_ends_during_drag (gui) | 3.4 | TRACE | drag not cancelled | a drop after the read |
| grid_keyboard_changes_instant (gui) | 3.4 | TRACE | motion runs | animating a reorder |
| grp_drag_ghost_and_drop_line (gui) | 3.4 | a press without movement does nothing; more than 4 px picks the row up (cursor `grab`, then `grabbing`); source card and rail dashed `line-focus`; a ghost 56 px with one chip per drawn cell; a 2 px drop line only between rows or at either end; a release outside the panel puts the row back; a move from a computed order makes Your order active; a press on Move up or Move down (enabled or disabled) moved more than 4 px picks the row up and the arrow does not move it (Q4) | no drag | a drop line between a row and itself |

FILTER 3.4 mr-gui grid_behaviour 5 grid_drag_esc_puts_back grid_move_announcement grid_read_ends_during_drag grid_keyboard_changes_instant grp_drag_ghost_and_drop_line

### Phase 4: the arrival banners

**4.1: arrived coins and the dismissed set (model).** Uses 3.1's writer; errata none (E-G12 is already in this spec's GR-12; this step's rows check it).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_banner_arrived_coin | 4.1 | TRACE | no banner | a coin before the epoch date raising it |
| grid_banner_dismiss_until_new_coin | 4.1 | TRACE | set is empty | clearing the set on every read |
| grid_no_d2_banner | 4.1 | TRACE | the RED stub returns a D-2 banner for a Refresh soon cell | a D-2 banner for the most urgent cell |
| grid_calendar_cell_tags_by_kind | 4.1 | TRACE | tags or banner empty | confirmed calendar coin raising the banner; no Open tag |
| grid_banner_variant_only | 4.1 | TRACE | no banner | T-GR-67 or T-GR-68 and an Open target for a coin only a variant holds; an empty Main banner drawn above it; T-GR-117 for an unconfirmed one |
| grid_banner_variant_only_several | 4.1 | TRACE | no banner | one variant body naming one cell for coins in two; <COUNT> counting variant wallets, not cells |
| grid_banner_both_stacked | 4.1 | TRACE | no banner | one banner for both kinds; the variant banner first; <AMOUNT> or <COUNT> adding the other banner's coins or cells; a cell of both banners counted in one only |
| grid_banner_dismiss_each | 4.1 | TRACE | set is empty | one Dismiss hiding both banners; a new coin of one kind raising the other banner again |
| grid_banner_confirmed_over_own_coins | 4.1 | TRACE | no banner | the confirmed or unconfirmed body or <HEIGHT> judged over every arrived coin |
| grid_banner_coin_own_opening | 4.1 | TRACE | no banner | "Your heirs can spend these coins now" (T-GR-67, T-GR-117) or "Once it confirms your heirs can spend it at once" (T-GR-68, T-GR-118) for a floored wait's or a calendar floor's coin before h + N; a coin that came before the floor raising it; a wallet with no epoch date judged against a missing H |
| grp_banner_texts_and_set | 4.1 | the model gives zero, one or two banners in the order Main then variant; each banner's cells are the cells (k, e) holding one of its own arrived coins not in the set (the Main banner's: in wallet (k, e); the variant banner's: in a hidden variant), in refuge then epoch order; Main: T-GR-67 with its newest coin's confirmation height when it has one cell and every coin confirmed, T-GR-68 when it has one cell and any coin unconfirmed, T-GR-69 with <COUNT> its cells for two or more, <W> its first cell and the Open target that cell's wallet; variant: T-GR-117, T-GR-118 or T-GR-119 by the same rules over its own coins, <W> its first cell and no Open target; each <AMOUNT> its own coins only; Dismiss on one banner adds only its coins to the set; the set is per Refugium in the settings file, one "dismissed" list for both banners; a spent coin leaves the set at the next read that does not list it; with the settings write failing (as 3.1's row), Dismiss still hides that banner for the session and nothing is shown | texts empty | counting variant coins in another cell or in the Main banner; an Open target on the variant banner |

FILTER 4.1 refugium-view grid 11 grid_banner_arrived_coin grid_banner_dismiss_until_new_coin grid_no_d2_banner grid_calendar_cell_tags_by_kind grid_banner_variant_only grid_banner_variant_only_several grid_banner_both_stacked grid_banner_dismiss_each grid_banner_confirmed_over_own_coins grid_banner_coin_own_opening grp_banner_texts_and_set

Row `grid_no_d2_banner` asserts an absence, so its RED is not a failing assertion: the RED commit makes the stub banner
function return a banner for any Refresh soon cell, so the row fails; the GREEN removes that.

**4.2: the banners on screen.** Errata E-G6.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_banner_open_button (gui) | 4.2 | TRACE | no banner | opening the wrong wallet |
| grp_banner_on_screen (gui) | 4.2 | each banner the amber notice above the grid panel, below the read line, full width, its own heading T-GR-66, body by case; with both shown the Main banner above the variant banner, 16 px (`space-5`) apart, and one shown alone in the top place; the Main banner's buttons T-GR-70 and T-GR-71, the variant banner's T-GR-71 alone, all always enabled; each banner one selectable block; Tab order the Main banner's T-GR-70, its T-GR-71, the variant banner's T-GR-71, then the panel (GR-10.1); Dismiss on one banner hides that banner only and persists; focus on a Dismiss that hides its banner moves to the other banner's first button when shown (from the Main banner's Dismiss to the variant banner's T-GR-71, from the variant banner's to the Main banner's T-GR-70), else to the panel's first Tab stop (GR-10.5); a read that leaves the focused Main banner nothing to show (its coin spent) moves focus to the variant banner's T-GR-71, and a read that ends without amounts while focus is on a banner moves it to Recheck balance (T-RB-01) | no banner | showing a banner with no arrived coin; one block for both banners; focus lost after Dismiss or after a read removes the focused banner |

FILTER 4.2 mr-gui grid_behaviour 2 grid_banner_open_button grp_banner_on_screen

### Phase 5: the footer and the key

**5.1: the footer row.**

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_footer_totals (gui) | 5.1 | TRACE | no footer | a footer total that differs from the header |
| grp_footer_on_screen (gui) | 5.1 | 54 px, 2 px top border, "All refuges" sticky under the label column, one 131 px cell per epoch index with T-GR-73 and the sum and T-GR-74 in amber 12 px Plex Mono when any cell is Open to heir; each cell text one selectable block; the scroll width is the larger of the extent and the footer's total | no footer | a non-selectable footer |

FILTER 5.1 mr-gui grid_behaviour 2 grid_footer_totals grp_footer_on_screen

**5.2: the key and the tab order.** Ten lines in GR-13.3's order below the panel. FOLLOWUPS `grid-spec-r3-i2` closes here
(its last row). Errata none.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grid_tick_every_52560_blocks (gui) | 5.2 | TRACE | no key line | ticks at another spacing |
| grid_cell_tags_by_first_coins (gui) | 5.2 | TRACE | no key | a second pill; "Move now" |
| grid_variant_explainer_cites_boards (gui) | 5.2 | TRACE | no comment | the comment far from the text |
| grid_one_refuge_no_order_controls (gui) | 5.2 | TRACE | controls remain | arrows disabled instead of absent |
| grid_tab_order (gui) | 5.2 | TRACE | order is wrong | key lines taking Tab stops |
| grp_key_lines (gui) | 5.2 | the lines in order: five tag pills with glosses (the Open to heir pill alone), calendar glyph and T-GR-79 beside the stopwatch glyphs and T-GR-80, T-DB-05 or T-DB-06 when any wait refuge is on the grid, the mark line T-GR-81, bars T-GR-82 and T-GR-83, the grip line T-GR-84 and the sort line T-GR-85 (neither with K = 1), the stack line T-GR-86 only when a drawn cell carries marks, the scroll hint T-GR-87 only while the track is wider than the panel, the tick line T-GR-94; 14 px `ink-caption`, no box, 1 px separators, no Tab stops | no key | the scroll hint always on |

FILTER 5.2 mr-gui grid_behaviour 6 grid_tick_every_52560_blocks grid_cell_tags_by_first_coins grid_variant_explainer_cites_boards grid_one_refuge_no_order_controls grid_tab_order grp_key_lines

### Phase 6: owed rows, goldens and the walk

**6.1: the lock-kind rows on a real node.** Regtest, Core 31.1 (settled; agents have no signet node), `scripts/regtest.sh`'s
`EXPECT_310100` raised by 3 and its Core 31.1 `FILTER` widened to take names beginning `grp_regtest_` (after screens G1:
`(test(/^regtest_/) | test(/^scpp_regtest_/) | test(/^grp_regtest_/)) - test(=regtest_core26_checks_pass)`; Core 26.0's
`EXPECT_260000` and `FILTER` unchanged). Each builds a funded card with real labels, reads it, builds the grid model from
the real read and checks F with `testmempoolaccept` of an heir spend, which judges the next block (tip + 1): for a block
wait (F = h + N; BIP 68: final in block h + N) the spend succeeds with the tip at F - 1 and fails with the tip at F - 2;
for a `from height` lock (F = H; nLockTime H, final in block H + 1) it succeeds with the tip at F and fails with the tip
at F - 1. Each RED plants that row's "RED fails because" fault in the model of 1.1 and 1.2 (for the opening, h + N
minus 1); the GREEN removes it. FOLLOWUPS `lock-kind-grid-coin-opening` and `lock-kind-grid-unordered` close at this GREEN
(with their unit rows of 1.1 and 1.2).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grp_regtest_coin_opening_oldest | 6.1 | F of the cell is the oldest coin's h + N; after that coin is refreshed and confirmed the next read's F is the next coin's | the planted opening is one block early | the newest coin; a cached F |
| grp_regtest_wait_cell_floor | 6.1 | with a `from height` floor ahead and a wait, F is the later of h + N and the floor; the empty cell's T-GR-116 names the floor's block; a date floor in the past gives T-GR-113 absent | opens at h + N | the earlier of the two |
| grp_regtest_cell_both_dates | 6.1 | a date wallet with a `from height` ahead and a past `from <date>`: both second lines T-GR-105 and hover T-GR-106; the heir spend is accepted at the first moment | one date only | the later date |

FILTER 6.1 refugium-view regtest_grid 3 grp_regtest_coin_opening_oldest grp_regtest_wait_cell_floor grp_regtest_cell_both_dates

6.1's RED and GREEN command (Core 31.1 from `ci/regtest/get-core.sh 31.1`; without `RW_REQUIRE_BITCOIND=1` a missing node
passes): `RW_BITCOIN_BIN=<core 31.1 bin dir> RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 cargo nextest run --locked -p refugium-view --features test-regtest --run-ignored only --test regtest_grid -E 'test(=grp_regtest_coin_opening_oldest) | test(=grp_regtest_wait_cell_floor) | test(=grp_regtest_cell_both_dates)'`,
expected "3 tests run, 3 failed" at RED; then `scripts/regtest.sh <core 31.1 bin dir>` at GREEN.

**6.2: the walk, the goldens, the follow-ups.** `grp_walk_through_the_grid`: with the scripted core, open the dashboard,
Tab to a cell, see its card, Enter opens the wallet, Esc returns focus to the cell, change the order by the menu, drag a
row, Dismiss the banner. The last golden commit; FOLLOWUPS lines checked closed; the full gate.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| grp_walk_through_the_grid (gui) | 6.2 | the walk above, each screen found by its title and each step's focus checked | a step is missing | a route that never returns focus |

FILTER 6.2 mr-gui grid_behaviour 1 grp_walk_through_the_grid

## UI spec errata (GR-20): where each is applied

| erratum | step | note |
|---|---|---|
| E-G1 | 1.5 | §5.3 "Epoch columns" becomes "Grid cells" |
| E-G2 | 1.1 | tags table: Open to heir, trigger in blocks |
| E-G3 | 1.3 | §5.4: the time line, ticks and key line |
| E-G4 | 3.1 | §10.3: local settings |
| E-G5 | 1.5 | §7 D-3 "The grid" |
| E-G6 | 4.2 | §7 D-2 gains its last sentence |
| E-G7 | 1.2 | the parent spec's SP-6 line and T-DB-04 row: the short form in the cell |
| E-G8 | 1.2 | §5.4's first bullet narrowed (reading point 1) |
| E-G9 | 1.1 | §7 under the tags table: first sentence only (E-G11) |
| E-G10 | none | already in this spec's GR-17.3; checked by 1.7's row |
| E-G11 | 1.1 | withdraws E-G9's second sentence: the wording written at 1.1 |
| E-G12 | none | already in this spec's GR-12; checked by 4.1's and 4.2's rows |

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| entry | closed by |
|---|---|
| mrgui-w3d-balance-to-grid | GREEN 1.5 (the grid is home; the stub is gone) |
| grid-amount-fit (a line of grid-spec-faithfulness-deferred-minors) | GREEN 1.5 (`grp_amount_fit`) |
| grid-spec-r3-i1 | GREEN 1.3 (`grid_no_opening_cell`) |
| grid-spec-r3-i2 | GREEN 5.2 (its last row, `grid_cell_tags_by_first_coins`; the others at 1.3, 3.1 and 4.1) |
| lock-kind-grid-coin-opening | GREEN 6.1 (`grp_regtest_coin_opening_oldest`; unit rows at 1.1 and 1.2) |
| lock-kind-grid-unordered | GREEN 6.1 (`grp_regtest_wait_cell_floor`, `grp_regtest_cell_both_dates`) |
| grid-spec-r1-m10 (a line of grid-spec-r1-deferred-minors) | GREEN 1.4 (`grp_ring_cases`, ruling Q2) |
| grid-spec-r2-m7 (a line of grid-spec-r2-deferred-minors) | GREEN 1.6 (`grp_hover_card_look_and_stays`, ruling Q6) |
| grid-spec-r1-m15 (a line of grid-spec-r1-deferred-minors) | GREEN 3.4 (`grp_drag_ghost_and_drop_line`; the cell leg at 2.1's `grp_scroll_inputs`), ruling Q4 |
| grid-spec-r1-m12 (a line of grid-spec-r1-deferred-minors) | GREEN 2.3 (`grp_back_past_row_end`, ruling Q3) |
| grid-spec-r2-m5 (a line of grid-spec-r2-deferred-minors) | GREEN 3.2 (`grp_focus_after_read`, ruling Q5) |

**Deferred minors, owned by the grid build (listed, not planned):** `grid-spec-faithfulness-deferred-minors` (every line
except `grid-amount-fit`), `grid-spec-r1-deferred-minors` (except `-m10`, `-m12` and `-m15`, ruled and planned above),
`grid-spec-r2-deferred-minors` (`grid-spec-r2-m1` to `grid-spec-r2-m8`, except `-m5` and `-m7`, ruled and planned
above), `grid-spec-r3-deferred-minors` (`grid-spec-r3-m2` to `grid-spec-r3-n2`),
`grid-plan-r1-deferred-minors` (`grid-plan-r1-m1` to `grid-plan-r1-n2`), `grid-plan-r2-deferred-minors` (`grid-plan-r2-m1`
to `grid-plan-r2-n1`), `grid-plan-r3-deferred-minors` (`grid-plan-r3-m2` to `grid-plan-r3-n1`).
`grid-spec-wording-review-rows-owed` is the coordinator's.

## Tests that change (GR-22), by step

`w38_every_screen_shift_tab_back_one_forward_one` and `round_screens_contrast` (both `crates/mr-gui/tests/round_screens.rs`):
1.5 (the grid's elements and colours), extended in the RED commit of each later gui step that adds a stop or a colour
(3.2, 3.3, 4.2, 5.1, 5.2). `screens_match_their_goldens_at_scale_1`, `_1_5`, `_2` (`crates/mr-gui/tests/screenshots.rs`):
re-blessed only where the compare fails, in their own commit at the end of phases 1 to 5 and at 6.2. The screens plan's
`scpp_stub_grid_opens_wallet` and `scp_breadcrumb_and_esc`: 1.5 (lookup only). No other existing test asserts on the grid
(GR-22; `git grep -i grid -- crates` finds only an unrelated create-step column check).

## Coverage map

`design/PLAN_grid-coverage.tsv` (made by `scripts/plan-grid-cov-gen.py`; columns spec line, section, quote, rows or
owner). Every sentence of GR-2 to GR-18, GR-20, GR-22 and GR-23 has a line: the quote is the sentence's first words; the
rows are assigned per bullet (a sentence override where a bullet spans steps); each GR-18 text id, each GR-20 erratum
and each GR-23 row has a line. The gate checks each quote occurs in the spec on its recorded line, every sentence of
those sections starts a quote, each row exists in the spec or this plan, every spec row is used.

## Gates

`scripts/plan-grid-gate.sh` (env `PLAN SPEC COV FOLLOWUPS`; no docs file name is written in any script,
`ci/code-docs-check.sh`). Modes: `static` (the spec gate and its self-test; `scripts/plan-grid-check.py`: rows, FILTER,
CHANGE and SEAM lines, coverage and sentence completeness, FOLLOWUPS, errata, no code fence; `ci/code-docs-check.sh`),
`built` or `--built` (static, then `cargo nextest list` counts for each FILTER, CHANGE and SEAM line of `STEPS`, default
every step; the regtest count at 6.1; no `docs/manual` path in the diff against `BASE`, default origin/main),
`red-proof` (plants faults, each must fail the check). Run once to a file and grep `^FAIL` and `^RESULT`.

**What it does NOT cover:** whether a row's expected output is what the spec means beyond the quotes; the planted-mutant
runs (each GREEN commit message carries them); layout, colours, the spoken form; a real node or display (the xvfb and
regtest jobs on the head); the toolkit manual; a spec sentence's meaning when its row is assigned per bullet; that a
regtest row's Core behaviour is right; `.github`; the screens plan's own rows.

**The full gate (every CI job), at each phase's last step, from the worktree root, each once to a file:** `fmt`
(`cargo fmt --all --check`); `linux` (`cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`,
`cargo test --locked --workspace --doc`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and the same
with `--target x86_64-pc-windows-gnu`); `windows` (nextest and doc tests on `x86_64-pc-windows-gnu`; CI on the head);
`policy` (`scripts/deny.sh --self-test`, `scripts/codec-check.sh` and `--self-test`, `scripts/check-unwrap-deny.sh`,
`scripts/check-unwrap-deny-plant-target-test.sh`, `ci/run-decision-test.sh`, `bash ci/code-docs-check.sh` (not executable)); `xvfb`
(`scripts/xvfb-tests.sh`, `scripts/w38-xvfb-diag.sh` inside `nix develop .#xvfb`); `regtest` (`scripts/regtest.sh` with
Core 31.1 and 26.0 from `ci/regtest/get-core.sh`; counts only change in 6.1); the spec gate and this plan's gate.
