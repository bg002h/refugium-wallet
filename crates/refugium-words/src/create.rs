//! Words moved out of `refugium-view`'s `create/texts.rs` (SP-2.2: the items that follow the move rule).

/// The note under the last tip warning line at each place that shows mr's
/// tip warnings outside a disclosure (UI §4.1.1 "The note under a tip
/// warning" [D24-E35 (c)], P-28, Brian's text).
pub const TIP_NOTE: &str = "In Refugium Wallet the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this warning is unexpected, let the node finish syncing and check that it is on the right network, then press Connect again.";

/// §8.3 step 1 (MD23-18): why Manual is disabled.
pub const MANUAL_REASON: &str = "Manual (your own template) is not part of this version.";

/// T-CE-40 (C9-12): why a later step is locked, and the reason of a Continue that waits; `<step>` is
/// a rail title.
pub const LOCKED_STEP: &str = "Finish <step> first.";

/// T-CE-41 (C9-12): "Continue to Engrave", disabled.
pub const MINT_FIRST: &str = "Mint the Refugium first.";

/// T-KE-01: step 6's intro (replaces T-CE-01).
pub const ENGRAVE_INTRO: &str = "Engrave every plate of every kit on your SeedHammer and tick it here: first each seed plate, by letter, then each kit's public cards from the kit payload, a card once all its plates are cut.";

/// T-KE-02: Part 1's heading.
pub const PART1_HEADING: &str = "Seed plates (MS1)";

/// T-KE-03: Part 1's lead.
pub const PART1_LEAD: &str = "Refugium Wallet never holds a seed: each row shows only the plate's letter. Tick a seed plate once it is engraved and read back.";

/// T-KE-08: Part 2's heading.
pub const PART2_HEADING: &str = "The kit payload";

/// T-KE-13: Part 3's heading.
pub const PART3_HEADING: &str = "Public cards";

/// T-KE-28: Part 4's heading.
pub const PART4_HEADING: &str = "After the last plate";

/// T-KE-29: Part 4's lead.
pub const PART4_LEAD: &str = "After the last plate, have mr-sitting write the wipe payload over the kit payload. Until then keep the SeedHammer unplugged and in your custody, and wipe it first if it will leave your custody.";

/// T-KE-04: a Part 1 row's title, a seed; `<L>` the seed's letter, `<kit title>` the kit card's title.
pub const SEED_ROW_TITLE: &str = "Seed <L> plate, <kit title>";

/// T-KE-05: a Part 1 row's title, a root; `<n>` the root's number.
pub const ROOT_ROW_TITLE: &str = "Root <n> plate, <kit title>";

/// T-KE-06: a Part 1 row's title, the phone wallet seed; `<C>` its own letter (W2-10).
pub const PHONE_ROW_TITLE: &str = "Phone wallet seed plate (HOT SEED <C>)";

/// T-KE-07: Part 1's `<holder>` for a kit with no person.
pub const NO_HOLDER: &str = "its holder";

/// Q-6 (UI §8 step 6): a Part 1 hint for a root, the phone wallet seed and a drawn or grown seed.
pub const ENGRAVED_IN_SITTING: &str = "engraved in the seed sitting";

/// Q-6: any other Part 1 hint; `<holder>` the kit's row title (T-KE-07 when none).
pub const ENGRAVED_BY: &str = "engraved by <holder>";

/// T-KE-16: a Part 3 row title, an extra plate; `<j>` the seat's number.
pub const EXTRA_ROW_TITLE: &str = "Extra mk1 plate for seat @<j>";

/// T-KE-18: Part 3's group heading for the extra plates.
pub const EXTRA_GROUP: &str = "Extra mk1 plates";

/// T-KE-09: Part 2's counts.
pub const PAYLOAD_COUNTS: &str = "<N> cards, <R> records.";

/// T-KE-20: Part 3's handshake line.
pub const HANDSHAKE: &str = "Card <k> of <N>: <kind>, begins <first 8>, ends <last 4>";

/// T-KE-23: Part 3's resume line.
pub const RESUME: &str =
    "Next: card <k> of <N>, <the row's title>. On the SeedHammer, start at card <k>.";

/// T-KE-24: Part 3's complete-kit line.
pub const KIT_COMPLETE: &str = "<kit title> is complete. Keep each kit apart from the others: never store an mk1 plate with its own seed's ms1 plate.";

/// T-KE-10: Part 2's digest label.
pub const PAYLOAD_DIGEST_LABEL: &str = "Payload Digest";

/// T-KE-11: Part 2's button.
pub const SAVE_PLAN: &str = "Save the kit payload plan…";

/// T-KE-12: Part 2 after a save; `<path>` the saved file's path.
pub const PLAN_SAVED: &str = "Saved to <path>. On this offline computer, have mr-sitting write this plan to the SeedHammer. When the SeedHammer shows its Payload Digest, compare all 8 groups with the ones above, and engrave nothing if any group differs.";

/// T-KE-25: Part 2, under the payloads.
pub const COMPARE_HINT: &str = "The SeedHammer's kit list shows each card as this list does: the same card number, kind, begins and ends. If any of them differs, stop and tick nothing more: this SeedHammer and Refugium Wallet disagree.";

/// T-KE-31: Part 2, a plan refused; `<the card's row title>` the first offending card's title.
pub const PLAN_REFUSED: &str = "Refugium Wallet wrote no plan: a string of <the card's row title> is not a public mr1, mk1 or md1 string.";

/// T-KE-17: a Part 3 row title, the md1 card (and T-KE-21, the group's heading).
pub const MD1_ROW_TITLE: &str = "The (0, 0) md1 card";

/// T-KE-19: the md1 switch.
pub const MD1_SWITCH: &str = "Also engrave the (0, 0) md1 card";

/// T-KE-22: the md1 switch's hint.
pub const MD1_HINT: &str = "Optional. Off: the kit payload leaves it out. On: it is the last card, and Engrave can be done without it.";

/// T-KE-26: why the md1 switch is disabled.
pub const MD1_LOCKED: &str =
    "Untick every public card first: the card numbers on the steel would change.";

/// T-KE-34: Part 2's counts when there is more than one payload.
pub const PAYLOAD_COUNTS_Y: &str = "Kit payload <x> of <y>: <N> cards, <R> records.";

