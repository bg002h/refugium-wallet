# Grid spec fold 2 (Claude Sonnet 5.5, claude-sonnet-5-5), 2026-11-19

Fold commit ba79ee4 on spec/grid. Brief: coordinator briefs/grid-spec-fold-2.md.

## Done
- STOP-G11 RULED (cite C:status/screens-designer-qs.md@6083f2c5f:L62): one scale per Refugium, 131 px per epoch of the shortest delta P. GR-3.3 (0.875 cell pitch = 114.6 px), GR-3.4 (scale, label thinning with k in {1,2,5,10,20,50}, label width 52 px assumed, 68 px step, three worked examples), GR-3.5, GR-5.1, GR-13.3 via T-GR-94, GR-14.4, E-G3, GR-21 items 19-20, TRACE rows `grid_scale_per_shortest_delta`, `grid_tick_labels_thin`.
- Variant marks v1: GR-17 rewritten (chip, stack lines, explainer, build rule for the code comment), T-GR-86 reworded, T-GR-97 and T-GR-98 new, GR-8.4, GR-11, GR-13.3, GR-26 amended, TRACE `grid_variant_marks_geometry`, `grid_variant_explainer_cites_boards`.
- GR-6: the 12:00 clockwise sentence added (the spec said it only as "shrinks back toward 12 o'clock").
- Gate script accepts 6083f2c5f; one new self-test plant. FOLLOWUPS `grid-spec-wording-review-rows-owed`.

## Author decisions for Brian to see (spec GR-21 items 19-20; none blocks)
1. P = least H(e+1)-H(e) over refuges that have one; no clamp (mr's guard minimum is 16,384 blocks).
2. Ticks stay every 52,560 blocks; only labels thin.
3. Chip count n = variant wallets holding coins (slot 1+); stack cards = min(n, 2) (VariantA's counts include the main wallet); chip "99+" above 99; chip text 12 px (VariantA 11 px, below the floor); stack lines take no placement space.
4. T-GR-94 gains two sentences (thinning, spacing by the shortest-delta refuge).
5. Ring sentence uses Brian's own "5 hours left = 12:00 to 5:00" as a 12-hour dial example.

## Not covered by the gate
Wording quality, board geometry (read by hand from VariantA's `.cnt` and `.edge` rules), arithmetic of the examples (tau 131 / 18.7 / 93.6 hand-computed from 131 x 52,560 / P).

STOPs: none.

Counts: Critical 0, Important 0, Minor 0
