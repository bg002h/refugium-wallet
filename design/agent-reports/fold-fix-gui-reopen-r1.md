**⚠ fold r1: STOPPED at step 1 on 4 Important questions; no FIX or FOLLOWUPS edit made**

# Fold: FIX_gui_reopen_unengraved r1 (I-1, I-2, Minors, Nit)

- Folder: Claude Haiku 5.5 (claude-haiku-5-5), 2026-11-16. Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-fix-gui-reopen-r1.md.
- Worktree /scratch/cache/wt-rw-fix-reopen, branch fix/reopen-unengraved, head ed12195, clean at start. Not pushed.
- Status: stopped before any edit, per the brief's "STOP and report anything that does not apply as written". No I-1 or I-2 commit made. Steps 3 (grep, spec gate) and 4 (FOLLOWUPS) not run.

## Anchors checked (read-only, all found)

- D2 "The card does not depend on the tip" (FIX L15): 1 match.
- D3 "at the stored tip and consents" (FIX L16): 1 match.
- S3 "17 bytes: the tip of the Mint's call" (FIX L41): present.
- S4 "at the replay record's tip and consents" (FIX L44): 1 match. "of 17 bytes" (FIX L44 and L121): 2 matches.
- Row sl5_mint_keeps_inputs, "the 0x000A equality" (FIX L69): 1 match.
- Row sl5_old_setup_opens_plates, "0x000A of 16 bytes" (FIX L73): present.
- Row sl5_continue_opens_plate_plan, "Leg, BMO: step 6" ends its Expected cell (FIX L74).
- Section 5 mr-gui row sl5_card_saved_in_file, "record of 17 bytes" (FIX L121): present.
- design/FOLLOWUPS.md and scripts/spec-saveload-gate.sh exist.
- Report minors M1 to M6, Nit N1 and the design concern exist at report L152-178 and L179 onward.

## Questions that block the fold (Brian or the brief author to answer)

1. **D2 (FIX L15), elision marker.** The fix text reads "then one consents byte (…as now…)". The "…as now…" is an elision, not literal text. My reading: change "17 bytes" to "25 bytes", insert the clock clause (the text the fix gives) before "then one consents byte", and keep the existing parenthetical "(bit 0 same_seed … bits 5 to 7 zero)" unchanged. Confirm, or give the literal text.
2. **D3 (FIX L16), placement.** The fragment "…at the stored tip, clock and consents (the model's `set_now` … mod.rs:3455-3463)." ends in a period, but the D3 sentence continues "…and with the draft's inputs, on a worker thread…". Only one placement keeps the sentence whole: "at the stored tip and consents" becomes "at the stored tip, clock and consents (…)", with the parenthetical inserted mid-sentence. Confirm that placement, or give the exact text.
3. **I-2 S4 clause (FIX L44), sequencing.** I-2 says to add ", with those consents ticked in Create as the card was minted under them" after "at the replay record's tip and consents". The I-1 S4 edit (applied first) changes that phrase to "at the replay record's tip, clock and consents", so the I-2 anchor no longer exists once I-1 is applied. Confirm the post-I-1 anchor, "at the replay record's tip, clock and consents", with the clause inserted before the sentence's period.
4. **I-2 new row sl5_continue_consented (§3 table).** The report gives the row's text but not its position in the §3 table. Give the position (for example, after sl5_continue_opens_plate_plan at FIX L74).

## Minor question

5. **I-1 new leg RED sentence.** The fix says "That leg's RED is the probe above". The probe is in the review, not the FIX, so the sentence would dangle. Also not stated: whether the RED sentence goes in the row 74 Expected cell (with the new leg) or in §4 RED rows. The new leg itself is placed by appending after "Leg, BMO: step 6" in row 74's Expected cell.

## Not run

- Step 3 (the "17 bytes" / "of 17" / "16 bytes" grep and the spec gate on /scratch/cache/rw-fix-reopen-r1fold/): depends on steps 1 and 2.
- Step 4 (FOLLOWUPS lines M1-M6, N1, reopen-r1-concern): held, because the brief sequences it after the FIX folds.

C / I / M / N: 0 / 4 / 1 / 0
