**⚠** r1: 0C/8I/7M/2N

# Review r1: rw grid build plan (plan/grid at 8bfbcd6)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Worktree /scratch/cache/review-grid-plan-r1/wt (detached 8bfbcd6).
Plan author 72ba9be Claude Sonnet 5.5 (claude-sonnet-5-5, medium); merge 8bfbcd6 by a Sonnet worker. Round 1: no
findings come from a previous fix commit.

## Findings (appended as found)

### I-1 (Important) 6.1: the regtest rows never run in `scripts/regtest.sh`, and the printed RED command cannot fail for the stated reason
design/PLAN_grid.md:371-375 (step 6.1 prose), :384 (FILTER 6.1), :362-364 (generic RED form).
Failure: `scripts/regtest.sh:10` selects Core 31.1 rows with `test(/^regtest_/)`; screens G1
(origin/plan/screens-plan PLAN_screens_plan.md:506) widens it only to `| test(/^scpp_regtest_/)`. The grid rows are
named `grp_regtest_*`, so neither matches: the rows never run in CI, and raising `EXPECT_310100` by 3 (as 6.1 says)
makes `scripts/regtest.sh` report "N rows run ... expected N+3" and fail. The plan does not say to widen the FILTER, so
the implementer must choose (rename rows, which breaks the coverage map and gate, or edit the filter). Separately the
generic RED form (`cargo nextest run --locked -p <pkg> --test <target> -E ...`) applied to `regtest_grid` has no
`--features test-regtest` (the target has `required-features`, so nextest finds no target) and no `--run-ignored only`
(rows are `#[ignore]`d), and without `RW_REQUIRE_BITCOIND=1` `regtest_support/mod.rs:39-47` skips and PASSES: the RED
cannot show "3 tests run, 3 failed". Screens G1 prints the exact command; the grid plan does not.
Fix: state 6.1's FILTER widening and print the RED/GREEN command (fix text F-I1 below, verified).

### I-2 (Important) 6.1: "F equals the lowest height at which `testmempoolaccept` succeeds, and it fails one block earlier" is wrong for one of the two lock kinds whichever "height" means
design/PLAN_grid.md:372-374. Core (validation.cpp `CheckFinalTxAtTip` L153-159, `CheckSequenceLocksAtTip` L255;
consensus/tx_verify.cpp L90 `nMinHeight = nCoinHeight + nSequence - 1`, L166 `lockPair.first >= block.nHeight` fails;
L21 IsFinalTx `nLockTime < nBlockHeight`) judges a mempool tx for block tip + 1. A block wait opening at F = h + N is
accepted with the tip at F - 1 (BIP 68: final in block h + N); a `from height H` lock (nLockTime H) is accepted with the
tip at H (final in block H + 1). If "height" is the tip, `grp_regtest_coin_opening_oldest` (wait, F = h + N) fails on a
correct GREEN (lowest accepting tip is F - 1); if it is the next block, `grp_regtest_wait_cell_floor` with the floor
dominant fails (lowest accepting block is H + 1). Either way a correct build fails one row and the implementer must pick
a reading. The screens plan G1 row (PLAN_screens_plan.md:512) states the two cases exactly.
Fix: F-I2 below.

### I-3 (Important) 1.1 `grp_calendar_cell_hp`: the "rounding" mutant its catches cell names cannot be caught
design/PLAN_grid.md:121. mediantime 1,893,456,000 is 2030-01-01 00:00:00 UTC and every T in the row is a 00:00 UTC date,
so every T - mediantime is a multiple of 86,400 = 144 x 600: (T - mediantime) / 600 is exact (52,560, 157,824, 8,496,
-1,440 checked) and a rounding (or floor-vs-truncate) mutant gives the same Hp. The GREEN commit must carry the planted
"rounding" run and it survives, so the implementer must decide (add a value or drop the claim). The spec row
`grid_calendar_date_placement_future` (SPEC_grid.md:521) has the same exact fixture, so no spec row catches it either.
Note also `Tip.mediantime` is `u64` (SPEC Q-47, node.rs L109-110): the past case must not compute T - mediantime in u64
(overflow panics with debug assertions); the row's `from 2029-12-22` value exercises that, keep it.
Fix: F-I3 below (a second tip whose mediantime is not a multiple of 600).

