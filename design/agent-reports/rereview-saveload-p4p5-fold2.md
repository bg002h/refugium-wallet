# Scoped re-review: rw#102 fold 2 (0f6e72803ce7222f632759f86f23fdc0711ac614), reviewer Sonnet high

Verdict: fold 2 closes both fold-1 Importants (I-1 SL-E31 key, I-2 SL-E32 "save again"). No Critical, no Important.

Fold accounting: fold 2 was authored by the architect (Opus, high). Of this round's findings, 2 M and 1 N come from that commit; 0 C, 0 I.

Copy: /scratch/cache/rereview-saveload-p4p5-fold2/wt (detached at the head), targets .../target (view, ~/.cargo/bin first) and .../target-gui (nix develop .#).
Runner: /scratch/cache/rereview-saveload-p4p5-fold2/scripts/rows.sh; logs in .../logs; probe source .../probe_gui.rs.

## Rows and planted faults (each fix's fault put back, row run as printed by rows.sh, reverted; `git status` clean after)

| Fix | Planted fault | Row | Result |
|---|---|---|---|
| I-1 | `setup_work` key back to `records_bytes(&records, false)` (kit notes in the key) | `slp5_remint_same_card_later_tip_writes_nothing` | FAIL (save_file.rs:6890, "a re-Mint of the same card at a later tip saves") |
| I-2 | `header_save_for`: `&& !s.close_failed()` removed | `slp4_gui_failed_close_other_screen_save_again` | FAIL (save_load_behaviour.rs:2093, "Save (as the text says) wrote nothing") |
| head | none | the 6 view rows + 5 gui rows (the two new, the neighbours) | all PASS (6/6, 5/5) |

The other view rows (slp5_remint_same_card_writes_nothing, mut_p5_close_question_for_the_card, ...) pass under the I-1 fault, so the new row alone pins it, as intended; the new gui row alone pins I-2.

## Checks that found no defect

- Kept first-Mint notes: the key is card text + digest + Mint count; `last_written` = key, `card_held` compares the same key, so the close question and the held-card test agree. The records written are those of the Mint that wrote the setup; the row proves stored notes == first Mint's text. A re-Mint after a failed Mint save still writes the latest notes (key equal, not held, `tried` skips autosave only). A change that clears the card still bumps the Mint count (new setup). No new way to lose work found.
- Save on the other screen while a failed Close shows, both directions. Create-open/Restore-screen: the new row. Mirror (Restore item open, Create screen, Close fails on Create's screen): no committed row, so I ran a probe (appended to the test file, run, reverted): Close -> T17b with `close_failed`; remove the `.tmp` folder; header Save -> file bytes changed, line reads T8b, `close_failed` false. PASS. Both directions follow because `begin_save_with` and `press_close_with` use the same `pending`, so the retried save is the one Close tried.
- The only other `header_save_for` callers (T24's Save, `on_mint_save`) run with no file open, where `other` is false; unaffected. The T17b "then save again" is followable with the header Save on both screens; T8b's "Close, beside Save" is followable (Close is on the same header).
- Amended SL-10/SL-11/SL-E31/SL-E32 text against code: SL-10 parenthesis, SL-E32 "Save on either screen ... once that save starts, the other screen reads T8b" (start clears `close_failed`, model.rs:1027; probe confirms), SL-E31 key/notes/close-question wording all match the code. `begin_save_with`'s doc and comment ("after a failed save of a Restore draft, a finishing save included") match `shape == Shape::Restore`.

## Findings

### M-1 (Minor): a second failure of the "save again" Save is invisible on the other screen
crates/mr-gui/src/save_load.rs:623-632 with model.rs:1027 and 797. On the screen that is not the open item's, T17b says "Move or rename it, then save again". If the holder presses Save before clearing the obstacle, the save starts (`close_failed` cleared), fails, and the line reads T8b again, not T17b/T17. Probe (both on Restore's screen, Create's item open, `.tmp` folder left in place): after Close, line = T17b, failed=true; after Save, line = T8b "Close the work open in this window first", failed=false (no failure text, no "Close without saving"); after the next Close, T17b again. Fails closed: the work stays due (the close/quit question still counts it unsaved), the holder reaches the failure again by Close, no printed command fails as printed. Conditions (each unusual): a failed Close on the screen that is not the open item's; Save pressed again with the obstacle still in place. The architect named this and left it (SL-10's rule for any failed save of the other screen's item). Fix wording if wanted: in SPEC SL-E32 add "a second failure of that Save leaves the other screen on T8b; its Close shows the failure again". Not gating.

### M-2 (Minor): two spec sentences still say the file holds the Mint's current kit notes
design/SPEC_gui_save_load_v0.md:440-441 ("its kit notes (kind 0x0009 ...: exactly the text "Save as text file..." writes") and L452-454 (the card's close question: "...counts as saved ... the file holds the same text"). After SL-E31 as amended, a Mint again at a later tip leaves the first Mint's notes, so the file need not hold "the same text" as the panel's current notes. SL-E31 (an erratum, to be folded by `saveload-errata-fold`) states the exception, so the contradiction is bounded; the fold's SL-11 L448 edit added the exception to one sentence only. Fix wording: L454 "the file holds the same text" -> "the file holds that card's kit notes (those of the Mint that wrote them, SL-E31)".

### N-1 (Nit): doc comment and mirror row
crates/refugium-view/src/saveload/format.rs:66 says the kit-notes record is "exactly the text "Save as text ..." writes", true only of the Mint that wrote it (same as M-2). And the mirror direction of SL-E32's Save (Restore item open, Close failing on Create's screen) has no committed row; my probe passes and the condition is one shared line, so a mutation on `item_on_restore() != on_restore` for that direction alone is the only gap.

## Not re-reported
Survivor model.rs:941 (filed saveload-arch-p4p5-fold2-autosave-back-to-failed), parked FOLLOWUPS, SL-E31/SL-E32 as choices.

0 C / 0 I / 2 M / 1 N
