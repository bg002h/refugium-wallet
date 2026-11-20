**⚠ r1: 0C/18I/17M/5N**

# Review r1: design/SPEC_grid.md (whole spec at ed6bb3d)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Adversarial, independent. Read-only in
/scratch/cache/wt-rw-grid-spec (spec/grid, head ed6bb3d, base 38ad064). Scratch: /scratch/cache/grid-r1/.
Sources checked at their pins: parent design/SPEC_screens_plan.md@38ad064 (SP-2, SP-5..SP-8, SP-14 rows),
mr-codec@3815bb4e (guard.rs L50-62, L95-115; tip.rs L30-40, L340-360; eval.rs L955-1010), rw crates at 38ad064
(format.rs L110-165, amount.rs, theme.slint, round_screens.rs, screenshots.rs), DESIGN_RULES@3617b94 (rows
R1-R28, L156-L250), coordinator rulings (screens-designer-qs.md@6083f2c5f L49-62, design-pre-brainstorm-visual.md
@6083f2c5f L61-72, L185-193, L250-251, plane-vocabulary-walk.md@28f29cbb0 L88-93), the architect's
open-points report (R1, R3, R22, R23, R25, M17), the DS snapshot tokens.json, VariantA.dc.html, BIP-68 raw text
(curl'd to /scratch/cache/grid-r1/ext/bip68.txt).

Numbers recomputed (python, output in /scratch/cache/grid-r1/numbers.txt): 0.875 x 131 = 114.625; lead blocks
25,920; 52,560 x 600 s = 365 d; tau and k for P = 52,560 (131, 1) and 367,920 (18.714, 5, 93.57); the
grid_tick_labels_thin row (131->1, 65.5->2, 37.4->2, 18.7->5, 13.1->10, 1->50): all match; 644/131 = 4.92;
4.9 x 7 = 34.3 yr; 7 x 131 = 917; 13,140/52,560 = 0.25; wait_text day ranges 52,560 -> 328-402 and
8,760 -> 54-67 (floor at 540 s, ceil at 660 s: consistent with the parent's quoted form). Mismatches are
findings below (M-4 row gap, M-5 1440 px track).

Tags: [pre-existing] = text from the author round (92c1c40) or earlier; [fold 2a92bc1] / [fold ba79ee4] =
text written by fold 1 / fold 2 (both Claude Sonnet 5.5, claude-sonnet-5-5, medium).

## Findings: Important

### I-1 A date wallet with no epoch date (no-lock refuge, absolute time-lock axis) has no x, no reading line, no rule line and a broken hover text [pre-existing]
Location: GR-5.1 (SPEC_grid.md:99), GR-5.2 (:102), GR-4.3 (:93), GR-8.4 (:137), GR-18 <DELTA> (:234).
Parent SP-2 (parent L77): "A wallet with no such part [relative lock] is a **date wallet**" and "A label with no
`from height` part has **no epoch date**"; the parent knows the case (T-RC-06 "picker row, neither", SP-8 item 1
"a wallet with neither"). mr supports absolute time locks (MIN_DELTA_SECONDS, guard.rs@3815bb4e:L61-62) and the spec
itself names a no-lock refuge (T-GR-12). For such a cell:
- ideal x: "its epoch date's x (date cells)" has no epoch date; F is none (GR-2 gives no opening height), so none of
  the three branches applies;
- reading line: T-GR-15 needs "F after the tip", T-GR-96 needs a <HEIGHT>; none exists;
- rule line: a time-axis refuge "with an epoch axis reads T-GR-11", whose <DELTA> is `wait_text(H(e+1) - H(e))`
  with no H;
- hover: an empty one gets T-GR-33 "Coins sent here open to your heirs at <EPOCH WHEN>." with no EPOCH WHEN (a
  wrong or empty sentence); a funded one is "Funded, date path" with no path; GR-5.4's no-opening rule covers only
  "a wallet whose waits count seconds", not this one.
Failure: a Sonnet builder either panics on a missing height, draws the cell at x = 0, or prints "open to your heirs
at ." on a refuge whose heirs may never get a time path.
Fix (replace GR-5.4's last paragraph and add to GR-5.1, GR-4.3): "A cell has **no opening** when no coin of it
has an opening height and, empty, its wallet has no epoch date and no N: a no-lock refuge, a time-lock epoch axis,
or waits that count seconds only. Such a cell's ideal x is the previous drawn cell's ideal x plus one cell pitch
(for the row's first cell, the window's left edge plus 0.875 of a pitch), shows no tag, no rail mark, no ring arc
and no leader; its reading line is T-GR-26; its hover state line is T-GR-88 when funded, T-WS-10 when empty. The
rule line of a refuge whose epoch axis is a time lock reads the new T-GR-99 "Opens on dates mr counts in time,
not blocks. Open a wallet to see mr's label."; a refuge with no lock keeps T-GR-12." (T-GR-99 row: "label rule
line, time-lock axis | Opens on dates mr counts in time, not blocks. Open a wallet to see mr's label. | author".)

### I-2 An empty wait cell that has an epoch date has no ideal x [pre-existing]
Location: GR-5.1 (:99): "Its ideal x ... is its epoch date's x (date cells), else its F's x, else, for an empty
wait cell with no epoch date, the x of tip + N." An empty wait cell WITH an epoch date is not a date cell, has no
F, and is not "with no epoch date". Every Rainy-day row (the fixture's wait refuge with dates) has such cells (the
X + 1 cell always). Builder must choose between H and tip + N (and the two differ on the screen by up to a delta).
Fix: "else, for an empty wait cell, its epoch date's x when its wallet has one, else the x of tip + N."

### I-3 Epoch-order placement pushes a due wait cell into the future; TRACE `grid_window_shows_due_wait_cell` cannot pass [fold 2a92bc1 for the row; rule pre-existing] DESIGN
Location: GR-5.1 (:99) "Cells are placed in epoch order, each at the larger of its ideal x minus 62 px and the
previous cell's right edge plus 8 px"; GR-3.3 (:76) "a due wait cell is never left of the window"; TRACE :426.
Scenario (the row's own data): Rainy-day, N 52,560, H(I) = tip + 105,120, Epoch I coins confirmed at
tip - 105,120, so F(I) = tip - 52,560 (due). Its Epoch 0 cell is empty with H(0) = H(I) - delta > tip (any delta
below 105,120), lies right of the window edge, so it is drawn, and its ideal x is H(0) or tip + N (I-2), both
right of the today line. Epoch I is placed after it: its left edge is at least that cell's right edge + 8 px, so
it sits right of the today line, while the row expects "drawn inside the panel, left of the today line". The holder
sees an Open-to-heir cell in the future zone with a long leader back to its X in the past zone.
Options (product choice): (a) place a row's cells in order of ideal x (time order), not epoch order, so the
due cell sits at its F; numerals then may run out of order along a row; (b) keep epoch order and put every cell
that has an epoch date at its epoch date (F drives only the rail mark, leader, ring and tag), so rows stay
monotone; a due wait cell then sits at its date with its X at F; (c) keep the rule and change the TRACE row to
expect "right of Epoch 0's cell, its leader to an amber X left of the today line".
Fix text for (b), the one that keeps the board's epoch rows: GR-5.1 "Its ideal x is its epoch date's x when its
wallet (k, e) has an epoch date, else its F's x, else the x of tip + N." and TRACE :426 expected "the Epoch I cell
sits at H(I)'s x, its amber X at F = tip - 52,560 inside the panel left of the today line, joined by its leader".

### I-4 A funded cell with no F (only unconfirmed wait coins, or seconds-only waits) has no x, no rail-mark x, no ring rule, no window or sort rule [pre-existing; window part fold 2a92bc1]
Location: GR-5.1 ideal x (:99), GR-5.5 "at F's x" (:115), GR-6 (:119-121), GR-3.3 (:76), GR-9.1 (:150).
Cases: (i) a wait wallet with no epoch date holding only unconfirmed coins (T-GR-19): tag Funded (GR-5.4), whose
rail mark is "a 10 px ice-300 dot" "at F's x", and F is none; its ideal x has no branch; GR-6 says nothing (empty
-> no arc, due -> no arc, this neither). (ii) seconds-only coins: GR-5.4 gives no mark and no arc, but ideal x and
GR-3.3's window start ("a funded cell with no F, holding only unconfirmed wait coins, counts as the tip" names
only case (i)) and GR-9.1's Soonest to open ("each refuge's smallest F over its funded cells"; "a refuge with no
coins last") have no rule.
Fix: GR-5.1 add "A funded cell with no F takes the x of tip + N when it holds only unconfirmed wait coins, else
the rule of I-1."; GR-5.5 add "A funded cell with no F draws no rail mark and no leader."; GR-6 add "A wait cell
with only unconfirmed coins draws the full arc (its wait has not started) in `ice-300`." ; GR-3.3 replace the
parenthesis by "(a funded cell with no F counts as the tip)"; GR-9.1 Soonest to open add "a refuge whose funded
cells have no F sorts after every refuge with one and before the refuges with no coins".

### I-5 The date cell's reading line has no rule for an empty cell, and <ABOUT WHEN>'s height is unbound [pre-existing; T-GR-15 form fold 2a92bc1]
Location: GR-5.2 (:102) "A date cell: T-GR-15 (F after the tip; T-GR-96 when no date is known) or T-GR-16
(due)"; GR-2 (:66) "An empty cell has none [F]"; GR-18 <ABOUT WHEN> "for a height H".
Failure: every empty date cell (the X + 1 cell of every date row, every empty epoch) has no F, so its reading
line is undecided (H's date, nothing, or "open to your heirs now" for an empty open epoch?). Separately, with a
variant whose wait opens before the epoch date (GR-17.2), a builder that binds <ABOUT WHEN> to the epoch date H
shows a later month than the first coins open.
Fix: "A date cell's **reading height** D is F when it is funded, else its epoch date H. T-GR-15 when D is after
the tip, with <ABOUT WHEN> taken at D; T-GR-16 when D is at or before the tip; T-GR-96 (<HEIGHT> = D) when no date
is known." T-GR-95 keeps H (the wallet's epoch date).

### I-6 The dashed dot ignores the epoch date: it can show a later opening than a deposit made now really has [pre-existing]
Location: GR-5.5 (:115) "the dashed dot ... at tip + N on a wait refuge's row for wallet (k, d(k)) when that cell
is empty: where a deposit made now would open by its wait"; key T-GR-81 (:315) "a dashed dot shows where a deposit
made now would open".
By GR-2 a coin in a wallet with epoch date H opens at min(conf + N, H). For Rainy-day (N 52,560), H(d) lies in
[tip + 25,920, tip + 25,920 + delta) (d is the first epoch at least the lead ahead, eval.rs@3815bb4e:L963-1005), so
with a yearly delta H(d) < tip + N about half the time. The dot then stands up to 26,640 blocks (about half a year)
later than the deposit really opens to heirs, and the key tells the holder that is where it opens: a wrong wait,
in the unsafe direction (heirs can spend earlier than shown).
Fix: GR-5.5 "... at min(tip + N, H(d(k))) when wallet (k, d(k)) has an epoch date, else at tip + N: where a
deposit made now would open." (and the same height wherever I-2's fix uses tip + N for an empty d(k) cell).

### I-7 Placeholders bound to the wrong sum: T-GR-43's <AMOUNT>, T-GR-32's <UNCONFIRMED>, the banner's <AMOUNT>/<COUNT> [pre-existing]
Location: GR-18 (:234) binds <AMOUNT> only as "`sbtc` forms"; T-GR-31 and T-GR-43 sit in the same card with two
different meanings; T-GR-32 uses the parent's <UNCONFIRMED>, which SP-2 (parent L79) defines as "the sum of wallet
(k, e)'s counted outputs with 0 [confirmations]", the Main wallet only, while GR-8.4 appends T-GR-32 "when the cell
has unconfirmed coins" (variants included); GR-12.2 T-GR-67/68/69 never say which coins <AMOUNT> sums, and GR-12.3
lets the banner return after a Dismiss.
Failures: (a) a builder binding <AMOUNT> once per card prints "0.50000000 sBTC of it is in variant wallets" with
the cell total; (b) a cell whose only unconfirmed coins are in a variant reads ", of which 0.00000000 sBTC is not
confirmed yet"; (c) after Dismiss and one new arrived coin, the body can sum all arrived coins, the dismissed ones
included, while Dismiss's own rule says only the new coin is news; (d) <COUNT> "wallets" can count a variant and
its Main wallet as two, naming one <W>.
Fix (GR-18, add): "<AMOUNT> in T-GR-31 and T-GR-56: the cell's amount. <AMOUNT> in T-GR-43: the sum of the cell's
variant wallets' counted outputs. <UNCONFIRMED> in T-GR-32: the sum of the cell's counted outputs (every wallet of
the cell) with 0 confirmations. In T-GR-67, T-GR-68 and T-GR-69, <AMOUNT> is the sum of the arrived coins not in the
dismissed set, <COUNT> the number of cells (k, e) holding one, a variant's coins counting with their cell, and
<HEIGHT> the newest such confirmed coin's confirmation height."

### I-8 TRACE `grid_cell_tags_by_first_coins` expects Funded where SP-2 gives Move soon [pre-existing]
Location: :434 "o = 1, d = 3: Family vault (0) funded Open to heir; (1) funded Move soon; (2) funded Funded".
SP-2 (parent L71): "**inside the lead** when o <= e < d". With o = 1, d = 3, epoch 2 is inside the lead, so a funded
date cell there is Move soon (GR-5.4 :110), not Funded. The row cannot pass against the spec's own rule.
Fix: "o = 1, d = 2: Family vault (0) funded Open to heir; (1) funded Move soon; (2) funded Funded (takes deposits);
(3) empty Empty".

### I-9 TRACE fixture underdetermined: Rainy-day's delta, the o/d per row and the epoch anchors are missing [fold 2a92bc1, ba79ee4]
Location: GR-23 fixture (:420) gives Family vault delta 52,560, Long horizon 105,120, Rainy-day "wait N 52,560 with
epoch dates" and no delta; "o and d fakes per row" while most rows state none.
Consequences: P = min over all three deltas (GR-3.4) is unknown, so `grid_tick_every_52560_blocks` ("ticks ... 131
px apart") holds only if Rainy-day's delta is at least 52,560; `grid_ring_follows_date_path` (:439) expects Move soon
at H = tip + 20,000 (needs o <= 2 < d) and Funded at H = tip + 40,000 (needs d <= 2): no single (o, d) gives both,
and the row names none (mr's real d at H = tip + 40,000 is 2); `grid_window_starts_at_oldest_funded_epoch` (:424)
"no epoch 0 cell is drawn" depends on the refuges' anchors (whose epoch 1 is earliest), which are not given.
Fix (GR-23 fixture line): "Rainy-day refuge (wait N 52,560, epoch dates every 52,560 blocks, H(0) = tip + 10,000).
Anchors: Family vault H(0) = tip - 20,000, Long horizon H(0) = tip - 40,000. o and d are mr's values for these
anchors at the tip unless a row states its own." and in :439 "... the tag Move soon (o = 2, d = 3); with H = tip +
40,000 (o = 2, d = 2) the arc is ice-300 and the tag Funded". (Re-derive :424 and :429 against these anchors when
transcribing.)

### I-10 The today line, "Today" and the past zone when the tip lies left of the window [pre-existing]
Location: GR-3.3 (:76) left edge = smallest F - 0.875 pitch; GR-3.4 (:77) "The today line is 2 px `ice-300` at the
tip's x"; GR-3.5 "at the today line T-GR-07 with T-GR-08".
Scenario: every funded cell opens more than 0.875 pitch ahead (common: a two-year refuge funded in its deposit epoch
1.9 years out; any Refugium funded only in d(k) epochs more than 0.875 delta ahead). The left edge then lies after
the tip: the today line, "Today", the tip label and the past zone have no place on the track. The spec does not
say whether to omit them, pin them at the edge, or extend the window.
Fix (GR-3.3, add): "When the tip lies left of the window's left edge, the today line, T-GR-07, T-GR-08 and the past
zone are not drawn, and the axis row's first label is the first labelled tick right of the edge; T-GR-02 still
names the start." (DESIGN alternative for Brian: start the window at min(tip, smallest F) - 0.875 pitch so that
today always shows; that changes plane walk Q4's ruled start, so it needs his ruling.)

### I-11 Colour, radius and spacing names do not resolve in the code, and two of them go against ruled rows [pre-existing]
Location: throughout (e.g. :74 `surface-200`, `radius-3xl`, `space-6`; :82 `ink-caption`; :106 `line-focus`,
`surface-active`, `surface-selected`; :112 `on-ice`).
theme.slint@38ad064 has none of `surface-100/200/300/active/selected`, `line-focus`, `line-muted`, `line-strong`,
`ink`, `ink-caption`, `amber-500`, `amber-surface`, `ice-100..500`, `on-ice`, no radius or spacing tokens (checked
by grep). They are the DS snapshot's names (/scratch/cache/design-system-snapshot-2026-11-17/project/tokens.json,
outside every repo), and the ruled design rules say: R1 "Keep the names" (theme.slint's), R3 "Keep one caption
colour #8FA8C8" (so `ink-caption` #9FB6D3 is not adopted), R22 "No DS spacing scale ... spacing tokens wait" (so
`space-6`, `space-1` have no value), R25 keep the ice focus ring with the inner ground ring on frost buttons (GR-5.3
says `line-focus`). A Sonnet builder has no table from these names to theme.slint and must guess, or adopt
#9FB6D3 against R3.
Fix (GR-3.8, add a table): "Names in this spec map to theme.slint (R1): surface-100 = panel-deep #081121;
surface-200 = panel #0B1628; surface-300 = card #0D1A30; surface-active = nav-active #102442; surface-selected =
panel-raised #12284A; line = line #16294A; line-strong = line-soft #1C3354; line-muted = empty-bar #2A3E5E;
line-focus = ice-300 = ice #7CC4FF; ink = text #E8F3FF; ink-caption = caption #8FA8C8 (R3); ice-100 = frost
#CFE9FF; ice-200 = ice-light #9DD3FF; ice-500 = ice-deep #3D8BFF; on-ice = on-frost #05213F; amber-500 = amber
#F2B35B; amber-surface = amber-ground #1E1608; amber-100 = amber-soft #E9CFA8; amber-200 = amber-pale #FFD9A0;
amber-line, on-amber, glow-selected, control-edge, caption as named. Radii (R23): radius-md 10, radius-lg 12,
radius-xl 14, radius-3xl 18, radius-pill 999. Spacing (R22: board gaps, no tokens): space-1 = 4 px, space-6 =
22 px. Focus ring: R25 (2 px `ice` at 2 px offset, the inner `ground` ring on frost buttons only)." (Hex values
copied from theme.slint@38ad064 L19-67 and tokens.json; R3 replaces ink-caption by caption.)

### I-12 The footer's epoch cells have no width [pre-existing]
Location: GR-13.1 (:189) "one equal-width cell per epoch index e drawn in any row, not aligned to the time line
... The footer scrolls sideways with the track". Equal to what? With 2 drawn epochs or 30, and a track of 644 px
or 6,000 px, a builder must choose (track width / count, a fixed width, the cell width).
Fix: "each 131 px wide (one cell pitch), from the track's left edge, left to right in epoch order; the scroll
width of the track, the axis row and the footer is the larger of the track's extent (GR-3.6) and the footer's
cells' total."

### I-13 A read that ends during a drag, an open menu or an open card, or ends without amounts while focus is in the grid [pre-existing]
Location: GR-10.5 (:166) covers only a focused cell that is no longer drawn ("passes focus to the order button");
GR-9.6, GR-9.3, GR-8.1 do not say what a read does to a held drag, an open menu or a card; SP-6 (parent L105)
removes the whole grid when a read has no amounts ("Nothing else is drawn in the panel"), order button included.
Failures: under Soonest to open or Largest balance, a read that lands mid-drag reorders the rows under the held
ghost (the drop gap then names a different neighbour); a read without amounts leaves focus on a destroyed element.
Fix (GR-10.5, add): "A read that ends while a row is held cancels the drag (the row goes back, as Esc) and closes
the menu and any card; the new values then show. A read that ends without amounts while focus is in the grid
panel moves focus to Recheck balance (T-RB-01)."

### I-14 After the right-edge marker scrolls, focus has nowhere to stay [fold 2a92bc1]
Location: GR-3.7 (:84) "Click, Space or Enter scrolls the track so that the most urgent hidden cell shows whole";
"not drawn when the row has no hidden cell". When that cell was the row's only hidden cell, the marker disappears
under the focus; the spec does not say where focus goes.
Fix: "... shows whole, and moves keyboard focus to that cell (its hover card opens as on any focus, GR-8.1)."

### I-15 Pointer card and focus card at once [pre-existing]
Location: GR-8.1 (:130) opens a card "while the pointer is on the cell and while the cell has keyboard focus"
and "At most one card shows". With focus on cell A and the pointer resting on cell B, which card shows is
undecided (and which cell takes the selected look, GR-5.3).
Fix: "When the pointer and the focus are on different cells, the card of the latest of the two events shows: a
pointer entering a cell shows that cell's card; a focus change shows the focused cell's card. Only the cell whose
card shows takes the selected look."

### I-16 One refuge: the menu's other openers and GR-10.5's fallback target are undefined [fold 2a92bc1]
Location: GR-9.9 (:158) removes the order button, the strip and two key lines; GR-9.3 right-click "anywhere in the
first column" and GR-10.2 Shift+F10 still open the menu; GR-10.5 "a cell no longer drawn passes focus to the order
button", which K = 1 does not draw.
Fix (GR-9.9, add): "With K = 1 no right-click or key opens the order menu, and GR-10.5's fallback is the row's
first drawn cell."

### I-17 A move under Creation order: does it start from the rows shown or from the stored Your order? [pre-existing]
Location: GR-9.7 (:156) covers "a computed order"; GR-9.1 calls the computed orders those recomputed at every read
(Soonest to open, Largest balance). A move under Creation order, with an older Your order stored, can be applied to
the stored Your order (the rows jump to an unrelated order) or to the rows shown.
Fix: "A move while Creation order, Soonest to open or Largest balance is active ... the active order becomes Your
order, which becomes the order shown with the move applied." (r3 Q4, dpbv L188, "starting from the sorted order",
is the same rule.)

### I-18 grid-settings: the bytes are undecided [pre-existing]
Location: GR-21 item 6 (:397). "keyed by SHA-256 of "refugium-grid" and its set id" (concatenation? set id as text
or bytes?), "the active order (one byte)" (which value is which order?), the file layout (JSON? binary?), and a
file that does not parse. A second build or a migration must read what the first wrote.
Fix: "grid-settings is UTF-8 JSON: {"v":1,"refugia":{"<hex key>":{"order":"creation|yours|soonest|largest",
"yours":[k,...],"dismissed":["<hex>",...]}}}; key = SHA-256("refugium-grid\n" || the set id as mr prints it),
lowercase hex; a dismissed entry = SHA-256(the set id as mr prints it || "\n" || txid hex || ":" || vout decimal). A file that does not
parse is treated as absent and is replaced at the next write."

