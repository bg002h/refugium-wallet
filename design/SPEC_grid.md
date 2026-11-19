# SPEC: the grid, the dashboard's body (mr-gui)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Workstream "screens-plan", its next spec (SP-22 first bullet of design/SPEC_screens_plan.md).

## GR-0 Status, base and scope

- Base: refugium-wallet `38ad064` (origin/main, the merge of rw#138, which landed design/SPEC_screens_plan.md). mr-codec cites stay at `3815bb4e` (the pin the parent spec cites). The design-rules document is cited on its own branch at `3617b94` (rw `docs/mr-gui-design-rules`). Coordinator rulings are cited at coordinator `28f29cbb0`, Brian's 2026-11-19 rulings on this spec's STOPs at coordinator `0bf321ec6` (status/screens-designer-qs.md, lines 50 to 61), and his 2026-11-19 rulings on the epoch scale (STOP-G11), the variant marks and the rings at coordinator `6083f2c5f`, and his 2026-11-19 canvas-review rulings (the shield glyph, no "card", the grid keys, row labels) at coordinator `12908cad5` (status/screens-designer-qs.md, lines 64 to 68); board copies by their path under /scratch/cache/grid-spec-inputs (prefix `I:`).
- Cite forms: rw `path@38ad064:Lnnn[-mmm]`; design rules `design/DESIGN_RULES_mr_gui.md@3617b94:Lnnn`; mr `mr:path@3815bb4e:Lnnn[-mmm]`; coordinator `C:path@28f29cbb0:Lnnn[-mmm]`, `C:path@0bf321ec6:Lnnn[-mmm]`, `C:path@6083f2c5f:Lnnn[-mmm]` or `C:path@12908cad5:Lnnn[-mmm]`; boards `I:path`. `scripts/spec-gate-grid.sh design/SPEC_grid.md` resolves every cite, checks every quote row (GR-19) against its cited lines, and checks this document's ids, rows and STOPs; `--self-test` plants one fault per check.
- Status: DRAFT, folded three times (fold 3). STOP-G1 to STOP-G11 and STOP-G13 are RULED (Brian 2026-11-19, GR-25) and their texts are built as written; STOP-G12 (the order of a row's cells, review r1 I-3) is OPEN: Brian withdrew his first answer and is asked again, so GR-5.1 keeps its epoch-order placement until he rules. Fold 2 applied STOP-G11 (each Refugium's scale is one cell pitch per epoch of its shortest delta, GR-3.4), Brian's variant-marks v1 look (GR-17) and the ring sentence (GR-6). Fold 3 applies review r1 (design/agent-reports/review-grid-spec-r1.md, its 18 Important findings), STOP-G12 (OPEN, GR-25), STOP-G13 (the keys on grid cells, GR-10.2) and the canvas-review rulings (Refugium plate, shield glyph).
- Parent: design/SPEC_screens_plan.md binds: the shell (SP-3), the crumb's row focus (SP-5), the dashboard header, the no-sums panel and the cell click (SP-6), Recheck balance and the read's o(k) and d(k) (SP-7), and the terms and placeholders of SP-2, which this spec uses unchanged. One parent text changes, in the cell only: T-DB-04's cell line becomes a short form (E-G7, STOP-G2). No other parent text changes, and where a parent text is used it is quoted (GR-19).
- Boards: built only from the CHOSEN line (brief addendum, Brian 2026-11-19): SynthGrid (the combination board), row connection B as ruled (I:canvas-W2PA3Xy4LikEyE93VHZnPt/project/SynthGridRowB-ruled.dc.html), ring option B at the top of the cell (I:canvas-DSKMYG9xNuziAEyHxrMJro/project/RingAlign.dc.html, left panel), HoverDefsRuledV2 (I:canvas-W2PA3Xy4LikEyE93VHZnPt/project/HoverDefsRuledV2.dc.html), the v1 shell board D1 (I:canvas-W2PA3Xy4LikEyE93VHZnPt/project/D1-grid.dc.html) as a draft the rulings beat, and VariantHiddenRuled for what a v1 cell shows of hidden variants (I:canvas-W2PA3Xy4LikEyE93VHZnPt/project/VariantHiddenRuled.dc.html). Boards write "Epoch I" for the first epoch, "[DATE]" and "12 months": this spec says Origin, mr's own n and mr's block waits (SP-2; SP-18 item 4).
- In this spec: the grid panel inside the dashboard (heading, earlier epochs, the axis row, the time line, rows, label cards and the row rail, cells and their states, the wait ring, rail marks, leaders, bars, tags, the hover card, the order button and menu, drag and the arrows, the arrival banner, the key, the footer totals), keyboard and focus, screen-reader names, narrow width and sideways scroll, motion and disabled looks; what the grid shows of hidden variants (v1 hidden-variants version only).
- Not in this spec (GR-26): variant lists, fans and screens, the wallet screen's visuals, Plates, Signers, Settings, the definitions setting and its modal, the "How Refugium works" tour panels.

## GR-1 Rulings applied, and the UI spec text each one affects

Rulings file: C:status/design-pre-brainstorm-visual.md@28f29cbb0 (lines below). Report design/agent-reports/author-grid-spec.md carries the full ledger (every grid ruling, with its section or "superseded by").

| ruling (line) | applied in | UI spec text affected |
|---|---|---|
| 11-17 Q2 Open to heir solid amber pill, soons outlined (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L167) | GR-5 tags | E-G2 |
| 11-17 Q3 option B, Q3b ring at the top of the cell, aligned across the row, amber when nearly over (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L170-172) | GR-6 | E-G1 |
| 11-17 Q5 Roman on grid, gloss in hover text (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L174) | GR-5, GR-8 | no spec text affected |
| 11-17 Q6 Open cell: solid tag only; stays-open sentence in its hover text; arrival warning separate (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L175) | GR-5, GR-8, GR-12 | no spec text affected |
| GRID DIRECTIONS (1) rings deplete, (2) Horizon grid with its timeline header row and bottom key, Instrument cells, (3) footer row (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L177) | GR-3, GR-5, GR-6, GR-13 | E-G1, E-G3 |
| synthesis Q1-Q5 (footer epoch totals, open-to-heir line, scopes, total three times, ring drain) (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L179) | GR-3, GR-6, GR-13 | no spec text affected |
| synthesis Q6-Q9 (creation order, drag, sorts; hover card below, above in the last row, bubble; rail dots by tag; scroll accepted) (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L180) | GR-4, GR-8, GR-9 | no spec text affected |
| Ledger key below the panel (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L181) | GR-13 | no spec text affected |
| r2 Q1, Q2, Q4-Q7 (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L182-184) | GR-3, GR-9, GR-13 | no spec text affected |
| reorder r3 Q1-Q9 (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L185-193) | GR-9, GR-10, GR-11 | E-G4 |
| RC-Q0, RC-Q2 row link B, folded-row drag, rail #8FA8C8 (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L197-198) | GR-4, GR-9 | no spec text affected |
| backlog 2 Q1 (cell follows the coins that open first, hidden variants included) (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L200) | GR-2, GR-5, GR-6 | no spec text affected |
| backlog 2 AGREED (i) most urgent tag, (iii) hover card names the hidden share (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L205) | GR-5, GR-8, GR-17 | no spec text affected |
| backlog 6 Q5, Q7, Q12 (definitions default on, first occurrence only, glossary pass before any underline) (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L207-213) | GR-8.3 | no spec text affected |
| REFUGE HOLDER DEFINITION RULED (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L218-221) | GR-8.3 | no spec text affected |
| V2-Q2 last-row card above (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L232) | GR-8 | no spec text affected |
| hidden-variants v1 (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L235; its "layers mark" look is superseded by the next row) | GR-17 | no spec text affected |
| VARIANT MARKS v1 (Brian 2026-11-19: marks only, VariantA's stack icon, count chip and stack lines, and an explainer that a future version supports variants; the code beside the explainer cites the variant boards) (C:status/design-pre-brainstorm-visual.md@6083f2c5f:L250) | GR-5.2, GR-8.4, GR-13.3, GR-17, GR-18, GR-23 | no spec text affected |
| RINGS (Brian 2026-11-19: the wait ring is a filled arc from 12:00 clockwise to the time-left point, shrinking anticlockwise toward 12:00) (C:status/design-pre-brainstorm-visual.md@6083f2c5f:L251) | GR-6 | E-G1 (already worded as draining) |
| GRID WALK Q1 grid is home (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L238) | GR-24 (closes mrgui-w3d-balance-to-grid) | E-G5 (and the parent's E2, E3) |
| GRID WALK Q4 an empty cell opens its wallet (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L241) | GR-5 (the parent's SP-6 rule) | no spec text affected |
| GRID WALK Q8 (b) Dismiss holds until new coins arrive in an open epoch, per Refugium, this computer only; (d) hover glossary line plain text (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L245) | GR-12, GR-8 | E-G4 |
| GRID WALK Q9 REOPENED and pass 2 Q13 (rail to a top bar below 1200 px, window minimum 960 px, grid 884 px) (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L247; C:status/screens-designer-qs.md@28f29cbb0:L42) | GR-14 | parent's E2 |
| pass 1 Q15 (a) sticky refuge column (C:status/screens-designer-qs.md@28f29cbb0:L19) | GR-14 | no spec text affected |
| pass 1 Q3 crumb refuge part: grid with that row focused (C:status/screens-designer-qs.md@28f29cbb0:L7) | GR-10 | no spec text affected |
| pass 1 Q14 signer gaps as a banner cause (C:status/screens-designer-qs.md@28f29cbb0:L18) | GR-12 (STOP-G5: the grid draws the arrival banner only; the signer-gap cause waits for the Signers spec) | E-G6 |
| pass 1 Q17 grid with no sums (C:status/screens-designer-qs.md@28f29cbb0:L21) | GR-3 | no spec text affected |
| pass 2 Q9 Rainy-day date on cells (C:status/screens-designer-qs.md@28f29cbb0:L38) | GR-7 | no spec text affected |
| plane walk P10 (arrival warning and stays-open sentence) (C:status/plane-vocabulary-walk.md@28f29cbb0:L48) | GR-8, GR-12 | no spec text affected |
| plane walk P12 (no grid-level move button) (C:status/plane-vocabulary-walk.md@28f29cbb0:L59) | GR-5 | no spec text affected |
| plane walk Q1 variants hidden but counted (C:status/plane-vocabulary-walk.md@28f29cbb0:L79) | GR-17 | no spec text affected |
| plane walk Q4 (3-6 epochs by width, scroll; window starts at the oldest epoch holding coins; must-decide off-screen signal) (C:status/plane-vocabulary-walk.md@28f29cbb0:L88-92) | GR-3 (STOP-G3) | E-G3 |
| walk-1118 Q2 rail dots are the amber X (C:memory/walk-1118-q2-q5-rulings.md@28f29cbb0:L8) | GR-5 | no spec text affected |
| walk-1118 Q4 arrow keys on Start only (C:memory/walk-1118-q2-q5-rulings.md@28f29cbb0:L11); overridden for grid cells by STOP-G13 (Q-44) | GR-10 (STOP-G6, STOP-G13) | no spec text affected |
| G3 one disabled look, 0.5 opacity (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L71) | GR-16 | no spec text affected |
| DESIGN-RULES OPEN POINTS Q1-Q5 (dot by state, sizes 15/15/19, #5F80AE on clickable borders, M9 not now, M14) (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L72) | GR-3, GR-5, GR-15 | no spec text affected |
| KEYBOARD = INSTANT (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L73) | GR-15 | no spec text affected |
| I1 RULED (every wait in blocks and a day range) and SP-18 item 4 (C:status/screens-designer-qs.md@28f29cbb0:L44) | GR-4, GR-5, GR-8 (STOP-G1, STOP-G2) | parent's E10, E-G7 |
| GRID SPEC STOPs G1 to G10 and the wait form in a cell, Brian 2026-11-19 (C:status/screens-designer-qs.md@0bf321ec6:L50-61) | GR-3, GR-5, GR-6, GR-8, GR-9, GR-10, GR-12, GR-13, GR-25 | E-G3, E-G4, E-G6, E-G7 |
| STOP-G11 ruled: each Refugium's scale is one cell pitch (131 px) per epoch of its shortest delta, Brian 2026-11-19 (C:status/screens-designer-qs.md@6083f2c5f:L62) | GR-3.3, GR-3.4, GR-3.5, GR-5.1, GR-13.3, GR-14.4, GR-21, GR-25 | E-G3 |
| Canvas review: Origin draws the shield glyph where a numeral sits (Brian 2026-11-19, Q-42; C:status/screens-designer-qs.md@12908cad5:L65) | GR-5.2, GR-9.6, GR-13.1 | no spec text affected |
| Canvas review: no "card" in holder text, "Refugium plate" everywhere (Brian 2026-11-19, Q-43; C:status/screens-designer-qs.md@12908cad5:L66) | GR-18 (T-GR-61) | no spec text affected |
| Canvas review: keys on a focused cell (Brian 2026-11-19, Q-44; C:status/screens-designer-qs.md@12908cad5:L67) | GR-10.2, GR-14.2 (STOP-G13) | no spec text affected |

## GR-2 Terms (SP-2's terms hold; these are added)

- **Cell (k, e)**: refuge k's place for epoch e. Its **wallets** are mr members (e, s) of shape k for every slot s: (e, 0) is wallet (k, e) (SP-2), s above 0 are its hidden variants. Its **amount** is the sum of all its wallets' counted outputs (confirmed and unconfirmed) in the latest read. It is **empty** when that amount is 0, else **funded**.
- **A coin's opening height**: for a confirmed counted output of a wait member with wait N (SP-2, that member's own label), `(blocks - c + 1) + N` (the parent's oldest-coin rule, design/SPEC_screens_plan.md@38ad064:L125); for any counted output of a member with an epoch date H, H. A coin with both has the smaller. An unconfirmed output of a wait member with no epoch date has none yet. A member whose relative locks count seconds gives its coins no wait opening (SP-2: no N).
- **The cell's first opening F(k, e)**: the smallest opening height over every coin of every wallet of the cell (backlog 2 Q1: hidden variants included). The **first coins** are the coins with that height. An empty cell has none.
- **Left L(k, e)**: F - blocks, the blocks from the read's tip to F. **Due**: L at most 0. **Soon**: 0 < L < S, with S = `Lead::from_days(180).blocks` = 25,920, mr's own conversion of the 180-day lead to blocks (mr:crates/mr-codec/src/guard.rs@3815bb4e:L104-110). The wait counts, the GUI's height arithmetic here is a subtraction of heights mr printed, and no block is converted to time (UI §5.4).
- **A cell's opening path**: **date** when F comes from an epoch date, **wait** when it comes from a wait (on a tie, date).
- **Window**: the part of the time line the grid draws (GR-3).
- **The refuge order**: the order of the grid's rows (GR-9).

## GR-3 The panel, the axis row and the time line

1. **Where.** With a read with amounts, SP-6's grid panel (`surface-200`, radius `radius-3xl`, padding `space-6`) holds, top to bottom: the heading row, the axis row, one row per refuge (K rows, 1 to 8, refuge order), the footer row. The key sits below the panel (GR-13). Without a read with amounts none of this is drawn (SP-6: "Nothing else is drawn in the panel", design/SPEC_screens_plan.md@38ad064:L105).
2. **Heading row.** Left: T-GR-01 (Cinzel, the app's 19 px section title, R17 tracking, DR Q2). Right: T-GR-02 (15 px, `ink-caption`), then the button T-GR-03 (T-GR-27 when the count is 1) when at least one epoch lies before the window, else nothing. With no funded cell at all, T-GR-02 reads T-GR-04.
3. **Window start.** The window's left edge sits 0.875 of a cell pitch (114.6 px, 0.875 x 131 px; GR-3.4) before the smallest F over every funded cell (a funded cell with no F counts as the tip); with no funded cell, the tip. For a date cell F is its epoch date (GR-2), so date refuges keep the ruled start, and a due wait cell is never left of the window. (plane walk Q4 RULED; SynthGrid r3 geometry: the window "-0.875 to 5.57 years", which at a yearly Refugium is -0.875 to 5.57 epochs.) A cell whose epoch date lies left of the window edge is not drawn; T-GR-03's N is the number of epoch indices e such that some refuge's cell (k, e) is not drawn for that reason. T-GR-03 moves the left edge to Origin's date of the refuge with the earliest Origin and becomes T-GR-05; T-GR-05 moves it back. The choice is not remembered (each dashboard opening starts at the ruled default). When the tip lies left of the window's left edge, the today line, T-GR-07, T-GR-08 and the past zone are not drawn, and the axis row's first label is the first labelled tick right of the edge; T-GR-02 still names the start.
4. **The time line (STOP-G1 ruled (a); STOP-G11 ruled).** x grows with block height from the left edge. **The Refugium's scale** (one scale for the whole grid, shared by every row and the axis row) is one **cell pitch**, 131 px (the board's cell spacing, SynthGrid r3 "cells 131px apart"), per epoch of the Refugium's **shortest delta** P, in blocks: P is the least of the deltas H(e+1) - H(e) (<DELTA>'s pair, GR-18) over the refuges that have a delta greater than 0; with none, P = 52,560. So x(h) = left edge + (h - left edge's height) x 131 / P px. A yearly refuge has P = 52,560 blocks, 131 px per year as the board draws it (52,560 blocks = 365 days at mr's 600-second anchor rate, mr:crates/mr-codec/src/tip.rs@3815bb4e:L35). P is not clamped: mr refuses a delta below 16,384 blocks unless the holder overrides its guard (mr:crates/mr-codec/src/guard.rs@3815bb4e:L58-59), and a shorter one only widens the track, while the placement rule (GR-5.1) keeps cells apart. Cells of a refuge with a longer delta than P sit further apart than a pitch; the scroll and the "more →" marker (GR-3.7) reach them. A **tick** stands every 52,560 blocks after the tip, so ticks are tau = 131 x 52,560 / P px apart. Labels thin to fit: the n-th tick is labelled only when n is a multiple of k, the smallest k in {1, 2, 5, 10, 20, 50} with k x tau at least 68 px, the label width plus 16 px; the assumed label width is 52 px, "+100 yr" in 12 px at 0.6 em a character (7 x 7.2 = 50.4, rounded up); when no k reaches 68 px, k = 50. The **past zone** is a band of `surface-100` from the left edge to the today line, the full height of the rows (G10/R26: a band, never reduced opacity). The **today line** is 2 px `ice-300` at the tip's x, the full height of the axis row and the rows. The tick labels "+1 yr", "+2 yr", "+5 yr" are graphics, not text estimates: Brian ruled that the I1 and SP-18 item 4 no-conversion rule governs text estimates (waits, dates in sentences), not graphic labels (Q-35), and the key says what a tick is (T-GR-94).
   Worked examples (the track is 644 px at 960 px: 884 px less the 224 px label column and the 16 px gap; GR-14.4):
   - **Yearly refuges only** (P = 52,560): 131 px per 52,560 blocks, tau = 131 px, k = 1; labels "+1 yr", "+2 yr", "+3 yr", "+4 yr" at 131 px, the track holds 4.9 epochs.
   - **One 7-year refuge** (P = 367,920) at 960 px: 131 px per 7 years, tau = 18.7 px (131 / 7), so k = 1 gives 18.7 px, k = 2 gives 37.4 px, k = 5 gives 93.6 px: k = 5, labels "+5 yr", "+10 yr", "+15 yr", "+20 yr" 93.6 px apart, a tick mark every 18.7 px, and the track holds 4.9 epochs (about 34 years).
   - **A 1-year and a 7-year refuge** (P = 52,560, the 1-year refuge's): 131 px per year, tau = 131 px, k = 1; the 7-year row's cells are 917 px apart (7 x 131 px), so at 960 px the 644 px track holds at most one of them whole, and the scroll and its "more →" marker reach the next.
5. **Axis row** (70 px). Left, over the label column: T-GR-06 (eyebrow: 12 px, 0.18em, `ink-caption`, R18) and under it the order button (GR-9). Over the track: at the today line (when it is drawn, item 3) T-GR-07 with T-GR-08 under it; then a tick every 52,560 blocks after the tip (GR-3.4), each tick whose number n is a multiple of the thinning step k (GR-3.4) labelled T-GR-09 (the n-th tick after the tip reads "+n yr"; with k = 5 the labels read "+5 yr", "+10 yr"), 12 px `ink-caption`, the number in Plex Mono. At the right end, above the last column: the total chip T-GR-10 (eyebrow word, value in 15 px Plex Mono, `surface-100` fill, `line-strong` 1 px border, `radius-md`; synthesis Q4 and r2 Q4).
6. **Track width and extent (STOP-G3 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L52).** The track starts at the left edge and ends 16 px right of the rightmost drawn cell. Each refuge draws every epoch from the window's left edge to X + 1, where X is the larger of d(k) and the refuge's last funded epoch e (a d(k) that is none or refused counts as 0; X is 0 when neither exists), never past mr's last valid epoch of slot 0. A refuge with no epoch axis draws its one cell (Origin).
7. **The right-edge marker** (STOP-G3 ruled (a), Q-37). A row with at least one **hidden cell** (a drawn cell whose right edge lies beyond the visible part of the track at the current scroll) shows the button T-GR-89 at the panel's right edge on that row; it stays put while the track scrolls and is not drawn when the row has no hidden cell. Its look is one of four, taken from the row's most urgent hidden cell (order: Open to heir, then Move soon or Refresh soon, then Funded, then Empty; on a tie the leftmost cell) and is that cell's tag look (GR-5.4), so the marker makes no new colour: not funded (every hidden cell is empty) takes the Empty look (outline 1 px `line-muted`, text `caption`); funded takes the Funded look (`ice-200` fill, `on-ice` text, check icon); funded, deadline approaching takes the Move soon or Refresh soon look (outline 1 px `amber-500`, `amber-500` text, that tag's arrow or clock icon); funded, past deadline takes the Open to heir look (solid `amber-500` fill, `on-amber` text, warning icon). A funded hidden cell with no tag (d(k) refused, or a wait counted in time) takes the Funded look. The look follows every scroll and every read. Its accessible name is T-GR-90 (not funded), T-GR-91 (funded), T-GR-92 (funded, deadline approaching) or T-GR-93 (funded, past deadline). Click, Space or Enter scrolls the track so that the most urgent hidden cell shows whole and moves keyboard focus to that cell (its hover card opens as on any focus, GR-8.1) (GR-10.3).
8. **Sizes and type.** Body 15 px, captions 12 px or more, the section title 19 px (DR Q2, design rules Q2); numbers and amounts in Plex Mono; epoch numerals in Cinzel; clickable borders `control-edge` (#5F80AE, theme.slint name, DR Q3: crates/mr-gui/ui/theme.slint@38ad064:L26); decorative lines `line` or `line-strong`. **Names in this spec map to theme.slint** (R1): surface-100 = panel-deep #081121; surface-200 = panel #0B1628; surface-300 = card #0D1A30; surface-active = nav-active #102442; surface-selected = panel-raised #12284A; line = line #16294A; line-strong = line-soft #1C3354; line-muted = empty-bar #2A3E5E; line-focus = ice-300 = ice #7CC4FF; ink = text #E8F3FF; ink-caption = caption #8FA8C8 (R3); ice-100 = frost #CFE9FF; ice-200 = ice-light #9DD3FF; ice-500 = ice-deep #3D8BFF; on-ice = on-frost #05213F; amber-500 = amber #F2B35B; amber-surface = amber-ground #1E1608; amber-100 = amber-soft #E9CFA8; amber-200 = amber-pale #FFD9A0; amber-line, on-amber, glow-selected, control-edge, caption as named. Radii (R23): radius-md 10, radius-lg 12, radius-xl 14, radius-3xl 18, radius-pill 999. Spacing (R22: board gaps, no tokens): space-1 = 4 px, space-6 = 22 px. Focus ring: R25 (2 px `ice` at 2 px offset, the inner `ground` ring on frost buttons only).

## GR-4 Rows: the label card and the row rail (row connection B as ruled)

1. **Row.** Each row is 222 px tall (or its tallest cell plus 32 px), with a 16 px gap between the label column (224 px) and the track (SynthGridRowB-ruled geometry).
2. **The row rail.** A 2 px line in `caption` (#8FA8C8, theme.slint `caption`, crates/mr-gui/ui/theme.slint@38ad064:L32; RC-Q2) runs from the label card's top-left corner across the whole track, 7 px below the row's top. It is the card's top edge: the card has no other top border, its top-right corner is square, its other corners `radius-xl` (14 px) (RC-Q0, board B: "the card's top edge is the rail"). The row's rail marks and leaders sit on it (GR-5).
3. **The label card** (224 x 203 px, `surface-300` fill, left, right and bottom borders 1 px `control-edge`, DR Q3). Left: the handle strip (GR-9). Right, padding 0 8px 0 12px, centred vertically, top to bottom:
   - the refuge glyph (calendar for a date refuge, stopwatch for a wait refuge, NwJE metaphor: a refuge is a **wait refuge** when wallet (k, d(k)) or, without d(k), wallet (k, 0) is a wait wallet, else a **date refuge**) and the name <R> (15 px, weight 500, `ink`);
   - the rule line (14 px, `ink-caption`): a date refuge with an epoch axis counted in blocks reads T-GR-11, one whose epoch axis is a time lock reads T-GR-99; a wait refuge reads the parent's T-DB-05 when its wallets have an epoch date, else T-DB-06 (pass 2 Q9 (a)'s label, in I1's words: design/SPEC_screens_plan.md@38ad064:L203-204); a refuge with no lock reads T-GR-12; a refuge whose d(k) or o(k) is refused reads T-GR-13 in place of the rule line;
   - the row total <ROW TOTAL>: the sum of the row's cell amounts over every epoch, drawn or not (14 px Plex Mono, `ink`).
4. The card is not a selectable block: it is the drag handle, and a press-and-drag on it drags the row (UI §5.5 "a row's label beside its controls" is not a block). Its accessible name is T-GR-14; its role is `groupbox`, holding the arrows and the row's cells in Tab order (GR-10).

## GR-5 Cells

1. **Place.** Each drawn cell is a button 124 x 190 px (taller when its texts wrap: every cell of a row takes the row's tallest cell's height), radius `radius-xl`, hanging 20 px below the row rail. Its **ideal x** (by the Refugium's scale, GR-3.4) is its epoch date's x (date cells), else its F's x, else, for an empty wait cell, its epoch date's x when its wallet has one, else the x of tip + N. A funded cell with no F takes the x of tip + N when it holds only unconfirmed wait coins, else the rule for a cell with no opening (GR-5.4). A cell with no opening takes the previous drawn cell's ideal x plus one cell pitch (for the row's first cell, the window's left edge plus 0.875 of a pitch). Cells are placed in epoch order, each at the larger of its ideal x minus 62 px (centred on it) and the previous cell's right edge plus 8 px. A **leader** (1 px `line-strong`) joins the cell's top centre to its rail mark when the two differ by more than 1 px (Horizon's "fixed spacing plus leaders", SynthGrid; synthesis R2).
2. **Faces** (top to bottom, `space-1` gaps, padding 8 px 6 px; Instrument cells, GRID DIRECTIONS (2)):
   - **instrument** (48 x 48): a date cell (the cell of a date wallet) draws a calendar page with the numeral; a wait cell (the cell of a wait wallet, on either opening path, empty or not) draws the stopwatch with the wait ring (GR-6) and the numeral in its dial. The numeral is the built `epoch_numeral(e)` in Cinzel 700 12 px `ink`; Origin draws the shield glyph in its place (UI §5.4: crates/refugium-view/src/dashboard/format.rs@38ad064:L145-151);
   - **reading line** (12 px Plex Mono, `ink-caption`, wraps to as many lines as it needs, never truncated; STOP-G2 ruled (b), C:status/screens-designer-qs.md@0bf321ec6:L51 and L61): the short forms, the full texts being in the hover card (GR-8.4). A date cell's **reading height** D is F when it is funded, else its epoch date H: T-GR-15 when D is after the tip, with <ABOUT WHEN> taken at D; T-GR-16 when D is at or before the tip; T-GR-96 (<HEIGHT> = D) when no date is known. A cell with no opening (GR-5.4) shows T-GR-26. A wait cell: T-GR-17 (soon or later: mr's block wait with its day range, then " left"; at 124 px it wraps to three lines at most counts), T-GR-18 (due), T-GR-19 (only unconfirmed wait coins), T-GR-20 (empty); a wait wallet with an epoch date adds a second line, T-GR-95 (the short form of the parent's T-DB-04, E-G7; design/SPEC_screens_plan.md@38ad064:L107, L202). The row takes its tallest cell's height (item 1);
   - **bar well** (58 px, bottom border 1 px `line-strong`): the bar's height is the cell's amount over the largest drawn cell amount, times 58 px, at least 3 px; an empty cell draws a 3 px stub in `line-muted` (synthesis R4). Funded bar: a gradient `ice-100` to `ice-500` (R8; enforced by `r8_funded_bar_runs_frost_to_ice_deep`); Open to heir: solid `amber-500`; Move soon and Refresh soon: `amber-500` hatched (UI §7 tags table, design/SPEC_ui_refugium_wallet.md@38ad064:L4158-4160);
   - **amount**: the built `sbtc` form (SP-2 "Amounts", design/SPEC_screens_plan.md@38ad064:L78), the value in 14 px Plex Mono `ink` (the DS `amount` role; D1 `.amt`), the unit in 12 px `caption`; 0 draws "0.00000000 sBTC" in `caption`. The value never breaks, and the unit wraps to a second line when the line passes the cell. When any variant wallet of the cell holds coins, the cell also carries the variant marks (GR-17): the count chip at its upper right and the stack lines under it;
   - **tag** (GR-5.4).
3. **Look by state.** Rest: `surface-300` fill, 1 px `control-edge` border (DR Q3). Pointer on it: `surface-active` (the hover shade only, DR "Hover", design/DESIGN_RULES_mr_gui.md@3617b94:L156). Keyboard focus: the 2 px `line-focus` ring 2 px outside (DR "Focus", design/DESIGN_RULES_mr_gui.md@3617b94:L158). The cell whose hover card is open (pointer or focus): `surface-selected` fill, `line-focus` border, `glow-selected` (R7); by pointer it comes in with the card's opening (GR-15). A click, Enter or Space opens wallet (k, e), empty or funded (parent SP-6, design/SPEC_screens_plan.md@38ad064:L106). The grid has no move, refresh or bulk button (plane walk P12; synthesis R9).
4. **Tags** (each a pill, 12 px weight 600 Plex Sans, 0.06em, `radius-pill`, padding 3 px 8 px; the word always shown, A2). The tag follows the first coins (backlog 2 Q1; AGREED (i): with wallets in different states the face shows the most urgent, which is the first coins' state):
   - T-GR-21 **Empty**: the cell is empty. Outline 1 px `line-muted`, text `caption`.
   - T-GR-22 **Open to heir**: funded, and either epoch e is open (SP-2 kind) or the first coins are due. Solid `amber-500` fill, `on-amber` text, warning icon (11-17 Q2).
   - T-GR-23 **Move soon**: funded, not Open to heir, the opening path is date and e is inside the lead (SP-2 kind). Outline 1 px `amber-500`, `amber-500` text, arrow icon.
   - T-GR-24 **Refresh soon**: funded, not Open to heir, the opening path is wait and the first coins are soon. Outline 1 px `amber-500`, `amber-500` text, clock icon.
   - T-GR-25 **Funded**: funded and none of the above. `ice-200` fill, `on-ice` text, check icon.
   With d(k) refused (SP-2 "Kinds when d(k) is refused") a cell shows no tag, no rail mark and no ring arc, and its reading line is T-GR-26: the GUI cannot tell its kind. With d(k) none, kinds follow SP-2 "Kinds when d(k) is none".
   A cell has **no opening** when no coin of it has an opening height and its wallet has no wait counted in blocks to start: funded, when every coin sits in a wallet with no epoch date and no wait N in blocks (a no-lock refuge, a time-lock epoch axis, or waits that count seconds only); empty, when its wallet has no epoch date and no N. Such a cell shows no tag, no rail mark, no ring arc and no leader; its reading line is T-GR-26; its hover card's state line is T-GR-88 when funded, T-WS-10 when empty.
5. **Rail marks** (on the row rail, at F's x; a funded cell with no F draws no rail mark and no leader; walk-1118 Q2, synthesis Q8 as amended): Open to heir, Move soon, Refresh soon: the amber X (10 px, `amber-500` strokes, as the node mark's X of SP-3); Funded: a 10 px `ice-300` dot; Empty date cell: a 10 px `line-muted` dot at its epoch date's x; the dashed dot (10 px, `caption` 1.5 px dashed ring on `surface-200`) at min(tip + N, H(d(k))) when wallet (k, d(k)) has an epoch date, else at tip + N, on a wait refuge's row for wallet (k, d(k)) when that cell is empty: where a deposit made now would open. An empty wait cell with no d(k) has no mark.

## GR-6 The wait ring

- On every wait cell, in the stopwatch at the top of the cell, so the rings of a row stand on one line across it (11-17 Q3b; RingAlign "Top of the cell"). Bezel: circle r 18.7 px, `surface-100` fill, 1.2 px `line-strong`; crown above. Track: circle r 14.28 px, 4 px `line`. Arc: 4 px, round caps, starting at 12 o'clock and running clockwise for the fraction L / N, clamped to 0..1, where L is the cell's L (GR-2) and N is the wait N of the wallet that holds the first coins (SP-2, that member's own label); a first-coins wallet with no N (its waits count seconds) draws no arc; as blocks pass its far end shrinks back toward 12 o'clock (GRID DIRECTIONS (1); synthesis Q5). Full when the wait starts; no arc once due. Read it as a clock face: the filled arc runs from 12:00 clockwise to the time-left point and shrinks anticlockwise toward 12:00 as time passes, so with 5 hours of a 12-hour dial left it covers 12:00 to 5:00 (the D3 wait wallet's drawing, Q-41).
- Colour: `amber-500` while the cell is soon (GR-2: 0 < L < S; the tag is Refresh soon on the wait path and Move soon on the date path), else `ice-300` (11-17 Q3b).
- A wait cell with only unconfirmed coins draws the full arc (its wait has not started) in `ice-300`.
- An empty wait cell draws the bezel and track and no arc. A wait cell whose first coins come from an epoch date (date path; STOP-G8 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L58) draws the same arc with L = H - blocks, so the ring shows the time to the date; the ring, the rail mark (at F = H) and the tag agree.
- The ring is decorative inside the cell's button (no own accessible name): its meaning is in the cell's name (GR-11) and reading line.

## GR-7 The Rainy-day date lines (parent SP-6, quoted, not redone)

The parent decides these texts (design/SPEC_screens_plan.md@38ad064:L107): a wait wallet with an epoch date adds T-DB-04 to its cell ("opens <EPOCH WHEN> at the latest"), and the key's line for wait wallets reads T-DB-05 when any wait wallet on the grid has an epoch date, else T-DB-06. This spec places them: T-DB-04 is the cell's second reading line (GR-5.2); T-DB-05 or T-DB-06 is also the wait refuge's rule line on its label card (GR-4.3) and the key's stopwatch line (GR-13). In the cell T-DB-04 appears as its short form T-GR-95 (E-G7; STOP-G2 ruled), and the hover card carries T-DB-04 whole (GR-8.4).

## GR-8 The hover card

1. **When.** A cell's card opens while the pointer is on the cell and while the cell has keyboard focus. It stays open while the pointer is on the cell or on the card, and closes on Esc (focus stays on the cell), when focus leaves the cell, or when the pointer leaves both (the WCAG 2.2 SC 1.4.13 pattern the definitions board follows). It opens and closes at once, with no animation (GR-15). At most one card shows. When the pointer and the focus are on different cells, the card of the latest of the two events shows: a pointer entering a cell shows that cell's card; a focus change shows the focused cell's card. Only the cell whose card shows takes the selected look.
2. **Look and place** (synthesis Q7; V2-Q2): a 320 px wide bubble, `surface-300` fill, 1 px `line-strong` border, `radius-lg`, the board's shadow (0 12px 32px at 55 % ground), padding 10 px 12 px, 15 px body text with 1.45 line height; a 12 px point on its edge aimed at the cell's centre. It opens below the cell, its point on its top edge; in the last row it opens above, its point on its bottom edge. It keeps inside the panel horizontally (it shifts left or right; the point stays on the cell's centre). It covers cells; it is a tooltip (role `tooltip`), not focusable.
3. **Definitions on the grid** (backlog 6 Q5, Q7, Q12; HoverDefsRuledV2): the first occurrence of a defined word in the grid panel, the word "refuges" in T-GR-01, carries the dotted underline and the definition card with T-GR-60 and its More text T-GR-61, the More button T-GR-62 (reading T-GR-63 when open), the plain glossary line T-GR-64 (GRID WALK Q8 (d)) and the link T-GR-65. Not built with this spec: the ruling puts the glossary holder-sentence pass before any underline ships (C:status/design-pre-brainstorm-visual.md@28f29cbb0:L213) and the Settings switch the link opens is unbuilt (parent SP-13, T-NV-01). The definitions build adds it with these texts; no cell, tag, button or other card carries an underline.
4. **Contents**, top to bottom (each a line of its own):
   1. T-GR-30 (heading, bold): the gloss <GLOSS e> (11-17 Q5).
   2. T-GR-31, with T-GR-32 appended when the cell has unconfirmed coins.
   3. By state:
      - A cell with no opening (GR-5.4): T-GR-88 when funded, T-WS-10 when empty, in place of every other state line below.
      - Empty date cell: T-GR-33. Empty wait cell: T-GR-34, with T-GR-35 appended when its wallet has an epoch date.
      - Funded, date path, not Open to heir: the parent's T-WS-09 (design/SPEC_screens_plan.md@38ad064:L225); Move soon adds T-GR-36.
      - Funded, wait path, not Open to heir: the parent's T-WS-07 (design/SPEC_screens_plan.md@38ad064:L223) with <OLDEST WHEN> = `when(F)`, then T-WS-08 when the epoch date is below F (design/SPEC_screens_plan.md@38ad064:L224), else the parent's T-DB-04 when the wallet has an epoch date (the card carries in full what the cell shortens, E-G7); Refresh soon adds T-GR-37.
      - Only unconfirmed wait coins: T-GR-38.
      - Open to heir, epoch e open: T-GR-39 then T-GR-40 (the stays-open sentence, 11-17 Q6, plane walk P10 (b)).
      - Open to heir, wait coins due: T-GR-39 then T-GR-41.
      - d(k) refused: T-GR-42.
   4. Variant share (only when a variant wallet holds coins; AGREED (iii); VARIANT MARKS v1): T-GR-97 (the count the chip shows); T-GR-43; then T-GR-44 when the first coins are in a variant; then T-GR-98 (the explainer that a future version shows variants). The code that draws T-GR-98 carries the variant-boards comment (GR-17.4).
   5. T-GR-45.

## GR-9 Order: the order button, the menu, drag and the arrows

1. **Orders** (synthesis Q6; r2 Q1; r3 Q3, Q5): T-GR-46 Creation order (shape order k = 0..K-1, the default); T-GR-47 Your order (the holder's; before the first move it equals Creation order); T-GR-48 Soonest to open (each refuge's smallest F over its funded cells, a due F counting as the tip; a refuge whose funded cells have no F sorts after every refuge with one and before the refuges with no coins; ties keep creation order; a refuge with no coins last); T-GR-49 Largest balance (by <ROW TOTAL>, largest first; ties keep creation order; a refuge with no coins last). The computed orders are recomputed at every read.
2. **The order button** (r3 Q1): in the axis row under T-GR-06, 224 x 44 px, transparent, 1 px `control-edge`, `radius-md`, a sort icon in `ice-200`, the active order's name (15 px weight 500, `ink`) and a chevron. Its accessible name is T-GR-50; role `button`. Click, Space or Enter opens the menu below it.
3. **The menu** (r3 Q1, Q3, Q7): heading T-GR-51 (12 px eyebrow, not an item), then T-GR-46 and T-GR-47, a 1 px `line` separator, then T-GR-48 and T-GR-49. 196 px wide, `surface-300`, 1 px `line-strong`, `radius-lg`, the card shadow. Each item 44 px, 15 px `ink`, an 18 px check column at the left showing a check in `ice-300` on the active order; each item has role `list-item` with `accessible-checked` true on the active one. Choosing an item makes it the active order at once (rows reorder in place, no animation) and closes the menu; focus returns to where it was. A right-click anywhere in the first column, from T-GR-06's cell to the footer's "All refuges" cell, gaps included, opens it with its top-left corner at the pointer, turning up or left only where the window has no room (r3 Q7). A right-click on a cell does nothing. Esc closes it, focus returning to where it was; a click outside closes it.
4. **The handle strip** (r3 Q2): 44 px wide down the label card's left edge, `surface-active` fill, 1 px `line-strong` divider on its right. Top to bottom: Move up (44 x 44, chevron, `ice-200`), the grip mark (six 4 px dots, 14 x 22, `ice-200`), Move down (44 x 44). Accessible names T-GR-52 and T-GR-53. Move up on the top row and Move down on the bottom row are disabled (GR-16) with descriptions T-GR-54 and T-GR-55.
5. **Arrows.** Space, Enter or a click on Move up or Move down moves the row one place at once. Focus stays on the same arrow of the moved row; when that arrow becomes disabled at an end, focus moves to the row's other arrow (r3 report §3, ruled with r3 Q9; STOP-G7 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L56).
6. **Drag** (r3 report §2; RC-Q0 drag style). A press anywhere on the label card (cursor `grab`) and a move of more than 4 px picks the row up (a press without movement does nothing). While held: the source card and its rail turn to a 1 px dashed `line-focus` outline (the rail dashed `line-focus`) on `surface-100`; every row stays still; a ghost of the whole row folded to 56 px follows the pointer (cursor `grabbing`): the strip, the glyph and name, and one chip per drawn cell at its x (numeral, or Origin's shield glyph, and tag colour), on `surface-selected` with a 1 px `line-focus` border and the card shadow; a 2 px `line-focus` drop line with a 10 px ring at its left end marks the gap where the row will land (only between rows or at either end). On release over the grid the rows take the new order at once, with no animation, and focus goes as GR-11 says. Esc while held, or a release outside the grid panel, puts the row back.
7. **A move while Creation order, Soonest to open or Largest balance is active** (r3 Q4, "starting from the sorted order"): the move takes effect and the active order becomes Your order, which becomes the order shown with the move applied; the button and the menu's check update at once.
8. **Remembered** (r3 Q6; STOP-G4 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L53): the active order and Your order, per Refugium, in the app's local settings on this computer, never on a card, plate or backup (E-G4; GR-21 item 6). A refuge index that Your order does not list joins its end (r3 Q6: a new refuge joins the end).
9. **One refuge** (K = 1; STOP-G9 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L59): the order button, the handle strip and the two reorder key lines are not drawn; the label card's content starts at its left padding. With K = 1 no right-click or key opens the order menu, and GR-10.5's fallback is the row's first drawn cell.

## GR-10 Keyboard and focus

1. **Tab order** in the panel, after the parent's header controls and the banner (GR-12): T-GR-03 or T-GR-05 when shown; the order button; then, row by row in refuge order: that row's Move up, Move down, then its cells left to right, then its right-edge marker when shown (GR-3.7); then the footer's blocks (GR-13), left to right. The key has no Tab stops. Shift+Tab goes back through the same list.
2. **Keys.** On a cell: Enter or Space opens wallet (k, e); Esc closes its hover card. On an arrow: Space or Enter moves the row (GR-9.5). Shift+F10 or the Menu key while focus is on the order button, an arrow or any element in the label column opens the order menu at the focused element (the keyboard twin of the right-click, r3 report §3). In the menu (STOP-G6 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L55): focus starts on the checked item; Up moves to the previous item and Down to the next, and neither wraps (Up on the first item and Down on the last do nothing); Space or Enter chooses; Esc closes; Tab and Shift+Tab close it, focus returning to where it was, as Esc does. The heading T-GR-51 is not an item and takes no focus. **Keys on a focused cell** (STOP-G13 ruled, C:status/screens-designer-qs.md@12908cad5:L67; overrides walk-1118 Q4, Q-32, for grid cells): Left moves focus to the previous cell of its row in drawn order and Right to the next, scrolling the track sideways so the cell shows whole (item 3); Left on the row's first cell and Right on its last do nothing (no wrap, as in the menu). Up moves focus to the refuge row above and Down to the row below, onto the cell of that row whose centre is nearest in x to the focused cell's centre (track x, scrolled or not); on a tie in distance the left cell takes focus; Up on the top row and Down on the bottom row do nothing. The target cell scrolls into view (item 3) and its hover card opens as on any focus (GR-8.1). Outside the order menu, Up and Down do nothing anywhere else on the grid, and they never reorder: reordering stays on the Move arrows (GR-9.5). The paging keys page the dashboard page as UI §5.5 says, never the grid sideways.
3. **Scroll into view.** Focus on a cell (by Tab, Shift+Tab, Left, Right, Up or Down) scrolls the panel sideways (and the page vertically) so the whole cell shows (pass 1 Q15's sticky column stays). Focus after the crumb part "<R>" (parent SP-5, design/SPEC_screens_plan.md@38ad064:L99) lands on refuge k's first drawn cell, scrolled into view.
4. **Keyboard is instant**: nothing a key does animates (GR-15).
5. **After a choice in the menu** focus returns to the element that opened it. After a read (Recheck balance) the focused element keeps focus when it still exists; a cell no longer drawn passes focus to the order button. A read that ends while a row is held cancels the drag (the row goes back, as Esc) and closes the menu and any card; the new values then show. A read that ends without amounts while focus is in the grid panel moves focus to Recheck balance (T-RB-01).
6. **Opening the grid** (STOP-G10 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L60). Back from a wallet screen, by Esc or by the crumb part "All refuges", focus is on that wallet's cell (k, e), scrolled into view as in item 3 (when that cell lies among the earlier epochs, the window shows them, as T-GR-05 does); the crumb part "<R>" keeps item 3's rule. Any other opening of the dashboard: the page takes focus silently (W3a Q3 (a)), with the panel at the window's start (GR-3.3).

## GR-11 Screen-reader names and announcements

- The panel heading is a heading; T-GR-02 is text.
- Each cell's accessible name is T-GR-56 (its description is its hover card's text, lines joined by spaces). The epoch's spoken name is the built `epoch_a11y(e)` ("Origin epoch", "Epoch 3": crates/refugium-view/src/dashboard/format.rs@38ad064:L154-160), as UI §5.4 asks for every numeral.
- Rail marks, leaders, the past zone, the today line, bars, the ring, the grip, the count chip and the stack lines are decorative (no accessible node); the chip's count reaches a screen reader as T-GR-97 in the cell's description (GR-8.4).
- The label card: T-GR-14 (GR-4.4). The arrows: T-GR-52, T-GR-53; disabled ones carry T-GR-54 or T-GR-55 as their description.
- **After a move** (r3 Q9): the moved row's focused arrow takes T-GR-57 as its accessible description at once, so a screen reader speaks it; it reverts to none on the next focus change. A drop moves keyboard focus to the moved row's Move up arrow (its Move down when it is now the top row) and gives that arrow T-GR-57, as an arrow move does.
- The right-edge marker (GR-3.7) is a button; its accessible name is T-GR-90, T-GR-91, T-GR-92 or T-GR-93 by its look.
- After an order is chosen from the menu, the order button's description is T-GR-58 until the next focus change.
- The banner (GR-12) is one selectable block with its heading; its buttons are buttons.

## GR-12 The arrival banner

1. **Shows** (plane walk P10 (a); 11-17 Q6 "stays separate"; GRID WALK Q8 (b)): when, in the latest read, a wallet of a cell whose epoch e is open (SP-2 kind) holds an **arrived coin**: an unconfirmed counted output, or a confirmed one whose confirmation height `blocks - c + 1` is at or above the epoch date H (it came after the epoch opened), and that coin is not in the Refugium's dismissed set. It sits above the grid panel, below the read line, full width (SP-6's dashboard column).
2. **Look**: the amber notice (DR "Feedback: warning": `amber-surface` fill, 1 px `amber-line` border, `amber-100` body, `amber-200` heading, warning icon, `radius-xl`), padding `space-6`. Heading T-GR-66. Body: one wallet with arrived coins, all confirmed: T-GR-67 with <HEIGHT> the newest arrived coin's confirmation height; one wallet with any unconfirmed arrived coin: T-GR-68; two or more wallets: T-GR-69, with <W> the first such wallet in refuge order then epoch order. Right: the buttons T-GR-70 (opens that first wallet) and T-GR-71.
3. **Dismiss** adds every arrived coin shown now to the dismissed set and hides the banner; it shows again only when a later read finds an arrived coin not in the set (GRID WALK Q8 (b)). The set is kept per Refugium, on this computer only (E-G4; GR-21 item 6; STOP-G4). A coin that is spent leaves the set at the next read that does not list it.
4. **No D-2 next-action banner in v1** (STOP-G5 ruled (a), C:status/screens-designer-qs.md@0bf321ec6:L54; UI §7 D-2, design/SPEC_ui_refugium_wallet.md@38ad064:L4162): the grid draws the arrival banner only. The D-2 banner and its other causes (the earliest Refresh soon, Move soon or Open coin, an uncalendared deadline, a signer gap, a scheduled plate re-check) wait for the Signers and Plates specs; the grid's amber tags and rail marks already show the soon and open cells. Pass 1 Q14 (a)'s signer-gap banner cause waits with them (GR-26). E-G6 lists the UI spec change.

## GR-13 The key and the footer totals

1. **Footer row** (synthesis Q1-Q4; GRID DIRECTIONS (3)), 54 px, top border 2 px `line-strong`, inside the panel: first, under the label column, T-GR-72 (eyebrow) with <TOTAL> under it (the whole Refugium, every epoch drawn or not, synthesis Q3); then one cell per epoch index e drawn in any row, each 131 px wide (one cell pitch), from the track's left edge, left to right in epoch order, not aligned to the time line (synthesis Q1), each separated by 1 px `line`: T-GR-73 (the word in the eyebrow style, the numeral or Origin's shield in Cinzel 700 15 px) with the sum of every refuge's cell (k, e) amount; under it, in `amber-500` 12 px Plex Mono, T-GR-74 when any of that epoch's cells is Open to heir, with the sum of those cells' amounts (synthesis Q2). Each footer cell's text is one selectable block (UI §5.5: a value); the right-click scope includes the "All refuges" cell (r3 Q7). The footer scrolls sideways with the track; its first cell is sticky with the label column. The scroll width of the track, the axis row and the footer is the larger of the track's extent (GR-3.6) and the footer's cells' total.
2. **The total three times** (synthesis Q4): the parent's header line, the axis row's chip T-GR-10, and the footer's "All refuges" carry the same <TOTAL>.
3. **The key** (Ledger placement below the panel, r2 report §6; 11-17 Brian at C:status/design-pre-brainstorm-visual.md@28f29cbb0:L181): small text (13 px is below the 14 px label floor, so 14 px `ink-caption`), no box, entries split by a 1 px `line` separator, lines in this order:
   1. the five tag pills, each followed by its gloss: T-GR-22 "T-GR-75", T-GR-23 and T-GR-24 "T-GR-76", T-GR-25 "T-GR-77", T-GR-21 "T-GR-78";
   2. calendar glyph and T-GR-79 | stopwatch glyphs (one ice ring, one amber ring) and T-GR-80;
   3. the parent's T-DB-05 or T-DB-06 (the key's line for wait wallets, SP-6), shown when any wait refuge is on the grid;
   4. the X, dot and dashed dot, and T-GR-81;
   5. a three-bar icon and T-GR-82 | T-GR-83;
   6. the grip mark and T-GR-84 (not drawn when K = 1);
   7. the sort icon and T-GR-85 (not drawn when K = 1);
   8. the stack mark (a small count chip and stack lines, drawn as on a cell) and T-GR-86, only when a drawn cell carries it (GR-17);
   9. the scroll hint T-GR-87, only while the track is wider than the panel (GR-14).
   10. the tick mark and T-GR-94 (STOP-G1 ruled (a)).

## GR-14 Width and scroll

1. **Widths** (parent SP-3; pass 2 Q13): at 1200 px and wider the icon rail (88 px) is on the left; below, the top bar; the window's minimum is 960 px. The grid panel takes the dashboard column's width (884 px of track and labels at 960 px, R4).
2. **Sideways scroll** (pass 1 Q15 (a); R4 frame 1): when the track is wider than the panel's room for it, the track, the axis row's ticks and chip, and the footer's epoch cells scroll sideways together inside the panel; the label column, the axis row's "Refuge" cell with the order button, and the footer's "All refuges" cell stay put (sticky). Shift with the mouse wheel, a sideways wheel or touchpad scroll, and Tab, Left or Right on a cell (GR-10.2, GR-10.3) scroll it. No scroll bar is drawn (the app draws none; UI §5.5 pages pan by drag), and a drag on the track pans it sideways as on the page. The scroll position is not remembered.
3. **Vertical**: the dashboard page scrolls as a whole (rows grow with K; synthesis Q9, r2 Q7, r3 Q8 accepted the scroll).
4. Plane walk Q4 asked for 3-6 epochs by width. The scale is one cell pitch per epoch of the Refugium's shortest delta (GR-3.4, STOP-G11), so the track holds about 4.9 epochs of the shortest-delta refuge at 960 px (644 px / 131 px) and 7.6 at 1440 px (996 px / 131 px): 4 to 7 whole epochs, whatever the delta. A refuge with a longer delta shows fewer: at a 1-year and a 7-year mix the 7-year row's cells are 917 px apart and its epochs lie further right, reached by the scroll and the "more →" marker (GR-3.7).

## GR-15 Motion

Only these move, each pointer-triggered (KEYBOARD = INSTANT; DR E6, design/DESIGN_RULES_mr_gui.md@3617b94:L204):
- cell, arrow, order button, menu item and banner button hover shades: M2 (120 ms ease-out); press: M1;
- the cell's selected look (GR-5.3: fill, border and glow colours) when its hover card opens by pointer: M10's recipe (design/DESIGN_RULES_mr_gui.md@3617b94:L250), 180 ms strong ease-out, colour only, no glow growth (M17: "The grid takes M10's recipe when built"); opened by focus, at once;
- nothing else: the hover card, the menu, the banner, a reorder, a sort, the drop and a read's new values appear at once (E1: no movement of laid-out content, design/DESIGN_RULES_mr_gui.md@3617b94:L199; E7: amounts never move, design/DESIGN_RULES_mr_gui.md@3617b94:L205; M18 ruled no; M9 not now, re-parked in GR-24). The drag ghost follows the pointer as direct manipulation, not as an animation.

## GR-16 Disabled looks

One look (G3): 0.5 opacity, no press, cursor `not-allowed` (memory disabled-action-cursor; G4's TouchArea-stays-on pattern), its reason as the accessible description (DR "Disabled", design/DESIGN_RULES_mr_gui.md@3617b94:L159). Grid controls that can be disabled: Move up on the top row (T-GR-54), Move down on the bottom row (T-GR-55). Nothing else on the grid is disabled: cells always open their wallet, the order button and menu always work, T-GR-03 is not drawn when nothing lies earlier, the banner's buttons always work.

## GR-17 Variant marks: what the v1 grid shows (VARIANT MARKS v1; plane walk Q1)

1. Every total counts variant coins: cell amount, <ROW TOTAL>, footer and the three Refugium totals (plane walk Q1: "hidden must not mean uncounted").
2. The ring, the rail mark, the reading line and the tag follow the first coins, which may be a variant's (backlog 2 Q1).
3. **The marks** (Brian 2026-11-19, Q-40; geometry read from Opus's VariantA board, /scratch/cache/design-synth2/out-backlog/VariantA.dc.html, its `.cnt` and `.edge` rules and its stacked sketches). A cell is **marked** when n variant wallets (slot 1 and above) of its epoch hold coins, n at least 1; an unmarked cell is drawn as before. The mark is two things, both decorative (GR-11):
   - **Count chip**, inside the cell at its upper right, 5 px from the top and right edges: a pill (`radius-pill`, 1 px `control-edge` border, `surface-100` fill, padding 1 px 5 px, 3 px gap) holding the stack icon (three layers, 12 px, `ice-200`, VariantA's icon) then n in 12 px Plex Mono `ink` (VariantA's 11 px is raised to the 12 px floor); it reads "99+" when n is above 99.
   - **Stack lines**: cards under the cell, the cell's own size and radius, `surface-300` fill, 1 px `control-edge` border, the first offset 5 px right and 5 px down (n = 1), and a second at 10 px right and 10 px down when n is 2 or more (VariantA draws one card for a count of 2 and two for 5 and 12; its count there includes the main wallet, so its card count is min(n, 2) here). They show as lines along the cell's bottom and right side, like cards under the top one. They are painted under every cell, so a stack line never covers the next cell, and they take no space in the placement rule (GR-5.1); the row's 12 px under the cell (GR-4.1) holds the lower one.
   The cell's hover, focus and selected looks (GR-5.3) apply to the cell only; the chip and the stack lines keep their rest look. Click, Enter and Space on a marked cell open wallet (k, e) as on any cell.
4. **The explainer and the code comment.** The app shows variants in a future version, and the grid says so: T-GR-98 in the hover card (GR-8.4) and, in the key, T-GR-86 (GR-13.3 line 8), which names the mark and ends with the same promise in its own words. No variant is named on the grid (their names are the variants spec's, SP-22). **Build rule**: the code that draws T-GR-98 and the code that draws the key's T-GR-86 line each carry a comment, next to the text, that cites the variant boards: "Variant boards: VariantA (the marks), VariantsFableA, VariantsRuledV3, VariantHiddenRuled; canvas https://claude.ai/artifact/W2PA3Xy4LikEyE93VHZnPt" (TRACE `grid_variant_explainer_cites_boards`).
5. v1 scope is unchanged: variant coins are counted, the share and the one move-in button belong to the Main wallet screen (the wallet visual spec), and there is no variant list and no variant screen (GR-26).

## GR-18 Texts (every new holder-visible text)

Placeholders are SP-2's, plus: <N EARLIER> a count; <DELTA> `wait_text(H(e+1) - H(e))` for the refuge's wallets (k, e) and (k, e+1) of slot 0, the first such pair; <ROW TOTAL>, <TOTAL>, <AMOUNT>, <OPEN AMOUNT> `sbtc` forms; <LEFT WAIT> `wait_text(L)`, mr's block-wait form with its day range (the parent's <DAYS TO DATE> form, "8,760 blocks (54 to 67 days)"); <TIP> `block(blocks)`; <ORDER> the active order's T-GR text; <n>, <K> a row number and the row count; <COUNT> a count of wallets; <HEIGHT> `block(h)`; <TICK> the tick's number, 1 for the first tick after the tip; <ABOUT WHEN> for a height H with a tip, the early date of mr's date band for H (`height_band(H, tip).0`, "YYYY-MM-DD", mr:crates/mr-codec/src/tip.rs@3815bb4e:L349-351) read as "about <Mon> <YYYY>", <Mon> being the three-letter English name of its month (Jan, Feb, Mar, Apr, May, Jun, Jul, Aug, Sep, Oct, Nov, Dec) and <YYYY> its year, so "2036-02-21" gives "about Feb 2036" (the GUI reads a month and a year out of the date mr printed and converts no block to time, UI §5.4); when that early edge is mr's "after the year 9999", <ABOUT WHEN> is "after the year 9999"; <EPOCH A11Y> the built `epoch_a11y(e)`; <TAG> the cell's tag text, or nothing with d(k) refused. <AMOUNT> in T-GR-31 and T-GR-56: the cell's amount. <AMOUNT> in T-GR-43: the sum of the cell's variant wallets' counted outputs. <UNCONFIRMED> in T-GR-32: the sum of the cell's counted outputs (every wallet of the cell) with 0 confirmations. In T-GR-67, T-GR-68 and T-GR-69, <AMOUNT> is the sum of the arrived coins not in the dismissed set, <COUNT> the number of cells (k, e) holding one, a variant's coins counting with their cell, and <HEIGHT> the newest such confirmed coin's confirmation height. Every text is plain text. "STOP-Gn" marks text not built until that STOP is answered.

| id | where | text | source |
|---|---|---|---|
| T-GR-01 | panel heading | Your refuges on one time line | SynthGrid, D1 |
| T-GR-02 | panel subtitle | Starts at the oldest epoch still holding coins | SynthGrid, D1 |
| T-GR-03 | earlier-epochs button | Show <N EARLIER> earlier epochs | D1 ("Show 2 earlier epochs"); author for the count |
| T-GR-27 | earlier-epochs button, count 1 | Show 1 earlier epoch | author |
| T-GR-04 | panel subtitle, no funded cell | Starts today: no epoch holds coins yet | author |
| T-GR-05 | earlier-epochs button, shown | Hide earlier epochs | author |
| T-GR-06 | axis corner | Refuge | SynthGrid |
| T-GR-07 | today tick | Today | SynthGrid |
| T-GR-08 | today tick, second line | <TIP> | author (boards' [DATE]: a date is the library's, SP-18 item 5; the tip has no date) |
| T-GR-09 | year ticks | +<TICK> yr | SynthGrid ("+1 yr"); STOP-G1 (a) |
| T-GR-10 | axis-row total chip | Total <TOTAL> | r2 Q4 ("TOTAL 5.15 BTC") |
| T-GR-11 | label rule line, date refuge | Opens on a date, one epoch every <DELTA> | author, from D1 "Opens by date, yearly" in I1's words |
| T-GR-12 | label rule line, no lock | No path waits for a time | author |
| T-GR-13 | label rule line, d(k) or o(k) refused | Refugium Wallet cannot tell when these wallets open. Open one to see mr's reply. | author, from SP-2 "cannot tell e's kind" |
| T-GR-14 | label card's accessible name | <R>, row <n> of <K>, <ROW TOTAL> | author |
| T-GR-15 | reading line, date cell | opens <ABOUT WHEN> | D1 "opens [DATE]"; STOP-G2 (b) with Brian's change (month and "about") |
| T-GR-16 | reading line, date cell due | open to your heirs now | D1 "opened [DATE]"; author (mr's "reached" has no date) |
| T-GR-17 | reading line, wait cell | <LEFT WAIT> left | D1 "1 of 12 mo left", I1; STOP-G2 (b) wait form, Q-38 |
| T-GR-18 | reading line, wait coins due | open now | VariantsRuled ruling 2 "open now" |
| T-GR-19 | reading line, wait coins unconfirmed | wait starts when confirmed | author, from T-WS-14 |
| T-GR-20 | reading line, empty wait cell | no coins waiting | author (D1 "no wait") |
| T-GR-21 | tag | Empty | UI §7 |
| T-GR-22 | tag | Open to heir | 11-17 Q2 (UI §7 "Open", E-G2) |
| T-GR-23 | tag | Move soon | UI §7 |
| T-GR-24 | tag | Refresh soon | UI §7 |
| T-GR-25 | tag | Funded | UI §7 |
| T-GR-26 | reading line, d(k) refused | not known | author |
| T-GR-30 | hover heading | <GLOSS e> | 11-17 Q5 |
| T-GR-31 | hover amount | <AMOUNT> in this epoch of <R> | D1 |
| T-GR-32 | hover amount, appended | , of which <UNCONFIRMED> is not confirmed yet | author |
| T-GR-33 | hover, empty date cell | This wallet holds no coins. Coins sent here open to your heirs at <EPOCH WHEN>. | author, from T-WS-10 and T-WS-09 |
| T-GR-34 | hover, empty wait cell | This wallet holds no coins. Each deposit opens to your heirs <WAIT> after it confirms | author, from T-WS-11 |
| T-GR-35 | hover, empty wait cell with a date, appended | , or at <EPOCH WHEN> if that comes first | T-RC-04's words |
| T-GR-36 | hover, Move soon | Move these coins forward before then. | author, from D1's banner |
| T-GR-37 | hover, Refresh soon | Refresh the wait before then. | author; P14 "Refresh the wait" |
| T-GR-38 | hover, only unconfirmed wait coins | Its coins are not confirmed yet: each wait starts when its deposit confirms. | author, from T-WS-14 |
| T-GR-39 | hover, Open to heir | Your heirs can spend these coins now. | D1 banner |
| T-GR-40 | hover, open epoch | Coins sent here later are open to your heirs at once. | SynthGrid hover card; 11-17 Q6 |
| T-GR-41 | hover, wait coins due | Refresh the wait to start their wait again. | author; P13, P14 |
| T-GR-42 | hover, d(k) refused | Refugium Wallet cannot tell when this wallet opens. Its screen shows mr's reply. | author |
| T-GR-43 | hover, hidden share | <AMOUNT> of it is in variant wallets, which this version does not show. They count in every total. | VariantHiddenRuled ("This version does not show variants. Their coins count in every total.") |
| T-GR-44 | hover, variant opens first | Those coins open to your heirs first, so the ring, the mark and the tag follow them. | VariantHiddenRuled; backlog 2 Q1 |
| T-GR-45 | hover, last line | Click or press Enter to open this wallet. | D1 "Click to open this wallet."; author adds the key |
| T-GR-46 | order name | Creation order | synthesis Q6; r2 Q1 |
| T-GR-47 | order name | Your order | r3 Q3 |
| T-GR-48 | order name | Soonest to open | synthesis Q6 |
| T-GR-49 | order name | Largest balance | synthesis Q6 |
| T-GR-50 | order button's accessible name | Row order: <ORDER>. Change the order | r3 report §4 |
| T-GR-51 | menu heading | Order the refuges | r3 Q3 |
| T-GR-52 | arrow's accessible name | Move <R> up | r3 report §1 |
| T-GR-53 | arrow's accessible name | Move <R> down | r3 report §1 |
| T-GR-54 | disabled Move up's reason | <R> is already the top row. | author |
| T-GR-55 | disabled Move down's reason | <R> is already the bottom row. | author |
| T-GR-56 | cell's accessible name | <R>, <EPOCH A11Y>: <TAG>, <AMOUNT> | author, from D1's aria labels |
| T-GR-57 | after a move | <R> moved to row <n> of <K> | r3 Q9 |
| T-GR-58 | after an order is chosen | Rows in <ORDER> | author |
| T-GR-60 | definition card, refuge | A refuge is a main wallet and its time-shifted copies, all derived from the same seed phrases, so one backup covers them all. | REFUGE HOLDER DEFINITION RULED |
| T-GR-61 | definition card, refuge, More | Each copy has its own keys and time locks: later dates each epoch, shorter or split waits for variants. The backup is your seed phrases plus your Refugium plate. | REFUGE HOLDER DEFINITION RULED; "card" becomes "Refugium plate" (Q-43) |
| T-GR-62 | definition card button | More | HoverDefsRuledV2 |
| T-GR-63 | definition card button, open | Less | HoverDefsRuledV2 (backlog 6 Q9) |
| T-GR-64 | definition card source line | From the Refugium glossary, refuge. | V2 Q11 |
| T-GR-65 | definition card link | Turn definitions off in Settings | HoverDefsRuledV2 |
| T-GR-66 | banner heading | Coins arrived in an epoch that is already open to your heirs | D1 |
| T-GR-67 | banner body, one wallet, confirmed | <AMOUNT> reached <W> in <HEIGHT>. Your heirs can spend these coins now. Open the wallet to move them forward. | D1, author (block in place of [DATE]) |
| T-GR-68 | banner body, one wallet, unconfirmed | <AMOUNT> is reaching <W> and is not confirmed yet. Once it confirms your heirs can spend it at once. Open the wallet to move it forward. | author |
| T-GR-69 | banner body, several wallets | <AMOUNT> reached <COUNT> wallets that are already open to your heirs, first <W>. Your heirs can spend these coins now. Open each wallet to move them forward. | author |
| T-GR-70 | banner button | Open <E> | D1 "Open Epoch I" |
| T-GR-71 | banner button | Dismiss | D1 |
| T-GR-72 | footer first cell | All refuges | synthesis footer |
| T-GR-73 | footer epoch cell | <E> | synthesis footer ("Epoch I"), built `epoch_title` |
| T-GR-74 | footer open line | <OPEN AMOUNT> open to heir | synthesis Q2 |
| T-GR-75 | key, Open to heir | your heirs can spend now | D1 key |
| T-GR-76 | key, soon tags | act before it opens | D1 key |
| T-GR-77 | key, Funded | resting | D1 key |
| T-GR-78 | key, Empty | no coins | D1 key |
| T-GR-79 | key, date refuge | Date refuge: each wallet opens on its own date | D1 key (r2 merge) |
| T-GR-80 | key, ring | Wait refuge: the ring shows the time left until its first coins open, full when the wait starts, amber when nearly empty | D1 key, reworded for backlog 2 Q1 |
| T-GR-81 | key, rail marks | A mark on the rail shows when a wallet's coins open to your heirs: an amber X where you need to act, an ice dot when funded, a dim dot when empty. A wait refuge's mark sits where its first coins open; a dashed dot shows where a deposit made now would open. | D1 key, reworded for backlog 2 Q1 |
| T-GR-82 | key, bars | Bar height: the balance against the largest wallet | D1 key |
| T-GR-83 | key, footer | The bottom row adds up each epoch across your refuges | D1 key |
| T-GR-84 | key, drag | Drag a refuge by its card, or use its arrows, to put the rows in your own order | r3 key |
| T-GR-85 | key, orders | Right-click the refuge column, or use the order button, for Creation order, Your order, Soonest to open or Largest balance | r3 key |
| T-GR-86 | key, variant marks | The stack and the number show how many variant wallets hold coins in that epoch. Their coins count in every total, and the ring and the mark follow whichever coins open first. This version does not show variants yet; a future version will. | D1 key, reworded for VARIANT MARKS v1 (Q-40) |
| T-GR-87 | key, scroll hint | The refuge column stays; the epochs scroll sideways (Shift and the mouse wheel, or Tab to a cell). | W-D9-1, author drops "the arrow keys" (walk-1118 Q4) |
| T-GR-88 | hover, wait counted in time | Refugium Wallet cannot tell when these coins open: their wait counts time, not blocks. The wallet's screen shows mr's label. | author |
| T-GR-89 | right-edge marker | more → | STOP-G3 (a), Brian |
| T-GR-90 | marker's accessible name, not funded | <R>: more epochs to the right, none holding coins | author |
| T-GR-91 | marker's accessible name, funded | <R>: more epochs to the right, funded | author |
| T-GR-92 | marker's accessible name, deadline approaching | <R>: more epochs to the right, funded, deadline approaching | author |
| T-GR-93 | marker's accessible name, past deadline | <R>: more epochs to the right, funded, past its deadline, your heirs can spend | author |
| T-GR-94 | key, ticks | Ticks are 52,560 blocks apart, about a year at 10 minutes a block. When they are close together only some carry a label. The epochs are spaced by the refuge with the shortest time between epochs. | STOP-G1 (a), Brian; STOP-G11 (fold 2) |
| T-GR-95 | cell's second reading line, wait wallet with an epoch date | opens <ABOUT WHEN> at the latest | the parent's T-DB-04, short form (E-G7; STOP-G2 (b)) |
| T-GR-96 | reading line, date cell, no date known | opens at <HEIGHT> | author (no tip: `when()` is the height alone) |
| T-GR-97 | hover, variant count | Variant wallets holding coins in this epoch: <COUNT> | VARIANT MARKS v1 (Q-40); author |
| T-GR-99 | label rule line, time-lock axis | Opens on dates mr counts in time, not blocks. Open a wallet to see mr's label. | author |
| T-GR-98 | hover, explainer | A future version of Refugium Wallet will show variants. | VARIANT MARKS v1 (Q-40: an explainer that variants will be supported in a future version); author |

## GR-19 Quote rows (parent, UI spec, built and ruling text this spec quotes; the gate checks each)

| id | cite | quoted text |
|---|---|---|
| Q-01 | design/SPEC_screens_plan.md@38ad064:L512 | Grid body (cells, rings, tags, hover card, order menu, banner, key, footer): a grid spec |
| Q-02 | design/SPEC_screens_plan.md@38ad064:L106 | A click, Enter or Space on any cell, empty or funded, opens wallet (k, e) |
| Q-03 | design/SPEC_screens_plan.md@38ad064:L105 | Nothing else is drawn in the panel |
| Q-04 | design/SPEC_screens_plan.md@38ad064:L107 | its cell adds the line T-DB-04; the key's line for wait wallets reads T-DB-05 when any wait wallet on the grid has an epoch date, else T-DB-06 |
| Q-05 | design/SPEC_screens_plan.md@38ad064:L202 | opens <EPOCH WHEN> at the latest |
| Q-06 | design/SPEC_screens_plan.md@38ad064:L203 | Opens <WAIT> after each deposit, or on a date |
| Q-07 | design/SPEC_screens_plan.md@38ad064:L204 | Opens <WAIT> after each deposit |
| Q-08 | design/SPEC_screens_plan.md@38ad064:L223 | The oldest coins here open to your heirs at <OLDEST WHEN>. |
| Q-09 | design/SPEC_screens_plan.md@38ad064:L224 | <E> itself opens to your heirs at <EPOCH WHEN>, before that. |
| Q-10 | design/SPEC_screens_plan.md@38ad064:L225 | Every coin in this wallet opens to your heirs at <EPOCH WHEN>. |
| Q-11 | design/SPEC_screens_plan.md@38ad064:L125 | its open height is (blocks - c + 1) + N |
| Q-12 | design/SPEC_screens_plan.md@38ad064:L78 | the built `sbtc` form, 8 decimals and "sBTC" |
| Q-13 | design/SPEC_screens_plan.md@38ad064:L99 | opens the dashboard with refuge k's row focused |
| Q-14 | design/SPEC_screens_plan.md@38ad064:L214 | Each deposit opens to your heirs <WAIT> after it arrives, or at <EPOCH WHEN> if that comes first. |
| Q-15 | design/SPEC_ui_refugium_wallet.md@38ad064:L3936-3937 | The UI never converts blocks to time. |
| Q-16 | design/SPEC_ui_refugium_wallet.md@38ad064:L4160 | Open \| A non-quorum path can spend some coins now |
| Q-17 | design/SPEC_ui_refugium_wallet.md@38ad064:L4158 | Refresh soon \| A coin's relative-lock path opens inside the lead |
| Q-18 | design/SPEC_ui_refugium_wallet.md@38ad064:L4162 | **D-2 Next action banner** (amber): the earliest Refresh soon, Move soon or Open coin |
| Q-19 | design/SPEC_ui_refugium_wallet.md@38ad064:L3925 | **Epoch columns:** a numeral, a bar for funds held |
| Q-20 | design/SPEC_ui_refugium_wallet.md@38ad064:L5404 | Everything the app stores |
| Q-21 | crates/refugium-view/src/dashboard/format.rs@38ad064:L147 | "Origin".to_owned() |
| Q-22 | crates/refugium-view/src/dashboard/format.rs@38ad064:L156 | "Origin epoch".to_owned() |
| Q-23 | crates/refugium-view/src/dashboard/mod.rs@38ad064:L66 | EpochStatus::Open => "Open", |
| Q-24 | crates/mr-gui/ui/theme.slint@38ad064:L32 | out property <color> caption: #8FA8C8; |
| Q-25 | crates/mr-gui/ui/theme.slint@38ad064:L26 | out property <color> control-edge: #5F80AE; |
| Q-26 | mr:crates/mr-codec/src/guard.rs@3815bb4e:L104-108 | pub fn from_days(days: u32) -> Lead { |
| Q-27 | mr:crates/mr-codec/src/tip.rs@3815bb4e:L35 | pub const ANCHOR_SECONDS_PER_BLOCK: i64 = 600; |
| Q-28 | C:status/design-pre-brainstorm-visual.md@28f29cbb0:L172 | grid ring at the TOP of the cell, vertically aligned across the row |
| Q-29 | C:status/design-pre-brainstorm-visual.md@28f29cbb0:L193 | after a move a screen reader announces "<name> moved to row <n> of <total>" |
| Q-30 | C:status/design-pre-brainstorm-visual.md@28f29cbb0:L190 | the active order and Your order are remembered per Refugium in the app's local settings, never on a card or backup |
| Q-31 | C:status/design-pre-brainstorm-visual.md@28f29cbb0:L245 | arrival banner Dismiss holds until new coins arrive in an open epoch, per Refugium, this computer only |
| Q-32 | C:memory/walk-1118-q2-q5-rulings.md@28f29cbb0:L11 | Up/Down arrow keys on Start only; add other screens when a walk asks. |
| Q-33 | C:status/plane-vocabulary-walk.md@28f29cbb0:L92-93 | Spec must-decide: when the funded span is wider than the window, the |
| Q-34 | design/DESIGN_RULES_mr_gui.md@3617b94:L159 | Drawn dimmed, takes no press, mouse cursor `not-allowed`, its reason as the accessible description. |
| Q-35 | C:status/screens-designer-qs.md@0bf321ec6:L50 | My rule was meant to apply to text based estimates, not UI image labels/graphics. |
| Q-36 | C:status/screens-designer-qs.md@0bf321ec6:L51 | Short form, but include month and the word "about" or the symbol "~" can suffice for conveying to user this is an estimate |
| Q-37 | C:status/screens-designer-qs.md@0bf321ec6:L52 | needs to change color based on not funded, funded but ok, funded but approaching deadline, or funded but past deadline |
| Q-38 | C:status/screens-designer-qs.md@0bf321ec6:L61 | blocks + day range in the cell (mr's wait_text form + " left"), even if two lines. |
| Q-39 | C:status/screens-designer-qs.md@6083f2c5f:L62 | each Refugium's scale = one cell pitch (131 px) per epoch of its SHORTEST delta (yearly refuges unchanged) |
| Q-40 | C:status/design-pre-brainstorm-visual.md@6083f2c5f:L250 | Marks only, and an explainer that variants will be supported in a future version. |
| Q-41 | C:status/design-pre-brainstorm-visual.md@6083f2c5f:L251 | filled arc from 12:00 clockwise to the time-left point, shrinking anticlockwise toward 12:00 as time passes |
| Q-42 | C:status/screens-designer-qs.md@12908cad5:L65 | Boards draw the shield glyph where a numeral sits. |
| Q-43 | C:status/screens-designer-qs.md@12908cad5:L66 | "Refugium plate" everywhere, including the refuge More text ("plus your Refugium plate"). |
| Q-44 | C:status/screens-designer-qs.md@12908cad5:L67 | Up/Down does nothing elsewhere; reordering stays on the Move arrows. |

## GR-20 UI spec errata (applied with the build that implements this spec; E-G7 is to the parent spec)

- **E-G1** §5.3 "Epoch columns" (Q-19) becomes: "**Grid cells:** a numeral on a calendar page (date wallets) or in a stopwatch whose ring drains with the time left on the first coins (wait wallets), a reading line, a bar for funds held, the amount and a status tag (§7; design/SPEC_grid.md)." Why: GRID DIRECTIONS (1)-(2) and 11-17 Q3b replace the columns by the grid's cells.
- **E-G2** §7 tags table: the tag "Open" (Q-16) reads "Open to heir", solid `amber` with the warning icon; Refresh soon and Move soon are drawn outlined (11-17 Q2). The Refresh soon trigger (Q-17) adds "(within mr's lead in blocks, `Lead::from_days(180).blocks`)". Why: 11-17 Q2 named and styled the tag; the trigger needed mr's own block count of the lead.
- **E-G3** §5.4 (Q-15) adds, after "The UI never converts blocks to time.": "The grid's time line places cells by block height at one scale per Refugium (131 px per epoch of its shortest delta), marks a tick every 52,560 blocks (mr's 10-minute anchor), labels the ticks \"+1 yr\", \"+2 yr\", and from fewer than 68 px apart only every k-th (\"+5 yr\", \"+10 yr\"), and says so in a key line. This rule governs text estimates, not graphic labels (design/SPEC_grid.md GR-3)." Why: GRID DIRECTIONS (2) ruled Horizon's timeline header row; STOP-G1 (a) ruled its labels (Q-35); STOP-G11 ruled the scale (Q-39).
- **E-G4** §10.3 (Q-20) adds: "Kept on this computer, outside save files, in the app-data folder: the grid's active row order and Your order per Refugium (grid r3 Q6), and the arrival banner's dismissed coins per Refugium (GRID WALK Q8 (b)), both keyed and hashed as design/SPEC_grid.md GR-21 item 6 says; never on a card, plate or backup." Why: Brian ruled local settings for both (Q-30, Q-31).
- **E-G5** §7 D-3 "Epoch horizon" (design/SPEC_ui_refugium_wallet.md@38ad064:L4167) becomes: "**D-3 The grid**: one row per refuge, its cells on one time line (design/SPEC_grid.md)." Why: GRID DIRECTIONS and GRID WALK Q1.
- **E-G6** §7 D-2 (Q-18) gains, at its end: "On the grid (D-3) only the arrival banner is drawn (design/SPEC_grid.md GR-12); the causes above wait for the Signers and Plates specs." Why: STOP-G5 ruled (a); faithfulness M-8 (the ruling drops pass 1 Q14 (a)'s signer-gap banner cause for v1).
- **E-G7** (to the parent, design/SPEC_screens_plan.md, SP-6 at L107 and the T-DB-04 row at L202): in the grid cell the line reads the short form T-GR-95 ("opens about <Mon> <YYYY> at the latest"), and the full T-DB-04 ("opens <EPOCH WHEN> at the latest") stays in the cell's hover card (GR-8.4). T-DB-05, T-DB-06 and the label card's rule line keep their texts. Why: STOP-G2 (b) (Q-36).

## GR-21 Decided by the author (technical mapping, each with its reason)

1. **Soon in blocks**: S = `Lead::from_days(180).blocks` (25,920), mr's conversion (Q-26), so the GUI converts no blocks to time (UI §5.4) and agrees with mr's own `--min-lead` reading of a lead for height locks.
2. **First coins across variants** (backlog 2 Q1): every member (e, s) of shape k in the read's descriptor list contributes; a member's own label gives its N and H (the SP-2 rules applied per member).
3. **Cell width 124 px** (board 116): the 10-character value "0.15000000" in 14 px Plex Mono is 84 px (0.6 em a character) and fits the 112 px inside a 124 px cell; the unit wraps (SP-2's amount form binds; DR R14's build check). The reading line is 16 px a line: a wait cell's wraps to three lines at most counts, the T-DB-04 short line to two; the board's 190 px is the least, and every cell of a row takes the tallest (GR-5.1). The cell pitch of 131 px (GR-3.4) still leaves 7 px between cells of the shortest-delta refuge; the overlap rule (GR-5.1) handles closer epochs.
4. **Placement rule** (GR-5.1): one rule for date and wait cells (ideal x, push right by 8 px, leader when moved; the order of a row's cells is STOP-G12, OPEN), from Horizon's "fixed spacing plus leaders" (grid-direction-horizon open question 2).
5. **Arrived coin** (GR-12.1): from the read's `listunspent` confirmations and the epoch date, so a coin that sat in an epoch before it opened (the normal case the tag covers) raises no banner.
6. **Local settings** (E-G4; STOP-G4 ruled (a)): one file `grid-settings` in the app-data folder (`config_dir`, as `last-save-path` and the scan record), written as SL-2 writes (`.tmp`, flush, rename), failures silent (a convenience, as last-save-path). `grid-settings` is UTF-8 JSON: {"v":1,"refugia":{"<hex key>":{"order":"creation|yours|soonest|largest","yours":[k,...],"dismissed":["<hex>",...]}}}; key = SHA-256("refugium-grid\n" || the set id as mr prints it), lowercase hex; a dismissed entry = SHA-256(the set id as mr prints it || "\n" || txid hex || ":" || vout decimal), so the file names no coin and no set id in clear. A file that does not parse is treated as absent and is replaced at the next write.
7. **Accessible roles**: cells `button`; label cards `groupbox`; menu items `list-item` with `accessible-checked` (the roles mr-gui already uses; Slint 1.18.1 has no menu-item role); the move announcement by a description change on the focused arrow, as mr-gui has no live-region element (no `announce` in crates/mr-gui/ui).
8. **Hover card width 320 px** (board 198 px at 14 px): 15 px body (DR Q2) and `when()` texts ("block 1,312,560, estimated between 2036-02-21 and 2036-02-28") need the width.
9. **Drag threshold 4 px**, so a click on the card does nothing (r3: "a press without movement does nothing").
10. **Footer cells as selectable blocks** (UI §5.5: values); cell amounts are inside buttons (a control's label is not a block) and the wallet screen shows them as blocks.
11. **Grid code lives in refugium-view** (`dashboard/grid.rs`: layout, states, orders and texts as pure functions of the read) and mr-gui (`ui/dashboard/grid.slint`); the stand-in fixture dashboard (`Route::Overview`, `Route::Epochs`) is untouched (CLAUDE.md "Fixtures versus real rounds").
12. **The date short form's month is the month of the estimate's EARLIER bound** (STOP-G2 ruled (b); for Brian FYI): the holder must act before the heir can open, so the cell names the earlier month, from mr's `height_band(H, tip).0` (a library date, so no block-to-time conversion by the GUI). "At the latest" in T-GR-95 then sits beside an early-bound month; the full text with both bounds is in the card. Edge cases decided here: no tip, T-GR-96; a stored tip ("estimated, no node") the same short form, the label being in the card's full text; an early edge past the year 9999, "opens after the year 9999". A wrapper `about_when` in refugium-view `dashboard/format.rs` makes it.
13. **The right-edge marker's four looks reuse the tags' looks** (STOP-G3; for Brian FYI): not funded = the Empty tag's look (`line-muted`, `caption`), funded OK = the Funded tag's (`ice-200`, `on-ice`), deadline approaching = the Move soon and Refresh soon tags' (`amber-500` outline), past deadline = the Open to heir tag's (solid `amber-500`, `on-amber`), each with its tag's icon (A2: not colour alone). Most urgent wins: past, approaching, funded, not funded. The click scrolls to that most urgent hidden cell. A hidden funded cell with no tag counts as funded.
14. **A date-path ring is amber while the cell is soon** (STOP-G8): GR-6's trigger is read as GR-2's "soon", so a date-path ring is amber under Move soon, agreeing with its tag. N on the date path is the wait of the wallet that holds the first coins.
15. **A wait wallet's cell is a wait cell on either opening path** (GR-5.2): so the date-path ring of STOP-G8 has a stopwatch to sit in.
16. **Menu keys** (STOP-G6): focus starts on the checked item; Up and Down do not wrap; Tab and Shift+Tab close the menu as Esc does.
17. **Opening the grid** (STOP-G10): a wallet's cell among the earlier epochs makes the window show them when the holder comes back.
18. **Rows draw to X + 1** (STOP-G3): a missing d(k) counts as 0.
19. **The scale's P and the label width** (STOP-G11): P is the least delta H(e+1) - H(e) of the refuges that have one, taken from the same pair as <DELTA>, because the ruling says "shortest delta" and the label rule text already names that pair; a refuge with one cell or a refused d(k) has none. The ticks stay every 52,560 blocks at every scale and only the labels thin, because the ruling thins the labels and leaves the tick rule; "+100 yr" is the widest label (52 px assumed), so the 68 px step is a constant, not a measurement; the build checks it against Plex Sans at scale 1, 1.5 and 2 with `grid-amount-fit` (GR-26).
20. **Variant marks** (GR-17.3): the card count min(n, 2) matches VariantA's cards for its counts (its count includes the main wallet); "99+" and the 12 px chip text are the author's, from the 124 px cell and the 12 px floor; the stack lines paint under every cell and take no placement space so that no x moves when a variant gains coins (E7).

## GR-22 Tests that change

- None of the existing tests at `38ad064` asserts on the grid (`git grep -i grid -- crates` finds only a create-step column check, crates/mr-gui/tests/create_round_behaviour.rs@38ad064:L1159, unrelated). The screens-plan build's rows (SP-20) stay as they are. The parent's T-DB-04 cell line (E-G7) is asserted by no test at 38ad064 (`git grep` for the text finds none in the built tests).
- Suites that walk every route gain the grid's elements once the parent's `Route::Dashboard` exists: `w38_every_screen_shift_tab_back_one_forward_one` (crates/mr-gui/tests/round_screens.rs@38ad064:L9407, the GR-10 order), `round_screens_contrast` (crates/mr-gui/tests/round_screens.rs@38ad064:L821, the colours of GR-3 to GR-13), and the screenshot goldens (crates/mr-gui/tests/screenshots.rs@38ad064:L128-140): the dashboard goldens are regenerated in their own commit. Expected values: this spec's.

## GR-23 TRACE rows (new tests; the test function carries the row name)

Fixtures: a fake read with three refuges as D1's example in sBTC: Family vault (date refuge, Δ 52,560), Long horizon (date refuge, Δ 105,120), Rainy-day refuge (wait N 52,560, epoch dates every 52,560 blocks, H(0) = tip + 10,000), tip `blocks` 1,302,560. Anchors: Family vault H(0) = tip - 20,000, Long horizon H(0) = tip - 40,000. o and d are mr's values for these anchors at the tip unless a row states its own (a row's own H, o or d overrides the anchors too).

| name | rule | expected |
|---|---|---|
| grid_window_starts_at_oldest_funded_epoch | GR-3.3 | Family vault funded only in epochs 1 and 2, the other refuges empty: the left edge is 0.875 pitch (45,990 blocks) before H(1) = tip + 32,560; Family vault (0) at tip - 20,000 and Long horizon (0) at tip - 40,000 are not drawn, Rainy-day's epoch 0 at tip + 10,000 is; the button reads "Show 1 earlier epoch" (T-GR-27); pressing it draws the two cells and the button reads T-GR-05; with Family vault funded only in epoch 3 the left edge is at tip + 91,690, the tip lies left of it so the today line, T-GR-07, T-GR-08 and the past zone are not drawn (GR-3.3), epoch indices 0, 1 and 2 are hidden and the button reads "Show 3 earlier epochs" |
| grid_no_funded_cell_subtitle | GR-3.2 | every cell empty: T-GR-04 shows, T-GR-03 is not drawn, the left edge is at the tip minus 0.875 cell pitches (114.6 px) |
| grid_window_shows_due_wait_cell | GR-3.3 | Rainy-day refuge (wait N 52,560, own anchor H(0) = tip + 52,560) funded only in Epoch I, H(I) = tip + 105,120, its coins confirmed at tip - 105,120 (F = tip - 52,560, Open to heir): the Epoch I cell is drawn inside the panel, left of the today line |
| grid_rows_draw_to_one_epoch_past | GR-3.6 (STOP-G3) | Family vault funded in epochs 0 and 1 with d(k) = 2: epochs 0 to 3 drawn; funded in epoch 4 with d(k) = 2: epochs up to 5; no funded cell and d(k) none: epochs 0 and 1; never past mr's last valid epoch |
| grid_more_marker_looks | GR-3.7 (STOP-G3) | at 960 px with hidden cells in a row: all empty gives T-GR-89 in the Empty look with name T-GR-90; one Funded, T-GR-91 in the Funded look; a Move soon or Refresh soon among them, the amber outline with T-GR-92; an Open to heir among them, solid amber with T-GR-93; Funded and Open to heir together: the Open to heir look; no hidden cell: no marker; Enter on it scrolls the most urgent hidden cell into view and moves focus to it, its hover card open; when it was the row's only hidden cell the marker is gone and focus stays on that cell |
| grid_tick_every_52560_blocks | GR-3.4, GR-13.3 (STOP-G1, STOP-G11) | the fixture's yearly refuges: the today line at the tip's x; ticks at tip + 52,560 and tip + 105,120 are 131 px apart and read "+1 yr" and "+2 yr"; the key shows T-GR-94 |
| grid_scale_per_shortest_delta | GR-3.4 (STOP-G11) | yearly refuges only: 131 px per 52,560 blocks; one refuge with delta 367,920: 131 px per 367,920 blocks, ticks 18.7 px apart, labels "+5 yr", "+10 yr" 93.6 px apart; a refuge with delta 52,560 and one with 367,920: 131 px per 52,560 blocks, the 7-year row's cells 917 px apart; no refuge with a delta: 131 px per 52,560 blocks |
| grid_tick_labels_thin | GR-3.4, GR-3.5 (STOP-G11) | tick spacing tau in px to the step k: 131 gives 1; 65.5 gives 2; 37.4 gives 2; 18.7 gives 5; 13.1 gives 10; 1 gives 50 (k x tau at least 68 px, else 50); labels only on ticks whose number is a multiple of k; tick marks at every 52,560 blocks |
| grid_rail_is_label_top_edge | GR-4.2 | the rail is 2 px #8FA8C8 and starts at the label card's left x; the card has no other top border and a square top-right corner |
| grid_rule_line_texts | GR-4.3 | Family vault: "Opens on a date, one epoch every 52,560 blocks (328 to 402 days)"; Rainy-day: T-DB-05 with <WAIT> "52,560 blocks (328 to 402 days)"; a refused d(k): T-GR-13 |
| grid_cell_tags_by_first_coins | GR-5.4 | o = 1, d = 2: Family vault (0) funded Open to heir; (1) funded Move soon; (2) funded Funded (takes deposits); (3) empty Empty; Rainy-day coin with L 8,760 Refresh soon; L 30,000 Funded; L 0 Open to heir |
| grid_variant_coins_lead_the_cell | GR-2, GR-17 | Rainy-day (2): main wallet oldest coin L 30,000, variant (2, 1) coin L 10,000: amount counts both, tag Refresh soon, ring amber, count chip "1" and one stack line shown, hover card has T-GR-97, T-GR-43, T-GR-44 and T-GR-98 |
| grid_ring_drains_from_twelve | GR-6 (Q-41) | L 13,140 of N 52,560: arc from 12 o'clock clockwise over a quarter turn; L / N = 5 / 12: the arc ends at the 5 o'clock point (12:00 to 5:00), and with L one block lower it ends earlier; L 0: no arc; soon: amber-500; else ice-300 |
| grid_variant_marks_geometry | GR-17.3 | n = 0: no chip, no stack line; n = 1: the chip with the stack icon and "1" 5 px from the cell's top and right edges, one stack line (a card 5 px right and 5 px down, under the cell); n = 2 and n = 5: chips "2" and "5", two stack lines (5 px and 10 px); n = 100: chip "99+"; the next cell's x is the same with and without the marks; chip and lines have no accessible node |
| grid_variant_explainer_cites_boards | GR-17.4 | the source that draws T-GR-98 and the one that draws the key's T-GR-86 line each hold, within 5 lines of the text, a comment naming VariantA, VariantsFableA, VariantsRuledV3, VariantHiddenRuled and the URL https://claude.ai/artifact/W2PA3Xy4LikEyE93VHZnPt; no holder text names "hidden" |
| grid_ring_follows_date_path | GR-6 (STOP-G8) | Rainy-day Epoch II, H = tip + 20,000, its oldest coin L 40,000 of N 52,560: the arc is 20,000 / 52,560 of a turn from 12 o'clock, `amber-500`, the tag Move soon (o = 2, d = 3), the rail mark at H's x; with H = tip + 40,000 (o = 2, d = 2) the arc is `ice-300` and the tag Funded |
| grid_refused_row | GR-5.4 | d(k) refused: that row's cells show amounts, T-GR-26, no tag, no mark, no arc; the label shows T-GR-13 |
| grid_seconds_wait_cell_has_no_state | GR-5.4 | a funded cell whose only wallet counts its wait in seconds, no epoch date: no tag, no rail mark, no ring arc; reading line T-GR-26; hover state line T-GR-88 |
| grid_cell_short_reading_lines | GR-5.2 (STOP-G2) | a date cell whose band's early date is 2036-02-21: "opens about Feb 2036"; early edge "after the year 9999": "opens after the year 9999"; no tip: "opens at block 1,312,560"; due: T-GR-16; Rainy-day coin with L 8,760: "8,760 blocks (54 to 67 days) left"; a wait wallet with an epoch date adds T-GR-95; its hover card shows T-DB-04 whole when T-WS-08 is not shown |
| grid_cell_opens_wallet | GR-5.3 | click, Enter and Space on an empty cell (k, e) each open wallet (k, e) |
| grid_hover_card_texts | GR-8.4 | Family vault (0) open: lines T-GR-30 "Origin (epoch 0 in mr)", T-GR-31, T-GR-39, T-GR-40, T-GR-45; Move soon cell adds T-GR-36 after T-WS-09 |
| grid_hover_card_opens_on_focus_and_esc_closes | GR-8.1 | Tab to a cell opens its card at once; Esc closes it with focus kept on the cell; Tab away closes it |
| grid_hover_card_above_in_last_row | GR-8.2 | the last row's card's bottom edge is above the cell's top; other rows' card top is below the cell |
| grid_hover_card_selected_look_eases_on_pointer | GR-15 | the pointer on a cell: the card is there at once and the cell's selected look (fill, border, glow colours) arrives over 180 ms, strong ease-out; the same cell reached by Tab shows its selected look at once |
| grid_order_menu_items | GR-9.3 | right-click on the footer's "All refuges" cell opens the menu with heading T-GR-51 and items Creation order, Your order, Soonest to open, Largest balance in that order, Creation order checked; right-click on a cell opens nothing |
| grid_sorts_and_ties | GR-9.1 | Soonest to open: a refuge with no coins last, ties in creation order; Largest balance by row total |
| grid_order_menu_up_down | GR-10.2 (STOP-G6) | the menu opened with Shift+F10: focus is on the checked item; Down moves to the next item, Up to the previous; Up on the first and Down on the last do nothing; Enter chooses; Tab closes it with focus back on the opener |
| grid_move_switches_to_your_order | GR-9.7 | with Creation order active and an older Your order stored, Move down on row 1 starts from the rows shown, not the stored order; with Largest balance active, Move down on row 1: the rows are the sorted order with that move, the active order is Your order, the menu checks Your order |
| grid_arrows_focus_and_ends | GR-9.5 (STOP-G7), GR-16 | Move up on row 2 moves it to row 1, focus stays on its Move up, now disabled at 0.5 opacity with T-GR-54, so focus moves to its Move down |
| grid_move_announcement | GR-11 | after a move the focused arrow's description is "Rainy-day refuge moved to row 2 of 3"; after a drop, focus is on the moved row's arrow (its Move down when it is now the top row) and its description is T-GR-57 |
| grid_drag_esc_puts_back | GR-9.6 | pick up row 1, Esc: order unchanged; release over the gap below row 2: the new order is applied with no animation |
| grid_order_remembered_hashed | GR-9.8, GR-21 item 6 | choose Your order, reopen: Your order is active with the same rows; the settings file holds neither the set id nor a refuge name in clear; it parses as the JSON of GR-21 item 6 with the key SHA-256("refugium-grid\n" + the set id as mr prints it); a file that does not parse is treated as absent and replaced at the next write |
| grid_new_refuge_joins_end | GR-9.8 | a saved Your order [2, 0] on a card with K = 3: rows 2, 0, 1 |
| grid_one_refuge_no_order_controls | GR-9.9 (STOP-G9) | K = 1: no order button, no handle strip, key lines 6 and 7 absent; right-click in the first column and Shift+F10 open no menu; after a read that drops the focused cell, focus goes to the row's first drawn cell |
| grid_banner_arrived_coin | GR-12.1 | o = 1: a coin in wallet (0, 0) confirmed at a height at or above its epoch date shows T-GR-66 and T-GR-67; a coin confirmed below it shows no banner; an unconfirmed one shows T-GR-68 |
| grid_banner_dismiss_until_new_coin | GR-12.3 | Dismiss hides it; the same coins at the next read: hidden; one more arrived coin: shown again |
| grid_banner_open_button | GR-12.2 | T-GR-70 reads "Open Origin" for wallet (0, 0) and opens it |
| grid_no_d2_banner | GR-12.4 (STOP-G5) | a read with a Refresh soon cell, a Move soon cell and no arrived coin: no banner is drawn; the tags and rail marks show the cells |
| grid_footer_totals | GR-13.1 | All refuges equals the header total and the chip; the epoch 0 footer cell adds "<sum> open to heir" in amber-500 when any epoch 0 cell is Open to heir |
| grid_tab_order | GR-10.1 | Tab from How Refugium works reaches: T-GR-03 (when shown), the order button, row 1 Move up, Move down, its cells, row 2 ..., then the footer blocks |
| grid_shift_f10_opens_menu | GR-10.2 | focus on a Move down arrow, Shift+F10 opens the order menu; Esc closes it with focus back on the arrow |
| grid_sticky_column_scrolls_sideways | GR-14.2 | at 960 px with a track wider than the panel, Tab to the last cell of row 1 scrolls the track so the cell shows; the label column's x is unchanged |
| grid_keyboard_changes_instant | GR-15 | a reorder by Space and a sort by the menu show the end state in the same frame (mock time 0) |
| grid_crumb_row_focus | GR-10.3 | crumb "<R>" of refuge 2: focus is on refuge 2's first drawn cell, in view |
| grid_esc_from_wallet_focuses_its_cell | GR-10.6 (STOP-G10) | open wallet (1, 2) from its cell and press Esc: the grid shows with focus on cell (1, 2), in view; the same by the crumb part "All refuges"; the dashboard opened from Start: the page has focus and the panel is at the window's start; a wallet opened after T-GR-03 was pressed: back, its earlier epochs are shown |
| grid_no_opening_cell | GR-5.1, GR-5.4 (r1 I-1) | a no-lock refuge and a refuge whose epoch axis is a time lock: each cell has no tag, no rail mark, no ring arc and no leader, reading line T-GR-26, hover state line T-WS-10 when empty and T-GR-88 when funded; the first cell's ideal x is the window's left edge plus 0.875 pitch, each next cell's the previous drawn cell's plus one pitch; the time-lock axis's rule line is T-GR-99, the no-lock refuge's T-GR-12 |
| grid_empty_cell_ideal_x | GR-5.1, GR-5.2, GR-5.5 (r1 I-2, I-4, I-5, I-6) | an empty wait cell with an epoch date sits at that date's x, one without at tip + N's x; a funded wait cell holding only unconfirmed coins sits at tip + N's x with no rail mark, no leader and a full `ice-300` arc; an empty date cell's reading line follows its epoch date H (T-GR-15 or T-GR-16); the dashed dot of an empty d(k) cell is at min(tip + N, H(d(k))), with H = tip + 20,000 at tip + 20,000's x |
| grid_hover_latest_event_wins | GR-8.1 (r1 I-15) | focus on cell A and the pointer entering cell B: B's card shows and only B has the selected look; then a focus change to cell C: C's card shows |
| grid_read_ends_during_drag | GR-10.5 (r1 I-13) | a read that ends while a row is held: the row goes back, the menu and any card are closed, the new values show; a read that ends without amounts while focus is in the grid: focus is on Recheck balance |
| grid_footer_cells_131_wide | GR-13.1 (r1 I-12) | footer epoch cells are 131 px wide from the track's left edge in epoch order; with 30 epoch indices the footer's scroll width is 30 x 131 px when that exceeds the track's extent |
| grid_left_right_move_focus_in_row | GR-10.2 (STOP-G13) | focus on a cell: Right moves focus to the next cell of its row in drawn order and scrolls the track so it shows whole; Left moves back; Left on the row's first cell and Right on its last do nothing; Left and Right on an arrow or the order button do not move focus between cells |
| grid_up_down_move_between_rows | GR-10.2 (STOP-G13) | focus on a cell: Down moves focus to the cell of the row below whose centre is nearest in x (on equal distance the left cell) and scrolls it into view; Up likewise; Up on row 1 and Down on the last row do nothing; the row order is unchanged; Up and Down on a Move arrow, the order button or the footer do nothing; in the open menu they still move between items |

## GR-24 FOLLOWUPS swept

- `mrgui-w3d-balance-to-grid` (design/FOLLOWUPS.md, owner "the grid build brief"): decided. GRID WALK Q1 made the grid home and Balance's content the wallet screen; the parent's `Route::Dashboard` replaces `Route::Balance` (SP-18 item 11). The grid build's GREEN commit closes it.
- `mrgui-m9-balance-refresh-flash` (owner "mr-gui new wallet screen build (Horizon grid/wallet spec delta)"): re-parked to the wallet visual spec, which owns its durations, colours and the changed/unchanged look (the entry says so); when that spec rules it, the grid's cell amounts, row totals, chip and footer take the same highlight. Until then the grid's amounts change at once (E7).

## GR-25 STOPs and their rulings (STOP-G1 to STOP-G11 and STOP-G13 ruled by Brian 2026-11-19; STOP-G12 OPEN)

Each ruled STOP names its ruling by line of C:status/screens-designer-qs.md at coordinator `0bf321ec6` (STOP-G11: `6083f2c5f`; STOP-G13: `12908cad5`), and where its text now stands.

### STOP-G1 The time line's scale and tick labels
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L50): ticks every 52,560 blocks labelled "+1 yr", "+2 yr" (mr's 10-minute anchor), with E-G3 and a key line (T-GR-94). His scope note (Q-35): the I1 and SP-18 item 4 no-conversion rule governs text estimates (waits, dates in sentences), not graphic labels. Applied in GR-3.4, GR-3.5, GR-13.3, T-GR-09, T-GR-94, E-G3, TRACE `grid_tick_every_52560_blocks`. Not taken: (b) ticks in blocks, (c) ticks by the year of mr's date estimate.

### STOP-G2 The cell's reading line in a 124 px cell
RULED (b) (C:status/screens-designer-qs.md@0bf321ec6:L51, L61): short forms in the cell, the full texts in the hover card (E-G7, an erratum to the parent's SP-6 T-DB-04). With his change (Q-36) the date short form carries the month and "about": "opens about Feb 2036" (T-GR-15, <ABOUT WHEN>; the month is the earlier bound's, GR-21 item 12). The wait form is blocks and a day range in the cell, mr's `wait_text` form and " left", even if two lines (Q-38; T-GR-17, <LEFT WAIT>): at 124 px it wraps to three lines at most counts, never truncated, and the row takes its tallest cell (GR-5.2, GR-21 item 3). Applied in GR-5.2, GR-7, GR-8.4, GR-18, E-G7, TRACE `grid_cell_short_reading_lines`. Not taken: (a) full texts in the cell.

### STOP-G3 The window's right end, and an epoch off to the right
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L52): each row draws to max(d(k), last funded) + 1, and the "more →" edge marker takes one of four looks from the hidden cell(s): not funded, funded OK, funded with the deadline approaching, funded past the deadline (Q-37); several hidden cells give the most urgent. The looks are the tags' looks (GR-3.7, GR-21 item 13), so no new colour. Applied in GR-3.6, GR-3.7, GR-10.1, GR-11, T-GR-89 to T-GR-93, TRACE `grid_rows_draw_to_one_epoch_past` and `grid_more_marker_looks`. Not taken: (b) every epoch to mr's last valid epoch.

### STOP-G4 Where the order and the banner's Dismiss are kept
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L53): an app-data file, hashed keys, written at once (E-G4, GR-21 item 6, GR-9.8, GR-12.3). His direction on notes (a separate fixed-size encrypted file outside the save file) belongs to the screens-plan spec's SP-21 and changes nothing here. Not taken: (b) the Refugium's save item.

### STOP-G5 The D-2 next-action banner on the grid
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L54): the v1 grid draws only the arrival banner; D-2 waits for the Signers and Plates specs. Applied in GR-12.4, E-G6 (the UI §7 D-2 change this needs, faithfulness M-8), GR-26, TRACE `grid_no_d2_banner`. Not taken: (b) a D-2 banner for the most urgent cell.

### STOP-G6 Up and Down inside the order menu
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L55): Up and Down move between menu items. Applied in GR-10.2 (details in GR-21 item 16), TRACE `grid_order_menu_up_down`. Not taken: (b) Tab only.

### STOP-G7 Focus when an arrow disables itself at the end of the list
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L56): focus moves to the row's other arrow. Applied in GR-9.5, TRACE `grid_arrows_focus_and_ends`. Not taken: (b) stay on the disabled arrow.

### STOP-G8 The ring of a wait cell whose first coins open on the epoch date
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L58; faithfulness I-1): the arc is L / N with L = H - blocks, the blocks left to the epoch date, coloured as GR-6; ring, mark and tag agree. Applied in GR-6, GR-21 items 14 and 15, TRACE `grid_ring_follows_date_path`. The key texts T-GR-80 and T-GR-81 follow it (I-2). Not taken: (b) the oldest wait coin's arc, (c) no arc.

### STOP-G9 The order controls when the Refugium has one refuge
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L59; faithfulness I-3): the order button, the arrows and the two reorder key lines are not drawn (GR-9.9, GR-13.3 lines 6 and 7, TRACE `grid_one_refuge_no_order_controls`). Not taken: (b) drawn, arrows disabled.

### STOP-G10 Focus and scroll when the dashboard opens
RULED (a) (C:status/screens-designer-qs.md@0bf321ec6:L60; faithfulness I-5): back from a wallet screen (Esc, or "All refuges") focus is on that wallet's cell, scrolled into view; any other opening, the page takes focus silently with the panel at the window's start. Applied in GR-10.6, TRACE `grid_esc_from_wallet_focuses_its_cell`. Not taken: (b) always the page.

### STOP-G11 The count of epochs the window shows at the ruled scale
RULED (C:status/screens-designer-qs.md@6083f2c5f:L62; faithfulness I-9): each Refugium's scale is one cell pitch (131 px) per epoch of its shortest delta (yearly refuges keep 131 px per 52,560 blocks); sparse long-delta rows rely on the scroll and the "more →" marker; tick labels thin to fit ("+5 yr", "+10 yr"). Brian asked what fits a 7-year delta: a fixed 131 px per year gives under one epoch per window at 960 px (917 px per epoch against a 644 px track), and scaling by the longest delta overlaps the short-delta cells. Applied in GR-3.3, GR-3.4 (the scale, the thinning rule, three worked examples), GR-3.5, GR-5.1, GR-13.3 and T-GR-94, GR-14.4, GR-21 item 19, E-G3, TRACE `grid_scale_per_shortest_delta`, `grid_tick_labels_thin` and `grid_tick_every_52560_blocks`. Not taken: (a) the fixed year scale; (b) a scale from the longest delta.

### STOP-G12 The order of a row's cells (review r1 I-3)
OPEN: awaiting Brian's re-answer (options a/b/c from review r1, design/agent-reports/review-grid-spec-r1.md:59-75). His first answer, (a) "Cells where coins open", is withdrawn (coordinator message 2026-11-19), so GR-5.1 keeps epoch-order placement and TRACE `grid_window_shows_due_wait_cell` stands as written. The finding: with epoch-order placement a due wait cell after an empty, later-dated Origin cell sits right of the today line, so that row cannot pass. Options: (a) place a row's cells in time order of ideal x, so numerals may run out of order; (b) keep epoch order and put every cell with an epoch date at its epoch date, F driving only the rail mark, leader, ring and tag; (c) keep epoch order and change the TRACE row to expect the cell right of Origin's, its leader to an amber X left of the today line. Built text waits for the ruling.

### STOP-G13 Arrow keys on a focused cell
RULED (C:status/screens-designer-qs.md@12908cad5:L67; canvas review, R4 hint): on a focused cell Left and Right move focus along its row and scroll the track, Up and Down move focus to the row above or below, nowhere else on the grid do Up or Down act, and reordering stays on the Move arrows; this overrides walk-1118 Q4 for grid cells (Q-44, Q-32). Decided by the author (for Brian FYI): the row ends do nothing (no wrap, as STOP-G6's menu), the nearest cell is by centre x and a tie goes to the left cell. Applied in GR-10.2, GR-10.3, GR-14.2, TRACE `grid_left_right_move_focus_in_row` and `grid_up_down_move_between_rows`.

## GR-26 Not in this spec, and follow-ups owed

- The variant list, fans and variant screens: the variants spec (SP-22). The count chip and the stack lines are v1 and are in GR-17 (VARIANT MARKS v1); this line amends the earlier "variant stacks, count chips" entry.
- The wallet screen's visuals (its big ring, deposit lanes): the wallet visual spec; it also owns `mrgui-m9-balance-refresh-flash`.
- The definitions underline and cards (GR-8.3): built with the glossary holder-sentence pass and the Settings screen.
- The three-panel explainer's automatic first show (11-17 Q7): with the tour (the parent's T-NV-01 page stands until then).
- Follow-up owed (new, owner: the grid build): `grid-amount-fit`: measure the 14 px amount value, the 12 px unit and the tag lines in 124 px cells at scale 1, 1.5 and 2 (DR R14's build check).
- The D-2 next-action banner and the signer-gap banner cause (pass 1 Q14 (a)): the Signers and Plates specs (STOP-G5, E-G6).
- The count of epochs the window shows (plane walk Q4): ruled by STOP-G11, built in GR-3.4 and GR-14.4.
