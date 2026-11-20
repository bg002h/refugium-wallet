# Grid spec fold 3 report

Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-19. Fold commit b66fa64 on spec/grid. Gate: spec-gate-grid PASS (145 cites, 44 quote rows, 96 texts, 52 TRACE rows, 13 STOPs, 7 errata), self-test all planted faults caught, ci/code-docs-check.sh ok.

Course correction: Brian withdrew his I-3 answer mid-task (coordinator message). No time-order text was kept: GR-5.1's placement sentence and TRACE `grid_window_shows_due_wait_cell` are as before; STOP-G12 is OPEN (options a/b/c). The commit title therefore differs from the brief's.

## Findings
- I-1 applied, adapted: "no opening" defined as funded (no epoch date, no N in blocks) or empty (no date, no N), so an unconfirmed-only wait cell (I-4) is not a no-opening cell. T-GR-99 added; rule line split by block or time axis in GR-4.3. TRACE `grid_no_opening_cell`.
- I-2 applied verbatim. I-4 applied verbatim (GR-3.3, 5.1, 5.5, 6, 9.1). I-5 applied verbatim. I-6 applied verbatim; the fix's parenthetical about tip + N for an empty d(k) cell is read literally (no change: tip + N is used only when no epoch date, where min() equals it). TRACE `grid_empty_cell_ideal_x`.
- I-3 NOT applied: STOP-G12 OPEN.
- I-7 verbatim (GR-18). I-8 verbatim. I-9 verbatim; :424 re-derived by hand against the anchors (Rainy-day's epoch 0 at tip + 10,000 stays drawn, so the row is Family-vault-only; 3-hidden case needs Family funded only in epoch 3); :426 got its own anchor H(0) = tip + 52,560 stated; :429 re-derived, holds (P = 52,560).
- I-10 verbatim (GR-3.3, GR-3.5 mention). I-11 verbatim table (GR-3.8). I-12 verbatim, plus TRACE. I-13, I-14, I-15, I-16 verbatim, with TRACE rows. I-17 verbatim. I-18 verbatim (GR-21 item 6).

## Brian rulings
- Grid keys: STOP-G13 RULED, GR-10.2, 10.3, 14.2, ledger row (walk-1118 Q4), TRACE rows. Author-decided (flagged FYI in GR-25): row ends do nothing (no wrap, STOP-G6 precedent), Up/Down nearest cell by centre x, tie to the left cell.
- Plate: T-GR-61 "plus your Refugium plate". Shield glyph: spec already drew it on cells and footer; added the drag ghost chip. Gate: 12908cad5 allowed, plants `stop-ruling-cite-g13`, `cite-commit-coordinator-new`; text-id plant moved to T-GR-199.

## STOPs (undecided, left unchanged)
1. STOP-G12 / I-3 OPEN.
2. T-GR-84 "Drag a refuge by its card": "card" here is the label card, not the plate; replacement wording undecided.
3. Row labels keep months: T-GR-11, T-DB-05/06 and TRACE `grid_rule_line_texts` use blocks + day range; a months label ("Opens after a 12-month wait or on a date") needs a block-to-month rule that UI 5.4 forbids. Options: (a) leave blocks + day range (recommended); (b) a fixed per-label month text from mr.
4. T-GR-87 scroll hint omits arrow keys; with STOP-G13 it could read "(Shift and the mouse wheel, Tab to a cell, or Left and Right on a cell)". Wording left.

Minors and Nits: 17 M and 5 N filed in design/FOLLOWUPS.md (`grid-spec-r1-deferred-minors`).

0C/0I/0M/0N (fold report; 4 STOPs open)