/// T-KE-35: Part 3's handshake line when there is more than one payload.
pub const HANDSHAKE_Y: &str =
    "Kit payload <x>, card <k> of <N>: <kind>, begins <first 8>, ends <last 4>";

/// T-KE-36: Part 3's resume line when there is more than one payload.
pub const RESUME_Y: &str = "Next: kit payload <x>, card <k> of <N>, <the row's title>. On the SeedHammer, with kit payload <x> loaded, start at card <k>.";

/// T-KE-37: Part 2 when one kit's cards alone are more than one payload holds.
pub const NO_PAYLOAD: &str = "Refugium Wallet writes no kit payload plan: the cards of <kit title> are more than one kit payload holds (255 records or 32,734 bytes). Engrave them by other means and tick each card here.";

/// T-KE-32: step 7's block title, an extra plate's string.
pub const EXTRA_STRING_TITLE: &str = "Extra mk1 plate for seat @<j>, string <i> of <m>";

/// T-KE-33: step 7's block title, an md1 string.
pub const MD1_STRING_TITLE: &str = "The (0, 0) md1 card, string <i> of <n>";

/// T-KE-27: Part 4's first radio.
pub const END_WIPED: &str = "wipe payload written; SeedHammer unplugged and in your custody";

/// T-KE-30: Part 4's second radio.
pub const END_FAILED: &str = "overwrite failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one is kept";

/// T-CE-02: step 6's tick.
pub const ENGRAVED: &str = "Engraved";

/// T-CE-03: beside the label plate.
pub const LABEL_OPTIONAL: &str = "Optional: it can be engraved later.";

/// T-CE-05: step 7's intro.
pub const CLOSING_INTRO: &str = "Check every plate before the first deposit: do each item of mr's closing checklist on your offline computer and tick it, then type back a few characters from each plate.";

/// T-CE-06: step 7 part 2's heading.
pub const CLOSING_LIST_HEADING: &str = "mr's closing checklist";

/// T-CE-08: step 7 part 3's heading.
pub const SPOT_HEADING: &str = "Read back each plate";

/// T-CE-09: step 7 part 3's lead.
pub const SPOT_LEAD: &str = "Read these characters from the steel, not from this screen. Refugium Wallet made these plates, so this reveals nothing new.";

/// T-CE-10: a range field's label.
pub const SPOT_FIELD: &str = "<plate title>: characters <A> to <B>";

/// T-CE-11: a match.
pub const SPOT_MATCH: &str = "Matches the plate Refugium Wallet made.";

/// T-CE-12: a range's first mismatch.
pub const SPOT_DIFFERS: &str =
    "These characters differ from the plate Refugium Wallet made. Read them again from the steel.";

/// T-CE-13: a range's second mismatch.
pub const SPOT_DIFFERS_TWICE: &str =
    "They still differ. Type the whole plate as it is on the steel.";

/// T-CE-14: the whole-plate field's label.
pub const SPOT_WHOLE_FIELD: &str = "<plate title>, the whole plate";

/// T-CE-15: one differing character.
pub const SPOT_ONE_CHAR: &str = "One character differs: <plate title> is misengraved. Destroy it, engrave it again, tick it again at Engrave, then check it here again.";

/// T-CE-16: two or more differing characters.
pub const SPOT_MANY_CHARS: &str = "<N> characters differ from the plate Refugium Wallet made. Check that this is <plate title>, then type it again. Make no deposit until every plate matches.";

/// T-CE-52: under step 7 part 2's rows.
pub const SIGNER_LINE_NOTE: &str = "mr's line about registering on a signer and checking its first address is not listed: Register signers and First address do it.";

/// T-CE-53: beside mr's card check (mr's errata E101 line), at step 5 and at the closing step,
/// off `--root`.
pub const PAPER_CARD_CHECK_NOTE: &str = "For a replacement card, read the card from the paper backup and compare it with the digest from the original kit. For a new wallet, compare the role table with your plan.";

/// Guidance for checking a steel card.
pub const CARD_CHECK_NOTE: &str = "Do this check on the offline computer before you engrave any plate, and again at the closing step once every plate is engraved: if you made this card again because one was lost, run the `mr verify` command above there, with MR1_CARD this Mint's card (now, as this screen or the saved file shows it; at the closing step, from the steel) and KIT_DIGEST from the kit sheet of the lost card, made before this Mint, never the digest this Mint printed; otherwise, read mr's role table above against your plan.";

/// T-CE-54: step 5's card-check heading.
pub const CARD_CHECK_HEADING: &str = "Check the card before engraving";

/// T-CE-55: step 5's card-check tick.
pub const CARD_CHECK_TICK: &str = "I did this check before engraving";

/// T-CE-56: "Continue to Engrave"'s reason while the card check is not ticked.
pub const CARD_CHECK_FIRST: &str =
    "Do the card check above first: engrave nothing until it passes.";

/// "Your setup at a glance": the card's title.
pub const GLANCE_TITLE: &str = "Your Refugium at a glance";

/// A seat with no seed, in the glance card.
pub const NOT_CHOSEN: &str = "not chosen";

/// A seat whose seed no kit holds yet, in the glance card.
pub const NOBODY_YET: &str = "nobody yet";

/// The sentence under the glance card's rows, Guided.
pub const GLANCE_GUIDED: &str =
    "This refuge has <n> seats. In Guided each seat needs its own seed phrase.";

/// The sentence under the glance card's rows, Advanced.
pub const GLANCE_ADVANCED: &str =
    "This refuge has <n> seats. One seed may fill several seats, with mr's consent at step 4.";

/// The glance card's Copy button.
pub const COPY_LABEL: &str = "Copy";

/// The glance card's Copy button, spoken.
pub const COPY_SPOKEN: &str = "Copy Your Refugium at a glance";

/// Step 2's people instruction.
pub const PEOPLE_INSTRUCTION: &str = "Add each person who keeps a seed, starting with yourself. Tick their roles and type their name.";

/// Preset step 2: the disabled Co-signer checkbox's reason (PT-1).
pub const ROW_COSIGNER_DISABLED: &str = "This Refugium has no keys for co-signers.";

/// Preset step 2: a letter ticked in another set of the row (PT-2).
pub const LETTER_IN_OTHER_SET: &str =
    "Seed <L> is already in <row title>'s kit (<Role>): each role keeps its own seed.";

