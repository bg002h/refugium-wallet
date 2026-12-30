//! Words moved out of `refugium-view`'s `saveload/texts.rs` (SP-2.2: the items that follow the move rule).

/// T1: no open file and Create has input.
pub const T1: &str = "Not saved yet. Save once to turn on autosave.";

/// T2: autosave is on.
pub const T2: &str = "Autosave is on: <file name>.";

/// T3: under the Save dialog's password fields.
pub const T3: &str = "Forgetting this password loses the work saved in this file, never funds: your plates restore every Refugium.";

/// T4: the Save dialog's reason while "Save to" names no file.
pub const T4: &str = "Name the file.";

/// T5: the two passwords differ.
pub const T5: &str = "The two passwords differ. Type the password again in both fields.";

/// T6: a file exists at the path.
pub const T6: &str = "That file exists: open it, or choose another name";

/// T6b: the name is one Refugium uses for its own files.
pub const T6B: &str = "Refugium Wallet uses that name for its own files. Choose another name.";

/// T9: the Open dialog's reason while "Open from" names no file.
pub const T9: &str = "Name the file.";

/// T10: no file at the path.
pub const T10: &str = "There is no file at <path>.";

/// T14: the file holds nothing this version can open.
pub const T14: &str = "This file holds nothing this version of Refugium Wallet can open.";

/// T11: the lock is held by another window (Open, and the Save dialog).
pub const T11: &str =
    "This file is already open in another Refugium Wallet window. Close it there first.";

/// T13: the one failure of opening.
pub const T13: &str = "Wrong password, or this is not a readable Refugium Wallet save file. A damaged file and a file from a newer version give the same message.";

/// T17: a write failed.
pub const T17: &str = "Refugium Wallet could not write <path>: <error>.";

/// T17b: a save's `.tmp` name is taken by an entry Refugium did not leave (SL-E22).
pub const T17B: &str =
    "Not saved: something is in the way at <path>. Move or rename it, then save again.";

/// T18: a read failed.
pub const T18: &str = "Refugium Wallet could not read <path>: <error>.";

/// T19: the lock failed for a reason other than another window.
pub const T19: &str = "Refugium Wallet could not lock <path>: <error>.";

/// A file that holds a private key is not opened.
pub const HOLDS_KEY: &str = "This file holds a private key. Refugium Wallet never takes one, so it does not open this file, and nothing in it has changed. Whoever has the file and its password can read the key. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

/// A save that would put a private key in the file is not made.
pub const SAVE_HOLDS_KEY: &str = "Not saved: your work holds a private key, and Refugium Wallet never writes one to a file. Take the key out and save again. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

/// T20: the open file changed or moved.
pub const T20: &str = "Not saved: <file name> changed or moved since it was opened. Save again to save your work in a new file.";

/// T21: the work is too large for a save file.
pub const T21: &str = "Not saved: this work is too large for a save file.";

/// T29: an export's path is a save file a window has open (SL-E23).
pub const T29: &str = "This is the open save file. Choose another name.";

/// T49: an export's check could not tell whether its path is the open save file (SL-E39, SL-E40).
pub const T49: &str = "Refugium Wallet could not check whether <path> is the open save file: <error>. Choose another name.";

/// T50: an export's path is a file another window or program holds (SL-E40).
pub const T50: &str = "This file is open in another Refugium Wallet window or in another program. Choose another name.";

/// T25: the Save dialog's "Save to" folder looks synced (SL-12); `<component>` is
/// the piece that names the service.
pub const T25: &str =
    "This folder looks synced (<component>): a copy of the file may leave this computer.";

/// T26: a weak password on Signet (SL-13).
pub const T26: &str =
    "This password is weak. That is fine for testing on Signet; on mainnet, choose a stronger one.";

/// T27: a weak password on every other network (SL-13, SL-E26).
pub const T27: &str = "This password is weak: anyone with a copy of this file can guess passwords on their own computer, offline and without limit.";

/// T51: an empty Password (MOH A5, E-MOH-9); it replaces T26 and T27 on every network.
pub const T51: &str = "No password: anyone with a copy of this file can read it and see this wallet's coins. It holds no seed.";

