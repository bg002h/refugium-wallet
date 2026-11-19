**⚠ Important: the architect's new note kind 0x0009 collides with the kit notes; three STOPs opened (STOP-3, -4, -5).**

# Fold: screens-plan spec, Brian's rulings + architect texts

Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-18. Brief: coordinator briefs/fold-screens-plan-rulings.md.
Worktree /scratch/cache/wt-rw-screens-spec, branch spec/screens-plan, from 602abe7. Fold commit ddffe6f; FOLLOWUPS commit follows it (second). Not pushed.
Gate: before, PASS (cites 44, quotes 38, texts 109, trace rows 18, stops 2). After, PASS (cites 45, quotes 39, texts 114, trace rows 22, stops 5); `--self-test` every plant caught.

## Items and sections touched
1. Brian's rulings: SP-1 (4 new rows, 2 changed), SP-10 (Change replaced by the SEND CHANGE RULED rule), SP-12, SP-13, SP-21 (STOP-1, STOP-2 "Ruled (a)" with his typed words), SP-17 E7.
2. Architect report: Q1 -> SP-2 (:65, :67), SP-14 (T-WS-06, T-AC-27, T-AC-28), SP-17 E10 (+ new quote row Q-39 for the old UI §5.4 bullet), SP-18 item 4, SP-19 (rw tests that change: 13 refugium-view + 6 mr-gui = 19, machine-counted), SP-23. Q2 -> SP-12, T-PN-06/07, E9, E11, TRACE rows. Q3 -> SP-10, E7, SP-19 last row, scp_send_change_in_deposit_epoch. Q4 -> SP-0, SP-3, SP-5, SP-6, SP-13, T-NV-01/02, scp_unbuilt_target_page.
3. P1-P5 -> SP-18 items 13-17, each marked "architect ruling 11-18 under Brian's overnight grant" (P1 SP-2 too, P4 SP-10, P5 SP-6/SP-13).
4. mr change -> new SP-23 "Build impact" (printed format only; 55 tests by pointer).
5. M1 -> rw design/FOLLOWUPS.md `screens-plan-m1-no-deadline-change-epoch`, deferred-minor, owning phase "screens-plan build".

## Defects found in the architect's report (corrected in the spec)
- **Important: kind 0x0009 is taken.** The save-load spec already uses 0x0009 for kit notes (SL spec :384-426) and 0x000A for the Mint replay. The spec says "the next kind free in the kinds table at the build" (a rule, no number). If Brian or the coordinator wants a fixed number, say so.
- Minor: the fixed part of a note record is 37 bytes, not 38 (2+8+1+8+8+8+2); a note is 44 + 36 per input, at most 87,308 bytes (not 87,309). The 131,072 budget and 917,296 remainder stand.
- Minor: the architect's Q-22 "becomes ..." and Q-38 "cites blocks_wait_text at the new pin" cannot be quote rows (the gate checks them against built text at 331d9c50/3815bb4e, and the new pin does not exist). Q-22 and Q-38 stay as quotes of today's text; the new Q-22 value is in SP-19 (dashboard_format.rs:116), and SP-0 says the build needs a later mr pin. Not holder-visible.

## STOPs (holder-visible points the texts leave open; nothing invented)
- **STOP-3** Send's change fallback (P4 (a)): only the heading T-SD-09 is given. Open: body, field label, tick box label, text beside Build, where on the Send screen the block shows, and the case e neither open nor inside the lead (or o and d unreadable).
- **STOP-4** T-PN-07: replaces the "Saved to <path>." line or follows it; and whether an unkept note shows this session.
- **STOP-5** Recovery manual and glossary entry points: Plates, Settings and the How page are bare pages under STOP-2 (a) and P5 (a), so no such control exists in this build, yet T-FW-04, T-FW-07, T-FW-11 name them. The architect's scp_unbuilt_target_page listed Recovery manual and Glossary and "How Refugium works" as bare pages, which also contradicts P5 (a) (the How page has the Finding-your-way entry); the TRACE row follows P5 (a) and omits the two.

## Joins and judgement (not holder-visible choices)
- New ids: T-NV-01/02, T-SD-09, T-PN-06 (architect's name), T-PN-07 (mine), Q-39.
- New TRACE rows derived from decided rules (architect gave one): scp_saved_note_record, scp_saved_note_not_on_plates, scp_saved_note_budget; scp_unbuilt_target_page. scp_send_change_in_deposit_epoch kept its name, with Brian's e = 4 case added.
- The mr hand-out of P1's time-axis "N days" text is stated as a rule in SP-2; the architect did not say how rw sees such a wait's text.

Counts: Critical 0, Important 1 (0x0009 collision), Minor 2, Nit 0; STOPs opened 3.