/// Preset step 2: a set's label when a row has two or more sets (PT-3).
pub const SET_LABEL_ROLE: &str = "Seeds this person keeps as <Role>";

/// Step 2's gate, seeds item, a row with two or more ticked roles (PT-4).
pub const SEEDS_ITEM_ROLE: &str = "Tick the seeds <row title> keeps as <Role>, or untick <Role>.";

/// Step 2's gate, letter item, a row with two or more ticked roles (PT-5).
pub const LETTER_ITEM_ROLE: &str =
    "Seed <L> in <row title>'s kit (<Role>) fills no seat: choose it for a seat, or untick it.";

/// Step 2's letter help (hint role).
pub const LETTER_HELP: &str = "Tick the letter of each seed phrase this person keeps in their kit. A seed's letter is the block of the word list its first word falls in: B for a seed whose first word is between avoid and cable. Refugium Wallet cannot see your seed, so it cannot check the letter. Not made the seed yet? Make it on the hardware wallet first, then come back: what you entered here is kept. A wrong letter mints a Refugium that names the wrong seed: the check each holder runs with their own seed before the first deposit refuses it, and the Refugium must be minted again.";

/// The letter table's disclosure, closed.
pub const SHOW_LETTER_TABLE: &str = "Show the letter table";

/// The letter table's disclosure, open.
pub const HIDE_LETTER_TABLE: &str = "Hide the letter table";

/// A row's role pills' label.
pub const ROLE_LABEL: &str = "Role";

/// A row's name field's label.
pub const NAME_LABEL: &str = "Name";

/// A row's ticks' label.
pub const SEEDS_LABEL: &str = "Seeds this person keeps";

/// An heir row's mode pills' label.
pub const HEIR_MODE_LABEL: &str = "How this heir's Refugium plate is kept";

/// The Sealed mode's line (P-9).
pub const SEALED_LINE: &str = "The heir's kit keeps the Refugium plate and its key plates in a sealed, tamper-evident bag until they are needed. The heir checks their own seed without opening the bag, and a broken seal shows that someone looked.";

/// The Open mode's line (P-9).
pub const OPEN_LINE: &str = "The heir's kit holds the Refugium plate unsealed. The heir can check it at any time, and can see every address and balance of this Refugium.";

/// The Executor mode's line (P-9).
pub const EXECUTOR_LINE: &str = "<that row's title> keeps the heir's Refugium plate in their kit and gives it to the heir when it is needed. Until then the heir's kit holds their seed's plates and a note naming <that row's title>, and the heir cannot see this Refugium's balances.";

/// A row's Remove button, spoken.
pub const REMOVE_SPOKEN: &str = "Remove <row title>";

/// Under the rows: adds a row with no role.
pub const ADD_PARTICIPANT: &str = "Add a participant";

/// A row with no role, as its title.
pub const NEW_PARTICIPANT: &str = "New participant";

/// Step 2's seats instruction.
pub const SEATS_INSTRUCTION: &str = "Choose the seed that fills each seat.";

/// A seat block while no kit has a ticked letter.
pub const NO_TICKED_LETTER: &str = "Tick a seed letter for a person above first.";

/// A seed pill's label.
pub const SEED_PILL: &str = "<L> · <the row titles of the kits that hold L, joined by ', '>";

/// A seed pill, spoken.
pub const SEED_PILL_SPOKEN: &str = "Seed <L>, kept by <those row titles>";

/// Guided: why a letter another seat chose is disabled.
pub const GUIDED_LETTER_REASON: &str =
    "Seed <L> already fills <that seat's name>. In Guided each seat has its own seed.";

/// Step 2's gate: no row.
pub const ADD_PARTICIPANT_FIRST: &str = "Add a participant first.";

/// Step 2's gate: a row with no role.
pub const PICK_ROLE: &str = "Pick a role for <row title>.";

/// Step 2's gate: no Creator.
pub const MAKE_CREATOR: &str =
    "Make one person the Creator: the one making this Refugium, who keeps a seed of it.";

/// Step 2's gate: a second Creator.
pub const ONLY_ONE_CREATOR: &str =
    "Only one person can be the Creator: untick Creator for <row title>.";

/// Step 2's gate: a row (not an Executor's) with no ticked letter.
pub const TICK_SEEDS: &str = "Tick the seeds <row title> keeps, or remove them.";

/// Step 2's gate: a seat with no seed.
pub const CHOOSE_SEED: &str = "Choose the seed for <seat name>.";

/// Step 2's gate: a kit letter that fills no seat.
pub const LETTER_FILLS_NO_SEAT: &str =
    "Seed <L> in <row title>'s kit fills no seat: choose it for a seat, or untick it.";

/// Step 2's gate: an heir keeping seeds that spend at any time (P-8c).
pub const HEIR_ANY_TIME: &str = "An heir cannot keep seeds that spend at any time: <row title> \
keeps the seeds of <seat names>. Untick some of them, or pick another role for <row title>.";

/// The cleared-keys notice after a step 1 change (P-8b).
pub const CLEARED_STEP1: &str =
    "A change at step 1 cleared every key record at step 3: paste each again there.";

/// The cleared-keys notice after step 2 changes (P-8).
pub const CLEARED_SEATS: &str = "A change cleared the key record of <the seat names, by the \
current preset's names, in seat order, joined by ', '> at step 3: paste each again there.";

/// mr's seed-letter table's header line (`crates/mr-cli/src/create/seedrun.rs:241`).
pub const LETTER_TABLE_HEADER: &str =
    "seed letters (a seed's letter is its word 1's block of 128 in the English list):";

/// §8.3 "Other Refugium cards" [D24-E24]: the tick, at step 3 (P-11).
pub const SIBLING_TICK: &str = "No other mr1 or md1 card of mine is on these paths";

/// §8.3 "Other Refugium cards": the title (P-11).
pub const OTHER_CARDS_TITLE: &str = "Other Refugium cards";

/// §8.3 "Other Refugium cards": the text (hint role; P-11).
pub const OTHER_CARDS_TEXT: &str = "Every Refugium card puts each seat's key at the same path in \
its seed, so mr asks whether you already have another mr1 or md1 card on these \
paths, from any seeds. A second card on keys that are already backed up can be lost: whoever \
holds the plates may recover one card's funds and never learn of the other. This version cannot \
take a list of your other cards, so it can make this card only when you have none.";