/// T22: Delete's question (SL-9); `<name>` is the row's name.
pub const T22: &str = "Delete draft '<name>'? This cannot be undone.";

/// T23: the warning above Mint while no file is open (SL-11).
pub const T23: &str = "Not saved yet: after Mint, Refugium Wallet offers to save this Refugium.";

/// T24: the question after a Mint with no file open (SL-11).
pub const T24: &str = "Save this Refugium? It records your plates. Losing it never loses funds.";

/// T28: Close with a Minted card not saved (SL-9, phases 3 and 4).
pub const T28: &str = "Close this work? The Refugium is not saved anywhere.";

/// T17c: T17b's Delete form, a Delete's `.tmp` name taken (SL-9, SL-E28).
pub const T17C: &str =
    "Not deleted: something is in the way at <path>. Move or rename it, then delete again.";

/// T20b: T20's Delete form, the open file changed or moved (SL-9, SL-E28).
pub const T20B: &str =
    "Not deleted: <file name> changed or moved since it was opened. Open it again, then delete.";

/// T8b: Save on a screen while the open item is the other screen's (SL-10).
pub const T8B: &str = "Close the work open in this window first (Close, beside Save).";

/// T30: the question on opening a minted setup that can continue (SL-11); `<name>` is
/// the item's name.
pub const T30: &str =
    "<name> is minted. Continue at <step>, or open it in Restore to watch its wallet?";

/// T31: the replay did not give the card the file holds (SL-11).
pub const T31: &str = "This version of Refugium Wallet cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet.";

/// The list's kind word of a finished setup that can continue (SL-9).
pub const KIND_MINTED_UNENGRAVED: &str = "Minted Refugium, can continue";

/// T32M: stands before T32 to T35 while a Mint runs for the open work (SL-5); `<name>` is the open
/// file, or the name the work's file would give it.
pub const T32M: &str = "A Mint is running for <name>. Opening another wallet stops it.";

/// T42M: T32M before the New question's texts, T42 to T45 (FIX D4).
pub const T42M: &str = "A Mint is running for <name>. Starting a new one stops it.";

/// T28M: T32M before the header Close's question (SL-9): T28, T28S, T36 or T37.
pub const T28M: &str = "A Mint is running for <name>. Closing it stops it.";

/// T28S: header Close while a Mint runs and nothing else would ask (SL-9).
pub const T28S: &str = "Close <file name>? Your work is saved in it first.";

/// T32: Open saved work while saved work is open (SL-5, SL-E35); `<file name>` is the open file.
pub const T32: &str = "Close <file name> and open another file? All your work is saved in it: there is no unsaved work.";

/// T33: Open saved work while Create's work is not saved (SL-5, SL-E35).
pub const T33: &str = "Close your work and open another file? Your work in Create is not saved.";

/// T33's Restore form: Restore's work is not saved.
pub const T33_RESTORE: &str =
    "Close your work and open another file? Your work in Restore is not saved.";

/// T34: T33 with a minted Refugium not saved anywhere (SL-5, SL-E35).
pub const T34: &str = "Close your work and open another file? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both.";

/// T34's Restore form.
pub const T34_RESTORE: &str = "Close your work and open another file? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both.";

/// T35: only a minted Refugium is not saved (SL-5, SL-E35).
pub const T35: &str = "Close your work and open another file? The Refugium you minted is not saved anywhere: Close without saving loses it.";

/// T36: T15 asked by a failed header Close, which ends the work, never the window (SL-9).
pub const T36: &str = "Close this work? Your work in Create is not saved.";

/// T36's Restore form.
pub const T36_RESTORE: &str = "Close this work? Your work in Restore is not saved.";

/// T37: T16 asked by a failed header Close (SL-9).
pub const T37: &str =
    "Close this work? Your work in Create is not saved, and the Refugium is not saved anywhere.";

/// T37's Restore form.
pub const T37_RESTORE: &str =
    "Close this work? Your work in Restore is not saved, and the Refugium is not saved anywhere.";

