//! The words of the Kits page: spec `SPEC_kits_slice1_v0_1.md` sections 5 to 7.
//! `<...>` stands for a value the caller fills in.

/// KP-01.
pub const KP_01: &str = "This Refugium has one card for all its wallets. Everyone who has a kit can see every wallet in it. [Keep it, and look after the kits] [Make new wallets and move the coins] [Not now]";
/// KP-02.
pub const KP_02: &str = "A new Refugium with the same people can be made with Create. Move each wallet in its own payment, and keep the old card until every old wallet is empty. People who hold an old kit can watch the coins leave and see where they go. Today's version still makes one card for all wallets, so wait if hiding wallets is your reason.";
/// KP-03.
pub const KP_03: &str = "Kits need everyone's public key and check number. Missing: <list, as SEED F (bob): key, check number>. Open Restore and add them from your key plates or your kit notes.";
/// KP-04.
pub const KP_04: &str = "This Refugium was opened without its kit notes, so it does not know the names. Who holds SEED <L>?";
/// KP-05.
pub const KP_05: &str = "Which of these seeds is yours?";
/// KP-94.
pub const KP_94: &str = "You gave the name <name> to two seeds. Is this one person? [Yes, one person] [No, change a name]";
/// KP-96.
pub const KP_96: &str = "A name here can have letters, digits, spaces and these signs: . , ' - \u{2019} _ ( ). Take out <character>.";
/// KP-96a.
pub const KP_96A: &str = "A name here has at most 64 characters. This one has <n>.";
/// KP-93.
pub const KP_93: &str =
    "An extra seed plate is a full secret. Destroy it, or use it for that person's kit.";
/// KP-93 once the coins have moved: no kit is made with it here any more.
pub const EXTRA_PLATE_OLD_KIT: &str = "An extra seed plate is a full secret. Destroy it.";
/// KP-97, before the warning for the kit's state.
pub const KP_97: &str = "This check file is for SEED <L>, and <name>'s kit is <gone, an old kit, given or packed>. Nothing was marked.";
/// KP-98.
pub const KP_98: &str = "<name>'s kit is gone. It opened wallets that are empty now. Make the new kit on the new Refugium's Kits page.";
/// KP-99.
pub const KP_99: &str = "<name>'s kit has a card that is too long for one load of the SeedHammer, so no file was saved for it. Choose Print <name>'s cards and keys instead: they are checked here in the same way.";
/// KP-06.
pub const KP_06: &str = "The kits kept here belong to an earlier card of this Refugium. Start a new list for this card? The old list is then removed, but a kit marked lost and a seal found open stay, for everyone who has one of those seeds. [Start a new list] [Cancel]";
/// On the list after KP-06: a lost kit of the earlier list that fits nobody here (PROPOSED wording, with KP_06B).
pub const KP_06A: &str = "The list of the earlier card says that <name>'s kit was lost, and nobody here fits that. If someone here has that seed now, open their kit, choose This kit is gone and answer It was lost or stolen, or I am not sure. Until then nothing here stops a new kit with it.";
/// KP-06a for a seal found open.
pub const KP_06B: &str = "The list of the earlier card says that the seal of <name>'s kit was found open, and nobody here fits that. If someone here has that seed now, open their kit, choose This kit is gone and answer It was lost or stolen, or I am not sure. Until then nothing here stops a new kit with it.";
/// KP-07.
pub const KP_07: &str = "This list was kept by a newer Refugium Wallet. You can read it here. To change it, update this program.";
/// KP-08.
pub const KP_08: &str =
    "Save this Refugium to a file first. The page must remember which plates were checked. [Save]";
/// KP-09.
pub const KP_09: &str =
    "Your backup is what your box holds: every seed plate and the wallet card. Kits are optional.";
/// KP-10.
pub const KP_10: &str = "Where is <name>'s seed plate, SEED <L>, now? [In my box] [<name> has it]";
/// KP-11.
pub const KP_11: &str =
    "Was <name>'s bag already sealed when this Refugium was made? [Yes, it is sealed] [No]";