/// RF-S4: Next waits for the other-cards tick while a seed is Brought.
pub const RF_S4_OTHER_CARDS: &str = "The sitting waits for your answer about other cards (step 4).";

/// A seat's key field's label at step 3.
pub const KEY_RECORD_LABEL: &str = "Key record";

/// A seat's key field, spoken.
pub const KEY_RECORD_SPOKEN: &str = "Key record for <seat name>";

/// A seat block's Path line's label ([D24-E33 (12)]).
pub const PATH_LABEL: &str = "Path:";

/// A seat block's first line at step 3.
pub const SEAT_BLOCK_LINE: &str =
    "<seat name> · seed <L> · <the row titles of the kits that hold L, joined by ', '>";

/// §8.3 "The path for each seat": the heading over any other result.
pub const PATH_OTHER_HEADING: &str = "Correct what mr names before the paths can be shown.";

/// §8.3 "The path for each seat": while the node is not Synced.
pub fn path_waits(state: &str) -> String {
    format!("The path for each seat's key shows once your node is synced (Node: {state}).")
}

/// §8.3 "A key in another wallet's form".
pub fn slip132_refusal(four: &str) -> String {
    format!(
        "This key is in a wallet-specific form ({four}…). Export it from your signer as a plain \
         tpub key record, `[fingerprint/path]tpub…`, at this seat's path."
    )
}

/// PMD-7h: a key labelled for another seat.
pub fn label_refusal(k: &str) -> String {
    format!("This key is labelled for seat @{k}: paste it into that seat's field.")
}

/// §8.3 "Key fields after a change".
pub const CLEARED: &str = "Cleared: the Refugium changed. Paste this seat's key record again, exported at the path shown.";

/// §8.3 "Gating this round".
pub fn mint_waits(state: &str) -> String {
    format!("Mint waits for a key record for every seat and a synced node (Node: {state}).")
}

/// §8.3 "Consents at step 4", in Guided.
pub const GUIDED_CONSENT: &str = "Switch to Advanced to consent, or change the Refugium.";

/// §8.3 Minted: the labels.
pub const SET_ID_LABEL: &str = "Set id";

/// §8.3 Minted.
pub const DIGEST_LABEL: &str = "Refugium digest";

/// §8.3 Minted.
pub const CARD_LABEL: &str = "Refugium plate";

/// §8.3 Minted: the two buttons.
pub const SAVE_LABEL: &str = "Save as text file…";

/// §8.3 Minted.
pub const PRINT_LABEL: &str = "Print…";

/// §8.3 Minted (PMD-3): why "Print…" is disabled.
pub const PRINT_REASON: &str =
    "Printing is not part of this version: save the text file and print it.";

/// STOP 2 (Brian 2026-10-20, A′; spec [D24-E3]): Save's gate text while a
/// consent the kept card was minted under is unticked.
pub const SAVE_WAITS_CONSENT: &str = "Tick the consent again to save this Refugium.";

/// Ratification batch item 34 (erratum D24-E12): the same gate's text in
/// Guided, which shows no consent tick.
pub const SAVE_WAITS_CONSENT_GUIDED: &str =
    "Switch to Advanced and tick the consent again to save this Refugium.";

/// §8.3 Minted: the close question and its buttons.
pub const CLOSE_QUESTION: &str = "Close Refugium Wallet? The Refugium is not saved anywhere.";

/// §8.3 Minted (and the save dialog's way back, STOP 7).
pub const GO_BACK: &str = "Go back";

/// §8.3 [D24-E2]: the heading of a re-Mint's refusal below a kept card.
pub const REFUSED_HEADING: &str = "This Mint was refused";

/// §8.3 "What step 5 shows" (MD23-4).
pub const MK_ENCODE_NOTE: &str =
    "Make each mk1 plate's strings with the `mk encode` command shown, on the offline computer.";

/// PMD-4: the save dialog's button.
pub const SAVE_BUTTON: &str = "Save";

/// STOP 7, provisional: the path field's label.
pub const SAVE_FIELD_LABEL: &str = "Save to";

/// STOP 7, provisional: the replace question's confirm button.
pub const REPLACE_LABEL: &str = "Replace";

/// STOP 7, provisional: the replace question.
pub fn replace_question(path: &str) -> String {
    format!("A file already exists at {path}. Replace it?")
}

/// STOP 7, provisional: a write that failed.
pub fn save_failed(path: &str, error: &str) -> String {
    format!("Refugium Wallet could not write {path}: {error}.")
}

/// The step kicker (§8.3 "Numerals" [D24-E37]).
pub const KICKER: &str = "CREATE A REFUGIUM · STEP <n> OF 9";

/// The step kicker, spoken.
pub const KICKER_SPOKEN: &str = "Step <n> of 9";

/// The bar's reason on step 1 while no preset is chosen (P-21).
pub const PICK_SHAPE_FIRST: &str = "Pick a refuge for this Refugium first.";

/// Step 1's bar line while Owner and heir is not the picked card (MOH A2).
pub const PICK_THEN_CONTINUE: &str = "Pick a ready-made refuge, then press Continue.";

/// MOH A2: step 1's instruction while Owner and heir is picked.
pub const A2_INSTRUCTION: &str =
    "Owner and heir is picked. Press Continue, or pick another refuge first.";

/// MOH A3: step 2's instruction on the owner-heir route.
pub const A3_INSTRUCTION: &str = "Type each person's name, or keep Owner and Heir.";

/// `3of5-2heirs`' heir-1 line (P-7).
pub const HEIR1_NOTE: &str = "Heir 1's wait starts again with each deposit: the key holders \
must refresh each deposit within <W> (send it to a new address of this Refugium), or heir 1 can spend it.";

/// The Back button that goes to step 1 (Brian 2026-11-16): "Back to step 1: Start",
/// so it differs from the start screen's "Back to start".
pub const BACK_TO_STEP_ONE: &str = "Back to step 1: Start";

/// The Back button's text for the step `to` whose rail title is `title`.
pub fn back_to(to: u8, title: &str) -> String {
    if to == 1 {
        BACK_TO_STEP_ONE.to_owned()
    } else {
        format!("Back to {title}")
    }
}

