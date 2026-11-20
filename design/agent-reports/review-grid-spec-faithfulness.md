**⚠ 11 Important: the ring and key texts against backlog 2 Q1 (I-1, I-2), a due cell hidden left of the window (I-4), seconds waits shown as Funded (I-11), M17 misread (I-7), I1's day range dropped (I-8), 12 px amounts (I-6), and four silent or open product points (I-3, I-5, I-9, I-10).**

# Review: grid spec faithfulness (rw design/SPEC_grid.md @ 92c1c40)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Brief: coordinator `briefs/grid-spec-faithfulness.md`.
Not a re-review: this is the first round, so none of these findings come from a fix commit.
Inputs: the independent ledger `C/agent-reports/grid-rulings-ledger.md` (237 rows), the author's report
(`design/agent-reports/author-grid-spec.md`: Inputs, Board-to-spec and Rulings ledger), the spec (whole, 464 lines),
and these sources, read in full: `C/status/design-pre-brainstorm-visual.md:160-249`, `C/status/screens-designer-qs.md`
(whole, including the NARROW PICK line added 11-19, which is newer than both ledgers), `C/status/plane-vocabulary-walk.md`
(whole), `C/memory/walk-1118-q2-q5-rulings.md`, `C/agent-reports/grid-synthesis.md:21-112`, `grid-reorder.md:19-75`,
`architect-design-rules-open-points.md:60-100`, `backlog-2-6-ruled-boards.md:15-32`, the design rules @3617b94 (rows
M9, M10, M17, M18 and the A/Hover/Focus/Disabled/Selection rows), tokens.json, D1 text and CSS, the VariantHiddenRuled
and SynthGridRowB-ruled texts, the parent's SP-2 and SP-5/SP-6, UI spec §5.3-5.4 and §7, and rv `dashboard/format.rs`
and `balance/plain.rs`.
Paths: C = /scratch/code/shibboleth/refugium-coordinator/coordinator. Spec lines are `SPEC_grid.md:<line>` at 92c1c40.
Machine checks I ran: every backticked token name in the spec resolves in tokens.json or theme.slint (none missing);
mr `Lead::from_days(180).blocks` = (180 x 86,400 + 599) / 600 = 25,920 (mr guard.rs @3815bb4e:L103-110), as the spec says.

## Coverage table (one row per independent-ledger row)

Grades: COVERED, WRONG, WEAKENED, MISSING, DEFERRED (R = parked by a ruling, S = parked by an author STOP, which the
brief settles), OUT (out of grid scope, or the parent spec carries it), SUP (superseded, rejected or process only).
A finding id in the last column points to the Findings section.