/// KP-12.
pub const KP_12: &str = "Then <name>'s kit counts as given. You cannot make another plate of SEED <L>: it is not here. If <name> loses it, you cannot replace it. [<name> has it] [Cancel]";
/// KP-95.
pub const KP_95: &str = "Then you cannot make another plate of SEED <L>: it is not here. If <name> loses it, you cannot replace it. <name>'s kit still needs its own plate of <SEED G>. [<name> has it] [Cancel]";
/// KP-13.
pub const KP_13: &str = "Your box needs the card with <name>'s key. Without it, and without this file, your box opens no wallet of this Refugium, not even one that is only yours. [Check it now] [Later]";
/// KP-14.
pub const KP_14: &str = "Leave the bag sealed: do not open it. SEED <L> is in its own envelope outside the bag. When the second plate is checked, put it and this page in one envelope marked <NAME>, SECRET, and keep that envelope with the bag, never in it.";
/// KP-20.
pub const KP_20: &str = "<name>'s kit needs its own plate of SEED <L>. It is made on the offline computer, from the plate in your box. Your plate stays yours. 1. Save the kit request to the stick. 2. On the offline computer run: <command> 3. Bring the stick back and choose Read a check file.";
/// KP-18.
pub const KP_18: &str = "Is there still a locked seed on your SeedHammer, from a sitting that stopped? Making the new plate replaces it. [No] [Yes, and I still have to cut it] [Yes, and I do not need it any more] [I am not sure]";
/// KP-18a.
pub const KP_18A: &str = "Cut those plates first. Open Sealed Payload on the SeedHammer and type the words from your paper. Nothing was erased. Come back when every plate is cut and checked.";
/// KP-18b.
pub const KP_18B: &str = "Then clear it. On the offline computer, connect the SeedHammer with BOOTSEL held and run: mr-sitting erase-sealed Then destroy the paper with its words.";
/// KP-18c.
pub const KP_18C: &str = "Then keep it as it is for now. Count the seed plates of your last sitting. If one is missing, cut it from the SeedHammer first. If all are there and checked, choose: Yes, and I do not need it any more.";
/// KP-19.
pub const KP_19: &str =
    "Seed plate: not known. Look for an envelope marked <NAME>, SECRET before you make another.";
/// KP-20a.
pub const KP_20A: &str = "If it says unrecognized subcommand, the offline stick is older than this program: make a new stick first.";
/// KP-21.
pub const KP_21: &str = "This saves one file for each person whose kit is still being made, all in one trip. They hold no secret: only the card and the public keys.";
/// KP-22.
pub const KP_22: &str = "On the offline computer, hold the SeedHammer's BOOTSEL button while you plug it in. Then run: <command> Cut only if the SeedHammer shows this Payload Digest: <digest>";
/// KP-23.
pub const KP_23: &str = "On the SeedHammer choose Engrave kit. It should say <N> cards. Stop between plates, never in the middle of one. It forgets what is cut when it is switched off; this page does not. Next card to cut: CARD <k>/<N>, <what it is>.";
/// KP-24.
pub const KP_24: &str = "Check each plate while the next one cuts. A plate holds several long codes, each starting mk1 or mr1 and running over several rows. For each code, type its last 6 characters: the ones just before the next mk1 or mr1, or at the very end. Then look along every row for a letter you cannot read.";
/// KP-25.
pub const KP_25: &str = "Do you already have <name>'s cards from the first sitting? Then check those here; nothing has to be cut again. [Check them] [Cut new ones]";
/// KP-26.
pub const KP_26: &str =
    "<file> exists and is different. Nothing was overwritten. Choose another folder.";
/// KP-27.
pub const KP_27: &str = "This check file is not from this Refugium. Nothing was marked.";
/// KP-27a.
pub const KP_27A: &str =
    "This is not a check file this program reads (line <n>: <reason>). Nothing was marked.";
/// KP-28.
pub const KP_28: &str = "This check file belongs to a request this program did not save, or to one that was changed. Nothing was marked. Save the kit request again and run the kit sitting with it. A second plate you already have can be checked with the answer have.";
/// KP-29.
pub const KP_29: &str = "This kit request is used up for SEED <L> since <day>: a check file was read, or a new kit was started. Nothing was changed. Save the kit request again and run the kit sitting with it. Answer have only if you still have the second copy you want checked; if it was destroyed, answer steel or paper.";
/// KP-30.
pub const KP_30: &str = "The file says: a second copy of SEED <L> (<name>), on <steel, paper or your own copy>, was typed back in full and matched. This program cannot see the plate. A file alone can be changed by anyone who has the stick, so type the check code you wrote down from the offline computer's screen:";
/// KP-31.
pub const KP_31: &str = "The code does not fit this file. Nothing was marked. Look at your paper again. If it is right, the file was changed or is another run's: save the kit request again, run the kit sitting with it and answer have.";
/// KP-32.
pub const KP_32: &str = "SEED <L>, <name>: second copy checked on the offline computer.";
/// KP-33.
pub const KP_33: &str = "The SeedHammer was not erased. Run mr-sitting erase-sealed on the offline computer until it says blank, before the SeedHammer leaves your hands.";
/// KP-40.
pub const KP_40: &str = "Card <k> of <N>, <what it is>: <m> of <M> codes found.";
/// KP-41.
pub const KP_41: &str = "A code never contains <character>. Look at the steel again.";
/// KP-41a.
pub const KP_41A: &str = "That is only <n> characters. Type the last 6 of the code.";
/// KP-42.
pub const KP_42: &str = "That code is already ticked.";
/// KP-43.
pub const KP_43: &str = "That is <name>'s own key. It is on no plate of this kit; it goes on the page. Whose kit is this plate from?";
/// KP-44.
pub const KP_44: &str = "No plate ends like this. Look again. If the steel is wrong, cut this card again: choose the same card on the SeedHammer, then go back, or the cards after it are cut again too. Bend the bad plate so it cannot end up in a bag.";
/// KP-45.
pub const KP_45: &str =
    "Two plates end like this. Type the last <10 characters, or the whole code>.";