/// §8.3 "What Mint makes": the card's title (P-22).
pub const SUMMARY_TITLE: &str = "What Mint makes";

/// A Key record cell while the field gives no record.
pub const KEY_NOT_YET: &str = "not yet";

/// A Key record cell holding an mk1 plate.
pub const KEY_MK1: &str = "mk1 plate";

/// Any other record (hint role).
pub const KEY_ENTERED: &str = "entered (mr reads it at Mint)";

/// An Heir row's line, Sealed.
pub const HEIR_SEALED: &str = "<row title>'s Refugium plate: sealed in a bag in their kit";

/// An Heir row's line, Open.
pub const HEIR_OPEN: &str = "<row title>'s Refugium plate: open in their kit";

/// An Heir row's line, Executor.
pub const HEIR_EXECUTOR: &str = "<row title>'s Refugium plate: kept by <that Executor row's title>";

/// An Heir row's line while its mode names no Executor row (D24-E34 (6)).
pub const HEIR_NO_MODE: &str =
    "<row title>'s Refugium plate: no way of keeping it is chosen (step 2)";

/// "Copy", spoken (P-18d).
pub const SUMMARY_COPY_SPOKEN: &str = "Copy What Mint makes";

/// §8.3 code 1, the refusal state [D24-E26]: a refused Mint's lead (P-14).
pub const MINT_REFUSED: &str = "mr refused to mint this Refugium.";

/// Row 1's lead: a record at another seat's path.
pub const LEAD_WRONG_PATH: &str = "<the seats of every clause that begins `seat @<i>: `, in mr's \
order, joined by ', '>: the key record is not at the seat's path. Export each again from its \
seed's hardware wallet, at the path step 3 shows for its seat, and paste it there.";

/// Row 2's lead: one seed's records under two letters.
pub const LEAD_ONE_SEED_TWO_LETTERS: &str = "The key records for <seat a> and <seat b> come from \
one seed (they have the same master fingerprint), but step 2 gives the two seats different \
seeds, <L1> and <L2>. Paste each seat's key record from the hardware wallet that holds that \
seat's own seed. If one seed is meant to fill both seats, choose it for both at step 2 \
(Advanced).";

/// Row 3's lead: two seeds under one letter.
pub const LEAD_TWO_SEEDS_ONE_LETTER: &str = "<seat a> and <seat b> both have seed <L> at step 2, \
but their key records come from two different seeds. Choose another seed for one of them at \
step 2.";

/// Row 4's lead: one seed inside one `thresh`.
pub const LEAD_SAME_SEED: &str = "One seed fills <seat a> and <seat b>, which sign together, so \
the quorum is weaker than it looks. Choose another seed for one of them at step 2, or, in \
Advanced, tick `--same-seed` above to accept it.";

/// Row 5's lead: a kit letter no seat uses.
pub const LEAD_UNUSED_LETTER: &str = "<row title> (<token>)'s kit lists seed <L>, but no seat \
uses seed <L>. Choose seed <L> for a seat at step 2, or untick it.";

/// The reason line with a matching row.
pub const CORRECT_AT_STEP: &str = "Correct it at step <n>, then press Mint again.";

/// §8.3 Minted [D24-E27]: the headline (P-15).
pub const MINTED_HEADLINE: &str = "Refugium minted";

/// The set line.
pub const SET_LINE: &str = "Set <set id>, minted at block <h>.";

/// "Who can spend, and when": its title.
pub const WHO_CAN_SPEND: &str = "Who can spend, and when";

/// The to-do list's title.
pub const TODO_TITLE: &str = "To do before the first deposit";

/// The save to-do, while the kept card is not saved.
pub const TODO_SAVE: &str = "Save the Refugium and its kit notes (Keep a copy, below): until you do, they exist only on this screen.";

/// A seat's check to-do.
pub const TODO_SEAT: &str = "<the row titles of the kits that hold <L>, joined by ', '>: check \
<seat j's name> (seed <L>) with your own seed, on your own offline computer. The command is in \
mr's text (Show details, below) and in step 5's closing checklist.";

/// The last to-do.
pub const TODO_ENGRAVE: &str = "Engrave the Refugium plate and each kit's plates (Engrave), and do every item of the closing checklist (Closing sitting).";

/// A to-do, spoken before its text.
pub const TODO_SPOKEN: &str = "To do: ";

/// "Keep a copy": its title (P-16).
pub const KEEP_COPY_TITLE: &str = "Keep a copy";

/// "Keep a copy": its text.
pub const KEEP_COPY_TEXT: &str = "The file holds the Refugium, every kit's notes and the public keys: no seed, no passphrase and no names (people appear as creator, heir1 …). A thief who also holds a seed can test passphrase guesses offline against its public keys: use a strong passphrase and never store it with this file. Whoever reads it can see every address and balance of this Refugium, so keep it as carefully as the kits. Each holder needs their own kit's part (step 5 shows which).";

/// After a save that wrote its file.
pub const SAVED_TO: &str = "Saved to <path>.";

/// The placeholder legend's first line (P-15).
pub const PLACEHOLDER_INTRO: &str = "A word in capitals in mr's commands is a placeholder: put its \
value in its place before running the command.";

/// §4.1.1 "\"Show details\"" [D24-E20]: the disclosure, closed (P-23).
pub const SHOW_DETAILS: &str = "Show details";

/// The disclosure, open.
pub const HIDE_DETAILS: &str = "Hide details";

/// §8.3 "Step 1's details": one preset's line (P-7b).
pub const STEP1_DETAILS_LINE: &str = "<mr's name>: <mr's description>";

/// §8.3 "The path for each seat" [D24-E20]: a seat mr's line gives no path
/// for.
pub const PATH_SEE_DETAILS: &str = "Path: see Show details";

/// §8.3 "What step 5 shows" [D24-E28]: item 1 (P-17).
pub const PLATES_TO_ENGRAVE: &str = "Plates to engrave: <total>";

/// A kit card's title.
pub const KIT_TITLE: &str = "<row title>'s kit";

/// A kit card's title when its person has more than one kit (S6-3).
pub const KIT_TITLE_WITH_ROLE: &str = "<row title>'s kit (<role>)";