### I-4 (Important) 2.3 `grp_focus_after_read` needs the order button, which is built at 3.2; its "3.2 row" is at 5.2
design/PLAN_grid.md:267 (row), :269 (FILTER 2.3). The row expects "a cell no longer drawn passes focus to the order
button" (GR-10.5), but the order button first exists at 3.2 (`grp_order_button_and_menu_look`, :293). At 2.3 GREEN
the row cannot pass on any implementation (there is no button to take focus), so the implementer must invent a button,
skip the leg, or reorder: a judgement call. The parenthetical "(to the row's first drawn cell when K = 1, which the
3.2 row asserts with the button absent)" names a 3.2 row; the K = 1 row `grid_one_refuge_no_order_controls` is at 5.2
(settled point 2), and no 3.2 row asserts K = 1. That wording also invites the 3.2 implementer to build GR-9.9's K = 1
absence at 3.2, after which the 5.2 row's RED ("controls remain") can pass on its starting head (no key exists at 5.2
RED, so "key lines 6 and 7 absent" is trivially true).
Fix: F-I4 below (move the row to 3.2, correct the reference, and say 3.2/3.3 draw the controls at every K so the 5.2
RED holds).

### I-5 (Important) 2.3 `grid_crumb_row_focus` does not fail for its stated RED reason: step 1.5 already makes the crumb focus the row's first cell
design/PLAN_grid.md:265, :269; :84 and :89-90. The 1.5 SEAM row `scp_breadcrumb_and_esc` keeps its assertions and is
re-pointed at the cell's name T-GR-56 in 1.5's RED; its TRACE expected (SPEC_screens_plan.md:497) includes "crumb
"<R>" opens the dashboard with that row's first cell focused". So 1.5 GREEN must already focus refuge k's first drawn
cell from the crumb. At 2.3 RED (head = 2.2 GREEN) `grid_crumb_row_focus` ("focus is on refuge 2's first drawn cell, in
view") finds focus already on that cell, so the stated RED reason "focus is on the page" is false. Sideways, the first
drawn cell sits at the window's left edge (the scroll position is not remembered, 2.1 `grp_scroll_inputs`), so the row
fails at RED only if refuge 2's row lies below the page fold and 1.5 did not scroll it in vertically: whether the RED
command prints "3 tests run, 3 failed" or "3 tests run, 2 failed" depends on the fixture's window height, and the
implementer must choose a geometry or a plant.
Fix: F-I5 below (move the row to 1.5, where its RED fails on "no cell named T-GR-56", as the SEAM rows do).

### I-7 (Important) 3.1 / 4.1: the settings-file write failure has no row that makes a write fail
design/PLAN_grid.md:282 (`grp_settings_file_robustness`), :328 (`grp_banner_texts_and_set`). GR-21 item 6 says
"failures silent"; the row lists the words but no injected failure and no observable result, so the implementer must
choose how to fail a write and what to assert, and a build that panics or shows an error on a read-only or full app-data
folder (a reachable state) passes every row. The Dismiss path (4.1) has no failure leg at all.
Fix: F-I7 below.

### I-8 (Important) 4.1 `grp_banner_texts_and_set` counts "cells" where the spec counts wallets, and a variant-only arrival gets unfollowable advice
design/PLAN_grid.md:328. GR-12.2 (SPEC_grid.md:198) and T-GR-69 count **wallets** ("<COUNT> wallets"), and GR-2
(SPEC_grid.md:72) makes a cell's hidden variants (e, s>0) wallets of the cell. The row says "<COUNT> cells": with one
cell whose wallet (k, e) and variant (k, e, 1) both hold arrived coins, the plan's row expects T-GR-67 (one cell) and the
spec T-GR-69 ("2 wallets"). Advice lens: when only a hidden variant holds the arrived coin, T-GR-67 names <W> = "<R>,
<E>" (SP-2, SPEC_screens_plan.md:81: the cell, not the variant) and says "Open the wallet to move them forward", and
T-GR-70 opens wallet (k, e), whose actions never move a variant's coins (SPEC_screens_plan.md:162 "Hidden variants'
coins never move here"; T-SD-05 "... stays where it is"): the advice cannot be followed. The spec does not decide this
case; the plan says "No ruling is owed".
Fix: F-I8 below (count wallets as the spec does; record a STOP owed before 4.1 for the variant-only arrival).

### I-6 (Important) 1.2 applies E-G7 to the parent spec without the parent's spec gate; E-G7 as worded breaks it (lesson 193)
design/PLAN_grid.md:126-128. E-G7 (SPEC_grid.md:432) words the parent's new text as "the short form T-GR-95". The
parent's gate `scripts/spec-gate-screens-plan.sh` (check 4, ids_check at :184-198) fails any `T-XX-n` id the parent
names that its SP-14 does not define. Run: on main's SPEC_screens_plan.md the gate prints `spec-gate-screens-plan: PASS`;
on a copy with ":111 its cell adds the line T-DB-04;" replaced by E-G7's wording naming T-GR-95 it prints
`FAIL texts: T-GR-95 named but not defined` / `spec-gate-screens-plan: FAIL` (outputs
/scratch/cache/review-grid-plan-r1/eg7/{base,eg7}.out). The grid plan's gates run only `spec-gate-grid.sh`, and CI runs
no spec gate, so the break lands silently and the next screens-plan gate run (its static mode runs this gate) fails.
The step does not say to run the parent's gate. (The screens plan's coverage quotes of :111 and :206 survive: its
`plan-screens-check.py` gave `RESULT ok` on three E-G7 variants; E-G8 and the UI-spec errata touch no unpinned quote:
the grid and screens gates read the UI spec at pinned commits.) Also: E-G7's own cites "SP-6 at L107 and the T-DB-04 row
at L202" are stale on main 5da7204 (the bullet is :111, the row :206); see M-5.
Fix: F-I6 below. Its wording (citing "design/SPEC_grid.md GR-18" instead of the id) was run: the gate prints
`spec-gate-screens-plan: PASS` (eg7/eg7c.out), and the printed command `bash scripts/spec-gate-screens-plan.sh
design/SPEC_screens_plan.md` was run as printed in the review worktree: PASS.