/// T38: the Save as dialog's first line; `<file name>` is the open file.
pub const T38: &str =
    "Save your work as a new file, with its own password. <file name> closes and stays as it is.";

/// T39: the save line when Create's work is a different Refugium from the one the file holds.
pub const T39: &str = "Not saved: <file name> keeps the Refugium you minted, so this change makes a new Refugium. Save to put it in a new file.";

/// T39R: T39 for Restore's work.
pub const T39_RESTORE: &str = "Not saved: <file name> keeps its Refugium, so a changed Refugium plate or Refugium digest is a new Refugium. Save to put it in a new file.";

/// T40: the save line when a change is due in a file that holds more than one Refugium.
pub const T40: &str = "Not saved: <file name> holds more than one Refugium, so this version does not write it. Save to put your work in a new file.";

/// T41: above the list of a file that holds more than one Refugium.
pub const T41: &str = "<file name> was saved by an earlier version and holds more than one Refugium. This version keeps one Refugium in each file: open one, then Save puts it in a file of its own. Only Delete changes <file name>.";

/// T41H: in T41's place when the file holds saved work that this window cannot open.
pub const T41H: &str = "<file name> also holds saved work that this window cannot open, so it is not in this list. A newer or an earlier version may have made it, or it is for another network. It stays in the file. This version keeps one Refugium in each file: open one, then Save puts it in a file of its own. Only Delete changes <file name>.";

/// T42: the New question, everything saved.
pub const T42: &str = "Close <file name> and start a new Refugium? All your work is saved in it: there is no unsaved work.";

/// T43: the New question, Create's work not saved.
pub const T43: &str = "Close your work and start a new Refugium? Your work in Create is not saved.";

/// T43R: T43 for Restore's work.
pub const T43_RESTORE: &str =
    "Close your work and start a new Refugium? Your work in Restore is not saved.";

/// T44: the New question, Create's work and the minted Refugium not saved.
pub const T44: &str = "Close your work and start a new Refugium? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both.";

/// T44R: T44 for Restore's work.
pub const T44_RESTORE: &str = "Close your work and start a new Refugium? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both.";

/// T45: the New question, only the minted Refugium not saved.
pub const T45: &str = "Close your work and start a new Refugium? The Refugium you minted is not saved anywhere: Close without saving loses it.";

/// T46: the save line of a file that holds more than one Refugium while nothing is due.
pub const T46: &str = "<file name> holds more than one Refugium, so this version does not write it. Save to put this one in a file of its own.";

/// T47a: the window title with a file open.
pub const T47A: &str = "<file name> - Refugium Wallet";

/// T47b: the window title while work is not saved.
pub const T47B: &str = "Not saved - Refugium Wallet";

/// T47c: the window title with no file open.
pub const T47C: &str = "Refugium Wallet";

/// T48a: the file line.
pub const T48A: &str = "Open file: <file name>.";

/// T48b: the file line of a file this version does not write.
pub const T48B: &str = "Open file: <file name>, which this version does not write.";

/// T48c: the file line, Create's work not saved.
pub const T48C: &str = "Your work in Create is not saved.";

/// T48d: the file line, Restore's work not saved.
pub const T48D: &str = "Your work in Restore is not saved.";

/// T48e: the file line, Create's work and the minted Refugium not saved.
pub const T48E: &str = "Your work in Create and the Refugium you minted are not saved.";

/// T48f: the file line, Restore's work and the minted Refugium not saved.
pub const T48F: &str = "Your work in Restore and the Refugium you minted are not saved.";

/// T48g: the file line, only the minted Refugium not saved.
pub const T48G: &str = "The Refugium you minted is not saved anywhere.";

/// The header button that saves the work as a new file.
pub const LABEL_SAVE_AS: &str = "Save as\u{2026}";

/// The New question's first button.
pub const LABEL_CLOSE_AND_START: &str = "Close and start";

/// The start screen's first button while the window holds work.
pub const LABEL_RETURN_TO_WORK: &str = "Return to your work";

/// FH-01: the overview's title, not minted; `<file name>`.
pub const FH_01: &str = "<file name>: your Refugium (not minted yet)";