| row | grade | spec text that carries it | finding |
|---|---|---|---|
| G-001 | COVERED | GR-16 (0.5 opacity) | |
| G-002 | COVERED | GR-5.5 rail marks; node dot is the parent's SP-3 | |
| G-003 | WEAKENED | GR-3.7 sizes; the cell amount is 12 px (GR-5.2) | I-6 |
| G-004 | COVERED | GR-3.7, GR-4.3, GR-5.3, GR-9.2 `control-edge` | |
| G-005 | DEFERRED-R | GR-24 re-parks M9 (ruled "not now") | |
| G-006 | OUT | parent SP-3 | |
| G-007 | WRONG | GR-15 calls M17 "ruled no" | I-7 |
| G-008 | COVERED | GR-10.4, GR-15 | |
| G-009 | COVERED | GR-3.7 | |
| G-010 | COVERED | token names throughout | |
| G-011 | COVERED | GR-5.4, E-G2 | |
| G-012 | COVERED | refined by G-051, GR-2 | |
| G-013 | COVERED | GR-6 (option B) | |
| G-014 | SUP | not drawn | |
| G-015 | COVERED | GR-6 | |
| G-016 | OUT | confirm step | |
| G-017 | COVERED | GR-5.2 numerals; T-GR-30 gloss | |
| G-018 | COVERED | GR-5.4, T-GR-40, GR-12 | |
| G-019 | DEFERRED-R | GR-26 (auto-show with the tour, P8 "build after core work"); button is the parent's | |
| G-020 | COVERED | GR-6 | |
| G-021 | COVERED | GR-3, GR-5, GR-13 | |
| G-022 | COVERED | GR-13.1 | |
| G-023 | OUT | | |
| G-024 | COVERED | GR-13.1 | |
| G-025 | COVERED | GR-13.1, T-GR-74 | |
| G-026 | COVERED | GR-13.1 | |
| G-027 | COVERED | GR-13.2 (but the chip scrolls away at narrow widths) | M-4 |
| G-028 | COVERED | GR-6 | |
| G-029 | COVERED | GR-9.1, GR-9.3, GR-9.6 | |
| G-030 | COVERED | GR-8.2 | |
| G-031 | COVERED | GR-5.5 | |
| G-032 | SUP | by G-046 | |
| G-033 | COVERED | GR-13.3 | |
| G-034 | COVERED | GR-9.1 | |
| G-035 | COVERED | GR-9.3, GR-9.4 | |
| G-036 | COVERED | GR-3.5, T-GR-10 | |
| G-037 | COVERED | Q6: T-GR-02 kept, no window sentence; Q5 OUT | |
| G-038 | SUP | by G-046 | |
| G-039 | WEAKENED | GR-9.2, but GR-9.9 removes the button when K = 1 | I-3 |
| G-040 | WEAKENED | GR-9.4, but GR-9.9 removes the arrows when K = 1 | I-3 |
| G-041 | COVERED | T-GR-47, T-GR-51 | |
| G-042 | COVERED | GR-9.7 | |
| G-043 | COVERED | GR-9.1 | |
| G-044 | DEFERRED-S | GR-9.8, E-G4, STOP-G4 (recommendation agrees with the ruling) | |
| G-045 | COVERED | GR-9.3 | |
| G-046 | COVERED | GR-14.3; GR-13.3 lines 6-7 | |
| G-047 | WEAKENED | GR-11 (no announcement after a drag) | I-10 |
| G-048 | SUP | resolved by G-049 | |
| G-049 | COVERED | GR-4.2, GR-9.6 | |
| G-050 | COVERED | GR-4.2 | |
| G-051 | WEAKENED | GR-2, GR-5.5 follow F; GR-6's date-path ring and T-GR-80/T-GR-81 do not | I-1, I-2 |
| G-052 | OUT | GR-17 (later version) | |
| G-053 | OUT | | |
| G-054 | OUT | the grid names no variant | M-5 |
| G-055 | COVERED | (i) GR-5.4; (iii) T-GR-43 | M-5 |
| G-056 | OUT | | |
| G-057 | DEFERRED-R | GR-8.3 (glossary pass first, :213) | |
| G-058 | OUT | | |
| G-059 | COVERED | GR-8.3 | |
| G-060 | OUT | | |
| G-061 | COVERED | GR-8.3 | |
| G-062 | COVERED | T-GR-60, T-GR-61 verbatim | M-1 |
| G-063 | COVERED | T-GR-24, T-GR-37, T-GR-41 | |
| G-064 | SUP | process | |
| G-065 | MISSING | the definition card's dialog role is not stated in GR-8.3 | M-6 |
| G-066 | COVERED | T-GR-64 | |
| G-067 | COVERED | gate hedge check | |
| G-068 | OUT | | |
| G-069 | COVERED | GR-8.2 | |
| G-070 | OUT | | |
| G-071 | OUT | | |
| G-072 | COVERED | GR-17 | |
| G-073 | OUT | | |
| G-074 | COVERED | GR-24, E-G5 | |
| G-075 | OUT | parent SP-9 | |
| G-076 | MISSING | focus and scroll on returning from a wallet screen | I-5 |
| G-077 | COVERED | GR-5.3 | |
| G-078 | OUT | parent SP-3 | |
| G-079 | OUT | | |
| G-080 | COVERED | GR-12.3 (store: STOP-G4); (d) T-GR-64 | |
| G-081 | SUP | | |
| G-082 | SUP | by G-104 | |
| G-083 | OUT | | |
| G-084 | OUT | parent | |
| G-085 | COVERED | GR-10.3 (parent SP-5) | |
| G-086 | OUT | parent SP-7 | |
| G-087 | OUT | | |
| G-088 | OUT | | |
| G-089 | OUT | parent | |
| G-090 | OUT | parent | |
| G-091 | OUT | | |
| G-092 | DEFERRED-S | STOP-G5 (its recommendation drops a ruled cause) | M-8 |
| G-093 | COVERED | GR-14.2 | |
| G-094 | OUT | parent | |
| G-095 | COVERED | GR-3.1 (parent SP-6) | |
| G-096 | OUT | | |
| G-097 | OUT | parent | |
| G-098 | OUT | parent / tour | |
| G-099 | COVERED | GR-5.2 shield, T-GR-73 | |
| G-100 | OUT | parent | |
| G-101 | COVERED | GR-7 | |
| G-102 | COVERED | parent :100 "on the dashboard Esc does nothing"; GR-10.2 Esc closes a hover card | |
| G-103 | OUT | | |
| G-104 | COVERED | GR-14.1 | |
| G-105 | OUT | | |
| G-106 | WEAKENED | T-GR-17 has no day range | I-8 |
| G-107 | OUT | parent | |
| G-108 | COVERED | T-GR-01 (board text; the title was never ruled) | |
| G-109 | COVERED | T-GR-06 | |
| G-110 | SUP | | |
| G-111 | SUP | | |
| G-112 | COVERED | T-GR-23 | |
| G-113 | COVERED | GR-12, T-GR-40 | |
| G-114 | COVERED | GR-5.3 | |
| G-115 | COVERED | GR-5.3 | |
| G-116 | COVERED | GR-5.3 (no bulk button) | |
| G-117 | COVERED | GR-4.3, GR-5.2 | |
| G-118 | COVERED | GR-17 | |
| G-119 | SUP | | |
| G-120 | WEAKENED | GR-14.4 says 3-6 epochs "follows"; it does not | I-9 |
| G-121 | WEAKENED | GR-3.3 can put a due cell left of the window; must-decide is STOP-G3 | I-4 |
| G-122 | OUT | | |
| G-123 | COVERED | <R> (parent SP-2) | |
| G-124 | MISSING | GR-21 item 11 leaves the fixture texts without saying why | M-9 |
| G-125 | OUT | parent | |
| G-126 | COVERED | GR-16 | |
| G-127 | SUP | resolved by MEM-AMBERX | |
| G-128 | OUT | | |
| G-129 | COVERED | GR-5.2 (R8) | |
| G-130 | COVERED | GR-15 (no modal dialog on the grid body) | |
| G-131 | OUT | | |
| G-132 | COVERED | GR-10.2 | |
| G-133 | COVERED | GR-10.5 | |
| G-134 | SUP | | |
| G-135 | OUT | | |
| G-136 | COVERED | GR-10.2 | |
| G-137 | COVERED | GR-15 (shades for buttons); cell hover is the author's | M-12 |
| G-138 | OUT | parent | |
| G-139 | COVERED | GR-15 | |
| G-140 | COVERED | | |
| G-141 | COVERED | the label card carries the rule line, not the W3e line | |
| G-142 | COVERED | GR-21 item 10 | |
| G-143 | MISSING | focus on landing on the grid | I-5 |
| G-144 | COVERED | GR-3.1 (K 1 to 8) | |
| G-145 | SUP | | |
| G-146 | WEAKENED | T-GR-61, T-GR-84 say "card" | M-1 |
| G-147 | COVERED | | |
| G-148 | COVERED | via G-044 | |
| G-149 | SUP | index | |
| MEM-AMBERX | COVERED | GR-5.5 | |
| MEM-ARROWS | COVERED | GR-10.2, T-GR-87, STOP-G6 | |
| MEM-BUSYDIM | OUT | parent SP-7 | |
| MEM-SEAT | COVERED | GR-3.1 | |
| MEM-VOCAB | COVERED | | |
| MEM-WARN | COVERED | | |
| MEM-MINWORK | COVERED | | |
| MEM-READALOUD | COVERED | texts as plain text | |
| MEM-CURSOR | COVERED | GR-16 | |
| MEM-HORIZON | COVERED | GR-3.6 (one Origin cell) | |
| MEM-FIXED | COVERED | no FIXED mark | |
| MEM-WORD | COVERED | via G-044 | |
| MEM-GOALS | MISSING | nothing on the heir's use of the grid | M-10 |
| MEM-PLAN | COVERED | GR-0 parent | |
| MEM-CONSENSUS | COVERED | GR-1 AGREED rows | |
| G-150 | COVERED | GR-3.4 (labels: STOP-G1) | |
| G-151 | SUP | rejected boards | |
| G-152 | COVERED | GR-5.2 (empty wait cell look differs) | M-3 |
| G-153 | COVERED | implied, not stated | N-2 |
| G-154 | COVERED | GR-5.2 | |
| G-155 | COVERED | GR-5.3, T-GR-45 | |
| G-156 | COVERED | GR-6 | |
| G-157 | COVERED | GR-5.5 | |
| G-158 | COVERED | GR-3.5 | |
| G-159 | WEAKENED | T-GR-80 "oldest coins" | I-2 |
| G-160 | COVERED | | |
| G-161 | COVERED | T-GR-03; later epochs STOP-G3 | |
| G-162 | COVERED | GR-9.4 (label hover missing) | M-7 |
| G-163 | COVERED | GR-9.6 | |
| G-164 | COVERED | GR-9.5, GR-10.2 (STOP-G6, STOP-G7) | |
| G-165 | COVERED | GR-9.2, GR-9.3 | |
| G-166 | COVERED | T-GR-84, T-GR-85 | |
| G-167 | COVERED | GR-3.3 geometry | |
| G-168 | COVERED | GR-4.2 | |
| G-169 | COVERED | GR-9.6 | |
| G-170 | COVERED | GR-9.6 | |
| G-171 | SUP | by G-004 | |
| G-172 | COVERED | K <= 8 (GR-3.1) | |
| G-173 | COVERED | GR-17, T-GR-43, T-GR-44, T-GR-86 (no variant name) | M-5 |
| G-174 | DEFERRED-R | GR-8.3 | |
| G-175 | COVERED | cell card tooltip GR-8.2; More card role missing | M-6 |
| G-176 | COVERED | GR-8.3 | |
| G-177 | OUT | | |
| G-178 | OUT | | |
| G-179 | COVERED | | |
| G-180 | WEAKENED | cell amount 12 px | I-6 |
| G-181 | COVERED | | |
| G-182 | OUT | parent SP-6 | |
| G-183 | COVERED | T-GR-81 (its "oldest coins" clause: I-2) | I-2 |
| G-184 | OUT | parent | |
| G-185 | OUT | parent SP-6/SP-7 | |
| G-186 | OUT | parent | |
| G-187 | COVERED | GR-2 "A coin with both has the smaller"; ring: I-1 | I-1 |
| G-188 | COVERED | GR-14 | |
| G-189 | COVERED | T-GR-87 (arrow clause dropped) | N-1 |
| G-190 | OUT | | |
| G-191 | COVERED | GR-14.1 | |
| G-192 | WEAKENED | T-GR-17 | I-8 |
| G-193 | MISSING | seconds waits give a funded cell no state | I-11 |
| G-194 | COVERED | | |
| G-195 | COVERED | GR-26 grid-amount-fit | |
| G-196 | WEAKENED | cell amount 12 px | I-6 |
| G-197 | OUT | parent | |
| G-198 | COVERED | GR-5.3 | |
| G-199 | COVERED | GR-4.2, GR-5.1 | |
| G-200 | COVERED | GR-3.4 | |
| G-201 | WRONG | GR-15 | I-7 |
| G-202 | DEFERRED-R | GR-24 | |
| G-203 | OUT | parent | |
| G-204 | COVERED | | |
| G-205 | COVERED | GR-10.2 | |
| G-206 | COVERED | GR-3.6 | |
| G-207 | COVERED in part | ended: GR-3.6; unread: parent; the deposit epoch is not marked | M-11 |
| G-208 | COVERED | T-GR-23; title from the board | |
| G-209 | MISSING | as G-124 | M-9 |
| G-210 | OUT | parent <R> | |
| G-211 | COVERED | GR-24 | |
| G-212 | COVERED | GR-21 item 10 | |
| G-213 | COVERED | GR-15 | |
| G-214 | COVERED | GR-15 | |
| G-215 | COVERED | GR-5.2, GR-22 | |
| G-216 | COVERED | GR-8.3 | |
| G-217 | COVERED | GR-6 (empty: bezel and track drawn) | M-3 |
| G-218 | COVERED | | |
| G-219 | COVERED | GR-14 | |
| G-220 | OUT | parent | |
| G-221 | COVERED | GR-5.2 shield (UI §5.4 D9) | |
| G-222 | COVERED | | |

