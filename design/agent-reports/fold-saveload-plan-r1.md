# Fold: save/load plan r1 (architect rulings I-1..I-6)

Commits: 93f1728 (fold) and 76f5e90 (minors/nits), pushed to plan/saveload-v0. STOPs: none.

## Per Important (plan = design/PLAN_gui_save_load_v0.md, spec = design/SPEC_gui_save_load_v0.md)
- I-1: plan Names, `KdfParams` bullet: the dev-dependency text, never `required-features`.
- I-2: plan D-5 replaced by the architect's table (the Ids and counters and Loading paragraph included); D-6 roles sentence replaced; "What the build changes" gains the visibility clause; rebase table gains the four-file row; P1b `Files:` gains the visibility of the four files.
- I-3: plan Names `SaveServices` gains ConfigEnv; row `slp1_residual_writes_named` middle cell; STOP bullet 1 reworded; P2 "Earlier rows it changes".
- I-4: P1d step 4 replaced by the architect's text.
- I-5: the five spec edits (SL-2 Creating, SL-4 check 2, SL-4 step 4, SL-4 autosave, SL-7 Changed); SL-E18; SL-16 rows; SL-18 item 2 (SL-E1..E19). Plan: STOP bullet for DISP parks, `ERRATA SL-E18 P1b`, four row-leg appends, seven DISP lines rewritten, the r2-m4 DISP line deleted. FOLLOWUPS: r2-m4 closed; r1-m2 and r2-m5 to wording review; r1-m3 to after v0.
- I-6: spec SL-9 T28 paragraph, SL-14 cells (sl1_close_question, sl3_close_card_question), SL-E19, SL-16 row. Plan: `ERRATA SL-E19 P5`, P5 "Earlier rows it changes", `sl3_close_card_question` catches cell.

## Decisions worth a look
- The coverage tsv needed three new SL-16 lines (the gate demanded them); the architect did not name rows. I mapped from the architect's own DISP/row text: SL-E18 to slp1_save_dialog_check_order, sl1_autosave, sl1_reserved_name_refused, sl1_file_changed; SL-E19 to sl1_close_question, sl3_close_card_question; the "no spec text" line to `NOT:parked or closed by the DISP lines, no spec text`.
- The I-5 FOLLOWUPS edits went into the first commit (the gate needed r2-m4 closed to exit 0).
- Minors: owning phase = the group whose text the fix edits (my reading of the review, not a product choice): M-1,2,4,7-11 and N-2 P1d; M-3,5,6,14,15 P1a; M-12,13 and N-1 P1b; N-4 P1c; N-3 P3. Entries are `saveload-plan-r1-m1..m15, n1..n4`, each with a DISP apply line. M-1's spec half is done by the SL-18 item 2 edit and M-4's format half by the I-4 text; both entries say so and stay deferred-minor.
- M-15 names `slp1_format_layout`, which is not an index row; copied as the review wrote it.
- The KDF benchmark was not run; no release build.

## Gates
- Plan gate static (log /scratch/cache/saveload-r1-fold-gate.log, after minors /scratch/cache/saveload-r1-fold-gate2.log): exit=0 both times; last lines `ok   red proof: KDF below the floor fails (KDF_FROZEN line is neither)` / `RESULT: 0 failure(s)`.
- Spec gate (needs `FOLLOWUPS_FILE=design/FOLLOWUPS.md`; usage line in the script): exit=0, `cites 67, trace rows 52, errata 19, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures`. Its self-test passes inside the plan gate.

Counts: 6 Importants folded, 2 errata (SL-E18, SL-E19), 19 minors/nits filed, 4 I-5 dispositions applied, 0 STOPs, 2 commits.
