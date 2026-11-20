**⚠ r2: 0C/2I/9M/0N**

# Review r2: design/SPEC_grid.md, `git diff 879a100..961a730` (head 961a730)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-19. Read-only in /scratch/cache/wt-rw-grid-spec.
Folds reviewed: fold 3 b66fa64 and fold 4 1338de3, both Claude Sonnet 5.5 (claude-sonnet-5-5), medium.
Of this round's 2I/9M, 2I + 8M come from fold 3 (one of the 8 is pre-existing text it left in place) and
part of I-A (the guideline "no change") from fold 4; M3 mixes both.
Checked: spec-gate-grid on 961a730 PASS (148 cites, 44 quote rows, 96 texts, 52 TRACE rows, 13 STOPs, 7 errata);
the same gate on a scratch copy carrying my T-GR-88 fix text below: PASS (same counts; copy outside the worktree, removed).
theme.slint@38ad064 L15-67 hex values against the GR-3.8 table: all match; R22 (space-6 = 22, space-1 = 4) and R23
(DS radius values) match; every backticked colour/radius/space name in the spec resolves through the table.
mr export.rs@3815bb4e L940 (`from height`), L952 (`from <date>`, LockKind::Time), L964 ("any time") read for I-A.
Arithmetic recomputed: grid_window rows (0.875 x 52,560 = 45,990; tip + 32,560 - 45,990 = tip - 13,430; H(3) = tip + 137,680,
edge tip + 91,690; hidden indices 0, 1, 2), ring row (20,000 / 52,560; o = 2, d = 3 gives Move soon, d = 2 gives Funded),
o = 1, d = 2 row: all hold.

## r1 Important status
- I-1 NOT CLOSED: see I-A (the time-lock axis is undefined) and I-B (T-GR-88 is a false sentence for a no-lock cell).
- I-2 CLOSED. I-3 CLOSED (STOP-G12 as ruled; TRACE re-derived: F = min(tip - 52,560, tip + 105,120) = tip - 52,560, edge tip - 98,550, X inside the panel).
- I-4 CLOSED (see M1). I-5 CLOSED. I-6 CLOSED (see M3, M4). I-7 CLOSED. I-8 CLOSED. I-9 CLOSED.
- I-10 CLOSED. I-11 CLOSED. I-12 CLOSED. I-13 CLOSED (see M5). I-14 CLOSED. I-15 CLOSED (see M7).
- I-16 CLOSED. I-17 CLOSED. I-18 CLOSED (see M6).
- REGRESSED: none.

## Important