### Rows only one ledger has, and the 11-19 ruling neither has

- Author only: :74-75 M6 (Start screen, not the grid's: correct); :237 skills and :249 W2 plate check (not the
  grid's: correct); SEND CHANGE (parent: correct). Checked at the source lines; the author is right on each.
- Where the ledgers disagree, I checked the source:
  - M17. The author's GR-15 says "M17, M18 ruled no". The independent ledger (G-201) says the grid takes M10's recipe.
    The source, `C/agent-reports/architect-design-rules-open-points.md` M17 row, reads: "No | Stand-in fixture
    screens that the ruled grid replaces. The grid takes M10's recipe when built". It was ruled as recommended at
    `C/status/design-pre-brainstorm-visual.md:72`. The independent ledger is right (I-7).
  - P1 grid title. The author maps P1 to T-GR-01 as ruled. The source (`plane-vocabulary-walk.md:9-12`) says
    "Open: which title". The independent ledger is right: the title text is the chosen board's, never ruled.
    That is acceptable for board text that goes to WORDING_REVIEW, so I raise no finding.
- NARROW PICK (`C/status/screens-designer-qs.md:48`, Brian 2026-11-19, after both ledgers): R4 is CHOSEN and D9 is
  excluded. GR-14 follows R4, so the spec is consistent with it. T-GR-87 still cites W-D9-1 (N-1).

## Findings

### Important

**I-1. The wait ring under a date path does not follow the first coins (a silent product decision).**
- Source: `C/status/design-pre-brainstorm-visual.md:200`, backlog 2 Q1: "a grid cell's ring, dot and 'opens' tag
  follow whichever coins open first in ANY wallet of that epoch". Also `C/agent-reports/design-screens-draw-r2.md`
  I2 (a deposit opens at the wait's end OR on the epoch date, whichever comes first). The independent ledger's open
  question 3 ("what the ring shows when the date comes first") was never ruled.
- Spec `SPEC_grid.md:111`: "A wait cell whose first coins come from an epoch date (date path) draws its arc for its
  own oldest wait coin, if any, in `ice-300`, and the tag follows the date path." It is not in GR-21 and not a STOP.
- Failure: take Rainy-day Epoch II with H = tip + 20,000 (inside the lead, so the tag is Move soon) and its oldest
  coin at L 40,000 of N 52,560. The ring draws about three quarters of a turn in ice, which reads as 40,000 blocks
  left. The heir can spend in 20,000. The ring, the tag and the rail mark (at F = H) then show three different times.
- Fix: add to GR-25: "### STOP-G8 The ring of a wait cell whose first coins open on the epoch date. Backlog 2 Q1 has
  the ring follow the coins that open first; on the date path those coins open at the epoch date H. (a) The arc is
  L / N as in GR-6, with L = H - blocks (the ring shows the time to the date), coloured as GR-6. (b) The arc is the
  oldest wait coin's, in `ice-300` (as drafted). (c) No arc; the reading line and tag carry the date. Recommendation
  (a): it is backlog 2 Q1 read literally, and ring, mark and tag then agree." Mark `SPEC_grid.md:111` "STOP-G8".

**I-2. The key texts T-GR-80 and T-GR-81 say "oldest coins", against backlog 2 Q1 and against the spec's own GR-5.5 and GR-17.**
- Source: `C/status/design-pre-brainstorm-visual.md:200` (as I-1). The independent ledger flags this reconciliation as
  owed (G-159, G-183, open question 13).
- Spec `SPEC_grid.md:295`, T-GR-80: "Wait refuge: the ring shows the time left on the oldest coins, ...". Spec
  `SPEC_grid.md:296`, T-GR-81: "A wait refuge's mark follows its oldest coins". Against these, GR-5.5 puts the
  mark "at F's x", GR-17 has the ring follow a variant's coins, and T-GR-86 (`:301`) says "the ring and the mark follow
  whichever coins open first".
- Failure: in VariantHiddenRuled's example (Main wallet's oldest coins 5 of 12 left, Variant 1's 3 of 6 left), the
  key shows both T-GR-80 ("oldest coins") and T-GR-86 ("whichever coins open first"), so it contradicts itself. With
  no variant, a Rainy-day cell on the date path puts its mark at H, not at its oldest coins.
- Fix: T-GR-80 becomes "Wait refuge: the ring shows the time left until its first coins open, full when the wait
  starts, amber when nearly empty". T-GR-81's second sentence becomes "A wait refuge's mark sits where its first
  coins open; a dashed dot shows where a deposit made now would open." Change the source column to "D1 key, reworded
  for backlog 2 Q1", and add both texts to the WORDING_REVIEW list.

**I-3. With one refuge the order button, the arrows and the two key lines disappear (a silent product decision).**
- Source: `C/status/design-pre-brainstorm-visual.md:185` (r3 Q1: "keep the visible order button"), `:186` (r3 Q2: keep
  the arrows "in each label strip"), `:192` (r3 Q8: "the key keeps two reorder lines"). No ruling or board covers
  K = 1, and K = 1 is the common Guided case (plane walk moment 1).
- Spec `SPEC_grid.md:147`, GR-9.9: "One refuge (K = 1): the order button, the handle strip and the two reorder key
  lines are not drawn". It is not in GR-21 and not a STOP. GR-16 (`:205`) builds on it ("Nothing else on the grid
  is disabled").
- Fix: add "### STOP-G9 The order controls when the Refugium has one refuge. (a) Not drawn (as drafted in GR-9.9).
  (b) Drawn: the order button works, both arrows are disabled with T-GR-54 and T-GR-55, and the key keeps its two
  reorder lines. Recommendation (a): nothing can be reordered, so nothing needs to be shown." Mark GR-9.9, GR-13.3
  lines 6-7 and TRACE `grid_one_refuge_no_order_controls` with "STOP-G9".

**I-4. The window's left edge can hide a due wait cell, which breaks plane walk Q4's "anything due to move is always visible".**
- Source: `C/status/plane-vocabulary-walk.md:91-92`, Q4 RULED: "the default window starts at the OLDEST epoch still
  holding coins, so anything due to move is always visible".
- Spec `SPEC_grid.md:72`, GR-3.3: the left edge sits before "the funded cell (k, e) with the smallest epoch date over
  all refuges, or, when no funded cell has an epoch date, the smallest F". GR-5.1 (`:90`) places a wait-path cell at
  "its F's x".
- Failure: a Rainy-day refuge (wait N 52,560 with epoch dates) is funded only in Epoch I, with H(I) = tip + 105,120,
  and its coins confirmed at tip - 105,120, so F = tip - 52,560 (due, Open to heir). GR-3.3 puts the left edge at
  H(I) - 0.875 x 52,560 = tip + 59,130. That is right of the today line. The cell's ideal x is 111,690 blocks (about
  278 px) left of the edge, so the Open to heir cell lies outside the panel. The same happens when any funded wait
  cell's F lies left of another refuge's oldest funded epoch date.
- Fix: GR-3.3's second sentence becomes "The window's left edge sits 0.875 of a tick spacing before the smallest F
  over every funded cell (a funded cell with no F, holding only unconfirmed wait coins, counts as the tip); with no
  funded cell, the tip." (For a date cell F is its epoch date, GR-2, so date refuges keep the ruled start.) Add
  TRACE row `grid_window_shows_due_wait_cell`: rule GR-3.3; expected: the fixture above draws the Rainy-day
  Epoch I cell inside the panel, left of the today line.

**I-5. Where focus and scroll land when the grid opens is not specified (an "implementer must choose" gap).**
- Source: `C/status/design-pre-brainstorm-visual.md:240` (GRID WALK Q3: "Esc goes up one level"; "All refuges"
  returns to the grid), `C/status/mrgui-wording-motion-walk.md:38` (W3a Q3 (a): "the page takes focus silently" after a
  step change), `C/status/design-pre-brainstorm-visual.md:238` (every open lands on the grid). The independent ledger
  marks this open (G-076, G-143, open question 10).
- Spec: GR-10 (`SPEC_grid.md:151-155`) gives focus only after the "<R>" crumb, after a menu choice and after a read.
  GR-14.2 (`:193`) says "The scroll position is not remembered", so a holder who opens a wallet from the far right of
  a scrolled track and presses Esc returns to a reset panel, with focus left for the implementer to choose. The
  parent (`design/SPEC_screens_plan.md:99-100`) is silent too.
- Fix: add "### STOP-G10 Focus and scroll when the dashboard opens. (a) Opened from a wallet screen (Esc, or the crumb
  'All refuges'): focus is on that wallet's cell (k, e), scrolled into view as GR-10.3; any other opening: the page
  takes focus silently (W3a Q3 (a)) with the panel at the window's start. (b) Always the page, silently, at the
  window's start. Recommendation (a): the holder keeps their place (minimize-user-work)." Then add GR-10.6 carrying
  the answer and a TRACE row `grid_esc_from_wallet_focuses_its_cell`.