/// A plain kit card's title.
pub const KIT_PLAIN_TITLE: &str = "Kit";

/// A kit card's role line.
pub const KIT_ROLE_LINE: &str = "<role> · <token> in mr's text";

/// A kit that holds no card.
pub const NO_CARD_LINE: &str =
    "The Refugium plate and this heir's key plates are in <the Executor row's title>'s kit.";

/// A kit that holds no card, when the Executor row's person has more than one kit
/// (S6-3, Build my own only).
pub const NO_CARD_LINE_EXECUTOR_KIT: &str = "The Refugium plate and this heir's key plates are in <the Executor row's title>'s kit (Executor).";

/// A kit's notes, closed.
pub const SHOW_KIT_NOTES: &str = "Show this kit's notes";

/// A kit's notes, open.
pub const HIDE_KIT_NOTES: &str = "Hide this kit's notes";

/// Item 4's sentence.
pub const CHECKLIST_SENTENCE: &str =
    "Before the first deposit, every item of the closing checklist must be done.";

/// The closing checklist, closed.
pub const SHOW_CHECKLIST: &str = "Show the closing checklist";

/// The closing checklist, open.
pub const HIDE_CHECKLIST: &str = "Hide the closing checklist";

/// mr's other plate lines, closed.
pub const SHOW_OTHER_LINES: &str = "Show mr's other plate lines";

/// mr's other plate lines, open.
pub const HIDE_OTHER_LINES: &str = "Hide mr's other plate lines";

/// W2-P-01 (body): the text under step 4's title.
pub const W2_P_01: &str = "Here you choose how each seed this Refugium needs is made. Every seed is made, or typed in, at the sitting: mr-sitting, a program that runs in a terminal on the offline computer, makes or reads it there. Refugium Wallet never sees a seed's words.";

/// W2-P-02 (body): the explanation's closing paragraph.
pub const W2_P_02: &str = "A seed can be drawn in the sitting from dice, coins or pills, brought by its holder, or grown from root 1, the Creator's root: root 1's plate and passphrase can make every seed grown from it again, as a second backup of an heir's seed.";

/// W2-S-01 (radio): drawn in the sitting.
pub const W2_S_01: &str = "Drawn in the sitting";

/// W2-S-02 (radio): grown from root 1.
pub const W2_S_02: &str = "Grown from root 1";

/// W2-S-03 (radio): brought.
pub const W2_S_03: &str = "Brought: its holder types an existing seed in the sitting";

/// MOH A4's step 4 instruction while both rows are Grown and every switch is off.
pub const A4_INSTRUCTION_GROWN: &str =
    "Both seeds grow from root 1, so one backup restores both. Press Export when ready.";

/// MOH A4's step 4 instruction while a row is Drawn in the sitting.
pub const A4_INSTRUCTION_DRAWN: &str =
    "Grown seeds share root 1's backup; a Drawn seed gets its own. Press Export when ready.";

/// MOH A4's step 4 instruction while any passphrase switch is on.
pub const A4_INSTRUCTION_PASSPHRASE: &str = "Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready.";

/// MOH A4: the hint under a row set to "Drawn in the sitting".
pub const A4_DRAWN_HINT: &str =
    "Drawn: this seed gets its own backup, made and checked in the sitting.";

/// MOH A4: the line beside a passphrase switch that is on.
pub const A4_PASSPHRASE_WARNING: &str = "Every kit page holds this seed's key plate. Anyone holding a page and a backup of this seed can test passphrase guesses offline. Use a long passphrase.";

/// MOH A4: the passphrase switch's label.
pub const A4_PASSPHRASE_LABEL: &str = "Passphrase";

/// MOH A4: the passphrase switch's More.
pub const A4_PASSPHRASE_MORE: &str = "With a passphrase, the seed's words alone give a different key: you type the passphrase on the signing device after loading the seed. Lose the passphrase and that seed's key can never sign.";

/// MOH A4: the words QR switch's label.
pub const A4_WORDS_QR_LABEL: &str = "Add a words QR (CompactSeedQR) to each seed backup page";

/// MOH A4: the words QR switch's More.
pub const A4_WORDS_QR_MORE: &str = "Adds a second QR code holding the seed's 24 words, which many signing devices scan. It is as secret as the words.";

/// MOH A4: the disclosure's label.
pub const A4_MORE_OPTIONS: &str = "More options";

/// W2-S-05 (description): why a grown seed's pill A is disabled.
pub const W2_S_05: &str = "A is a root's letter: a grown seed takes a letter from B to P.";

/// W2-S-06 (hint): a brought seed's letter line.
pub const W2_S_06: &str = "Letter: read from the seed in the sitting.";

/// W2-S-08 (field label): a brought seed's letter question.
pub const W2_S_08: &str = "Which block holds this seed's first word?";

/// W2-S-09 (radio): the brought seed's letter is not known yet.
pub const W2_S_09: &str = "Not known yet";

/// W2-S-11 (hint): under the letter question.
pub const W2_S_11: &str = "The BIP-39 word list is in alphabetical order, and each block of 128 words gives one letter: a seed's letter is the block of its first word. Refugium Wallet never asks for the words; the sitting reads the letter from them.";

/// W2-R-02 (hint): what the root plate is.
pub const W2_R_02: &str = "Root 1 is a seed of its own, made in the sitting and engraved on a plate titled ROOT 1: OFFLINE COMPUTER ONLY. Keep it with the Creator's kit; never load it on a signer.";

/// W2-PC-02 (hint): the public plates; the clause from `; one more` only when the plan has a root.
pub fn w2_pc_02(root: bool) -> String {
    if root {
        "After Mint, step 6 lists the public plates of each kit; one more, optional, for root 1's label plate, engraved last.".to_owned()
    } else {
        "After Mint, step 6 lists the public plates of each kit.".to_owned()
    }
}

/// W2-K-02 (hint): a sitting seed's key field before the hand-back is read.
pub const W2_K_02: &str = "Filled in when the sitting's hand-back is read.";

/// W2-X-01 (warning).
pub const W2_X_01: &str = "mr gave no seat paths for this plan, so nothing was exported:";

/// W2-X-02 (warning).
pub const W2_X_02: &str = "<seed title> has no <letter or role> yet: give it one, then export.";