/// FH-02: the overview's title, minted; `<file name>`.
pub const FH_02: &str = "<file name>: your Refugium (minted)";

/// FH-03: the Refugium row's title; its line is "<n> people . epoch length ...".
pub const FH_03: &str = "The Refugium itself";

/// FH-04: a row's Edit button.
pub const FH_04: &str = "Edit";

/// FH-06: the add button.
pub const FH_06: &str = "+ Add a refuge";

/// FH-09: the start screen's and the overview's new-work button.
pub const FH_09: &str = "Create a Refugium";

/// FH-11: add stage 1's title.
pub const FH_11: &str = "Name the new refuge";

/// FH-12: add stage 2's title; `<name>`.
pub const FH_12: &str = "Start <name> from";

/// FH-13: the copy row's title; `<refuge name>`.
pub const FH_13: &str = "A copy of <refuge name>";

/// FH-13's second line.
pub const FH_13_SUB: &str = "Its spending paths, copied; you can change them after.";

/// FH-14: add stage 3's title; `<name>`.
pub const FH_14: &str = "Where does <name> sit?";

/// FH-15: the save line of a target; `<target>`.
pub const FH_15: &str = "Editing <target>.";

/// FH-16: the conversion confirm of a preset draft.
pub const FH_16: &str = "<file name> changes from <preset title> to Build my own. <preset title> becomes its first refuge, and the keys you set at step 4 are cleared. Change it?";

/// FH-17: the delete question; `<name>`, `<file name>`.
pub const FH_17: &str =
    "Delete <name>? Its settings are removed from <file name>. This can't be undone.";

/// FH-17 (keys): added to the delete question when the Delete also clears key records;
/// `<names>` is the seats' names as the cleared-keys notice gives them.
pub const FH_17_KEYS: &str =
    "Deleting it also clears the key record of <names> at step 4: you paste each again there.";

/// FH-18: Delete disabled on the last refuge.
pub const FH_18: &str = "A Refugium needs at least one refuge, so the last one cannot be deleted.";

/// FH-19: Check found nothing.
pub const FH_19: &str = "Ready to mint.";

/// FH-20: Check's heading above its list.
pub const FH_20: &str = "Not ready to mint:";

/// FH-21: a refuge locked while another target is edited; `<target>`, `<refuge name>`.
pub const FH_21: &str =
    "Locked while you edit <target>. To change <refuge name>, press Done, then Edit on its line.";

/// FH-22: steps 1 and 2 locked while a refuge is edited; `<refuge name>`.
pub const FH_22: &str = "Locked while you edit <refuge name>: a change here changes every refuge. To change it, press Done, then Edit on The Refugium itself.";

/// FH-23: step 1 locked while the Refugium row is edited, Build my own.
pub const FH_23: &str = "Each refuge picks its own start now: Build my own or a copy of another refuge. Press Done, then + Add a refuge.";

/// FH-24: the minted line (D13).
pub const FH_24: &str =
    "This Refugium is minted; its cards are made. Changing it means minting a new Refugium.";

/// FH-25: the placeholder button.
pub const FH_25: &str = "Add a refuge (addendum)";

/// FH-26: add disabled on a preset draft (made before the Shape; RW-1 refuses these with
/// RF-G9).
pub const FH_26: &str =
    "To combine named presets, edit The Refugium itself and choose Add another preset on Start.";

/// SH-5: the Save dialog's title when Approve opened it with no file open.
pub const SAVE_FIRST_TITLE: &str = "Save this Refugium first";

/// RF-G10 (SH-5): Approve on the sitting page, the save cancelled.
pub const RF_G10: &str = "Not approved: save the Refugium to a file to approve it.";

/// RF-G9: an old Create draft (schema 1 to 4) is not loaded (SH-0, D15); the Open dialog shows
/// this text and the file is not changed.
pub const RF_G9: &str = "This Create draft was saved by an earlier version of Refugium Wallet, which made wallets another way. This version does not continue it, and nothing in the file has changed. Start a new Refugium in Create. If a sitting was already run for this draft, its wallet is never used: destroy every plate and paper of the seeds made in that sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it.";