**I-6. The cell amount drops to 12 px, below the app's sizes, which weakens design-rules Q2.**
- Source: `C/status/design-pre-brainstorm-visual.md:72`, Q2: "new grid/wallet screens use the app sizes 15/15/19 (not
  the boards')". The floors are 14 px for small text and 12 px for tags and captions only
  (`C/agent-reports/architect-design-rules-open-points.md:67-68`, R13 and R14). D1, the shell board drawn to these
  rulings, sets `.amt{font-size:14px;line-height:16px}` and `.amt .unit{font-size:12px}`
  (`I:canvas-W2PA3Xy4LikEyE93VHZnPt/project/D1-grid.dc.html:223-224`). tokens.json's Figures `amount` role is 14 px.
  The design rule "Type roles" says "a new size needs a role there first".
- Spec `SPEC_grid.md:95`: "**amount**: the built `sbtc` form ..., 12 px Plex Mono, `ink`". GR-21 item 3 (`:355`)
  sizes the cell for this.
- Failure: the figure the holder compares most is drawn smaller than D1 and the app's amount role, at caption size.
- Fix: `SPEC_grid.md:95` becomes "**amount**: the built `sbtc` form (SP-2 "Amounts"), the value in 14 px Plex Mono
  `ink` (the DS `amount` role; D1 `.amt`), the unit in 12 px `caption`; the value never breaks, and the unit wraps to
  a second line when the line passes the cell." GR-21 item 3 becomes "... the 10-character value '0.15000000' in
  14 px Plex Mono is 84 px (0.6 em a character) and fits the 112 px inside a 124 px cell; the unit wraps." GR-26's
  `grid-amount-fit` measures 14 px.

