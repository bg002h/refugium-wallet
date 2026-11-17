**⚠ 2 Important: the Continue label names a step Build my own does not have, and T31 uses "Refugium" in two senses and reads as a loss.**

# Wording review: the reopen question's holder texts

Reviewer: Claude Opus 5.5 (claude-opus-5-5), medium effort, 2026-11-16. This is a first-round review, so no finding comes from an earlier fix commit.
Scope: refugium-wallet worktree /scratch/cache/wt-rw-fix-reopen, branch fix/reopen-unengraved, head d0da4e7 (read only). Wording only.
Read: design/FIX_gui_reopen_unengraved.md D1-D11, S2-S9; design/SPEC_gui_save_load_v0.md §SL-9 to §SL-11; crates/refugium-view/src/saveload/texts.rs:104-110; crates/mr-gui/ui/round/save_dialog.slint:308-332; crates/refugium-view/src/create/texts.rs:440-450; crates/refugium-view/src/create/menu/mod.rs:38-49; crates/refugium-view/src/restore/texts.rs:8-30.

## Important

### I1. "Continue at Plate plan" names a step that Build my own does not have
- Text: the button "Continue at Plate plan" (save_dialog.slint:319) and the same words inside T30 (texts.rs:106). FIX D4, S4 and spec §SL-9 use them too.
- Problem: in a Build my own Refugium, Continue opens step 6, "Backup kits" (FIX D4; spec §SL-11 S4: "step 6 (Backup kits) for Build my own"). The Build my own rail has no step called "Plate plan" (`BMO_STEP_TITLES`, create/menu/mod.rs:38-49: ... "Check and mint", "Backup kits", "Engrave" ...). The list row for the same item reads "Step 6: Backup kits" (spec §SL-9). So the Build my own holder sees "Step 6: Backup kits" on the list row, then a button promising "Plate plan", and then lands on "Backup kits". The modal promises a step the holder never reaches, and on one path it contradicts the list.
- Brian's direction stays unchanged for a preset Refugium. Only the step's name changes with the entry, which is what the list row already does.
- Fix: the button and T30 name the step that Continue opens, which is the rail title of step 5 (preset) or step 6 (Build my own):
  - Preset: button "Continue at Plate plan"; T30 "<name> is minted, and no engraving is recorded. Continue at Plate plan, or open it in Restore to watch its wallet?" (this is unchanged).
  - Build my own: button "Continue at Backup kits"; T30 "<name> is minted, and no engraving is recorded. Continue at Backup kits, or open it in Restore to watch its wallet?"
  - Spec wording for S4 and §SL-19: T30 "<name> is minted, and no engraving is recorded. Continue at <step>, or open it in Restore to watch its wallet?", where `<step>` is "Plate plan" for a preset's setup and "Backup kits" for Build my own's (the titles §SL-9's list row shows). The button reads "Continue at <step>". The other places that name the button by its literal label (S4's "disables "Continue at Plate plan"", D5, D7, S9) say "Continue at <step>" instead.
- Grade: Important (the text is wrong on the Build my own path, and the screen promises one step while the list names another).

### I2. T31 uses "Refugium" twice with two meanings, and reads as if something is lost
- Text: T31 "This version of Refugium cannot make this Refugium plate again from its saved inputs. Open it in Restore to watch its wallet." (texts.rs:108)
- Problems:
  1. "Refugium" means the app in "This version of Refugium" and the holder's thing in "this Refugium plate", both in one sentence. The modal above it also reads "Minted Refugium" on the list. The brief counts a word with two meanings on one screen as Important.
  2. "cannot make this Refugium plate again" can be read as "your plate cannot be recovered" or "your plate is wrong". A holder who has already engraved the plate outside the app (D10 allows this) may decide the plate is bad, or that the wallet is lost. In fact nothing is lost: the file still holds the card and its digest, and Restore uses them (D7, §SL-10).
  3. "its saved inputs" makes "its" refer to the plate. The inputs are saved in the file.
  4. The text does not say what stopped working. The button above it is now disabled (D7). Saying that Continue cannot run explains why the button is greyed out.
- Fix: T31 "This version of the app cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet."
  - This avoids naming the step, so it is right on both rails (see I1), and "the app" sidesteps the clash between the two senses of "Refugium".
  - If Brian wants the app called "Refugium" everywhere (T14 reads "This version of Refugium ..."), the other way out is "This version of Refugium cannot rebuild this setup's plates ...". But that brings back "setup", which the settled vocabulary drops. "The app" is my recommendation. Choosing between them is a product point for Brian.
- Grade: Important.

## Minor
- M1. The list kind "Minted Refugium, not engraved" (texts.rs:110) states as fact something the app cannot know. D10 says the plates may have been engraved outside the app, and T30 is careful to say "no engraving is recorded". One flow therefore says both "not engraved" and "no engraving is recorded". Replacement: "Minted Refugium, engraving not recorded".
- M2. Collisions for the later rename FIX: next to the new texts, the holder sees "setup" in the item name ("Setup <8 chars>", §SL-9 Names, which is T30's `<name>`), in the kind "Finished setup", and in Restore's button "Watch this setup" (restore/texts.rs:30). T30 will read "Setup 1a2b3c4d is minted, ..." until that FIX lands.
- M3. "Open in Restore to watch its wallet" does not say that Restore then asks for each seat's mk1 plate (step 3, Plates; restore/texts.rs:20-21, `record_refusal`). A holder who has not made the plates yet presses "Open in Restore" and is stopped on step 3. Optional addition to T30: "... or open it in Restore, with its plates, to watch its wallet?"
- M4. "minted" is the Create rail's own word ("Check and mint"). An heir who never used Create may not know it. It is acceptable because the default button leads back to that rail. No change is required.

## Nit
- N1. The Create rail's buttons read "Continue to <step>" (create/mod.rs:1118, create/menu/mod.rs:107), while this button reads "Continue at <step>". "At" fits resuming better and is Brian's choice, so keep it.

## Final recommended wording

| Text | Where | Recommended |
|---|---|---|
| T30 (preset) | texts.rs:106 | "<name> is minted, and no engraving is recorded. Continue at Plate plan, or open it in Restore to watch its wallet?" (unchanged) |
| T30 (Build my own) | texts.rs:106 | "<name> is minted, and no engraving is recorded. Continue at Backup kits, or open it in Restore to watch its wallet?" |
| Button 1 (primary, default) | save_dialog.slint:319 | "Continue at Plate plan" (preset) / "Continue at Backup kits" (Build my own) |
| Button 2 | save_dialog.slint:325 | "Open in Restore" (unchanged) |
| Button 3 | save_dialog.slint:330 | "Go back" (unchanged) |
| T31 | texts.rs:108 | "This version of the app cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet." |
| List kind | texts.rs:110 | "Minted Refugium, engraving not recorded" |

No commands or RED rows are prescribed, so there is nothing to run.

C / I / M / N: 0 / 2 / 4 / 1