/// W2-X-03 (warning).
pub const W2_X_03: &str =
    "Refugium Wallet could not write the plan to <folder> (<os error>). Choose another folder.";

/// W2-X-04 (warning).
pub const W2_X_04: &str = "Refugium Wallet could not put the plan and hand-back in <folder> for the check (<os error>), so it did not start. Put back the drive the plan was exported to, then check again.";

/// W2-X-05 (warning).
pub const W2_X_05: &str = "Your node is not synced (Node: <state>). Export does not need it: a seat's path does not depend on the chain tip. mr has not checked the locks against the chain tip yet; it checks them at Mint (step 5), which waits for a synced node. If mr refuses a lock there, change that lock at step 3 and press Mint again: the plan holds no lock, so the hand-back still fits.";

/// W2-SI-03 (warning).
pub const W2_SI_03: &str =
    "The terminal could not be started (<os error>). Run this command in a terminal:";

/// W2-SI-06 (body).
pub const W2_SI_06: &str = "Press Enter to close this window.";

/// W2-HB-01 (warning).
pub const W2_HB_01: &str = "The hand-back <path> could not be read (<os error>). If the sitting has not finished, finish it first.";

/// W2-HB-02 (warning).
pub const W2_HB_02: &str =
    "The hand-back <path> is not a hand-back mr-sitting wrote: line <n>: <reason>.";

/// W2-HB-03 (warning).
pub const W2_HB_03: &str = "The hand-back <path> is not for the plan exported last: its <plan-id, plan-sha256 or network> differs.";

/// W2-HB-04 (warning).
pub const W2_HB_04: &str = "The hand-back <path> does not answer the plan exported last: <what differs>. Export the plan again and run a new sitting.";

/// W2-HB-06 (warning).
pub const W2_HB_06: &str = "The plan changed after it was exported, so the hand-back no longer fits it. Export the plan again and run a new sitting.";

/// W2-HB-W1 (warning).
pub const W2_HB_W1: &str = "The sitting ran on a computer with a network (the hand-back says so). On signet this is allowed; for real funds, make seeds only on the mr-sitting-stick or an offline computer.";

/// W2-K-01 (hint).
pub const W2_K_01: &str = "Filled in from the sitting's hand-back.";

/// T-EN-03 (SPEC_screens_plan SP-4 item 3, architect D1): Create's finish, disabled reason.
pub const T_EN_03: &str = "Open your Refugium waits for the phone wallet check to pass and for your answer about where its words go.";

/// W2-M-01 (hint).
pub const W2_M_01: &str = "Mint waits for the sitting's hand-back (step 4).";

/// W2-M-02 (warning).
pub const W2_M_02: &str = "Refugium Wallet could not write the hand-back to this computer's temporary folder, so mr was not asked and nothing was minted.";

/// W2-S-07 (hint): a brought seed's letter, read in the sitting.
pub const W2_S_07: &str = "Letter: <L>, read from the seed in the sitting.";

/// W2-V-01 (warning).
pub const W2_V_01: &str = "Plate <TITLE> was not checked in the sitting (<the keys it covers>). Check it before you rely on it: check it here, type the verify code mr-sitting verify printed, or type that its holder checked it at their kit.";

/// W2-V-02 (body).
pub const W2_V_02: &str = "Plate <TITLE>: checked (verify code).";

/// W2-V-03 (warning).
pub const W2_V_03: &str = "That is not plate <TITLE>'s verify code. The code is printed by mr-sitting verify when the plate matches.";

/// W2-V-04 (body).
pub const W2_V_04: &str =
    "Type exactly: <holder> checked plate <TITLE> at their kit and it matched";

/// W2-V-04's hint.
pub const W2_V_04_HINT: &str =
    "Only for a check that passed: a plate that failed its check stays unchecked.";

/// W2-V-05 (body).
pub const W2_V_05: &str = "Plate <TITLE>: checked by its holder's word.";

/// W2-V-06 (warning).
pub const W2_V_06: &str = "That is not the sentence above. Type it exactly.";

/// W2-V-07 (warning).
pub const W2_V_07: &str =
    "Plate <TITLE> is not yet checked; <holder> can check it with mr-sitting verify.";

/// W2-L-01 (body).
pub const W2_L_01: &str = "Root 1's plate can have a second, optional plate beside it: a label with this card's set id. It is public; add it now or later.";

/// W2-L-02 (warning); `<what differs>` is filled by the caller.
pub const W2_L_02: &str = "Adding the label changed the card, so it was not added: <what differs>. The card stays as it was.";

/// W2-L-03 (body).
pub const W2_L_03: &str =
    "Root 1's label plate is added to the Creator's kit (step 6); engrave it last.";

/// W2-H-01 (body).
pub const W2_H_01: &str = "Make a phone wallet in this sitting?";

/// W2-H-06 (hint, SH-4, DS-13): the phone wallet's words always go on a backup.
pub const W2_H_06: &str =
    "The phone wallet's words go on a backup made and checked in the sitting, like every seed's.";

/// W2-W-01 (body).
pub const W2_W_01: &str = "The phone wallet's words were shown in the sitting. Where do they go?";

/// W2-W-02 (description).
pub const W2_W_02: &str =
    "Spending from this computer comes with Refugium Wallet's hot wallet, in a later version.";

/// W2-W-03 (body).
pub const W2_W_03: &str = "Open the phone wallet app with those words. Which of these does it show as its first receive address?";

/// W2-W-05 (warning).
pub const W2_W_05: &str = "Then the app uses another account or address type: set it to one of the four above, or type the words again.";

/// W2-W-06 (radio).
pub const W2_W_06: &str = "None of these";

/// W2-C-01 (warning).
pub const W2_C_01: &str = "Wallet check before any deposit: not yet done.";

/// W2-C-02 (body); `<path>` is filled by the caller.
pub const W2_C_02: &str =
    "Refugium wallet file written: <path>. Go back to mr-sitting to verify it.";

/// W2-C-03 (warning); `<path>` and `<os error>` are filled by the caller.
pub const W2_C_03: &str = "The closing result <path> could not be read (<os error>).";

/// W2-C-04 (warning); `<path>` and `<plan-id, plan-sha256 or network>` are filled by the caller.
pub const W2_C_04: &str = "The closing result <path> is not for this sitting: its <plan-id, plan-sha256 or network> differs.";