**I-7. GR-15 says M17 was "ruled no", but the ruling has the grid take M10's recipe.**
- Source: `C/agent-reports/architect-design-rules-open-points.md:94`: "| M17 | No | Stand-in fixture screens that the
  ruled grid replaces. The grid takes M10's recipe when built |". It was ruled as recommended at
  `C/status/design-pre-brainstorm-visual.md:72` ("Every other point follows the architect's recommendation").
  M10's recipe is in rw `design/DESIGN_RULES_mr_gui.md@3617b94:L250`: background, border-color, 180 ms strong
  ease-out, colour only.
- Spec `SPEC_grid.md:201`: "nothing else: the hover card, ... appear at once (... M17, M18 ruled no; ...)". The
  selected look in GR-5.3 (`:97`: `surface-selected` fill, `line-focus` border, `glow-selected`) therefore switches
  at once on pointer.
- Fix: add a bullet after `SPEC_grid.md:200`: "the cell's selected look (GR-5.3: fill, border and glow colours) when
  its hover card opens by pointer: M10's recipe, 180 ms strong ease-out, colour only, no glow growth (M17: 'The grid
  takes M10's recipe when built'); opened by focus, at once." In `:201`, "M17, M18 ruled no" becomes "M18 ruled no".

**I-8. T-GR-17 prints a wait without I1's day range, and neither STOP-G2 option adds it.**
- Source: `C/status/screens-designer-qs.md:47`, I1: "every wait shows blocks and a day range (9 min lower, 11 min
  upper), in mr AND rw". The parent already writes a remaining count this way: `<DAYS TO DATE>` is
  "`wait_text(H - blocks)` ... in mr's block-wait form" (`design/SPEC_screens_plan.md:76`).