/// KP-46.
pub const KP_46: &str = "Clear the SeedHammer when you are done: it still shows which wallets exist. On the offline computer run: mr-sitting kit-wipe";
/// KP-50.
pub const KP_50: &str =
    "<name>'s plates and page work: <every wallet, or every wallet of the person> open.";
/// KP-50a.
pub const KP_50A: &str =
    "<name>'s plates and page do not open <wallet>: <mr's first line>. The page was not made.";
/// KP-51.
pub const KP_51: &str = "<name>'s seed needs a passphrase that is on no plate. How will <name> get it after you are gone? Write that down somewhere other than this bag. Type arranged:";
/// KP-52.
pub const KP_52: &str = "<name>'s seed needs a passphrase that is on no plate. Tell <name> in person. Never write it on this page or put it with the plate.";
/// KP-53.
pub const KP_53: &str = "<name>'s page needs the address to download this program, and this version has none. The page cannot be made yet. Everything else on this kit can go on.";
/// KP-54.
pub const KP_54: &str = "This version cannot write the steps <name> would need for one way to spend: <the CV line of that path, with its full stop> The page cannot be made yet. Everything else on this kit can go on.";
/// KP-55.
pub const KP_55: &str = "The page waits for a synced node (Node: <state>). It says from when people can spend, and that depends on where the coins are now.";
/// KP-94 with more than two seeds.
pub const KP_94_MANY: &str = "You gave the name <name> to <n> seeds. Is this one person? [Yes, one person] [No, change a name]";
/// KP-95 when two or more seeds stay in the kit.
pub const KP_95_MANY: &str = "Then you cannot make another plate of SEED <L>: it is not here. If <name> loses it, you cannot replace it. <name>'s kit still needs its own plates of <SEED G>. [<name> has it] [Cancel]";
/// KP-14 with two seeds of the kit.
pub const KP_14_TWO: &str = "Leave the bag sealed: do not open it. SEED F and SEED G are in their own envelopes outside the bag. When the second plates are checked, put them and this page in one envelope marked <NAME>, SECRET, and keep that envelope with the bag, never in it.";
/// Spec 5.5, S2.
pub const STATE_OLD_KIT: &str = "old kit";
/// Spec 5.5, S4.
pub const STATE_PACKED_NOT_GIVEN: &str = "packed, not given";
/// Spec 5.5, S5.
pub const STATE_READY: &str = "ready to pack";
/// Spec 5.5, S6.
pub const STATE_WAITING: &str = "waiting for its seed plate";
/// Spec 5.5, S7.
pub const STATE_CARDS: &str = "<n> of <N> cards checked";
/// Spec 5.5, S7, added when every seed of the kit is checked.
pub const STATE_SEED_CHECKED: &str = ", seed plate checked";
/// Spec 5.5, S8.
pub const STATE_NOT_STARTED: &str = "not started";
/// Spec 5.5, S1.
pub const BUTTON_NEW_KIT: &str = "Make a new kit";
/// A person's page: the kit is lost or destroyed (spec 10.1).
pub const BUTTON_GONE: &str = "This kit is gone";
/// A packed or given kit is in the wrong hands (spec 10.2).
pub const BUTTON_SOMEBODY: &str = "Someone else got this kit";
/// Spec 5.5, S3.
pub const BUTTON_LOOK: &str = "Look at it";
/// Spec 5.5, S4.
pub const BUTTON_GIVE: &str = "Give it";
/// Spec 5.5, S5.
pub const BUTTON_PACK: &str = "Pack it";
/// Spec 9.1: a pouch has no number, so this marks the kit packed.
pub const BUTTON_POUCH_CLOSED: &str = "The pouch is closed";
/// Spec 5.5, S6 and S7.
pub const BUTTON_CONTINUE: &str = "Continue";
/// Spec 5.5, S8.
pub const BUTTON_START: &str = "Start";