## Mandatory check 2: case table for step order (RED before GREEN)

| row | step | fails at RED because | passes after GREEN because | verdict |
|---|---|---|---|---|
| grp_cell_amount_and_state | 1.1 | new `dashboard/grid.rs` stub amount 0 vs the fixture's sum | GREEN sums counted outputs of (e, s) over s (B1's descriptor lookup gives the members) | ok |
| grid_coin_opening_oldest | 1.1 | F stub `None` vs 1,252,560 | min over coins of screens B1 `scpp_coin_open_height` (h + N, H, earliest part) | ok |
| grp_calendar_cell_hp | 1.1 | Hp stub `None` | GREEN computes Hp; but the "rounding" mutant also passes (I-3) | I-3 |
| grid_rule_line_texts | 1.2 | rule line empty | needs screens P1 GREEN (`wait_text` = mr `blocks_wait_text`, "52,560 blocks (328 to 402 days)"); the table names the pin before 1.2 | ok |
| grp_about_when | 1.2 | new fn, stub "" (no `about_when` in rw today: grep finds none) | GREEN wraps mr `height_band(H, tip).0` | ok |
| grid_hover_card_texts | 1.2 | card lines empty | quotes screens B3a's T-WS-09 constants (dependency row present) | ok |
| grid_cell_opens_wallet (gui) | 1.5 | at RED the panel is still the A4 stub; no element is named T-GR-56 | GREEN cells call A4's open-wallet entry | ok |
| grp_panel_replaces_stub (gui) | 1.5 | heading T-GR-01 absent from the stub panel | GREEN draws grid.slint | ok |
| grid_crumb_row_focus (gui) | 2.3 | NOT for the stated reason: 1.5 GREEN already focuses the row's first cell to keep SEAM `scp_breadcrumb_and_esc` green; only a below-the-fold "in view" leg can fail | passes | I-5 |
| grp_focus_after_read (gui) | 2.3 | fails | cannot pass: no order button until 3.2 | I-4 |
| grid_order_remembered_hashed | 3.1 | stub order empty and no file written | GREEN writer per GR-21 item 6 | ok |
| grp_settings_file_robustness | 3.1 | no writer | GREEN; but no failing-write leg (I-7) | I-7 |
| grid_no_d2_banner | 4.1 | planted stub returns a banner for a Refresh soon cell (:332) | GREEN removes it | ok |
| grid_calendar_cell_tags_by_kind | 4.1 | tags pass (1.1), hover lines (1.2) and footer (1.3) pass; fails on the banner legs (the planted stub's banner, or none for the unconfirmed coin) | GREEN banner per GR-12.1 calendar rule | ok, RED reason wording M-1 |
| grid_one_refuge_no_order_controls (gui) | 5.2 | the order button drawn at K = 1 by 3.2, if 3.2 drew it at every K | GREEN removes controls for K = 1 | holds only with F-I4's 3.2 sentence (I-4) |
| grid_tab_order (gui) | 5.2 | footer blocks and key lines absent from the stop list at 5.2 RED (key built here) | every element exists by 5.1 | ok |
| grp_regtest_coin_opening_oldest | 6.1 | planted h + N - 1: with F' = h + N - 1 the row mines to tip F' - 1 = h + N - 2, where Core rejects (BIP 68 needs block h + N) | GREEN removes the plant | ok only with F-I1/F-I2 (as printed: never runs, wrong height reading) |

## Mandatory check 7: external protocol facts (raw text saved under /scratch/cache/review-grid-plan-r1/ext/)

- BIP 68 (bip68.txt:51): "a relative block lock-time n can be included n blocks after the mining date of the output";
  its reference code (:155) `nMinHeight = nCoinHeight + nSequence - 1`, and Core consensus/tx_verify.cpp L90, L166
  (`lockPair.first >= block.nHeight` is not final): an input confirmed at h with wait N is final in block h + N. The
  spec's opening h + N (GR-2) is the first block that may hold the spend; `testmempoolaccept` judges tip + 1
  (validation.cpp L153-159 `CheckFinalTxAtTip`, L255 `CheckSequenceLocksAtTip`), so it accepts with the tip at h + N - 1.
- nLockTime height (tx_verify.cpp L17-21 `IsFinalTx`: final when `nLockTime < nBlockHeight`): `after(H)` is final in
  block H + 1, accepted by the mempool with the tip at H. The two kinds differ by one in tip terms: I-2.
- Time locks (BIP 113, bip113.txt:18, :32): compared with the median time past of the last 11 blocks
  (`CheckFinalTxAtTip` passes the tip's MTP). Settled point 3 judged: a `from <date>` before the regtest chain's MTP is
  final at once; fresh regtest blocks take wall-clock timestamps and `regtest_support` sets no mocktime (grep finds
  none), so "a date in the past at creation" is reached and needs no mocktime; "a height ahead" is reached by mining.
  No 6.1 row needs a future date to become reached (the both-dates row asserts the unreached display with the height
  ahead, GR-2's "a date when epoch e is open while every `from height` lock is above blocks"), so the assumption is sound
  for Core. It is NOT sound for every spec row: a calendar cell's Hp (GR-2) is never exercised on a real node's
  `mediantime` (none of 6.1's rows has a time-lock refuge); recorded as M-6, not a defect of the assumption.
- Spec's filed `grid-spec-r1-m1` (Due one block late on the wait path) is the same BIP 68 fact at the spec level; not
  re-reported.

## Minors and Nits

- M-1 design/PLAN_grid.md:327 `grid_calendar_cell_tags_by_kind` RED cell "tags or banner empty": its tags (1.1), hover lines (1.2) and footer cell (1.3) pass at 4.1 RED and, under :332's planted stub, the banner is not empty; it fails on the banner legs. Say "the banner legs fail (the planted stub's banner; no T-GR-68 banner)".
- M-2 PLAN:118 / :210 / :251 no row sums past `u64::MAX` (cell amount, <ROW TOTAL>, <TOTAL>, footer sums); unreachable from Core (21e6 BTC = 2.1e15 sats, four orders below u64::MAX; per-member values already saturate, balance/read.rs:218, :226); conditions: a node answering amounts beyond the supply, in a release build. Name `saturating_add` as the built read does.
- M-3 PLAN:121 Hp for a past date not on a 600 s boundary: "plain division" is Rust's truncation toward zero or a floor (`div_euclid`); the spec does not say; position only, sub-block. Also `Tip.mediantime` is `u64` (SPEC Q-47): add "signed arithmetic (a past date in u64 overflows)" to the catches cell.
- M-4 PLAN:440-442 (Tests that change) says `w38_every_screen_shift_tab_back_one_forward_one` and `round_screens_contrast` are extended at 3.2, 3.3, 4.2, 5.1 and 5.2, but only 1.5 has a CHANGE line, so the built gate never counts those rewrites. Add CHANGE lines for those steps.
- M-5 SPEC_grid.md:432 E-G7 cites the parent's SP-6 "at L107" and T-DB-04 "at L202"; on main 5da7204 they are :111 and :206 (e8476ef added lines). PLAN:127 names neither; add "(main 5da7204 :111, :206)".
- M-6 PLAN:371-384 6.1 names no card or labels; the unit rows' labels (52,560-block waits, `from height 1,260,000`) need 52,560 to 1.26 M mined blocks, so the implementer must pick mineable Build-my-own labels; no 6.1 row exercises a time-lock refuge's Hp against a real `mediantime`. Name the labels (or "Build-my-own labels with waits under 200 blocks and floors under tip + 400").
- M-7 PLAN:382 `grp_regtest_cell_both_dates` "the heir spend is accepted at the first moment": say "accepted at creation through the past date's part (BIP 113 median time past), rejected through the height part until tip H".
- N-1 PLAN:102-104 the generic RED command omits the `nix develop .# -c` wrapper that :16 mandates for every cargo call; print it once in the form.
- N-2 PLAN:45 "steps 1.2, 1.3 go after the pin lands" means after screens P1's GREEN (`wait_text` routed through mr), not the rev bump alone; say "after screens P1 GREEN".

## Fix texts (fold-check.sh format; F-I1 to F-I8 in one file)

Applied by an applier with fold-check semantics (/scratch/cache/review-grid-plan-r1/fix/apply.py) to a scratch copy
(/scratch/cache/review-grid-plan-r1/fix/PLAN_grid.fixed.md); `plan-grid-gate.sh static` on it: `RESULT ok (static)`
(spec gate PASS, self-test ok, plan-grid-check.py RESULT ok, code-docs ok). Map: F-I3 = the grp_calendar_cell_hp block;
F-I6 = the 1.2 prose block; F-I5 = the 1.5 prose, the inserted 1.5 row, FILTER 1.5, the 2.3 heading and 2.3 rows blocks;
F-I4 = FILTER 2.3, the 3.2 heading, the inserted 3.2 row, FILTER 3.2; F-I7 = the 3.1 row and the 4.1 row's write leg;
F-I8 = the 4.1 row's wallets count and the line-85 STOP; F-I1/F-I2 = the 6.1 prose block and the inserted command.

```
# fix texts for review-grid-plan-r1 (Claude Opus 5.5, claude-opus-5-5)
gate: PLAN=design/PLAN_grid.md SPEC=design/SPEC_grid.md COV=design/PLAN_grid-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-grid-gate.sh static > /scratch/cache/review-grid-plan-r1/fixgate.out 2>&1; tail -1 /scratch/cache/review-grid-plan-r1/fixgate.out
expect: RESULT ok (static)

@@ file design/PLAN_grid.md
@@ anchor
| grp_calendar_cell_hp | 1.1 |
@@ old
| grp_calendar_cell_hp | 1.1 | tip blocks 1,302,560, mediantime 1,893,456,000: `from 2031-01-01` gives Hp = tip + 52,560, `from 2033-01-01` tip + 157,824, `from 2030-03-01` tip + 8,496 (plain division, no rounding), `from 2029-12-22` tip - 1,440; a calendar cell has no F, L, ring, rail mark or leader and its opening path counts as date | Hp is none | rounding; using the date at noon; giving the cell an F from Hp |
@@ new
| grp_calendar_cell_hp | 1.1 | tip blocks 1,302,560, mediantime 1,893,456,000: `from 2031-01-01` gives Hp = tip + 52,560, `from 2033-01-01` tip + 157,824, `from 2030-03-01` tip + 8,496 (plain division, no rounding), `from 2029-12-22` tip - 1,440; with mediantime 1,893,456,300 (300 s later), `from 2031-01-01` gives tip + 52,559 (31,535,700 / 600 = 52,559.5, not rounded); a calendar cell has no F, L, ring, rail mark or leader and its opening path counts as date | Hp is none | rounding; using the date at noon; giving the cell an F from Hp |
@@ end

@@ file design/PLAN_grid.md
@@ anchor
row) and E-G8 (UI §5.4) are applied at this step's GREEN.
@@ old
row) and E-G8 (UI §5.4) are applied at this step's GREEN. The T-GR texts live in one module; every text is plain.
@@ new
row) and E-G8 (UI §5.4) are applied at this step's GREEN. The T-GR texts live in one module; every text is plain. E-G7 edits text
`scripts/spec-gate-screens-plan.sh` checks (every T- id the parent names must be defined in its SP-14), so the parent names
no T-GR id: the cell's line is written as the short form "opens about <Mon> <YYYY> at the latest" (design/SPEC_grid.md
GR-18); the GREEN runs `bash scripts/spec-gate-screens-plan.sh design/SPEC_screens_plan.md` once to a file, last line
`spec-gate-screens-plan: PASS`.
@@ end

@@ file design/PLAN_grid.md
@@ anchor
Space on a cell calls the open-wallet entry of A4
@@ old
Space on a cell calls the open-wallet entry of A4; the focus-row entry stays the crumb's. The stub buttons are deleted.
@@ new
Space on a cell calls the open-wallet entry of A4; the focus-row entry stays the crumb's and lands on that row's first drawn cell (`grid_crumb_row_focus`, which the SEAM row `scp_breadcrumb_and_esc` also asserts). The stub buttons are deleted.
@@ end

@@ file design/PLAN_grid.md
@@ anchor
| grp_time_line_on_screen (gui) | 1.5 |
@@ old
@@ new
| grid_crumb_row_focus (gui) | 1.5 | TRACE | no cell is named T-GR-56 | focusing the row's last cell; focusing the page |
@@ end

@@ file design/PLAN_grid.md
@@ anchor
FILTER 1.5 mr-gui grid_behaviour 7
@@ old
FILTER 1.5 mr-gui grid_behaviour 7 grid_cell_opens_wallet grid_rail_is_label_top_edge grp_panel_replaces_stub grp_label_card grp_cell_faces grp_amount_fit grp_time_line_on_screen
@@ new
FILTER 1.5 mr-gui grid_behaviour 8 grid_cell_opens_wallet grid_rail_is_label_top_edge grp_panel_replaces_stub grp_label_card grp_cell_faces grp_amount_fit grp_time_line_on_screen grid_crumb_row_focus
@@ end

@@ file design/PLAN_grid.md
@@ anchor
**2.3: opening the grid, focus after a read.**
@@ old
**2.3: opening the grid, focus after a read.** The crumb's refuge part lands on that row's first drawn cell; Esc and
"All refuges" from a wallet land on its cell, scrolled in (earlier epochs shown if needed); any other opening: the
page, the window at its start.
@@ new
**2.3: opening the grid.** (The crumb's refuge part is 1.5's; focus after a read is 3.2's.) Esc and
"All refuges" from a wallet land on its cell, scrolled in (earlier epochs shown if needed); any other opening: the
page, the window at its start.
@@ end

@@ file design/PLAN_grid.md
@@ anchor
| grid_crumb_row_focus (gui) | 2.3 |
@@ old
| grid_crumb_row_focus (gui) | 2.3 | TRACE | focus is on the page | focusing the row's first cell without scrolling |
| grid_esc_from_wallet_focuses_its_cell (gui) | 2.3 | TRACE | focus is on the page | showing the window at its start after T-GR-03 |
| grp_focus_after_read (gui) | 2.3 | after a read the focused element keeps focus when it still exists; a cell no longer drawn passes focus to the order button (to the row's first drawn cell when K = 1, which the 3.2 row asserts with the button absent); a read without amounts while focus is in the panel moves focus to Recheck balance (T-RB-01) | focus is lost | losing focus to the page |
@@ new
| grid_esc_from_wallet_focuses_its_cell (gui) | 2.3 | TRACE | focus is on the page | showing the window at its start after T-GR-03 |
@@ end

@@ file design/PLAN_grid.md
@@ anchor
FILTER 2.3 mr-gui grid_behaviour 3
@@ old
FILTER 2.3 mr-gui grid_behaviour 3 grid_crumb_row_focus grid_esc_from_wallet_focuses_its_cell grp_focus_after_read
@@ new
FILTER 2.3 mr-gui grid_behaviour 1 grid_esc_from_wallet_focuses_its_cell
@@ end

@@ file design/PLAN_grid.md
@@ anchor
**3.2: the order button, the menu, right-click, Shift+F10.**
@@ old
**3.2: the order button, the menu, right-click, Shift+F10.**
@@ new
**3.2: the order button, the menu, right-click, Shift+F10.** The order button (here) and the handle strip (3.3) are drawn at every K; GR-9.9's K = 1 absence is built at 5.2, so
`grid_one_refuge_no_order_controls`'s RED fails on the order button being drawn.
@@ end

@@ file design/PLAN_grid.md
@@ anchor
| grp_order_button_and_menu_look (gui) | 3.2 |
@@ old
@@ new
| grp_focus_after_read (gui) | 3.2 | after a read the focused element keeps focus when it still exists; a cell no longer drawn passes focus to the order button (to the row's first drawn cell when K = 1, which the 5.2 row `grid_one_refuge_no_order_controls` asserts with the button absent); a read without amounts while focus is in the panel moves focus to Recheck balance (T-RB-01) | focus is lost | losing focus to the page |
@@ end

@@ file design/PLAN_grid.md
@@ anchor
FILTER 3.2 mr-gui grid_behaviour 4
@@ old
FILTER 3.2 mr-gui grid_behaviour 4 grid_order_menu_items grid_order_menu_up_down grid_shift_f10_opens_menu grp_order_button_and_menu_look
@@ new
FILTER 3.2 mr-gui grid_behaviour 5 grid_order_menu_items grid_order_menu_up_down grid_shift_f10_opens_menu grp_order_button_and_menu_look grp_focus_after_read
@@ end

@@ file design/PLAN_grid.md
@@ anchor
| grp_settings_file_robustness | 3.1 |
@@ old
| grp_settings_file_robustness | 3.1 | written as `.tmp`, flush, rename; failures silent; a write keeps the other Refugia's records; a file that does not parse or has another `v` is absent and replaced at the next write; txid in the dismissed hash is hex | no writer | overwriting other Refugia |
@@ new
| grp_settings_file_robustness | 3.1 | written as `.tmp`, flush, rename; failures silent; a write keeps the other Refugia's records; a file that does not parse or has another `v` is absent and replaced at the next write; txid in the dismissed hash is hex; with the override pointing at a folder whose path runs through a regular file (so the `.tmp` create fails), a choice of order applies for the session, nothing is shown, nothing panics, and no file appears | no writer | overwriting other Refugia; an error shown or a panic on a failed write |
@@ end

@@ file design/PLAN_grid.md
@@ anchor
| grp_banner_texts_and_set | 4.1 |
@@ old
| grp_banner_texts_and_set | 4.1 | T-GR-67 with the newest arrived confirmed coin's height, T-GR-68 for any unconfirmed arrived coin, T-GR-69 with <COUNT> cells and the first <W> in refuge then epoch order; the set is per Refugium in the settings file; a spent coin leaves the set at the next read that does not list it | texts empty | counting variant coins in another cell |
@@ new
| grp_banner_texts_and_set | 4.1 | T-GR-67 with the newest arrived confirmed coin's height, T-GR-68 for any unconfirmed arrived coin, T-GR-69 with <COUNT> wallets (a cell's hidden variants are wallets, GR-2) and the first <W> in refuge then epoch order; the set is per Refugium in the settings file; a spent coin leaves the set at the next read that does not list it; with the settings write failing (as 3.1's row), Dismiss still hides the banner for the session and nothing is shown | texts empty | counting variant coins in another cell |
@@ end

@@ file design/PLAN_grid.md
@@ anchor
No ruling is owed to build this plan
@@ old
No ruling is owed to build this plan: GR-25 is all ruled. Three reading points of this plan (not product points; the
@@ new
One ruling is owed before step 4.1 (STOP-P1): when only a hidden variant (e, s > 0) of a cell holds an arrived coin, T-GR-67 names <W> ("<R>, <E>", the cell) and says "Open the wallet to move them forward", and T-GR-70 opens wallet (k, e), whose actions never move a variant's coins (parent SP-11): does such a coin raise the banner, and with what text? GR-25 is otherwise all ruled. Three reading points of this plan (not product points; the
@@ end

@@ file design/PLAN_grid.md
@@ anchor
**6.1: the lock-kind rows on a real node.**
@@ old
**6.1: the lock-kind rows on a real node.** Regtest, Core 31.1 (settled; agents have no signet node), `scripts/regtest.sh`'s
`EXPECT_310100` raised by the new rows (Core 26.0's `EXPECT_260000` unchanged). Each builds a funded card with real
labels, reads it, builds the grid model from the real read and asserts F equals the lowest height at which
`testmempoolaccept` of an heir spend succeeds, and that it fails one block earlier. The RED plants the off-by-one the
lock-kind report names. FOLLOWUPS `lock-kind-grid-coin-opening` and `lock-kind-grid-unordered` close at this GREEN
(with their unit rows of 1.1 and 1.2).
@@ new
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
@@ end

@@ file design/PLAN_grid.md
@@ anchor
FILTER 6.1 refugium-view regtest_grid 3 
@@ old
@@ new

6.1's RED and GREEN command (Core 31.1 from `ci/regtest/get-core.sh 31.1`; without `RW_REQUIRE_BITCOIND=1` a missing node
passes): `RW_BITCOIN_BIN=<core 31.1 bin dir> RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 cargo nextest run --locked -p refugium-view --features test-regtest --run-ignored only --test regtest_grid -E 'test(=grp_regtest_coin_opening_oldest) | test(=grp_regtest_wait_cell_floor) | test(=grp_regtest_cell_both_dates)'`,
expected "3 tests run, 3 failed" at RED; then `scripts/regtest.sh <core 31.1 bin dir>` at GREEN.
@@ end

```

## Mandatory check 1: create-input table (scratch build at 8bfbcd6, own CARGO_TARGET_DIR /scratch/cache/review-grid-plan-r1/target)

`cargo nextest list --workspace --locked`: 1,358 tests (list.out). Every FILTER line (1.1 to 6.2) names only new
tests in new targets (`grid`, `grid_behaviour`, `regtest_grid`): 0 of them exist, as expected. SEAM 1.5
(`screens_plan_behaviour`: `scpp_stub_grid_opens_wallet`, `scp_breadcrumb_and_esc`): 0 today, made by screens A4.
CHANGE 1.5: `cargo nextest list --locked -p mr-gui --test round_screens -E 'test(=w38_every_screen_shift_tab_back_one_forward_one) | test(=round_screens_contrast)'`
lists both (`mr-gui::round_screens round_screens_contrast`, `... w38_every_screen_shift_tab_back_one_forward_one`): 2 of 2.

## Mandatory check 4: run what the plan prints

- Gate modes: static, red-proof and built were given; I ran `static` on my fixed copy (RESULT ok (static)).
- The generic RED form (PLAN:103-104) applied to a regtest target, proxy `cargo nextest run --locked -p refugium-view
  --test regtest_balance -E 'test(=regtest_balance_split)'`: exit 101, "error: target `regtest_balance` in package
  `refugium-view` requires the features: `test-regtest`" (generic.out). This is how 6.1's RED runs as printed (I-1).
- F-I1's printed form, proxy on the existing target with Core 31.1 from the local get-core cache:
  `RW_BITCOIN_BIN=<31.1 bin> RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 cargo nextest run --locked -p refugium-view
  --features test-regtest --run-ignored only --test regtest_balance -E 'test(=regtest_balance_split)'`: exit 0,
  "1 test run: 1 passed" (proxy.out). The form runs; `regtest_grid` itself is made by the build.
- The full-gate scripts the plan names all exist (ci/regtest/get-core.sh, scripts/xvfb-tests.sh, w38-xvfb-diag.sh,
  deny.sh, codec-check.sh `--self-test`, check-unwrap-deny*.sh, ci/run-decision-test.sh, ci/code-docs-check.sh; flake
  has an `xvfb` shell). Not run: they gate the build head, not the plan.

- F-I1's widened Core 31.1 filter, run as `cargo nextest list --locked -p refugium-node -p refugium-view --features
  refugium-node/test-regtest,refugium-view/test-regtest --run-ignored only -E '(test(/^regtest_/) | test(/^scpp_regtest_/)
  | test(/^grp_regtest_/)) - test(=regtest_core26_checks_pass)'`: exit 0, 17 tests (= today's `EXPECT_310100=17`), so the
  expression parses and keeps today's rows; with the 3 grid rows it gives 17 + screens G1's 4 + 3.

## Design concern (ungraded)

The plan leaves the spec's filed undecided minors (`grid-spec-r1-m10`, `-m12`, `-m15`, `grid-spec-r2-m5`, `-m7`) "listed,
not planned"; each is a STOP an implementer will meet mid-step (1.4, 2.3, 2.1/3.4, 3.2, 1.6): ruling them before phase 1
would keep the build free of judgement calls.

## Re-review note

Round 1: none of these findings comes from a previous round's fix commit (plan author 72ba9be, Claude Sonnet 5.5,
claude-sonnet-5-5, medium; merge 8bfbcd6 by a Sonnet worker).

0 C / 8 I / 7 M / 2 N (Claude Opus 5.5, claude-opus-5-5)