/// RF-G9b: a finished setup made by the old Mint is not continued in Create (SH-0, DS-23,
/// PARK-2); its question shows this text, the file is not changed, and it still opens in Restore.
pub const RF_G9B: &str = "This Refugium was set up by an earlier version of Refugium Wallet. This version does not continue its setup, and nothing in the file has changed. Its wallet may already hold coins: keep every plate and paper made for it, and open it in Restore to watch it.";

/// FH-27: rename disabled on a preset draft.
pub const FH_27: &str = "A preset refuge keeps the preset's name.";

/// FH-28: the placeholder's line (D15, Brian 2026-11-22).
pub const FH_28: &str = "Adding a refuge to a minted Refugium (an addendum) is not available in this version yet. The cards you already made are not changed.";

/// FH-29: Check on a minted file, nothing found.
pub const FH_29: &str = "All checks pass. This Refugium is minted; its cards are made.";

/// The save line after a save inside a target (D6, "Saved"): decided by the builder.
pub const FH_SAVED: &str = "Saved";
pub const SAVE_NOT_STARTED: &str = "Save could not start. Save again.";

// Words of refugium-view `saveload/file.rs` (Studio P0, B-18).
pub const KEY_LENGTH: &str = "key length";

// Words of refugium-view `saveload/format.rs` (Studio P0, B-18).
pub const RECORD_2: &str = "Record";

// Words of refugium-view `saveload/items.rs` (Studio P0, B-18).
pub fn last_saved_2(p1: impl std::fmt::Display) -> String {
    format!("Last saved {}", p1)
}
pub const CREATE_DRAFT: &str = "Create draft";
pub fn step_2(n: impl std::fmt::Display, title: impl std::fmt::Display) -> String {
    format!("Step {n}: {title}")
}
pub const RESTORE_DRAFT: &str = "Restore draft";
pub fn step_3(n: impl std::fmt::Display, title: impl std::fmt::Display) -> String {
    format!("Step {n}: {title}")
}
pub const FINISHED_REFUGIUM: &str = "Finished Refugium";
pub fn step_4(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("Step {}: {}", p1, p2)
}
pub const FINISHED_REFUGIUM_2: &str = "Finished Refugium";
pub fn refugium_2(p1: impl std::fmt::Display) -> String {
    format!("Refugium {}", p1)
}
pub const CREATE_DRAFT_2: &str = "Create draft";

// Words of refugium-view `saveload/model.rs` (Studio P0, B-18).
pub fn this_file_contains_work_open_a(network: impl std::fmt::Display) -> String {
    format!(
        "This file contains {network} work. Open a {network} window from Start, then open this file there."
    )
}
pub const FILE_NAME_2: &str = "file name";
pub const FILE_NAME_3: &str = "file name";
pub const FILE_NAME_4: &str = "file name";
pub const FILE_NAME_5: &str = "file name";
pub const FILE_NAME_6: &str = "file name";
pub const FILE_NAME_7: &str = "file name";
pub const FILE_NAME_8: &str = "file name";
pub fn continue_at(p1: impl std::fmt::Display) -> String {
    format!("Continue at {}", p1)
}
pub const FILE_NAME_9: &str = "file name";
pub const DASHBOARD_2: &str = "Dashboard";
pub fn dashboard_2(stem: impl std::fmt::Display) -> String {
    format!("Dashboard \u{b7} {stem}")
}
pub const FILE_NAME_10: &str = "file name";

// Words of refugium-view `saveload/model/overview.rs` (Studio P0, B-18).
pub const FILE_NAME_11: &str = "file name";
pub const FILE_NAME_12: &str = "file name";
pub const THE_REFUGIUM_ITSELF: &str = "the Refugium itself";
pub const THE_REFUGIUM_ITSELF_2: &str = "the Refugium itself";
pub const FILE_NAME_13: &str = "file name";

/// A saved setup or Restore draft whose card this release does not read:
/// the codec's sentence, then that the file is as it was
/// (`SPEC_versioning_v0_1.md` R57).
pub fn unread_saved_card(sentence: &str) -> String {
    format!("{sentence} Nothing in the file has changed.")
}
