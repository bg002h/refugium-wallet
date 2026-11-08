fold saveload-plan-stops

Source: architect-saveload-plan-stops.md (edc5372), untouched.

Per answer
- Q1 (SL-E16): spec SL-2, SL-18 item 4, SL-15 bullet, SL-16 row; plan ERRATA/GONE/EDIT, P1d step 4, STOP-1 bullet, KDF_FROZEN pending, step table, gate-does-not-cover, defects bullet; FOLLOWUPS owed line; checker regex and message; gate header and "KDF below the floor" red proof.
- Q2a (SL-E17): spec SL-9 sentence, SL-15, SL-16; plan ERRATA/MANUAL, DISP r3-m6, row slp3_unopenable_items_hidden.
- Q2b: D-15, row slp3_empty_list_after_last_delete, DISP r1-m4 tail.
- Q2c: D-16, row slp3_name_follows_entry, DISP r1-n2, FOLLOWUPS wording-review sentence.
- Q3a: D-17, row slp5_gui_mint_with_restore_open, DISP r3-m3.
- Q3b: D-18, row slp5_gui_header_save_after_not_now, DISP r3-m4.
- Bookkeeping: rows in both tables and FILTERs; RED 17 and 11; "ruled" lines; STOP bullets merged.

Written beyond exact texts
- Four coverage TSV lines (SL-9 sentence; three SL-16 rows).
- Placement order of new rows; wording of the DISP r1-m4/r3-m6 tails per the architect's DISP lines.
- Controller ruling (a): "STOP 1/2/3" (no hyphen) in the five spec places, because spec gate check 5 bans STOP-<n>; the coverage quotes match.
- Controller-ordered stale-text folds: plan L99 and D-1 say STOPs ruled (cite report); protocol "Never --release" excepts P1d step 4 (SL-E16); SL-18 item 2 range is SL-E1 to SL-E17.

Open flag (not decided)
- SL-18 item 2's parenthetical phase list still names only SL-E1..E15 phases; SL-E16 (P1d) and SL-E17 (P3) are not in it.

Gate (static): plan checks 0 failures; spec gate "stops left 0 ... 0 failures"; spec gate self-test ok; red proof "KDF below the floor" fails as expected.

STOPs: one raised earlier (STOP-n ban vs exact texts), ruled (a) by the controller.

Counts: 0 Critical, 0 Important, 1 flag