- Spec `SPEC_grid.md:236`, T-GR-17: "<LEFT> of <N> blocks left". GR-18 (`:215`) defines <LEFT> as "L with comma
  separators". STOP-G2 (`:424-425`): (a) "Full texts as drafted (T-GR-15, T-GR-17, ...)", (b) "wait: '8,760 blocks
  left'". Both drop the range.
- Fix: T-GR-17 becomes "<LEFT WAIT> left", where <LEFT WAIT> = `wait_text(L)` (mr's `hot::blocks_wait_text`, as the
  parent's <DAYS TO DATE>). STOP-G2 (b)'s wait form becomes "`wait_text(L)` + ' left'". Replace <LEFT> in GR-18 with
  <LEFT WAIT>. Both STOP-G2 options then keep I1, and the only open question is the date form.

**I-9. GR-14.4 says plane walk Q4's "3-6 epoch columns" follows from the fixed scale, but it does not, and no STOP asks.**
- Source: `C/status/plane-vocabulary-walk.md:88`, Q4: "3-6 epoch columns visible by default depending on window
  width". The independent ledger records it as contradiction C-2 against the time line.
- Spec `SPEC_grid.md:195`: "Plane walk Q4's '3-6 epoch columns visible depending on width' follows from the fixed
  scale (GR-3.4) and the panel's width; STOP-G1 and STOP-G3 decide its exact form." STOP-G1's options
  (`:417-419`) are all ticks every 52,560 blocks at 131 px, and STOP-G3 is about the right end.
- Failure, from the spec's own numbers: at 960 px the track is 884 - 224 - 16 = 644 px, or 4.9 tick spacings. A
  refuge with a delta of 105,120 (the spec's own TRACE fixture "Long horizon") shows 2 epochs. At 1440 px (D1's
  990 px track, 7.6 spacings) a yearly refuge shows 7. Brian's 3-6 range holds only for yearly epochs at narrow widths.
- Fix: `SPEC_grid.md:195` becomes "Plane walk Q4 asked for 3-6 epochs by width. At the fixed scale the track holds
  about 4.9 tick spacings at 960 px and 7.6 at 1440 px: 4 to 7 epochs of a yearly refuge, 2 or 3 of a two-yearly
  one. STOP-G1 (d) asks whether to fit the count instead." Add to STOP-G1: "(d) A scale set per Refugium so that the
  window shows at least 3 epochs of the refuge with the longest delta at 960 px (ticks still every 52,560 blocks,
  their spacing varies)."

**I-10. After a drag no screen reader announces the move, which weakens r3 Q9.**
- Source: `C/status/design-pre-brainstorm-visual.md:193`, r3 Q9: "after a move a screen reader announces '<name>
  moved to row <n> of <total>'".
- Spec `SPEC_grid.md:163`: "A drag gives the same description to the moved row's Move up arrow without moving
  focus." A description change on an element that does not have focus is not spoken, so a pointer user who runs a
  screen reader (low vision) hears nothing after a drop. GR-21 item 7 (`:359`) confirms that mr-gui has no live region.
- Fix: `SPEC_grid.md:163`'s last sentence becomes "A drop moves keyboard focus to the moved row's Move up arrow (its
  Move down when it is now the top row) and gives that arrow T-GR-57, as an arrow move does." Extend TRACE
  `grid_move_announcement` with "after a drop, focus is on the moved row's arrow and its description is T-GR-57".

**I-11. A funded cell whose wait counts seconds gets no state and shows "Funded" (a missing case).**
- Source: the parent's SP-2 keeps seconds waits ("When every relative lock counts seconds, `<WAIT>` is the built 'N
  days' text", `design/SPEC_screens_plan.md:74`). The architect's P1, on time-based older() waits for Build my own
  cards, is still open (`C/agent-reports/architect-screens-plan-rulings.md:29-31`, ledger G-193). UI §5.4 forbids the
  GUI's own block-to-time conversion.
- Spec `SPEC_grid.md:61`: "A member whose relative locks count seconds gives its coins no wait opening (SP-2: no N)."
  T-GR-25 (`:103`): "**Funded**: funded and none of the above." For such a wallet with no epoch date, GR-5.2 gives no
  reading line, GR-6 gives no ring and GR-5.5 gives no mark.
- Failure: a Build my own refuge with a time-based older() and no epoch axis is funded, and its heir's wait has
  passed. Its cell reads "Funded" (the key's "resting") and never Refresh soon or Open to heir, so the grid tells
  the holder the coins are resting when the heir can spend them.
- Fix: add to GR-5.4, after `:104`: "A funded cell whose coins have no opening height (every one sits in a wallet whose
  waits count seconds, with no epoch date) shows no tag, no rail mark and no ring arc. Its reading line is T-GR-26,
  and its hover card's state line is T-GR-88." Add the text row "T-GR-88 | hover, wait counted in time | Refugium
  Wallet cannot tell when these coins open: their wait counts time, not blocks. The wallet's screen shows mr's
  label. | author". Add TRACE `grid_seconds_wait_cell_has_no_state` (expected: no tag, T-GR-26, T-GR-88).

### Minor (one line each)

- M-1 "card" in GUI text: T-GR-61 ("plus your card", Brian's ruled text, `SPEC_grid.md:276`) and T-GR-84 ("by its card", `:299`) conflict with `C/status/mrgui-open-save-walk.md:18` ("no 'card' in GUI text"), and the spec does not flag the conflict. Note it in the WORDING_REVIEW list for Brian's wordsmithing pass (the ruled definition allows that, `:218`).
- M-2 The Empty tag outline is `line-muted` (`SPEC_grid.md:99`); UI §7 (`design/SPEC_ui_refugium_wallet.md:4156`) says "`control-edge` outline". Add the change to E-G2, or use `control-edge`.
- M-3 An empty wait cell draws the bezel and track (`SPEC_grid.md:111`). The synthesis says "An empty wait wallet shows only the numeral" (`C/agent-reports/grid-synthesis.md:30-31`), and RingAlign says "no coins, so no ring". Draw the face without the track, or cite the reason.
- M-4 The axis-row total chip scrolls with the track (`SPEC_grid.md:193`), so at 960 px it leaves the "top-right cell" that synthesis Q4 ruled (`C/status/design-pre-brainstorm-visual.md:179`). Make it sticky at the panel's right edge.
- M-5 GR-17 (`SPEC_grid.md:211`) names no variant, but the CHOSEN VariantHiddenRuled hover card and banner do ("0.02 in Variant 1, 6-month wait", ruling 3). Cite the parent's binding reason (`design/SPEC_screens_plan.md:64`: "named in Send's stays line (SP-10) only") instead of "the variants spec's".
- M-6 GR-8.3 does not give the definition card with More `role="dialog"` (ruled-boards Q9 "card is a dialog", `C/status/design-pre-brainstorm-visual.md:223`). Add it for the definitions build.
- M-7 The label card's pointer look (r3: "the card border turns ice", `C/agent-reports/grid-reorder.md:28`) is missing from GR-4 and GR-15.
- M-8 STOP-G5's recommendation (a) drops pass 1 Q14 (a)'s ruled grid banner cause (`C/status/screens-designer-qs.md:18`), and it also needs a UI §7 D-2 erratum, which GR-20 does not list.
- M-9 S-C (`C/status/plane-vocabulary-walk.md:114`) left the fixture "member" texts to this spec. GR-21 item 11 leaves them untouched without saying why; state that they are unreachable in the round (`design/SPEC_ui_refugium_wallet.md:417-419`: the round has no sidebar), or reword them.
- M-10 Nothing in the spec covers an heir reading the grid (memory product-goals-v1: holders AND heirs). Name it in GR-26 with an owner.
- M-11 The epoch taking deposits now is not marked on the grid (architect Q4 "current", `C/agent-reports/architect-plane-vocabulary.md:198-203`, never ruled). Add it to GR-26 as an open point.
- M-12 GR-21 does not list these product-adjacent choices: the cell hover shade `surface-active`, "selected" meaning the card is open, the hover card role `tooltip`, T-GR-03 not remembered, and the scroll position not remembered. List them with reasons.
- M-13 The claim at `SPEC_grid.md:163` that a description change on the focused arrow is spoken ("so a screen reader speaks it") is unverified; TRACE `grid_move_announcement` checks only the property. Add an Orca or AT-SPI check to the build.

### Nits

- N-1 T-GR-87's source is W-D9-1, but D9 is now excluded (NARROW PICK, `C/status/screens-designer-qs.md:48`); cite R4 frame 1, which carries the same hint.
- N-2 GR-5.2 does not say that the calendar page is neutral in every state (synthesis tension 3, `C/agent-reports/grid-synthesis.md:46-47`).
- N-3 T-GR-70 "Open <E>" does not say which refuge when several refuges have an open epoch; consider "Open <W>".

## Counts

Rows checked: 237 (independent ledger), plus the author ledger's extra rows (4, all correct) and the 11-19 NARROW PICK.
Grades over the 237 (counted by awk over the table): covered 142 / wrong 2 / weakened 13 / missing 7 / deferred 7 (5 by a ruling, 2 by a STOP) / out of scope or parent 50 / superseded, rejected or process 16.
Findings: Critical 0, Important 11 (I-1 to I-11), Minor 13, Nit 3. Model: Claude Opus 5.5 (claude-opus-5-5).

0 C / 11 I / 13 M / 3 N