/// W2-C-05 (body).
pub const W2_C_05: &str = "Wallet check passed: each seat the sitting's seeds fill on the wallet card holds that seed's key.";

/// W2-C-06 (warning).
pub const W2_C_06: &str =
    "Wallet check failed: make no deposit to this wallet. The sitting's screen says why.";

/// W2-C-07 (warning); `<path>` and `<os error>` are filled by the caller.
pub const W2_C_07: &str = "Refugium Wallet could not write the closing file <path> (<os error>). The sitting reads it from there: put that drive back or make the folder writable, then write it again.";

/// W2-C-08 (warning).
pub const W2_C_08: &str = "Refugium Wallet wrote no closing file: mr's output for this card does not hold exactly one phone wallet check command. In the sitting, press s to skip the check. Make no deposit to this card until a phone wallet check passes.";

/// W2-C-09 (warning); `<path>` is filled by the caller.
pub const W2_C_09: &str = "The closing result <path> is not for this wallet card: the sitting checked a closing file other than the one Refugium Wallet wrote for this card.";

/// W2-H-05 (body).
pub const W2_H_05: &str =
    "This card is made without a phone wallet. A phone wallet can be added later, on a new card.";

/// T-CE-17: step 8's intro.
pub const REGISTER_INTRO: &str = "Register this Refugium's first deposit wallet on each signer, so that each signer checks its own key before any deposit.";

/// T-CE-18: the wallet line.
pub const REGISTER_WALLET: &str = "Wallet: <WALLET>. Its name on each signer: <NAME>.";

/// T-CE-20: after a save.
pub const REGISTER_SAVED: &str = "Saved to <path>. From this computer, copy it to each signer's microSD card and import it on the signer.";

/// T-CE-21: a seat's radio.
pub const REGISTER_REGISTERED: &str = "Registered";

/// T-CE-22: a seat's radio.
pub const REGISTER_REFUSED_RADIO: &str = "Refused";

/// T-CE-23: under a refused seat.
pub const REGISTER_REFUSED: &str = "The signer refused it. If it says \"missing in descriptor\" or \"wrong pubkey\", this signer's seed or passphrase is not the one this seat was made with: load the right seed with its passphrase, check the fingerprint on the Coldcard's main screen, then register again. If it says \"wrong chain\", turn on Danger Zone > Testnet Mode (Testnet4 on signet), then register again. If it says a wallet with this name already exists, delete that wallet on the signer, then import this file again. Make no deposit until every seat is registered.";

/// T-CE-24: under the rows while a seat is not Registered.
pub const REGISTER_SEATS_LINE: &str =
    "No address is offered until every seat is registered: each signer checks its own key only.";

/// T-CE-25: steps 1 to 5 once live.
pub const LIVE_NOTE: &str = "This setup is live: a signer has registered it, so it can no longer change. To change it, make a new setup and move to it.";

/// T-CE-45: the tip's height field.
pub const TIP_HEIGHT_FIELD: &str = "Height from First address";

/// T-CE-47: the offline-copy tick.
pub const OFFLINE_COPY_TICK: &str = "I opened the copy that never left this offline computer";

/// T-CE-48: the tip button.
pub const USE_THIS_TIP: &str = "Use this tip";

/// T-CE-49: a typed tip older than the kept one.
pub const TIP_OLDER: &str = "This tip is older than the one this wallet was worked out at. Type the height and time First address shows.";

/// T-CE-50: the file button's reason before the offline tick.
pub const OFFLINE_COPY_REASON: &str = "Tick that this is the copy that never left this computer.";

/// T-CE-51: once every seat is Registered.
pub const SAVE_TWICE: &str = "Save this work twice: one copy for the online computer, and one on a drive that never leaves this offline computer. If First address sends you back, open the second one here.";

/// T-CE-26: step 9's button.
pub const FIRST_ADDRESS_BUTTON: &str = "Show the first address";

/// T-CE-27: step 9's tick.
pub const FIRST_ADDRESS_TICK: &str = "My signer shows this same address";

/// T-CE-28: Copy's reason while the tick is not ticked.
pub const FIRST_ADDRESS_COPY_WAITS: &str = "Copy waits until your signer shows this same address.";

/// T-CE-31: step 9's intro.
pub const FIRST_ADDRESS_INTRO: &str = "The first deposit address of this Refugium, shown on a registered signer and ticked against this screen.";

/// T-CE-32: under the address.
pub const FIRST_ADDRESS_UNDER: &str =
    "On your signer: Address Explorer, then <NAME>. Its first address (index 0) must be this one.";

/// T-CE-44: the epoch is too close.
pub const FIRST_ADDRESS_TOO_CLOSE: &str = "This wallet's first deadline is now too close to hand out an address: the chain is at height <H>, on <date>. On the offline computer, open the copy you kept there, type this height and date at Register signers, and register the new wallet on every signer.";

/// T-CE-29: the ready note's title.
pub const READY_TITLE: &str = "Your Refugium is ready";

/// T-CE-30: the ready note's line.
pub const READY_LINE: &str =
    "Every step is done. The dashboard shows where your bitcoin rests and what needs you next.";

/// W-A4 (walk A, walk E): Create's finish shows the wallet-file question's two buttons below, so
/// the run's waiting line points there, not away to Restore's step 6. Logged choice (speed
/// ruling 2026-11-22), for design/WORDING_REVIEW.md.
pub const RUN_WAITS_LINE_CREATE: &str = "Refugium Wallet is waiting for your answer about Bitcoin Core's wallet file: press 'Create the wallet' or 'Back' below.";

/// SH-5: the note on the sitting page, naming the saved file.
pub fn approve_saved_note(file_name: &str) -> String {
    format!(
        "This approval is saved in {file_name}. After the sitting, open that file: it finds the result by itself. If the sitting runs on another computer, keep its last screen open to compare the result check."
    )
}

/// OP-REG's QR when no registration file can be made (no epoch or tip is kept).
pub const REGISTRATION_QR_NONE: &str = "There is no registration file to show yet.";

/// OP-REG's QR when the registration file is longer than one QR code holds.
pub const REGISTRATION_QR_TOO_LONG: &str =
    "The registration file is too long for one QR code. Save the file to its card instead.";
