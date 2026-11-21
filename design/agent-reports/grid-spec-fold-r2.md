# Grid spec fold r2 (Claude Sonnet 5.5, claude-sonnet-5-5), 2026-11-19

Fold commit 52b0d18 on spec/grid (from 258ae2c). Gate: spec-gate-grid 157 cites, 49 quote rows, 99 texts, 55 TRACE rows, 14 STOPs, 8 errata: PASS; self-test every planted fault caught; code-docs check ok. STOPs: none.

## Per item
1. I-A (STOP-G14 ruled). (a) GR-2: adapted from the report's text: three new GR-2 bullets (time-lock epoch date, refuge axis / no lock by wallet (k, 0)'s label, calendar cell with placement height Hp); additions: "earliest" when several `from <date>` parts (as SP-2's smallest), "after the year 9999" is not a date, wait wallets stay wait cells, wallets with `from height` stay date cells. (b) authored: T-GR-100 "opens <DATE>", T-GR-101 / T-GR-102 hover lines (from T-WS-09 / T-GR-33), T-GR-99 loses its "Open a wallet" sentence, T-GR-26 kind renamed. Hp = blocks + (T - mediantime) / 600, T = date 00:00:00 UTC, unrounded; the GUI's tip time is `Tip.mediantime` (crates/refugium-node/src/node.rs@38ad064:L104-110, Q-47), rate Q-27. Three TRACE rows: `grid_calendar_date_placement_future`, `_past`, `grid_calendar_cell_reading_line` (values hand-derived with python: 2031-01-01 = tip + 52,560 = +131 px; 2029-12-22 = tip - 1,440 = -3.589 px). Touched texts agreed: GR-3.3 (window start counts Hp), GR-3.7, GR-4.3, GR-5.1, GR-5.2, GR-5.4 (definition split), GR-5.5, GR-8.4, refused-row sentence, GR-5.4 TRACE row `grid_no_opening_cell`.
2. UI 5.4 erratum: new E-G8 in GR-20 and a GR-1 row; replacement and exception texts verbatim (the three sentences are ordered: replacement 1, exception, replacement 2). The original parenthetical "(durations rounded down in the "after N days" family)" is dropped because the replacement is verbatim: Brian/coordinator to confirm. E-G3's anchor reworded to "at the end of that bullet as E-G8 words it". Grid sentences citing "no block converted to time" (GR-2 Left, placeholders, GR-21 items 1 and 12) now say "in text"/"prints no figure".
3. I-B: T-GR-88 row applied verbatim.
4. M9: `grid-spec-r1-m14` closed as decided the other way. M1-M8 filed as `grid-spec-r2-m1`..`m8` (deferred-minor, grid build); not fixed.
5. See item 1 for the touched texts.

## Decided by me (flagged in GR-25 STOP-G14 "Decided by the author (FYI Brian)")
Calendar cells draw no tag, rail mark, ring arc or leader (the ruling gives no height); window start / not-drawn rule use Hp; no rounding; 00:00 UTC; in a d(k)-refused row a calendar cell keeps its date (the label needs no d(k)). Each is open to reversal.

## Gate changes
scripts/spec-gate-grid.sh accepts coordinator commit d54ac039a (cites and 5b ruling check) and has two new plants. The gate cannot check that Hp arithmetic is right (hand-derived).

0C / 0I / 0M / 0N
