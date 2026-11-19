# Grid spec fold 4 report (Claude Sonnet 5.5, claude-sonnet-5-5)

Fold commit 1338de3. Gate: spec-gate-grid PASS (148 cites, 52 TRACE rows, 13 STOPs); self-test all 20 plants caught; code-docs-check ok.

1. STOP-G12: applied verbatim. GR-5.1 first ideal-x sentence replaced by the reviewer's text; TRACE grid_window_shows_due_wait_cell (the row the review calls :426) expected text replaced. Adapted: the review's line numbers are stale, so the rows were found by name; GR-5.1's following sentences (unconfirmed wait coins, no opening) are kept because the replacement sentence's "else tip + N" still needs them. Leaders, rail marks (at F) and the Soonest sort (by F) already read F apart from the cell's x, so no change; the GR-21 item 4 note and the GR-25 section, status line and ruling ledger now say RULED. No extra TRACE rows.
2. T-GR-84 now "Drag a refuge by its name, or use its arrows, to put the rows in your own order" (adapted: the ruling gives only "by its name"; the rest of the sentence is kept). T-GR-87 verbatim as ruled.
3. Time format: confirmed T-GR-11, T-DB-05/06 (<WAIT>, blocks and day range), T-GR-17, grid_rule_line_texts follow it; T-GR-99 is time-lock axis text without a month; T-GR-15 reads an estimated date ("about Feb 2036") for a block epoch, allowed. No month figure remains in any holder text. No change.
4. STOP-G13 edge rules kept, marked "FYI Brian".
Gate script: added coordinator commit d36049a80 to the allowed cite commits and 5b, plus self-test plant stop-ruling-cite-g12.
STOPs: none.