## Findings: Minor (one line each)

- M-1 [pre-existing, parent rule L125] GR-2 Due (L <= 0) is one block late on the wait path: BIP-68 (raw text, bip68.txt L155, L166) makes a CSV-N input valid in a block of height >= coin height + N, so the next block (tip + 1) can spend when L <= 1; the date path (nLockTime H, final in a block above H) is right at L <= 0. Fix: "Due: L at most 0 on the date path, at most 1 on the wait path" (or define a wait coin's opening height as (blocks - c + 1) + N - 1 in the parent). Fails closed by one block only.
- M-2 [pre-existing] At L = 0 on the date path mr's o still counts e as unopened (eval.rs: e with D >= tip + 0 is unopened), so the cell is Open to heir by "first coins due" while GR-8.4's two Open-to-heir state lines are "epoch e open" and "wait coins due": neither fits; the banner and footer also skip it for that block. Fix: "Open to heir, first coins due on the date path: T-GR-39 then T-GR-40."
- M-3 [fold ba79ee4] P unclamped: above P = 5,062,765 blocks (delta about 96 years) no k reaches 68 px, k = 50 labels overlap and tick marks fall under 1 px apart; with the guard overridden and P of a few blocks the track passes f32's exact-integer range (16.7 M px). Two unusual conditions each; fix: "with k = 50 still under 68 px, label only ticks at least 68 px from the last label; tick marks are not drawn closer than 2 px".
- M-4 [fold ba79ee4] GR-17.3 "the row's 12 px under the cell (GR-4.1) holds the lower one": rail 7 + hang 20 + cell 190 = 217 of a 222 px row leaves 5 px, so the 10 px stack line overflows 5 px into the next row. Fix: "a row with a cell carrying two stack lines is 5 px taller (227 px, or its tallest cell plus 37 px)".
- M-5 [fold ba79ee4] GR-14.4 "7.6 at 1440 px (996 px / 131 px)": from the stated 960 -> 884 px column and the 88 px rail, 1440 gives 1036 px of track (7.9 epochs); 996 is not derivable from the spec. State the column rule or the figure.
- M-6 [pre-existing] T-GR-56 with no tag reads "<R>, Epoch 3: , 0.1 sBTC", and <TAG>'s definition covers only d(k) refused, not the seconds or no-opening cell (I-1). Fix: "with no tag, T-GR-56 reads <R>, <EPOCH A11Y>: <AMOUNT>".
- M-7 [fold 2a92bc1] T-GR-80 "amber when nearly empty" is wrong for any wait of 25,920 blocks or less (amber from full) and for a date-path ring clamped full; fix: "amber when it opens within 25,920 blocks (mr's 180-day lead)".
- M-8 [pre-existing] T-GR-33 and T-GR-35 on an empty cell of an open epoch print "open to your heirs at block 1,250,000, reached": the coins would be open at once. Fix: an empty cell of an open epoch shows, in place of T-GR-33 or T-GR-34 + T-GR-35, the new line "This wallet holds no coins. Coins sent here are open to your heirs at once." (T-GR-40's words).
- M-9 [pre-existing] An amount of 14 or more characters (10,000 sBTC and up) is 117.6 px at 14 px Plex Mono, over the 112 px inside a cell, and "the value never breaks"; the spec does not say clip, shrink or widen. Fix: "a value wider than the cell widens that cell (the placement rule uses its real width)". Rare on signet.
- M-10 [pre-existing] GR-6 N "of the wallet that holds the first coins": two wallets of the cell tied at F with different N leave N undecided; fix "the smallest N among them".
- M-11 [pre-existing] o(k) refused with d(k) Ok leaves cell kinds undefined (GR-5.4 handles d(k) refused only; the label card handles both). Practically unreachable (a lead-0 refusal implies the lead-180 one); fix: "with o(k) refused, cells follow the d(k)-refused rule".
- M-12 [fold 2a92bc1] GR-10.6 back from wallet (k, e) when that cell is no longer drawn (the holder emptied the last funded epoch, X dropped below e - 1): undecided; fix "focus goes to the row's last drawn cell".
- M-13 [pre-existing] No TRACE row pins GR-5.1 placement and leaders, GR-5.5 rail marks (the dashed dot of I-6), GR-5.2 bar heights, T-GR-69, GR-8.2's horizontal shift, or T-GR-05's hide; placement decides every cell's x.
- M-14 [pre-existing] d(k) refused and a seconds-only cell together: hover state line T-GR-42 or T-GR-88 undecided; fix "T-GR-42 wins".
- M-15 [pre-existing] A press-and-drag that starts on a cell (track pan, GR-14.2, or a click?) or on an arrow (row drag, GR-9.6, or arrow press?) is undecided; fix "a press on a cell or arrow that moves more than 4 px pans the track (cell) or drags the row (arrow) and does not activate it".
- M-16 [fold 2a92bc1] "ring, the rail mark and the tag agree" (GR-6, STOP-G8) holds only when the refuge's header has a height kind alone; with a time kind as well, mr's d (eval.rs L976-1003) can come from the time deadline while the ring uses heights. Say so, or derive the date-path amber from the tag.
- M-17 [fold 2a92bc1] TRACE `grid_esc_from_wallet_focuses_its_cell` last clause "a wallet opened after T-GR-03 was pressed: back, its earlier epochs are shown" holds only when that wallet's cell is among the earlier epochs (GR-3.3: the choice is not remembered); say "a wallet among the earlier epochs".

## Findings: Nit (one line each)

- N-1 [pre-existing] GR-22 "`git grep -i grid -- crates` finds only ... create_round_behaviour.rs:1159": it also finds crates/refugium-view/tests/create_menu.rs:2675 and :2724 (unrelated, a comment and a message).
- N-2 [fold ba79ee4] "99+" is unreachable: VariantA's note says a cell has 1 to 32 wallets; harmless.
- N-3 [fold 2a92bc1] T-GR-96 ("no tip") cannot show under a read with amounts (the read always carries `blocks` and `mediantime`, SP-7); harmless.
- N-4 [pre-existing] GR-8.4's T-WS-08 branch on the wait path is dead: every coin in a wallet with epoch date H opens at or before H (GR-2), so H < F needs first coins in a dateless variant.
- N-5 [fold ba79ee4] GR-21 item 20's "its count includes the main wallet, so its card count is min(n, 2)" holds only when the Main wallet holds coins; with an empty Main wallet VariantA would draw one card fewer. The decision itself (count = variants holding coins, cards = min(n, 2)) is sound for v1.

## Fold-2 author decisions graded (GR-21 items 19-20, T-GR-94)

- P has no clamp: sound for every delta mr hands out without an override (16,384 .. ~5 M blocks); edges in M-3.
- Ticks every 52,560 blocks, labels thinning by k in {1, 2, 5, 10, 20, 50} with k x tau >= 68: sound; recomputed; the 52 px "+100 yr" width is right at 12 px x 0.6 em (50.4); edge in M-3.
- Chip count = variant wallets holding coins, one or two stack cards: sound (N-5 on its rationale); geometry gap M-4.
- "99+" above 99: harmless, unreachable (N-2).
- T-GR-94's two added sentences: correct and decided.

## Mandatory check 1: case table (decided output quoted, or the finding)

| rule | case | decided output |
|---|---|---|
| GR-3.1/3.2 | no read with amounts | "Nothing else is drawn in the panel" (SP-6) |
| GR-3.2 | no funded cell | T-GR-04; left edge tip - 114.6 px (TRACE :425) |
| GR-3.3 | earlier epochs hidden, count 1 / many | T-GR-27 / T-GR-03, then T-GR-05 |
| GR-3.3 | all funded F > tip + 0.875 P | undecided today line: I-10 |
| GR-3.3 | funded cell with no F (seconds) | undecided: I-4 |
| GR-3.4 | P tiny / huge | decided; edges M-3 |
| GR-3.4 | no refuge with a delta | P = 52,560 |
| GR-3.6 | d none / refused | counts as 0 |
| GR-3.7 | hidden cells empty / funded / soon / open / no tag | four looks, no-tag -> Funded; focus after press: I-14 |
| GR-4.3 | date / wait / no lock / refused / time-lock axis | T-GR-11 / T-DB-05,06 / T-GR-12 / T-GR-13 / undecided: I-1 |
| GR-5.1 | date cell / funded wait / empty wait no date | H / F / tip + N |
| GR-5.1 | empty wait cell with a date; funded no F; no-date date cell | undecided: I-2, I-4, I-1 |
| GR-5.1 | later epoch with earlier F | pushed right (I-3) |
| GR-5.2 | date cell funded / due / empty | T-GR-15 / T-GR-16 / undecided: I-5 |
| GR-5.2 | wait cell soon-later / due / unconfirmed / empty | T-GR-17 / T-GR-18 / T-GR-19 / T-GR-20 |
| GR-5.4 | tags, d refused, d none, seconds | decided (o refused M-11) |
| GR-5.5 | dashed dot with an epoch date | wrong height: I-6 |
| GR-6 | empty / due / soon / date path / no N | no arc / no arc / amber / L = H - blocks / no arc; unconfirmed-only: I-4 |
| GR-8.1 | pointer and focus on two cells | undecided: I-15 |
| GR-8.4 | each state; variants; amounts | decided except bindings (I-7), L = 0 date (M-2), refused + seconds (M-14) |
| GR-9 | K = 1 | controls gone; menu and fallback undecided: I-16 |
| GR-9.7 | move under computed / Creation order | decided / undecided: I-17 |
| GR-10.5 | read in flight: drag, menu, card, no amounts | undecided: I-13 |
| GR-12 | arrived confirmed / unconfirmed / dismissed / spent | decided; amounts after Dismiss: I-7 |
| GR-13.1 | footer epoch cells | width undecided: I-12 |
| GR-17 | variants 0 / 1 / 2 / 5 / 99+ | none / chip 1 + 1 card / 2 cards / 2 cards / "99+" |

## Mandatory check 3: TRACE rows

- Not passable against the spec: `grid_window_shows_due_wait_cell` (I-3), `grid_cell_tags_by_first_coins` (I-8).
- Not derivable without unstated fixture data: `grid_tick_every_52560_blocks`, `grid_ring_follows_date_path`, `grid_window_starts_at_oldest_funded_epoch` (I-9); `grid_esc_from_wallet_focuses_its_cell` last clause (M-17).
- Derivable and recomputed: `grid_no_funded_cell_subtitle`, `grid_rows_draw_to_one_epoch_past`, `grid_scale_per_shortest_delta`, `grid_tick_labels_thin`, `grid_ring_drains_from_twelve`, `grid_variant_coins_lead_the_cell`, `grid_variant_marks_geometry`, `grid_new_refuge_joins_end`, `grid_banner_*`, `grid_footer_totals`, the order and focus rows.
- Rows that pin text only (no rule): `grid_rule_line_texts`, `grid_banner_open_button`, `grid_variant_explainer_cites_boards` (a source-comment check Brian asked for), `grid_hover_card_texts` (text order).
- Rules with no row: M-13.

## Mandatory check 4: cites relied on

All resolved at their pins and say what the spec claims, except: GR-3.4's guard cite L58-59 is the MIN_DELTA_BLOCKS
constant (right fact; the override itself is elsewhere); DR R1/R3/R22/R25 contradict the token use (I-11); GR-22's
grep claim (N-1). Parent SP-2 kinds (L71) contradict TRACE :434 (I-8). BIP-68 (M-1) checked in its raw text.

## Design concern outside the question (ungraded)

- The window starts at the oldest coin's opening, so one old due wait coin can put the whole visible track in the past zone at the default scroll; the ruling (plane walk Q4) chose this, and the marker only signals the right side.

Origin of findings: fold 2a92bc1 (Sonnet 5.5): I-3 (row), I-4 (part), I-5 (part), I-9 (part), I-14, I-16, M-7,
M-12, M-16, M-17, N-3; fold ba79ee4 (Sonnet 5.5): I-9 (part), M-3, M-4, M-5, N-2, N-5; the rest pre-existing.

0 C / 18 I / 17 M / 5 N