/// Spec 11, shown after the last check.
pub const KP_92: &str = "The stick still holds the kit files. They cannot spend, but they show your balances. Delete them when all kits are done.";
/// Spec 5.1: the file windows.
pub const TITLE_REQUEST: &str = "Choose where to save the kit request";
pub const TITLE_PLANS: &str = "Choose where to save the kit files";
pub const TITLE_PRINT: &str = "Choose where to save <name>'s cards and keys";
pub const TITLE_CHECK: &str = "Choose the check file";
/// Spec 5.2: the owner's row.
pub const OWN_SPARE_SET: &str = "Your own spare set";
/// Spec 6: from a person's page to the list.
pub const ALL_KITS: &str = "All kits";
/// Spec 5.4: a file window answered while another save ran.
pub const NOT_SAVED_BUSY: &str =
    "The file was not saved: another save was running. Press the button again.";
/// Spec 6.2: the six steps.
pub const STEP_SEED: &str = "1 Seed plate";
pub const STEP_SAVE: &str = "2 Save and load";
pub const STEP_CUT: &str = "3 Cut";
pub const STEP_CHECK: &str = "4 Check";
pub const STEP_PAGE: &str = "5 Page";
pub const STEP_PACK: &str = "6 Pack";
/// Spec 6.2 and 6.3: the buttons.
pub const SAVE_REQUEST: &str = "Save the kit request";
pub const READ_CHECK: &str = "Read a check file";
pub const SAVE_KITS: &str = "Save the kit files";
pub const PRINT: &str = "Print <name>'s cards and keys instead";
pub const STEEL: &str = "Cut <name>'s cards on steel instead";
pub const MAKE_PAGE: &str = "Make <name>'s page";
/// Spec 8.6: the box's page.
pub const MAKE_BOX_PAGE: &str = "Make the page for my box";
/// Spec 5.6: the button of a packed kit.
pub const UNPACK: &str = "Unpack";
pub const WHOLE_LINE: &str = "Check a whole line";
pub const UNTICK: &str = "Take the tick off";
/// Spec 6.2: what a card is.
pub const CARD_WALLET: &str = "the wallet card";
pub const CARD_KEY: &str = "<name>'s key";

// Words of refugium-view `kits/check.rs` (Studio P0, B-18).
pub const AN_OLD_KIT: &str = "an old kit";
pub const IT_WAS_WRITTEN_FOR_A_DIFFERENT_VERSION: &str = "it was written for a different version";
pub const YOUR_OWN_COPY: &str = "your own copy";

// Words of refugium-view `kits/endings.rs` (Studio P0, B-18).
pub const KP_45_WHOLE: &str = "Two plates end like this. Type the whole code.";
pub const THE_WHOLE_CODE: &str = "the whole code";
pub const CHARACTERS_10: &str = "10 characters";

// Words of refugium-view `kits/files.rs` (Studio P0, B-18).
pub fn cards_and_keys_refugium(name: impl std::fmt::Display, p1: impl std::fmt::Display) -> String {
    format!("{name}: cards and keys, Refugium {}\n", p1)
}
pub fn card(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!("\nCARD {}/{}: {title}\n", p1, p2)
}

// Words of refugium-view `kits/mod.rs` (Studio P0, B-18).
pub fn seat_at(p1: impl std::fmt::Display) -> String {
    format!(", seat @{}", p1)
}
pub const KEY_CHECK_NUMBER: &str = ": key, check number";
pub const KEY_ONLY: &str = ": key";
pub const CHECK_NUMBER: &str = ": check number";
pub fn seed_seat(letter: impl std::fmt::Display, seat: impl std::fmt::Display) -> String {
    format!("SEED {letter}, seat @{seat}")
}
pub const THE_WALLET_CARD: &str = CARD_WALLET;
pub fn s_key(name: impl std::fmt::Display) -> String {
    CARD_KEY.replace("<name>", &name.to_string())
}

pub const FINISH_CHOOSING: &str = "Finish choosing a file or folder in the open window first.";
pub const NO_REQUEST_SAVED: &str = "No kit request was saved.";
