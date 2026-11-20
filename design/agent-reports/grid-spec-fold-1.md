# Report: grid spec fold 1 (rw spec/grid)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Fold commit 2a92bc1 on top of cba245e. Target design/SPEC_grid.md (cites below are its section ids; the gate script is scripts/spec-gate-grid.sh). Rulings cited as `C:status/screens-designer-qs.md@0bf321ec6:L50-61` (L50 G1, L51 G2, L52 G3, L53 G4, L54 G5, L55 G6, L56 G7, L58 G8, L59 G9, L60 G10, L61 cell wait form). RED not applicable (spec text).

## STOP asked back
- **STOP-G11 (faithfulness I-9), written into GR-25.** I-9's fix adds an option (d) to STOP-G1, which Brian ruled (a), so that fix conflicts with a ruling. GR-14.4 now carries the fix's factual sentence (4.9 / 7.6 tick spacings, 4-7 epochs of a yearly refuge, 2-3 of a two-yearly one) and points at STOP-G11. Options: (a) keep the fixed scale; (b) a per-Refugium scale showing at least 3 epochs of the longest-delta refuge at 960 px. Recommendation (a) (Brian ruled the fixed 131 px spacing; (b) re-opens it).

## Applied, per item
- G1: GR-3.4 (scope note, Q-35), GR-3.5, GR-13.3 line 10, T-GR-09, T-GR-94, E-G3, TRACE grid_tick_every_52560_blocks.
- G2: GR-5.2 reading line, GR-7, GR-8.4 (card carries T-DB-04 whole when T-WS-08 is not shown), T-GR-15/16/17, T-GR-95, T-GR-96, <ABOUT WHEN>, E-G7 (erratum to the parent's SP-6 T-DB-04), TRACE grid_cell_short_reading_lines. The date API can give the month with no conversion: mr's `height_band(H, tip).0` is a "YYYY-MM-DD" string (mr:crates/mr-codec/src/tip.rs@3815bb4e:L349-351); the GUI reads month and year out of it. No STOP needed.
- Cell wait (I-8): T-GR-17 = <LEFT WAIT> left, <LEFT WAIT> = wait_text(L); <LEFT> replaced in GR-18; Q-38; GR-21 item 3 (cell height).
- G3: GR-3.6 (rows to X + 1), new GR-3.7 (marker, four looks), GR-10.1 (Tab order), GR-11, T-GR-89..93, TRACE grid_rows_draw_to_one_epoch_past and grid_more_marker_looks.
- G4: GR-25 only plus the "not built until answered" marks gone (E-G4, GR-9.8, GR-12.3, GR-21 item 6). SP-21 not touched.
- G5: GR-12.4, E-G6 (the UI §7 D-2 change, M-8), GR-26, TRACE grid_no_d2_banner.
- G6: GR-10.2, TRACE grid_order_menu_up_down. G7: GR-9.5. G9: GR-9.9 marked RULED.
- G8 (I-1) with I-2: GR-6 (three bullets), T-GR-80 and T-GR-81 reworded exactly, TRACE grid_ring_follows_date_path.
- G10 (I-5): GR-10.6, TRACE grid_esc_from_wallet_focuses_its_cell.
- I-4: GR-3.3 second sentence replaced (fix text plus one clause: a due wait cell is never left of the window); TRACE grid_window_shows_due_wait_cell.
- I-6: GR-5.2 amount bullet, GR-21 item 3, GR-26 grid-amount-fit (14 px).
- I-7: GR-15 new bullet and "M18 ruled no"; GR-5.3 pointer clause; TRACE grid_hover_card_selected_look_eases_on_pointer.
- I-10: GR-11 last sentence, GR-9.6 end; TRACE grid_move_announcement extended.
- I-11: GR-5.4 paragraph, T-GR-88, GR-8.4 state line; TRACE grid_seconds_wait_cell_has_no_state.
- GR-25 rewritten (G1-G10 RULED with cites and where applied, G11 OPEN); GR-0 status and cite forms; GR-1 rows; Q-35..Q-38 added (GR-19).
- Gate: C cites accepted at 28f29cbb0 and 0bf321ec6; new check 5b (every STOP opens with RULED or OPEN; RULED cites 0bf321ec6); three new self-test plants. README row updated.
- FOLLOWUPS: one section `grid-spec-faithfulness-deferred-minors`, 18 Owed lines (M-1..M-7, M-9..M-13, N-1..N-3, the I-2 WORDING_REVIEW part owed to the coordinator, author M-1, M-2, M-4 grid-amount-fit). Not filed: M-8 (folded), author M-3 (the coordinator's catalog row).

## Author decisions (GR-21 items 12-18)
- **For Brian FYI:** (1) the date short form's month is the month of the estimate's EARLIER bound (item 12; "at the latest" in T-GR-95 then sits beside an early month). (2) The marker's four looks reuse the tags' looks, with the tags' icons (item 13).
- Others: date-path ring is amber while soon (item 14); a wait wallet's cell is a wait cell on either opening path (item 15); menu keys: focus starts on the checked item, no wrap, Tab closes (item 16); coming back reveals earlier epochs (item 17); missing d(k) counts 0 for X (item 18); date-short-form edge cases (no tip, stored tip, past 9999) in item 12; the marker scrolls to the most urgent hidden cell.

## Deviations and notes for the brief
- The brief said wait cells may take two lines; at 124 px "8,760 blocks (54 to 67 days) left" wraps to three. The spec says three at most counts, never truncated, rows take the tallest cell.
- `merge-master.sh` is not in the coordinator catalogs; not run. rw origin/main is still 38ad064 (nothing to merge).
- WORDING_REVIEW has no file in rw; the T-GR-80/81 rows are left to the coordinator (FOLLOWUPS line).
- Gate: spec-gate-grid PASS (129 cites, 38 quote rows, 93 texts, 41 TRACE rows, 11 STOPs, 7 errata); self-test all caught; ci/code-docs-check.sh ok. No other CI check reads spec files.

Counts: Critical 0, Important 11 (10 applied, 1 asked back as STOP-G11), STOPs ruled 10 / open 1, Minor and Nit filed 18 lines, folded 1 (M-8).