### I-A "Time-lock epoch axis" has no detection rule, and the ruled time-format guideline is not met for it [fold 3 text from r1 I-1; fold 4 "no change"]
Location: GR-4.3 (SPEC_grid.md:97) "one whose epoch axis is a time lock reads T-GR-99"; GR-5.4 (:118) "a time-lock epoch axis";
T-GR-99 (:337); fold-4 report item 3 ("T-GR-99 is time-lock axis text without a month ... No change").
Failure 1 (implementer must choose): neither the spec nor the parent SP-2 defines "epoch axis" or "time lock" for a
refuge. SP-2 gives only "epoch date = smallest `from height H`" and "no `from height` part = no epoch date". A no-lock
refuge (label "any time", export.rs L964) and an absolute-time refuge (label part `from <YYYY-MM-DD>`, LockKind::Time,
export.rs L952) both read "no epoch date, no N" to a builder, so the T-GR-12 / T-GR-99 choice, and the refuge-level
verdict (which wallet's label decides: (k, 0), (k, d(k)), any?), are guesses. A wrong guess prints T-GR-12 "No path waits
for a time" on a refuge whose heirs open on a date, or T-GR-99 on a refuge with no lock.
Failure 2 (ruling): Brian's guideline (screens-designer-qs.md:70-71) says a calendar-timed lock reports "the exact
date". For this very case mr prints the exact date in the label (`from 2036-02-21`), and the GUI already reads a date out
of mr's text for <ABOUT WHEN>. The spec instead shows "not known" (T-GR-26), T-GR-88 and T-GR-99 "Open a wallet to see mr's
label": the opposite of the guideline, and fold 4 recorded "no change" without covering it.
Fix (needs Brian: new STOP-G14, since the cell text is a product point). Proposed wording to put to him:
(a) GR-2, add: "A wallet has a **time-lock epoch date** when its receive label has a part `from <YYYY-MM-DD>` (mr's
`LockKind::Time`, mr:crates/mr-codec/src/export.rs@3815bb4e:L952) and no `from height` part; a refuge's epoch axis is a
time lock when wallet (k, 0)'s label has one; a refuge with no lock is one whose wallet (k, 0)'s label is "any time"."
(b) either keep T-GR-99 and say in GR-25 that exact calendar dates are deferred because the GUI has no x for a date,
or (Brian's guideline) give each such cell the reading line "opens <YYYY-MM-DD>" (the date as mr printed it) and place it
by parsing that date against the tip (a conversion UI §5.4 forbids, hence the STOP).
Until ruled, add the (a) text and state in GR-25 "STOP-G14 OPEN: calendar-timed epoch axes show no date".

### I-B T-GR-88 is a false sentence for a funded cell of a no-lock refuge [fold 3, text verbatim from r1 I-1]
Location: GR-5.4 (:118), GR-8.4 item 3 (:142), T-GR-88 (:327): "Refugium Wallet cannot tell when these coins open: their wait
counts time, not blocks. The wallet's screen shows mr's label."
Failure: GR-5.4 now sends every funded no-opening cell to T-GR-88, and the definition names "a no-lock refuge" first. A
holder hovering a funded cell of a refuge whose label is "any time" is told "their wait counts time": there is no wait; the
coins are spendable now. A wrong statement about when funds open, in a hover on a funded cell.
Fix (T-GR-88 row, run through spec-gate-grid on a scratch copy: PASS; no hedge word): "| T-GR-88 | hover, no opening in blocks |
Refugium Wallet cannot tell when these coins open: their lock counts time, not blocks, or there is none. The wallet's screen
shows mr's label. | author |" (kind column renamed; ids and the two call sites unchanged).

## Minor (one line each)
- M1 [fold 3] GR-5.1 (:103): sentence 1 still ends "else the x of tip + N", so a no-opening cell (no N) reads two rules; and "the rule for a cell with no opening (GR-5.4)" points at GR-5.4, which holds no x rule (the x rule is the next sentence). Fix: "A cell with no opening, in place of the above, takes ..." and cite "the next sentence".
- M2 [fold 3] GR-5.2 (:106): "A cell with no opening shows T-GR-26" now also hits an EMPTY seconds-only wait cell (no date, no N), which T-GR-20 "no coins waiting" used to read; `grid_no_opening_cell` pins only no-lock and time-lock refuges. Fix: say "T-GR-26 (T-GR-20 for an empty wait cell)" or add a TRACE case.
- M3 [fold 3] GR-5.5 (:119): "min(tip + N, H(d(k)))" has no N for a wait wallet counting seconds that has an epoch date (then H(d(k)) alone); and with the tip left of the window (I-10) tip + N can lie left of the window edge, where the dot has no place. Fix: "N undefined: H(d(k)); a dot left of the edge is not drawn". Needs two unusual conditions each (fails closed).
- M4 [fold 3] TRACE `grid_empty_cell_ideal_x` (:471): "H = tip + 20,000" for a d(k) cell is below mr's 25,920-block lead (d(k) is at least the lead ahead), a state mr never produces; use H = tip + 30,000 (dot at tip + 30,000's x).
- M5 [fold 3] GR-10.5 (:171): a read that closes the open order menu leaves focus undefined (the focused item is gone). Fix: "closes the menu as Esc does, focus returning to its opener".
- M6 [fold 3] GR-21 item 6 (:406): "txid hex" is not pinned to the display order (Core/explorer) versus the internal byte order, "does not parse" is not said to include a wrong schema (unknown `order` value, `v` other than 1, non-integer k), and a write must keep other Refugia's records. Fix: "txid hex in the usual display order; a file whose JSON or schema does not match counts as unparsable; a write keeps every other Refugium's record".
- M7 [fold 3] GR-8.1 (:135): when the pointer leaves cell B while focus stays on cell A, the "latest event" rule does not say A's card returns. Fix: "when the pointer leaves, the focused cell's card shows".
- M8 [pre-existing, made the norm by fold 4's STOP-G12] GR-5.1: cell 124 px + gap 8 px = 132 px against the 131 px pitch, so every cell of a yearly row is pushed 1 px more than the last and a leader (more than 1 px) shows from the third cell on. Fix: min gap 7 px, or leaders only above 4 px.
- M9 [fold 3] design/FOLLOWUPS.md `grid-spec-r1-m14` ("T-GR-42 wins" over T-GR-88) is contradicted by GR-8.4 (:142) "T-GR-88 ... in place of every other state line". Fix: close m14 as decided the other way, or make GR-8.4 read "except T-GR-42".

## Advice lens and other checks
- T-GR-26 (reading line) and T-WS-10 / T-GR-88 (hover) for no-opening cells: followed in every reachable case; only I-B above gives a wrong sentence.
- GR-3.7 marker fix: Enter moves focus to the cell and the marker vanishes under it only when it was the sole hidden cell: focus stays; correct.
- GR-9.9 K = 1: no menu opener remains (right-click, Shift+F10, Menu key) and the fallback target exists; correct.
- Key texts (STOP-G13): edge rules are complete; FYI Brian only.
- No holder text contains "card" (T-GR-61 now "Refugium plate"); T-GR-84 "by its name", T-GR-87 as ruled.
- Run-what-you-print: no shell command is printed by the fold. TRACE rows pinning computed values were recomputed above.
- External facts: only mr export.rs and theme.slint (read in the repos at the pinned commits); no BIP/Core fact is new in these folds.
- Design concern (ungraded): the parent's `<DAYS TO DATE>`/"about <Mon> <YYYY>" forms read as estimates; whether a calendar-timed epoch's exact date should drive placement is Brian's (I-A).

0C / 2I / 9M / 0N
