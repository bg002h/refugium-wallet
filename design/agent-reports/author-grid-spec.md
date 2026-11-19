**⚠ 1 Important (I-1: the parent's T-DB-04 does not fit a grid cell; STOP-G2), 7 STOPs.**

# Agent report: author, rw design/SPEC_grid.md

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Brief: coordinator `briefs/author-grid-spec.md`.
Worktree /scratch/cache/wt-rw-grid-spec, branch spec/grid, base origin/main 38ad064 (rw#138 merge).

## Inputs table (written as read)

| file | read (lines) | decides for the grid | used in spec |
|---|---|---|---|
| rw design/SPEC_screens_plan.md | 1-117, 188-215, 313, 510-525 | parent: SP-2 terms, SP-3 shell, SP-5 crumb focus, SP-6 header/panel/cell click/Rainy-day texts T-DB-04..06, SP-22 grid owner | GR-0, GR-1, GR-7 |
| C status/design-pre-brainstorm-visual.md | 1-80 (rules rulings), 160-249 | G3 0.5 disabled; DR Q1 status dot ice/amber/dim, Q2 sizes 15/15/19, Q3 border #5F80AE clickable, Q4 M9 not now, Q5 M14; KEYBOARD = INSTANT; Q3/Q3b ring top aligned amber when soon; Q5 numerals gloss; Q6 open tag solid amber; GRID DIRECTIONS 1-4; synthesis Q1-Q9; r2 Q1-Q7; r3 Q1-Q9; RC-Q0/Q2 (B wins, A/C/D drag ghost, rail #8FA8C8); backlog 2 Q1 (cell follows earliest coins incl. hidden), AGREED (i) most urgent tag, (iii) hover names hidden share; backlog 6 Q5 hover defs on, Q7 first occurrence underline; refuge definition; V2-Q2 last row card above; GRID WALK Q1-Q9, Q9 reopened | whole spec; Rulings ledger |
| C status/screens-designer-qs.md | 1-47 | pass1 Q3 crumb focus row, Q14 signer gaps = grid banner cause, Q15 sticky refuge column narrow, Q17 no-sums; pass2 Q1 Origin naming, Q9 Rainy-day, Q13 960 min/884 grid | GR-1, GR-8, GR-12, GR-13 |
| C briefs/author-brief-template.md | 1-101 | process only | gate, sections |
| rw CLAUDE.md, AGENTS.md | whole | fixtures vs real rounds hazard (grid shows real reads only) | GR-0 |
| I canvas W2PA/project/canvas.json | whole (boards, notes) | board list/titles | Board table |
| I D1-grid.dc.html | text dump (515 lines), render frame 1 at 1440x1250 | draft of grid in shell: positions on time line (131 px a year), cells, tags, rail dots, hover card, order menu, footer, key, banner, Receive picker | GR-2..GR-12 |
| I D2-grid-states.dc.html | text dump | no-sums panel: parent SP-6 owns; grid spec only says the grid body is absent | GR-1 |
| I D9-narrow.dc.html | board notes | sticky refuge column (Q15 kept); 640 px frames retired by R4/SP-3 | GR-13 |
| I boards-pass2 R4-narrow, R2-navigation, R3 | text dumps, notes | R4: 960 px grid with top bar, sticky column; R2: any cell opens its wallet | GR-13, GR-1 |
| C agent-reports/grid-reorder.md | 1-60 | handle strip, arrows, drag (no shuffle, ghost, drop line, Esc cancels), keyboard (Space/Return on arrows, Shift+F10/Menu key, menu arrows), menu items/order, order button aria label, key lines | GR-9, GR-10 |
| C agent-reports/architect-keyboard-scroll.md | 27-87 | PageKeys built; dashboard horizon sideways not paged; page keys page the dashboard page | GR-11 |
| rw refugium-view dashboard/format.rs | 48-166 | epoch_title, epoch_a11y ("Origin epoch"/"Epoch 3"), when, block, wait_text | GR-3, GR-11 |
| rw UI spec §5.3-5.4, §7 | 3923-3947, 4077-4240 | tags table (Empty/Funded/Refresh soon/Move soon/Open), D-2 banner causes, D-3 horizon from Origin; "UI never converts blocks to time" | GR-3, GR-6, errata |
| C status/design-pre-brainstorm-visual.md (whole) | 1-249 all read | adds §3-§4: dark theme kept; feasibility (EpochItem lacks kind field) | GR-0 |
| C status/plane-vocabulary-walk.md | 1-128 whole | P1-P3 row/corner header must say what a row is; P10 RULED (arrival warning + stays-open sentence); P11 cell opens wallet; P12 move control lives with its wallet (no grid move button); P14 Refresh the wait; Q1 variants hidden but counted; Q4 RULED window starts at oldest epoch holding coins, 3-6 columns by width + scroll; "signal off-screen current epoch" must-decide | GR-4, GR-5, GR-8, STOP-G1 |
| C status/walk-mr-gui-design-2026-11-18.md | 1-29 whole | D3b colour-blind: amber dot reads as success -> X shape (memory walk-1118 Q2 ruling) | GR-4 |
| C status/walk-mr-gui-motion-m4-2026-11-18.md | 1-17 whole | Enter presses a dialog's default button (bug); nothing grid-specific | none |
| C status/walk-mr-gui-w3w4-2026-11-18.md | 1-29 whole | X8b focus stays on a self-disabling button; X1c arrows on Start only (walk-1118 Q4: no arrow keys on other screens until a walk asks) | GR-11 |
| C status/mrgui-wording-motion-walk.md | 1-39 whole | KEYBOARD = INSTANT; shades set C; W3d holder expected the epoch grid | GR-14 |
| C status/mrgui-open-save-walk.md | 1-54 whole | "Refugium"/"refuge" words; one Refugium per file; K <= 8 refuges; nothing else for the grid | GR-2 |
| C status/visual-metaphor-backlog.md | whole | items 1-7 tracked; decided elsewhere | none |
| C memory (12 files) | whole | walk-1118 Q2 amber X rail dots; K <= 8 one row per refuge; one meaning per word; definite words; minimize work; texts as plain text; disabled = not-allowed cursor; horizon never constrains shapes; every refuge eternal; local settings for remembered order; v1 goals; screens-plan first | GR-2, GR-4, GR-9, GR-14 |
| C agent-reports/grid-synthesis.md | 1-112 | R2-R15 synthesis anatomy: true-date x for date cells, fixed spacing + leaders for wait cells, cell anatomy (instrument, reading line, 58 px bar well, amount, tag), bars scaled to largest wallet, footer epoch totals not axis-aligned, window 6.4 yr | GR-3..GR-7 |
| C agent-reports/grid-synthesis-r2.md | 1-79 | total chip in axis row, ring drain geometry (12 o'clock, clockwise for time left), hover bubble geometry, rail dot colours, key moved below panel (5 lines, Ledger merge) | GR-5, GR-6, GR-8 |
| C agent-reports/grid-row-connection.md | 1-82 | option B geometry (2 px rail at label top, card 202 px, square top-right), folded-row ghost (56 px, one chip per wallet), rail #8FA8C8 | GR-2, GR-9 |
| C agent-reports/grid-direction-horizon.md | 1-70 (REJECTED board; pieces named by :177) | time axis, past zone, today line, rail dots, leaders; wait cells fixed gap + leader | GR-3 |
| I ds/refugium/tokens.json | whole | token names used for every look | all looks |
| rw crates/mr-gui/ui/theme.slint | 1-90 | Theme names for colours tokens.json lacks (caption #8FA8C8, control-edge #5F80AE, empty-bar, amber-hover...) | all looks |
| rw DESIGN_RULES_mr_gui.md @3617b94 (branch docs/mr-gui-design-rules) | 28-41, 146-300 | A2 colour never alone; Targets 44; Hover shade only; Focus ring; Disabled; E1 no movement of laid-out content; E6 keyboard instant; E7 amounts never move; M17/M18 no | GR-10, GR-14 |
| C agent-reports/architect-design-rules-open-points.md | 1-146 | R14 12 px tags (fit check), R19 large figures, R23 14 px radius cells, G10/R26 past = darker band not opacity, M9 no for now, M17/M18 no, G13 | GR-3, GR-14 |
| C agent-reports/architect-design-rules-r6-r11.md | whole | glow/scrim tokens; goldens regenerate when screens change; nothing grid-specific | GR-15 (goldens) |
| rw crates/mr-gui/tests/design_rules.rs | fn list | r7 selection glow, r8 funded bar frost->ice-deep already enforced | GR-15 |
| rw design/SPEC_screens_plan.md SP-18 | 392-411 | item 4: UI never converts blocks to time, boards' "12 months" is example data; item 11 Route::Dashboard | STOP-G1, STOP-G2 |
| C agent-reports/backlog-2-6-boards.md | 40-60, 95-160 | hidden variants cell (layers mark, totals, ring/dot follow variant), hover-def card behaviour (opens on focus at once, closes on Esc/Tab/pointer leaves; WCAG 1.4.13 pattern), first occurrence only | GR-8, GR-17 |
| C agent-reports/backlog-2-6-ruled-boards{,-v2,-v3}.md | grep for grid items | ruling 2 "open now" reading; most urgent tag; hover card names hidden share; More/Less makes a card a dialog; last-row card above | GR-5, GR-8, GR-17 |
| I VariantHiddenRuled.dc.html | text dump 92-150 | v1 hidden-variant hover lines and key line | GR-8, GR-13, GR-17 |
| C agent-reports/design-screens-draw.md | 1-31, 88-160 | D1 frames, W-D2-1..3, W-D9-1, key line rewritten for the X | GR-13, GR-14 |
| C agent-reports/design-screens-draw-r2.md | 94-150, 272-296 | I2 epoch date for wait refuges (Q9 (a) label "or on a date"), R4 960 px: grid 884 px, sticky column | GR-4, GR-14 |
| C agent-reports/recon-screens-epoch-rules.md | headings, 39-55, 82-86 | case B: wait refuges with epochs carry an absolute lock per epoch; case C older-only = one epoch | GR-5 |
| C agent-reports/architect-screens-plan-rulings.md | 9-40 | blocks_wait_text format; P1 time-axis waits keep days | GR-5, STOP-G2 |
| C agent-reports/architect-plane-vocabulary.md | 155-232 | ragged rows (one cell for a no-axis refuge), K 1..8, about 11 epochs at default horizon, date in the cell not a column header, cell states | GR-3, GR-5 |
| C agent-reports/architect-plane-wording-texts.md | headings 1-236 and grep for grid/timeline/cell | the settled plane wording FIX texts (create, balance, send); decides nothing for the grid | none |
| C agent-reports/architect-w3-w4-walk-batch.md | 40-50 (Q4) | mrgui-w3d-balance-to-grid: round Balance becomes the wallet screen, the grid is home (GRID WALK Q1) | GR-24 |
| C agent-reports/design-screen-plan.md | 45-121 | S17 grid links, hover/focus -> card, D1 recipe (RowB-ruled + SynthGrid menu) | GR-8 |
| rw design/FOLLOWUPS.md | 7381-7394, sweep | mrgui-m9-balance-refresh-flash (re-parked), mrgui-w3d-balance-to-grid (closed by GR-1) | GR-24 |
| rw UI spec §5.5, §10.3 | 3947-4076, 5402-5425 | selectable-text rule, paging keys; §10.3 everything stored in save files (erratum for order/dismiss) | GR-11, GR-20 |
| mr guard.rs, tip.rs @3815bb4e | L104-110, L35-39 | Lead::from_days (180 d = 25,920 blocks, mr's own conversion), ANCHOR 600 s | GR-5, STOP-G1 |
| rw crates/refugium-view/src/route.rs, dashboard/mod.rs, balance/amount.rs | 1-60, 64-66, 37-40 | stand-in routes Overview/Epochs stay; built tag word "Open"; `sbtc` form | GR-21 item 11, E-G2, GR-5 |
| rw crates/mr-gui/tests (design_rules.rs, round_screens.rs, screenshots.rs) | fn lists, 9298-9340 | route-wide suites that gain the grid | GR-22 |
| I canvas-DSKMYG9xNuziAEyHxrMJro RingAlign.dc.html | text dump (32 lines) | "Top of the cell" CHOSEN, "Centred" REJECTED | GR-6 |
| I HoverDefsRuledV2.dc.html | board notes | definition card states (rest, pointer, Tab), More/Less, dialog when More, setting link | GR-8.3 |
| I SynthGridRowB-ruled.dc.html | text dump, notes | B at rest: rail = card top edge, card 202 px, square top-right; drag ghost folded row | GR-4, GR-9 |
| I SynthGrid.dc.html | text dump (256 lines), diff against D1 | the base; drag, keyboard and menu insets; Open-cell hover card | GR-3..GR-13 |

## Board-to-spec table

Board status (brief addendum, rulings file lines): SynthGrid CHOSEN (:177, :179-193); SynthGridRowB-ruled CHOSEN (:197-198); RingAlign left panel CHOSEN, right panel REJECTED (:170-172); HoverDefsRuledV2 CHOSEN (:207-221); D1, D2 CHOSEN as drafts under the rulings (v1 shell boards); D9 REJECTED (superseded by GRID WALK Q9 REOPENED :247 and parent SP-3; R4 retired its 640 px frames); VariantHiddenRuled CHOSEN for the v1 cell (:235); Ledger/Horizon/Shelves/Instrument REJECTED except named pieces (:177, :180, :181); SynthGridRow A, C, D and the unruled SynthGridRowB REJECTED (:197). Note: the addendum's line cites are off by one to four lines against the file at 28f29cbb0 (it says :248 for Q9 REOPENED, :247 here; :226 for P14, :222 here; :196-198, :197-198 here; :208-214, :207-213 here; :219-221, :218-221 here). The spec cites the file's own lines.

| board | element | spec section / text id, or the ruling that dropped it |
|---|---|---|
| D1 F1 | icon rail, node mark, crumb-less header, title "Where your bitcoin rests" | parent SP-3, SP-6 (T-DB-01 "Dashboard" replaces the board title) |
| D1 F1 | header total, Receive, How Refugium works | parent SP-6 (T-DB-02) |
| D1 F1 | arrival banner, heading, body, Open Epoch I, Dismiss | GR-12; T-GR-66..71 |
| D1 F1 | read line "Press Refresh to read again." + Refresh | parent SP-6/SP-7 (T-RB-01, T-RB-02) |
| D1 F1 | panel heading, subtitle, Show 2 earlier epochs | GR-3.2-3.3; T-GR-01, T-GR-02, T-GR-03, T-GR-27, T-GR-05 |
| D1 F1 | axis: Refuge, order button, Today [DATE], +1..+6 yr, TOTAL chip | GR-3.5; T-GR-06..10; ticks STOP-G1 |
| D1 F1 | past zone, today line | GR-3.4 |
| D1 F1 | row rail with dots and amber X, leaders, dashed dot | GR-4.2, GR-5.1, GR-5.5 |
| D1 F1 | label card: strip (up, grip, down), glyph, name, rule line, row total | GR-4.3, GR-9.4; T-GR-11..13, T-DB-05/06 |
| D1 F1 | cells: calendar/stopwatch, numeral, reading line, bar well, amount, tag, layers mark | GR-5.2, GR-6, GR-17; reading lines STOP-G2 |
| D1 F1 | tags Open to heir, Move soon, Refresh soon, Funded, Empty | GR-5.4; T-GR-21..25 |
| D1 F1 | hover card (Rainy-day II, variant share) | GR-8.4; T-GR-30, T-GR-31, T-WS-07, T-GR-43, T-GR-44, T-GR-45 |
| D1 F1 | footer: All refuges, Epoch I-IV totals, open-to-heir line | GR-13.1; T-GR-72..74 |
| D1 F1 | key lines 1-8 | GR-13.3; T-GR-75..86 |
| D1 F1 | "Dashboard · Example Refugium · example data" eyebrow | dropped: board convention (fixtures vs real rounds, CLAUDE.md); parent SP-6 has no eyebrow |
| D1 F2 | order menu (heading, four items, separator, check) | GR-9.3; T-GR-46..51 |
| D1 F3 | Receive picker | parent SP-9 (T-RC-*) |
| D2 F1-F5 | no-sums panel states, Receive off, Not read yet | parent SP-6 ("Nothing else is drawn in the panel", Q-03) |
| D9 F1 | grid at 640 px, rail stays, sticky column, scroll hint W-D9-1 | REJECTED width (Q9 REOPENED, pass 2 Q13); sticky column kept GR-14.2 (pass 1 Q15); hint T-GR-87 without arrow keys (walk-1118 Q4) |
| D9 F2 | wallet at 640 px | not this spec's (wallet visual spec) |
| SynthGrid | everything of D1 F1-F2 above (same base) | as D1 |
| SynthGrid | hover card on Family vault Epoch I: gloss, "Open to your heirs since [DATE]", "Coins sent here later are open to your heirs at once.", "Click to open this wallet." | GR-8.4: T-GR-30, T-GR-39 (no date: mr says "reached" for a passed height), T-GR-40, T-GR-45 |
| SynthGrid | key line "A dot marks ... in the colour of its tag" | superseded by walk-1118 Q2 (amber X): T-GR-81 |
| SynthGrid | inset "While you drag": label ghost | superseded by RC-Q0 (folded whole row): GR-9.6 |
| SynthGrid | inset "With the keyboard": focus ring on Move up, Space/Return, Shift+F10, menu Up/Down | GR-9.5, GR-10.2; menu arrows STOP-G6 |
| SynthGrid | inset "The order menu" right-click scope, at pointer | GR-9.3 |
| SynthGrid | "REFUGIUM / Timelocked cold storage" brand in the side nav | superseded by GRID WALK Q5/Q6 icon rail (parent SP-3) |
| SynthGridRowB-ruled | 2 px rail #8FA8C8 as the card's top edge, card 202/203 px, square top-right corner | GR-4.2-4.3 |
| SynthGridRowB-ruled | drag: dashed card and rail, folded 56 px row ghost with chips, ice drop line, no animation | GR-9.6 |
| SynthGridRowB-ruled | twelve-row specimen (House fund, Travel float ...) | board note: K <= 8 per card (memory seat-letters-purpose); GR-3.1 |
| HoverDefsRuledV2 | dotted underline on "refuges", pointer and Tab states, refuge card + More/Less, source line, Settings link | GR-8.3; T-GR-60..65 (build waits for the glossary pass, :213) |
| HoverDefsRuledV2 | Settings screen switch, the turn-back-on modal, explainer line | not this spec's (Settings, tour) |
| RingAlign | "Top of the cell": rings on one line above the bars, amber when nearly over | GR-6 |
| RingAlign | "Centred in the cell" | REJECTED (11-17 Q3b) |
| RingAlign | empty wallet: no ring | GR-6 (bezel and track, no arc) |

D1 against SynthGrid, where no ruling decides (addendum: a STOP, not a pick): the text diff of the two boards (sort -u of their visible texts) shows only (1) the rail-mark key line, decided by walk-1118 Q2; (2) the variant key line and layers mark, decided by hidden-variants v1 (:235); (3) the hover card's example cell (two states, both specified); (4) "+6 yr", a consequence of the 88 px rail; (5) the read line and header, the parent's. None is left undecided, so no STOP comes from the comparison.

## Rulings ledger (every grid ruling; section or "superseded by")

Rulings file C:status/design-pre-brainstorm-visual.md (line numbers at 28f29cbb0):
- :71 G3 one disabled look 0.5 -> GR-16. :72 DR open points Q1 (dot by state) -> GR-5.5 (parent SP-3 node mark); Q2 sizes 15/15/19 -> GR-3.7; Q3 #5F80AE clickable borders -> GR-3.7, GR-4.3, GR-5.3; Q4 M9 not now -> GR-15, GR-24; Q5 M14 -> not the grid's (rail and page fades, parent). :73 KEYBOARD = INSTANT -> GR-10.4, GR-15. :74-75 M6 -> not the grid's (Start screen).
- :166 Q1 design-system artifact -> tokens used in every look (GR-3..GR-13). :167 Q2 Open to heir solid, soons outlined -> GR-5.4, E-G2. :168-169 Q3 boards -> superseded by :170. :170 Q3 RULED B -> GR-6. :171 Q3b placements rejected -> superseded by :172. :172 Q3b RULED top of cell, amber -> GR-6. :173 Q4 confirm picture -> not the grid's (parent SP-11). :174 Q5 numerals, gloss -> GR-5.2, GR-8.4 (T-GR-30). :175 Q6 Open cell tag only, stays-open in hover, arrival separate -> GR-5.4, GR-8.4 (T-GR-40), GR-12. :176 Q7 explainer -> GR-26 (tour). :177 GRID DIRECTIONS (1) deplete -> GR-6; (2) Horizon base, timeline header, key, Instrument cells -> GR-3, GR-5, GR-13, STOP-G1; (3) footer -> GR-13.1; (4) confirm -> parent SP-11. :178 WALLET SCREEN -> not the grid's.
- :179 synthesis Q1 footer epoch totals not aligned -> GR-13.1; Q2 open-to-heir line -> T-GR-74; Q3 scopes -> GR-13.1; Q4 total three times -> GR-13.2; Q5 drain -> GR-6. :180 Q6 orders and drag -> GR-9.1, GR-9.6; Q7 hover below/above, bubble -> GR-8.2; Q8 rail dots by tag colour -> GR-5.5 as amended by walk-1118 Q2; Q9 scroll -> GR-14.3. :181 Ledger key below -> GR-13.3.
- :182 r2 Q1 four orders -> GR-9.1 (Manual sort renamed by :187). :183 r2 Q2 right-click scope, visible handle -> GR-9.3, GR-9.4. :184 r2 Q3 -> superseded by r3 (:185-193); Q4 TOTAL chip -> T-GR-10; Q5 lanes -> wallet spec; Q6 Ledger window sentence out -> GR-3.2 (not drawn); Q7 scroll -> GR-14.3.
- :185 r3 Q1 order button -> GR-9.2. :186 Q2 arrows -> GR-9.4, GR-9.5. :187 Q3 "Your order", heading -> T-GR-47, T-GR-51. :188 Q4 move under a sort -> GR-9.7. :189 Q5 sorts -> GR-9.1. :190 Q6 remembered locally, new refuge at end -> GR-9.8, E-G4, STOP-G4. :191 Q7 right-click whole first column -> GR-9.3. :192 Q8 scroll, two key lines -> GR-13.3 lines 6-7. :193 Q9 announcement -> GR-11, T-GR-57.
- :194 row-connection brief -> superseded by :197. :197 RC-Q0 B with A/C/D drag -> GR-4.2, GR-9.6. :198 RC-Q2 #8FA8C8 -> GR-4.2.
- :199 draw 2 and 6 -> process. :200 backlog 2 Q1 -> GR-2, GR-5.4, GR-6, GR-17. :201 metaphor A + chip -> later version (GR-17, GR-26). :202 Q2 move-in -> parent SP-22 (not shown). :203 naming -> variants spec (the grid names no variant, GR-17). :204 Main wallet -> not on the grid. :205 AGREED (i) most urgent tag -> GR-5.4; (ii) fold empty variants -> later version; (iii) hover names hidden share -> GR-8.4 (T-GR-43); (iv) click stacked cell -> later version. :206 Receive on open variants -> variants spec.
- :207 backlog 6 Q5 default on -> GR-8.3. :208 Q6 turn-back-on -> Settings/tour (not this spec). :209 Q7 first occurrence -> GR-8.3. :210 Q8 Settings screen -> not this spec. :211 Q9 app-wide -> not this spec. :212 Q10/Q11 glossary pass -> GR-8.3 (build waits). :213 Q12 modal every time; glossary first -> GR-8.3. :214-217 refuge definition drafts -> superseded by :218. :218-221 REFUGE DEFINITION RULED -> T-GR-60, T-GR-61. :222 P14 "Refresh the wait" -> T-GR-37, T-GR-41. :223 ruled-boards Q1-Q8 -> variants (not this spec); Q1's "whole window" rule -> boards only. :224 WORDING RULE no hedge words -> gate check 7, every T-GR text. :226-233 V2 Qs -> variants spec, except V2-Q2 (:232) last row above -> GR-8.2. :234 V3 Q1 built-in set only -> variants spec. :235 hidden-variants v1 -> GR-17. :236 BD-WI3 -> parent (not shown until the variants spec). :237 skills -> process.
- :238 GRID WALK Q1 -> GR-24, E-G5. :239 Q2 -> parent SP-9. :240 Q3 -> parent SP-5. :241 Q4 empty cell opens -> GR-5.3 (parent SP-6). :242 Q5 -> parent SP-3. :243 Q6 -> parent SP-3. :244 Q7 -> parent SP-11. :245 Q8 (a) parent; (b) Dismiss -> GR-12.3, E-G4, STOP-G4; (c) parent; (d) glossary line plain -> GR-8.3 (T-GR-64); (e) parent. :246 Q9 -> superseded by :247. :247 Q9 REOPENED -> GR-14 (via pass 2 Q13). :248 screens-plan name -> process. :249 W2 plate check -> not the grid's.
C:status/screens-designer-qs.md: pass 1 Q1, Q2 parent SP-9; Q3 crumb row focus -> GR-10.3; Q4 Recheck balance -> parent SP-7; Q5-Q13 parent; Q14 signer gaps as a grid banner cause -> STOP-G5; Q15 sticky column -> GR-14.2; Q16 parent SP-3; Q17 no sums -> GR-3.1 (parent SP-6); Q18-Q20 parent. Pass 2: I1 withdrawn (Origin) -> GR-0, gate check 8; Q1 gloss -> T-GR-30; Q2-Q8 parent; Q9 Rainy-day date -> GR-7; Q10-Q12 parent; Q13 width -> GR-14.1; SEND CHANGE, SCREENS-PLAN STOPs, I1 RULED -> parent; I1 -> STOP-G1, STOP-G2, T-GR-11.
C:status/plane-vocabulary-walk.md: P1 title says these are their wallets over time -> T-GR-01; P2-P3 corner says what a row is -> T-GR-06 "Refuge" (and the label card, GR-4); P4-P5 -> GR-8.3; P6-P8 -> tour (GR-26); P9 pass; P10 RULED -> GR-12, T-GR-40; P11 cell opens wallet -> GR-5.3; P12 move control with its wallet, bulk deferred -> GR-5.3 (no grid move button); P13-P14 -> T-GR-37, T-GR-41; Q1 hidden but counted -> GR-17; Q2 Roman for epochs only -> GR-5.2; Q4 direction and RULED -> GR-3.3, GR-14.4, STOP-G3; Q5/Q6 and S-A..S-D, S-1, S-2 -> wording FIXes (not the grid's).
C:memory/walk-1118-q2-q5-rulings.md: Q2 amber X -> GR-5.5; Q3 Restore rail -> not the grid's; Q4 arrows on Start only -> GR-10.2, STOP-G6, T-GR-87; Q5 dim while own job -> parent SP-7.
C:status/mrgui-wording-motion-walk.md, walk-mr-gui-design, motion-m4, w3w4: KEYBOARD = INSTANT -> GR-15; D3b X shape -> GR-5.5; X8b focus stays on a self-disabling button -> conflicts with r3's arrow rule at a list end: STOP-G7 (GR-9.5).

## WORDING_REVIEW lines (one per new text; not written to WORDING_REVIEW.md)
- T-GR-01 (panel heading): Your refuges on one time line [source: SynthGrid, D1]
- T-GR-02 (panel subtitle): Starts at the oldest epoch still holding coins [source: SynthGrid, D1]
- T-GR-03 (earlier-epochs button): Show <N EARLIER> earlier epochs [source: D1 ("Show 2 earlier epochs"); author for the count]
- T-GR-27 (earlier-epochs button, count 1): Show 1 earlier epoch [source: author]
- T-GR-04 (panel subtitle, no funded cell): Starts today: no epoch holds coins yet [source: author]
- T-GR-05 (earlier-epochs button, shown): Hide earlier epochs [source: author]
- T-GR-06 (axis corner): Refuge [source: SynthGrid]
- T-GR-07 (today tick): Today [source: SynthGrid]
- T-GR-08 (today tick, second line): <TIP> [source: author (boards' [DATE]: a date is the library's, SP-18 item 5; the tip has no date)]
- T-GR-09 (year ticks (STOP-G1)): +<TICK> yr [source: SynthGrid ("+1 yr")]
- T-GR-10 (axis-row total chip): Total <TOTAL> [source: r2 Q4 ("TOTAL 5.15 BTC")]
- T-GR-11 (label rule line, date refuge): Opens on a date, one epoch every <DELTA> [source: author, from D1 "Opens by date, yearly" in I1's words]
- T-GR-12 (label rule line, no lock): No path waits for a time [source: author]
- T-GR-13 (label rule line, d(k) or o(k) refused): Refugium Wallet cannot tell when these wallets open. Open one to see mr's reply. [source: author, from SP-2 "cannot tell e's kind"]
- T-GR-14 (label card's accessible name): <R>, row <n> of <K>, <ROW TOTAL> [source: author]
- T-GR-15 (reading line, date cell (STOP-G2)): opens <EPOCH WHEN> [source: D1 "opens [DATE]"; SP-18 item 5]
- T-GR-16 (reading line, date cell due (STOP-G2)): open to your heirs now [source: D1 "opened [DATE]"; author (mr's "reached" has no date)]
- T-GR-17 (reading line, wait cell (STOP-G2)): <LEFT> of <N> blocks left [source: D1 "1 of 12 mo left", I1]
- T-GR-18 (reading line, wait coins due (STOP-G2)): open now [source: VariantsRuled ruling 2 "open now"]
- T-GR-19 (reading line, wait coins unconfirmed (STOP-G2)): wait starts when confirmed [source: author, from T-WS-14]
- T-GR-20 (reading line, empty wait cell (STOP-G2)): no coins waiting [source: author (D1 "no wait")]
- T-GR-21 (tag): Empty [source: UI §7]
- T-GR-22 (tag): Open to heir [source: 11-17 Q2 (UI §7 "Open", E-G2)]
- T-GR-23 (tag): Move soon [source: UI §7]
- T-GR-24 (tag): Refresh soon [source: UI §7]
- T-GR-25 (tag): Funded [source: UI §7]
- T-GR-26 (reading line, d(k) refused): not known [source: author]
- T-GR-30 (hover heading): <GLOSS e> [source: 11-17 Q5]
- T-GR-31 (hover amount): <AMOUNT> in this epoch of <R> [source: D1]
- T-GR-32 (hover amount, appended): , of which <UNCONFIRMED> is not confirmed yet [source: author]
- T-GR-33 (hover, empty date cell): This wallet holds no coins. Coins sent here open to your heirs at <EPOCH WHEN>. [source: author, from T-WS-10 and T-WS-09]
- T-GR-34 (hover, empty wait cell): This wallet holds no coins. Each deposit opens to your heirs <WAIT> after it confirms [source: author, from T-WS-11]
- T-GR-35 (hover, empty wait cell with a date, appended): , or at <EPOCH WHEN> if that comes first [source: T-RC-04's words]
- T-GR-36 (hover, Move soon): Move these coins forward before then. [source: author, from D1's banner]
- T-GR-37 (hover, Refresh soon): Refresh the wait before then. [source: author; P14 "Refresh the wait"]
- T-GR-38 (hover, only unconfirmed wait coins): Its coins are not confirmed yet: each wait starts when its deposit confirms. [source: author, from T-WS-14]
- T-GR-39 (hover, Open to heir): Your heirs can spend these coins now. [source: D1 banner]
- T-GR-40 (hover, open epoch): Coins sent here later are open to your heirs at once. [source: SynthGrid hover card; 11-17 Q6]
- T-GR-41 (hover, wait coins due): Refresh the wait to start their wait again. [source: author; P13, P14]
- T-GR-42 (hover, d(k) refused): Refugium Wallet cannot tell when this wallet opens. Its screen shows mr's reply. [source: author]
- T-GR-43 (hover, hidden share): <AMOUNT> of it is in variant wallets, which this version does not show. They count in every total. [source: VariantHiddenRuled ("This version does not show variants. Their coins count in every total.")]
- T-GR-44 (hover, variant opens first): Those coins open to your heirs first, so the ring, the mark and the tag follow them. [source: VariantHiddenRuled; backlog 2 Q1]
- T-GR-45 (hover, last line): Click or press Enter to open this wallet. [source: D1 "Click to open this wallet."; author adds the key]
- T-GR-46 (order name): Creation order [source: synthesis Q6; r2 Q1]
- T-GR-47 (order name): Your order [source: r3 Q3]
- T-GR-48 (order name): Soonest to open [source: synthesis Q6]
- T-GR-49 (order name): Largest balance [source: synthesis Q6]
- T-GR-50 (order button's accessible name): Row order: <ORDER>. Change the order [source: r3 report §4]
- T-GR-51 (menu heading): Order the refuges [source: r3 Q3]
- T-GR-52 (arrow's accessible name): Move <R> up [source: r3 report §1]
- T-GR-53 (arrow's accessible name): Move <R> down [source: r3 report §1]
- T-GR-54 (disabled Move up's reason): <R> is already the top row. [source: author]
- T-GR-55 (disabled Move down's reason): <R> is already the bottom row. [source: author]
- T-GR-56 (cell's accessible name): <R>, <EPOCH A11Y>: <TAG>, <AMOUNT> [source: author, from D1's aria labels]
- T-GR-57 (after a move): <R> moved to row <n> of <K> [source: r3 Q9]
- T-GR-58 (after an order is chosen): Rows in <ORDER> [source: author]
- T-GR-60 (definition card, refuge): A refuge is a main wallet and its time-shifted copies, all derived from the same seed phrases, so one backup covers them all. [source: REFUGE HOLDER DEFINITION RULED]
- T-GR-61 (definition card, refuge, More): Each copy has its own keys and time locks: later dates each epoch, shorter or split waits for variants. The backup is your seed phrases plus your card. [source: REFUGE HOLDER DEFINITION RULED]
- T-GR-62 (definition card button): More [source: HoverDefsRuledV2]
- T-GR-63 (definition card button, open): Less [source: HoverDefsRuledV2 (backlog 6 Q9)]
- T-GR-64 (definition card source line): From the Refugium glossary, refuge. [source: V2 Q11]
- T-GR-65 (definition card link): Turn definitions off in Settings [source: HoverDefsRuledV2]
- T-GR-66 (banner heading): Coins arrived in an epoch that is already open to your heirs [source: D1]
- T-GR-67 (banner body, one wallet, confirmed): <AMOUNT> reached <W> in <HEIGHT>. Your heirs can spend these coins now. Open the wallet to move them forward. [source: D1, author (block in place of [DATE])]
- T-GR-68 (banner body, one wallet, unconfirmed): <AMOUNT> is reaching <W> and is not confirmed yet. Once it confirms your heirs can spend it at once. Open the wallet to move it forward. [source: author]
- T-GR-69 (banner body, several wallets): <AMOUNT> reached <COUNT> wallets that are already open to your heirs, first <W>. Your heirs can spend these coins now. Open each wallet to move them forward. [source: author]
- T-GR-70 (banner button): Open <E> [source: D1 "Open Epoch I"]
- T-GR-71 (banner button): Dismiss [source: D1]
- T-GR-72 (footer first cell): All refuges [source: synthesis footer]
- T-GR-73 (footer epoch cell): <E> [source: synthesis footer ("Epoch I"), built `epoch_title`]
- T-GR-74 (footer open line): <OPEN AMOUNT> open to heir [source: synthesis Q2]
- T-GR-75 (key, Open to heir): your heirs can spend now [source: D1 key]
- T-GR-76 (key, soon tags): act before it opens [source: D1 key]
- T-GR-77 (key, Funded): resting [source: D1 key]
- T-GR-78 (key, Empty): no coins [source: D1 key]
- T-GR-79 (key, date refuge): Date refuge: each wallet opens on its own date [source: D1 key (r2 merge)]
- T-GR-80 (key, ring): Wait refuge: the ring shows the time left on the oldest coins, full when the wait starts, amber when nearly empty [source: D1 key (r2 merge)]
- T-GR-81 (key, rail marks): A mark on the rail shows when a wallet's coins open to your heirs: an amber X where you need to act, an ice dot when funded, a dim dot when empty. A wait refuge's mark follows its oldest coins; a dashed dot shows where a deposit made now would open. [source: D1 key ("rewritten for the X"), author joins its two lines]
- T-GR-82 (key, bars): Bar height: the balance against the largest wallet [source: D1 key]
- T-GR-83 (key, footer): The bottom row adds up each epoch across your refuges [source: D1 key]
- T-GR-84 (key, drag): Drag a refuge by its card, or use its arrows, to put the rows in your own order [source: r3 key]
- T-GR-85 (key, orders): Right-click the refuge column, or use the order button, for Creation order, Your order, Soonest to open or Largest balance [source: r3 key]
- T-GR-86 (key, layers): Includes coins in a variant wallet, which this version does not show. They count in every total, and the ring and the mark follow whichever coins open first [source: D1 key]
- T-GR-87 (key, scroll hint): The refuge column stays; the epochs scroll sideways (Shift and the mouse wheel, or Tab to a cell). [source: W-D9-1, author drops "the arrow keys" (walk-1118 Q4)]

## Gate (machine checks run)

- `scripts/spec-gate-grid.sh design/SPEC_grid.md`: `spec-gate-grid: 104 cites, 34 quote rows, 84 texts, 31 TRACE rows, 7 STOPs, 5 errata; PASS` (exit 0).
- Shown RED once on the real spec: the first run failed (exit 1) with 40+ lines such as `FAIL 1 cite file missing at its commit: C:status/design-pre-brainstorm-visual.md@28f29cbb0:L167` (the coordinator is a subdirectory of its repository; the gate now shows `./path`), then PASS.
- `scripts/spec-gate-grid.sh --self-test design/SPEC_grid.md`: 12 planted faults, each caught (cite-range, cite-commit, board-path, quote, text-id, parent-id, trace-dup, stop-ref, errata-ref, fence, hedge, origin-gloss): `self-test: every planted fault was caught`.
- `bash ci/code-docs-check.sh` with the new files added: `code-docs check: ok (277 code files, 649 docs files, 27 listed as code)` (a first run failed on the word "design-rules" in the script's header; reworded).
- Does NOT cover (paste into the review brief): that a text reads well or is the right decision; that a ruling says what the spec says it says (only GR-19's quoted ruling lines are matched); that a TRACE row's expected value is achievable (the build's RED/GREEN); that the Inputs, Board and Rulings tables of this report are complete; board geometry (px values read off the boards by hand: D1 CSS for cell 116 x 190, well 58, label 224 x 203, row 222, foot 54, track scale 131 px a year, ring r 14.28/18.7); that GR-22's list of changing tests is complete (`git grep` at 38ad064); mr behaviour.
- No cargo run: the spec changes no code (the build's gate is the full suite).

## Rulings vs UI spec text (one line each; errata in GR-20)

- 11-17 Q3/Q3b, GRID DIRECTIONS (1)-(2): UI §5.3 "Epoch columns" -> E-G1.
- 11-17 Q2 (Open to heir): UI §7 tag "Open" -> E-G2 (with the Refresh soon trigger's block count).
- GRID DIRECTIONS (2) timeline vs UI §5.4 "never converts blocks to time" -> E-G3, held for STOP-G1.
- r3 Q6, GRID WALK Q8 (b) local settings vs UI §10.3 -> E-G4, held for STOP-G4.
- GRID WALK Q1, GRID DIRECTIONS: UI §7 D-3 "Epoch horizon" -> E-G5.
- Every other ruling in the ledger: no UI spec text affected, or the parent's errata already carry it.

## STOPs (7; detail in the spec GR-25)

1. STOP-G1 time line scale and tick labels vs I1/§5.4. Rec (a) "+1 yr" ticks at 52,560 blocks with a key line.
2. STOP-G2 cell reading lines (full `when()` and T-DB-04 do not fit a 124 px cell). Rec (b) short forms in the cell, full text in the hover card (a parent erratum to T-DB-04's place).
3. STOP-G3 the window's right end and an off-screen epoch (plane walk Q4 must-decide). Rec (a) to max(d, last funded) + 1 with an edge marker.
4. STOP-G4 where the order and Dismiss are kept (ruled local settings vs UI §10.3; the parent STOP'd the same words for notes). Rec (a) app-data file, hashed keys.
5. STOP-G5 the D-2 next-action banner on the grid. Rec (a) arrival banner only in v1.
6. STOP-G6 Up/Down in the order menu (r3) vs walk-1118 Q4 (arrows on Start only). Rec (a) keep Up/Down in the menu.
7. STOP-G7 focus when an end-of-list arrow disables itself: r3 (move to the other arrow) vs walk w3w4 X8b (stay put). Rec (a) r3.

## Findings

- **Important I-1** (parent text): the parent's T-DB-04 puts a full `when()` ("opens block 1,312,560, estimated between 2036-02-21 and 2036-02-28 at the latest") into a grid cell; in 12 px mono it wraps to four or five lines in a 124 px cell. Carried as STOP-G2; an answer (b) is an erratum to SP-6's placement of T-DB-04.
- **Minor M-1** (brief): the addendum's line cites into the rulings file are off by one to four lines against 28f29cbb0 (:248 is :247; :226 is :222; :196-198 is :197-198; :208-214 is :207-213; :219-221 is :218-221). The spec cites the file's own lines.
- **Minor M-2** (boards): D1's aria labels gloss "Epoch I (epoch 1 in mr)" for the second epoch, the off-by-one pass 2 I1 found; the spec's names use `epoch_a11y` and SP-2's gloss.
- **Minor M-3** (catalog): the new script's row is added to rw scripts/README.md in the spec commit; the coordinator's `scripts/catalog/refugium-wallet.tsv` row is owed by the coordinator (a different repository, so it cannot share the commit).
- **Minor M-4** (follow-up named, not filed): GR-26 names `grid-amount-fit` (owner: the grid build) for DR R14's 12 px build check; FOLLOWUPS.md was not edited (append-only record, direct-to-master track).
- Decided by the author: GR-21 items 1-11 (soon in blocks by mr's `Lead::from_days`, first coins across variants, cell width 124 px, placement rule, arrived coin, hashed local settings, roles, hover width, drag threshold, footer blocks, code placement).

Counts: Critical 0 · Important 1 · Minor 4 · STOPs 7 · texts 84 · TRACE rows 31. Model: Claude Opus 5.5 (claude-opus-5-5).
