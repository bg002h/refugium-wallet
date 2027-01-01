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

/// §8.3 "A key in another wallet's form": `key` is `xpub` on Bitcoin's main network, else `tpub`.
pub fn slip132_refusal(four: &str, key: &str) -> String {
    format!(
        "This key is in a wallet-specific form ({four}…). Export it from your signer as a plain \
         {key} key record, `[fingerprint/path]{key}…`, at this seat's path."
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
mr's text (Show details, below).";

/// The last to-do.
pub const TODO_ENGRAVE: &str = "Engrave the Refugium plate and each kit's plates (mr's text, under Show details below, lists them), and do every item under \"closing checklist:\" in that text.";

/// A to-do, spoken before its text.
pub const TODO_SPOKEN: &str = "To do: ";

/// "Keep a copy": its title (P-16).
pub const KEEP_COPY_TITLE: &str = "Keep a copy";

/// "Keep a copy": its text.
pub const KEEP_COPY_TEXT: &str = "The file holds the Refugium, every kit's notes and the public keys: no seed, no passphrase and no names (people appear as creator, heir1 …). A thief who also holds a seed can test passphrase guesses offline against its public keys: use a strong passphrase and never store it with this file. Whoever reads it can see every address and balance of this Refugium, so keep it as carefully as the kits. Each holder needs their own kit's part: in the file it starts at a line such as \"kit heir1 (heir):\", and lines further down that begin \"kit heir1,\" are theirs too.";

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
/// W2-HB-W1 on Bitcoin's main network.
pub const W2_HB_W1_MAIN: &str = "The sitting ran on a computer with a network (the hand-back says so). This wallet is for real money, and a seed made on such a computer can be stolen without a sign. Run a new sitting on the mr-sitting-stick or an offline computer, unless you accept that risk.";
/// W2-HB-08: a practice run's hand-back on Bitcoin's main network.
pub const W2_HB_08: &str = "The hand-back comes from a practice run of mr-sitting, and a practice run makes no backups to keep. Refugium Wallet does not make a mainnet wallet from it. Run the sitting itself.";

/// W2-K-01 (hint).
pub const W2_K_01: &str = "Filled in from the sitting's hand-back.";

/// T-EN-03 (SPEC_screens_plan SP-4 item 3, architect D1): Create's finish, disabled reason.
pub const T_EN_03: &str = "Open your Refugium waits for the phone wallet check to pass and for your answer about where its words go.";

/// W2-M-01 (hint).
pub const W2_M_01: &str =
    "Mint waits for the sitting: start it at step 4, then read its hand-back at step 5.";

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
pub const REGISTER_REFUSED: &str = "The signer refused it. If it says \"missing in descriptor\" or \"wrong pubkey\", this signer's seed or passphrase is not the one this seat was made with: load the right seed with its passphrase on a new or empty signer, and not on this one unless its own seed is backed up, check the fingerprint on the Coldcard's main screen, then register again. If it says \"wrong chain\", turn on Danger Zone > Testnet Mode (Testnet4 on signet), then register again. If it says a wallet with this name already exists, delete that wallet on the signer, then import this file again. Make no deposit until every seat is registered.";
/// T-CE-23 on Bitcoin's main network.
pub const REGISTER_REFUSED_MAIN: &str = "The signer refused it. If it says \"missing in descriptor\" or \"wrong pubkey\", this signer's seed or passphrase is not the one this seat was made with: load the right seed with its passphrase on a new or empty signer, and not on this one unless its own seed is backed up, check the fingerprint on the Coldcard's main screen, then register again. If it says \"wrong chain\", set Danger Zone > Testnet Mode to Bitcoin, then register again. If it says a wallet with this name already exists, delete that wallet on the signer, then import this file again. Make no deposit until every seat is registered.";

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

// Words of refugium-view `create/a10.rs` (Studio P0, B-18).
pub fn marked_securely_destroyed_on(date: impl std::fmt::Display) -> String {
    format!("Marked securely destroyed on {date}.")
}
pub fn marked_stolen_or_lost_on(date: impl std::fmt::Display) -> String {
    format!("Marked stolen or lost on {date}.")
}
pub const BACKUP_PAGE: &str = "backup page";
pub const HAND_COPY_OF_THE_WORDS: &str = "hand copy of the words";
pub const HAND_COPY_OF_THE_MS1_STRING: &str = "hand copy of the ms1 string";
pub const STEEL_PLATE: &str = "steel plate";
pub const RECOVERY_SHEET: &str = "recovery sheet";
pub fn s_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!("{}'s {} ({})", p1, p2, p3)
}
pub fn its_wallet_restore_page_only(title: impl std::fmt::Display) -> String {
    format!("{title}: its wallet restore page only.")
}
pub const MADE_NOT_READ_BACK: &str = "made, not read back";
pub fn wallet_restore_page(shown: impl std::fmt::Display) -> String {
    format!("Wallet restore page: {shown}.")
}
pub const SHOW_OR_PRINT_THE_FIRST_KITS: &str = "Show or print the first kit's wallet restore page, then check it. The other kits can wait for a later day.";
pub const KITS_NOT_MADE_YET_MAKE_EACH: &str =
    "Kits not made yet. Make each kit's wallet restore page from Kits.";

// Words of refugium-view `create/a7.rs` (Studio P0, B-18).
pub const A7_TERMINAL: &str =
    "The sitting opened in a terminal. Finish it there; this page moves on by itself.";
pub const A7_COMMAND: &str =
    "Run this command in a terminal on this computer. This page moves on by itself.";
pub const A7_COPY: &str = "Copy the approval file to the offline computer, run this command there, and bring its result file back.";
pub const A7_COPY_SHOWS: &str =
    "No offline computer? You can make one from a spare computer and two USB sticks.";

// Words of refugium-view `create/a8.rs` (Studio P0, B-18).
pub const BACKED_UP: &str = "backed up";

// Words of refugium-view `create/approve.rs` (Studio P0, B-18).
pub const TYPE_THE_HEIGHT_IN_DIGITS_AS: &str =
    "Type the height in digits, as your node or block explorer shows it.";
pub const H2: &str =
    "That height is too low for this network. Type today's block height from a source you trust.";
pub const TYPE_THE_DATE_AS_2026_12: &str = "Type the date as 2026-12-13, or as 13 December 2026.";
pub const TODAY_BLOCK_HEIGHT_DATE_FROM_YOUR: &str =
    "Today: block <height>, <date>. From your Bitcoin node.";
pub const APPROVE_TO_START_THE_SITTING_THE: &str =
    "Approve to start the sitting. The heir's lock is checked against this block height.";
pub const TYPE_TODAYS_BLOCK_HEIGHT_FROM_A: &str =
    "Type today's block height from a source you trust. The heir's lock is checked against it.";
pub const THE_SITTING_SHOWS_THIS_HEIGHT_AND: &str =
    "The sitting shows this height and date again; press Enter there if they are still right.";
pub const THE_DATE_COMES_FROM_THIS_COMPUTERS: &str =
    "The date comes from this computer's clock. If the clock is wrong, type the right date.";
pub const HEIGHT_LABEL: &str = "Today's block height";
pub const DATE_LABEL: &str = "Today's date";
pub const APPROVE: &str = "Approve and start the sitting";
pub const BACK: &str = "Back to seeds";
pub const CONFIRM: &str = "These values are right";
pub const AN_INVALID_DATE: &str = "an invalid date";

// Words of refugium-view `create/backups.rs` (Studio P0, B-18).
pub const SEPARATE_BACKUP: &str = "Separate backup";
pub fn part_of_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    count: impl std::fmt::Display,
) -> String {
    format!("{} · part {} of {count}", p1, p2)
}
pub const COULD_NOT_BUILD_THE_KIT_INVENTORY: &str = "Could not build the kit inventory";
pub const MISSING_MINT_BINDING: &str = "Missing mint binding";
pub const MISSING_MINTED_KITS: &str = "Missing minted kits";
pub const MISSING_HOLDERS_PUBLIC_KIT: &str = "Missing holder's public kit";
pub fn selected_backups(mode: impl std::fmt::Display) -> String {
    format!("Selected backups · {mode}")
}
pub const NOT_REQUESTED: &str = "not requested";
pub const CONFIRMED_BY_ITS_HOLDER_NOT_CHECKED: &str = "confirmed by its holder, not checked";
pub fn paper_steel(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    kit: impl std::fmt::Display,
    label: impl std::fmt::Display,
) -> String {
    format!("{kit} · {label} — Paper {} · Steel {}", p1, p2)
}
pub const SEEDHAMMER_PAYLOAD_STILL_NEEDS_ATTENTION: &str =
    "SeedHammer payload still needs attention.";

// Words of refugium-view `create/k1.rs` (Studio P0, B-18).
pub const WALLET_RESTORE_PAGE_SCAN_THIS_PAGE: &str = "WALLET RESTORE PAGE. Scan this page to restore the wallet. It holds no secret and cannot spend.";
pub const PHOTOGRAPH_THIS_PAGE_IT_HOLDS_NO: &str =
    "Photograph this page; it holds no secret. Then close it and check your photo.";
pub const GENERAL_WARNING: &str = "If a seed here has a passphrase, anyone holding this page and a backup that regrows that seed can test passphrase guesses offline. Use a long passphrase and never store it with the kit.";
pub fn choose_where_to_save_s_wallet(kit: impl std::fmt::Display) -> String {
    format!(
        "Choose where to save {kit}'s wallet restore page, then print it from a private window of your browser."
    )
}
pub fn seed_has_a_passphrase_anyone_holding(letter: impl std::fmt::Display) -> String {
    format!(
        "Seed {letter} has a passphrase. Anyone holding this page and a backup that regrows seed {letter} can test passphrase guesses offline. Use a long passphrase and never store it with the kit."
    )
}
pub fn code_of(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!("Code {} of {}: {}", p1, p2, p3)
}
pub fn wallet_restore_page_2(p1: impl std::fmt::Display) -> String {
    format!("{} wallet restore page", p1)
}
pub const THE_WALLET_RESTORE_PAGE_CANNOT_BE: &str =
    "The wallet restore page cannot be made: no accepted result is held.";
pub const WALLET_BIRTH: &str = "Wallet birth";
pub fn wallet_card_part_of(p1: impl std::fmt::Display, k: impl std::fmt::Display) -> String {
    format!("Wallet card, part {} of {k}", p1)
}
pub fn seat_check_2(p1: impl std::fmt::Display) -> String {
    format!("Seat check {}", p1)
}
pub fn key_plate_part_of(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!("Key plate {}, part {} of {n}", p1, p2)
}
pub fn wallet_restore_page_html(p1: impl std::fmt::Display) -> String {
    format!("{} wallet restore page.html", p1)
}

// Words of refugium-view `create/k2.rs` (Studio P0, B-18).
pub const NO_KIT_PAGE_IS_MADE_AND: &str =
    "No kit page is made and checked yet: until one is, this wallet lives only on this computer.";
pub const RECEIVE_TURNS_ON_WHEN_ONE_KITS: &str = "Receive turns on when one kit's wallet restore page is made and checked. To make one: Open saved work, press Continue, then Kits.";
pub const K2_RECEIVE_OFF: &str =
    "Receive stays off until one kit's wallet restore page is made and checked.";
pub const KITS_NOT_MADE_YET_MAKE_EACH_2: &str =
    "Kits not made yet. Make each kit's wallet restore page from Kits.";
pub const K2_NOT_MADE: &str = "Show or print the wallet restore page first, then check it.";
pub fn scan_each_qr_code_from_your(kit: impl std::fmt::Display) -> String {
    format!("Scan each QR code from your photo or print of {kit}'s page, not from this screen.")
}
pub fn that_string_is_not_on_s(kit: impl std::fmt::Display) -> String {
    format!("That string is not on {kit}'s page. Scan the next QR, or print the page again.")
}
pub fn wallet_restore_page_made_and_checked(title: impl std::fmt::Display) -> String {
    format!("{title}: wallet restore page made and checked.")
}
pub fn wallet_restore_page_made_not_read(title: impl std::fmt::Display) -> String {
    format!("{title}: wallet restore page made, not read back.")
}
pub fn s_backup(p1: impl std::fmt::Display) -> String {
    format!("{}'s backup", p1)
}
pub const SEAL_THIS_PAGE_IN_THE_TAMPER: &str = "Seal this page in the tamper-evident bag.";
pub fn seal_this_page_in_the_tamper(p1: impl std::fmt::Display) -> String {
    format!(
        "Seal this page in the tamper-evident bag, and {} in its own envelope.",
        p1
    )
}
pub const KEEP_THIS_PAGE_WHERE_ITS_HOLDER: &str = "Keep this page where its holder can find it.";
pub fn put_the_backups_listed_on_its(title: impl std::fmt::Display) -> String {
    format!("Put the backups listed on its row and this page in {title}, and keep it safe.")
}
pub const THIS_PAGE: &str = "this page";
pub fn put_in_and_keep_it_safe(
    p1: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!("Put {} in {title}, and keep it safe.", p1)
}
pub fn seed_has_a_passphrase_and_this(l: impl std::fmt::Display) -> String {
    format!(
        "Seed {l} has a passphrase, and this kit holds its key plate and a backup of it. Use a long passphrase; never store it here."
    )
}

// Words of refugium-view `create/kits.rs` (Studio P0, B-18).
pub const CREATOR: &str = "Creator";
pub const EXECUTOR: &str = "Executor";
pub const W_1_PLATE: &str = "1 plate";
pub const THE_REFUGIUM_PLATE: &str = "the Refugium plate";

// Words of refugium-view `create/late.rs` (Studio P0, B-18).
pub fn the_card(p1: impl std::fmt::Display) -> String {
    format!("{}, the card", p1)
}
pub fn card_string_of(
    p1: impl std::fmt::Display,
    i: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!("{}, card string {i} of {n}", p1)
}
pub fn key_2(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("{}, key {}", p1, p2)
}
pub fn key_string_of(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    j: impl std::fmt::Display,
    m: impl std::fmt::Display,
) -> String {
    format!("{}, key {}, string {j} of {m}", p1, p2)
}
pub fn root_s_label_plate(p1: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{}, root {n}'s label plate", p1)
}
pub const CHECK_THE_CARD_FROM_YOUR_PAPER: &str =
    "Check the card from your paper kit. Confirm that ";
pub fn could_not_update_the_kit_inventory(e: impl std::fmt::Display) -> String {
    format!("Could not update the kit inventory ({e}).")
}

// Words of refugium-view `create/menu/checks.rs` (Studio P0, B-18).
pub fn spending_path_never_opens_first_spending(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} never opens first: spending path {} lets the same people spend as soon or sooner. Move it to a refuge of its own, or remove it.",
        p1, p2
    )
}
pub fn can_spend_alone_after_each_deposit(
    p1: impl std::fmt::Display,
    name: impl std::fmt::Display,
    w: impl std::fmt::Display,
) -> String {
    format!(
        "{name} can spend alone {w} {} after each deposit or refresh, under the suggested 91 days (about 3 months).",
        p1
    )
}
pub fn can_spend_alone_after_each_deposit_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{name} can spend alone {} after each deposit or refresh ({} blocks), under the suggested 13,140 blocks (about 3 months).",
        p1, p2
    )
}
pub fn is_on_no_spending_path_of(t: impl std::fmt::Display) -> String {
    format!(
        "{t} is on no spending path of this refuge: once it is funded, {t} can never spend it or take it back."
    )
}
pub const ADD_A_REFUGE_FIRST: &str = "Add a refuge first.";
/// Why a taproot (`-tr`) preset cannot be chosen (Brian 2026-12-24; PROPOSED).
pub const TAPROOT_PRESET_REASON: &str =
    "Not in this version: no signing device has been tried with a taproot wallet yet.";
pub fn needs_a_signing_role_for_edit(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "{} needs a signing role for {}. Edit their role at step 2, or remove this refuge.",
        p1, p2
    )
}
pub fn has_no_spending_path_add_one(p1: impl std::fmt::Display) -> String {
    format!(
        "{} has no spending path: add one, or remove the refuge.",
        p1
    )
}
pub fn spending_path_of(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    t: impl std::fmt::Display,
) -> String {
    format!("Spending path {} of {}: {t}", p1, p2)
}
pub fn spending_path_of_is_now_the(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    t: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} of {}: {t} is now the Creator, who cannot also be an heir. Remove this path.",
        p1, p2
    )
}
pub fn spending_path_of_is_no_longer(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    t: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} of {}: {t} is no longer an heir. Remove this path, or make them an heir again at step 2.",
        p1, p2
    )
}
pub fn spending_path_of_emergency_keys_are(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} of {}: emergency keys are yours alone. Remove this path, or make {} the Creator again at step 2.",
        p1, p2, p3
    )
}
pub fn spending_path_of_is_an_heir(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} of {}: {} is an heir, and this path lets them spend alone any time. Give it a wait or a Not before.",
        p1, p2, p3
    )
}
pub fn spending_path_of_an_emergency_key(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} of {}: an emergency key needs a wait or a Not before; without one it is a second key that spends any time.",
        p1, p2
    )
}
pub fn is_on_no_spending_path_add(t: impl std::fmt::Display) -> String {
    format!("{t} is on no spending path: add them to one.")
}
pub fn is_on_no_spending_path_add_2(t: impl std::fmt::Display) -> String {
    format!("{t} is on no spending path: add them to one, or remove them at step 2.")
}
pub fn this_refugium_needs_seeds_and_one(
    p1: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!(
        "This Refugium needs {n} seeds, and one Refugium tells at most 16 seeds apart by letter: remove people who hold a key at step 2, or give a person fewer keys on a path, until it needs 16 or fewer{}.",
        p1
    )
}
pub const OR_REMOVE_EVERY_EMERGENCY_KEY_PATH: &str = ", or remove every emergency key path";
pub fn is_the_same_as_a_refugium(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!(
        "{} is the same as {}: a Refugium cannot hold two refuges with the same spending paths. Change one of them, or remove one.",
        p1, p2
    )
}
pub fn has_more_ways_to_sign_than(p1: impl std::fmt::Display) -> String {
    format!(
        "{} has more ways to sign than mr can check (over 4,096 spending paths). Give its Decaying multisig fewer people or fewer keys at first, or use a Multisig instead.",
        p1
    )
}
pub fn this_refugium_needs_seats_and_one(seats_n: impl std::fmt::Display) -> String {
    format!(
        "This Refugium needs {seats_n} seats, and one Refugium holds at most 32: put fewer people on one refuge's spending paths, or remove a person who holds a key at step 2."
    )
}
pub fn has_spending_paths_and_a_refuge(
    p1: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!(
        "{} has {n} spending paths, and a refuge holds at most 16: remove a spending path, or move some to a new refuge.",
        p1
    )
}

// Words of refugium-view `create/menu/consent.rs` (Studio P0, B-18).
pub const I_ACCEPT_SEED_TITLE_CAN_SPEND: &str = "I accept: <seed title> can spend alone at once or within about 15 days, and is also one key of a multisig.";
pub fn i_accept_can_each_spend_alone(titles: impl std::fmt::Display) -> String {
    format!(
        "I accept: {titles} can each spend alone at once or within about 15 days, and each is also one key of a multisig."
    )
}

// Words of refugium-view `create/mod.rs`: the set-end tick. The first says `mr`'s own lines of
// its refusal; the second stands when no refusal or card has given them this session.
pub fn i_accept_the_set_ends_as(what: impl std::fmt::Display) -> String {
    format!("I accept: {what}; funds received after the set ends need a new set to leave by.")
}
pub const I_ACCEPT_THE_SET_ENDS: &str = "I accept: the set ends before the tip plus the horizon; funds received after the set ends need a new set to leave by.";

// Words of refugium-view `create/menu/derive.rs` (Studio P0, B-18).
pub fn key_3(title: impl std::fmt::Display, m: impl std::fmt::Display) -> String {
    format!("{title}, key {m}")
}

// Words of refugium-view `create/menu/mint.rs` (Studio P0, B-18).
pub const IN_TIME_MRS_EPOCH_MOVE_LINE: &str = "in time: mr's epoch move line above says when.";
pub const BEFORE_THAT_PATH_OPENS: &str = "before that path opens.";
pub fn can_spend_from_alone_once_their(
    name: impl std::fmt::Display,
    refuge: impl std::fmt::Display,
    tail: impl std::fmt::Display,
) -> String {
    format!(
        "{name} can spend from {refuge} alone once their spending path opens, even while you \
         live. To keep that from happening, move this refuge's coins to its next epoch {tail}"
    )
}
pub const THE_SEATS_OF_EVERY_CLAUSE_THAT: &str = "<the seats of every clause that begins `seat @<i>: `, in mr's \
order, joined by ', '>: the key record is not at the seat's path. Export each again from its \
seed's hardware wallet, at the path step 4 shows for its seat, and paste it there.";
pub const THE_KEY_RECORDS_FOR_SEAT_A: &str = "The key records for <seat a> and <seat b> come from \
one seed (they have the same master fingerprint), but they are seats of two different seeds, \
<L1> and <L2>. Paste each seat's key record from the hardware wallet that holds that seat's own \
seed. If one seed is meant to serve both, make a second seed and pick its letter at step 4.";
pub const SEAT_A_AND_SEAT_B_ARE: &str = "<seat a> and <seat b> are both seed <L>, but their \
key records come from two different seeds. Paste each seat's key record from the hardware wallet \
that holds seed <L>.";
pub const MINT_MAKES_ONE_REFUGIUM_MR1_AND: &str = "Mint makes one Refugium (mr1) and the kit notes of each person at step 2, one kit per role: <k> kits.";

// Words of refugium-view `create/menu/mod.rs` (Studio P0, B-18).
pub const BUILD_MY_OWN: &str = "Build my own";
pub const ADD_EACH_PERSON_WHO_WILL_HOLD: &str = "Add each person who will hold a key, starting with yourself. Tick their roles and type their name.";
pub const ROLES: &str = "Roles";
pub const ADD_A_PERSON: &str = "Add a person";
pub const ADD_EVERYONE_WHO_WILL_HOLD_A: &str = "Add everyone who will hold a key or be an executor, starting with yourself, and tick each one's roles. Names stay on this computer and never go on a plate.";
pub const A_REFUGE_IS_ONE_WALLET_WITH: &str = "A refuge is one wallet with its own coins. Put each refuge where it fits: small and cheap to spend at the top, large and costlier to spend at the bottom. Then say who can spend from it, and when.";
pub const MINT_READS_THE_CURRENT_BLOCK_FROM: &str = "Mint reads the current block from your node, then makes the Refugium (mr1) and every kit's notes on this computer from what you entered at steps 1 to 4. Nothing is engraved, and nothing is sent to anyone.";
pub const A_CHANGE_AT_STEP_1_CLEARED: &str =
    "A change at step 1 cleared every key record at step 4: paste each again there.";
pub const A_CHANGE_CLEARED_THE_KEY_RECORD: &str = "A change cleared the key record of <the seat names, by the \
current preset's names, in seat order, joined by ', '> at step 4: paste each again there.";
pub const KEEP_SEED_PLATE_E_IN_A: &str = "Keep seed plate <E> in a different place from seed plate <M>; an emergency key kept with your main seed adds no safety.";
pub const SAVED_SAVE_AGAIN: &str = "Saved. Save again…";
pub const SAVE_THIS_KITS_NOTES: &str = "Save this kit's notes";
pub const SAVED_SAVE_AGAIN_2: &str = "Saved. Save again";
pub const NEXT_VERIFY_EACH_SELECTED_BACKUP_CHECK: &str = "Next, verify each selected backup, check each kit, register your signers and show the first address. Each is a step of its own, in the rail.";
pub const CREATE_A_REFUGIUM_STEP_N_OF: &str = "CREATE A REFUGIUM · STEP <n> OF 6";
pub const STEP_N_OF_6: &str = "Step <n> of 6";
pub fn continue_to_4(p1: impl std::fmt::Display) -> String {
    format!("Continue to {}", p1)
}
pub const ROW_TITLE_IS_THE_CREATOR_WHO: &str =
    "<row title> is the Creator, who holds no other role: untick their other roles.";
pub const TWO_PEOPLE_ARE_CALLED_ROW_TITLE: &str =
    "Two people are called \"<row title>\": give each their own name.";
pub const TWO_PEOPLE_ARE_CALLED_EARLIER_ROW: &str = "Two people are called \"<earlier row title>\" and \"<later row title>\": names that differ only in capitals count as one. Give each their own name.";
pub const SMALL_AMOUNTS_YOU_SPEND_OFTEN_ONE: &str =
    "Small amounts you spend often: one key, no wait, the cheapest to spend.";
pub const SAVINGS_A_WAIT_A_MULTISIG_OR: &str = "Savings: a wait, a multisig, or both.";
pub const MOST_OF_YOUR_COINS_HEIRS_AN: &str =
    "Most of your coins: heirs, an emergency key and long waits. The costliest to spend.";
pub const EVERYDAY: &str = "Everyday";
pub const MIDDLE: &str = "Middle";
pub const VAULT: &str = "Vault";
pub const TYPE_A_NAME_FOR_THIS_REFUGE: &str = "Type a name for this refuge.";
pub const A_REFUGE_NAME_HAS_AT_MOST: &str = "A refuge name has at most 40 characters.";
pub const A_REFUGE_NAME_CANNOT_START_OR: &str = "A refuge name cannot start or end with a space.";
pub const A_REFUGE_NAME_CANNOT_HOLD_A: &str =
    "A refuge name cannot hold a tab, a line break or another control character.";
pub const ANOTHER_REFUGE_IS_NAMED_NAME_GIVE: &str =
    "Another refuge is named \"<name>\": give each its own name.";
pub const SMALLER_POOL_CHEAPER_TO_SPEND: &str = "Smaller pool, cheaper to spend";
pub const LARGER_POOL_COSTLIER_TO_SPEND: &str = "Larger pool, costlier to spend";
pub const DATES_ARE_ESTIMATES_A_BLOCK_HEIGHT: &str =
    "Dates are estimates: a block height can be reached earlier or later than the date shown.";
pub const A_REFUGIUM_HOLDS_AT_MOST_8: &str = "A Refugium holds at most 8 refuges.";
pub const CLASSIC_NEEDS_A_LOCK_GIVE_ONE: &str =
    "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.";
/// Under step 1's slot table: the holder's own refuge `own` is made with the slot table `made`,
/// not with the one shown (PROPOSED wording, with [`slot_table_not_own_several`]).
pub fn slot_table_not_own(own: &str, made: &str) -> String {
    format!("The slot table is for the presets. Your own refuge {own} is made with {made}.")
}
/// [`slot_table_not_own`] for `first` (one name or more) and `last`.
pub fn slot_table_not_own_several(first: &str, last: &str, made: &str) -> String {
    format!(
        "The slot table is for the presets. Your own refuges {first} and {last} are made with {made}."
    )
}
pub const ADD_REFUGE_HERE: &str = "Add a refuge here";
pub const REFUGE_NAME_LABEL: &str = "Refuge name";
pub const ADD_THE_FIRST_SPENDING_PATH: &str = "Add the first spending path";
pub const ADD_A_SPENDING_PATH: &str = "Add a spending path";
pub const REMOVE_REFUGE: &str = "Remove refuge";

// Words of refugium-view `create/menu/path.rs` (Studio P0, B-18).
pub const WHO_CAN_SIGN_THIS_PATH: &str = "Who can sign this path?";
pub const A_PERSON_WHO_IS_ONLY_AN: &str =
    "A person who is only an executor keeps no seed, so they are not listed.";
pub const TICK_WHO_SIGNS_THEN_PICK_A: &str = "Tick who signs, then pick a kind of path.";
pub const TO_CHANGE_WHO_SIGNS_REMOVE_THIS: &str =
    "To change who signs, or how many keys a person holds, remove this path and add it again.";
pub const A_SECONDARY_HEIRS_PATH_ALWAYS_HAS: &str =
    "A secondary heir's path always has a Not before.";
pub const WAIT_HINT_DAYS: &str =
    "Bitcoin counts a wait in days in steps of 512 seconds, so up to 388 days.";
pub const NB_DATE_HINT: &str =
    "Bitcoin's date locks end at 2038-01-19. Block heights have no such limit.";
pub const WAIT_BLOCKS_REFUSAL: &str = "Enter a whole number of blocks from 1 to 65,535.";
pub const WAIT_DAYS_REFUSAL: &str = "Enter a whole number of days from 1 to 388.";
pub const NB_BLOCKS_REFUSAL: &str = "Enter a whole number of blocks from 1 to 525,600.";
pub const NB_BLOCKS_REFUSAL_SECONDARY: &str = "Enter a whole number of blocks from 65,535 to 525,600: a secondary heir's date is at least 65,535 blocks after Mint.";
pub const NB_DATE_REFUSAL: &str =
    "Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.";
pub const NB_LOW_BLOCKS_HINT: &str = "Under 4,800 blocks, the Refugium may start this refuge at its next epoch, so this path may open 52,560 blocks later.";
pub const NB_DATE_REFUSAL_SECONDARY: &str = "Enter a date as YYYY-MM-DD, from <today + 457 days> to 2038-01-19: a secondary heir's date is at least 455 days after Mint.";
pub const PRIMARY_HEIR: &str = "Primary heir";
pub const SECONDARY_HEIR: &str = "Secondary heir";
pub const MULTISIG: &str = "Multisig";
pub const DECAYING_MULTISIG: &str = "Decaying multisig";
pub const EMERGENCY_KEY: &str = "Emergency key";
pub const A_PRIMARY_HEIR_OFTEN_A_SPOUSE: &str = "A primary heir, often a spouse, can spend alone once each coin has waited: by default 26,280 blocks (about 164 days) after it was deposited or last refreshed. Refreshing your coins (sending them to a new address of this refuge) starts the wait again.";
pub const A_SECONDARY_HEIR_CAN_SPEND_ALONE: &str = "A secondary heir can spend alone only from a set block, by default 105,120 blocks (about 657 days) after you mint this Refugium, and once each coin has waited 65,535 blocks (about 409 days), the longest wait Bitcoin allows. Before that block, move the refuge's coins to its next epoch: each epoch opens 52,560 blocks (about 328 days) later.";
pub const THESE_PEOPLE_SIGN_TOGETHER_THE_PATH: &str = "These people sign together: the path needs as many of their keys as you choose. One person can hold several of the keys, each from a seed of its own. With one key, it is that person alone.";
pub const THESE_PEOPLE_SIGN_TOGETHER_AND_ONCE: &str = "These people sign together, and once a coin has waited, fewer of their keys are needed. One person can hold several of the keys, each from a seed of its own.";
pub const A_SECOND_KEY_OF_YOURS_MADE: &str = "A second key of yours, made from its own seed and kept apart from your main seed (some call it zenHodl). By default it can spend alone once each coin has waited 61,215 blocks (about 382 days), 4,320 blocks (about 27 days) less than a secondary heir's wait, so you can still move your coins if your main seed is lost.";
pub const EARLIEST_SPENDING_BLOCK_AT_ORIGIN: &str = "Earliest spending block at Origin";
pub const REQUIRED_SIGNATURES: &str = "Required signatures";
pub const WAIT_AFTER_EACH_DEPOSIT_BLOCKS: &str = "Wait after each deposit (blocks)";
pub const ENTER_AN_ABSOLUTE_BLOCK_HEIGHT_FROM: &str =
    "Enter an absolute block height from 1 to 499999999.";
pub const CHOOSE_A_THRESHOLD_BETWEEN_ONE_AND: &str =
    "Choose a threshold between one and the number of signers.";
pub const ENTER_A_DEPOSIT_WAIT_OF_1: &str =
    "Enter a deposit wait of 1 to 65535 blocks (0 is allowed for the owner).";
pub fn about_after_each_deposit_or_refresh(p1: impl std::fmt::Display) -> String {
    format!("About {} after each deposit or refresh.", p1)
}
pub fn about_after_mint(p1: impl std::fmt::Display) -> String {
    format!("About {} after Mint.", p1)
}
pub fn block_at_origin(p1: impl std::fmt::Display) -> String {
    format!("block {} at Origin", p1)
}
pub fn after_mint_2(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("{} {} after Mint", p1, p2)
}
pub fn after_each_deposit_4(p1: impl std::fmt::Display) -> String {
    format!("{} after each deposit", p1)
}
pub fn and_2(n: impl std::fmt::Display, w: impl std::fmt::Display) -> String {
    format!("{n}, and {w}")
}
pub fn once_a_coin_has_waited(p1: impl std::fmt::Display) -> String {
    format!("once a coin has waited {}", p1)
}
pub const AFTER_THE_WAIT: &str = "after the wait";
pub fn of_then_of_them(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
    label: impl std::fmt::Display,
    when: impl std::fmt::Display,
    tail: impl std::fmt::Display,
) -> String {
    format!(
        "{label}: {} of {} {when}, then {} of them {tail}",
        p1, p2, p3
    )
}
pub fn s_emergency_key_alone(one: impl std::fmt::Display) -> String {
    format!("{one}'s emergency key alone")
}

// Words of refugium-view `create/menu/people.rs` (Studio P0, B-18).
pub const SEALED_2: &str = "Sealed";
pub const OPEN_2: &str = "Open";
pub fn executor_2(p1: impl std::fmt::Display) -> String {
    format!("Executor: {}", p1)
}

// Words of refugium-view `create/menu/seedpage.rs` (Studio P0, B-18).
pub const LETTERS_AND_KEY_ORDER: &str = "Letters and key order";
pub const YOUR_SEEDS: &str = "Your seeds";
pub const MAKE_EACH_SEED: &str = "Make each seed";
pub const THE_ROOT: &str = "The root";
pub const PHONE_WALLET: &str = "Phone wallet";
pub const PLATES_2: &str = "Plates";
pub const THE_SITTING: &str = "The sitting";
pub const EACH_SEATS_KEY: &str = "Each seat's key";
pub fn one_key_so_there_is_no(name: impl std::fmt::Display) -> String {
    format!("{name}: one key, so there is no key order.")
}
pub fn its_keys_are_sorted_so_their(name: impl std::fmt::Display) -> String {
    format!(
        "{name}: its keys are sorted, so their order does not change its addresses. Rebuilding it still needs every one of its keys and the Refugium plate."
    )
}
pub fn key_order_matters_swapping_the_seeds(
    p1: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{name}: key order matters. Swapping the seeds of two of its seats would give other addresses. Its order: {}",
        p1
    )
}
pub const PROGRAM: &str = "These commands use the `mnemonic` program, version 0.106.0 or later. Check it first; this prints `mnemonic` and its version:";
pub const FLIP: &str = "Flip a coin 7 times. Heads is 1, tails is 0, and the first flip is the leftmost digit. The 7 digits are the number of your first word in this list.";
pub const CHOOSE_WORD_1_WITH_7_COIN: &str = "Choose word 1 with 7 coin flips from letter <L>'s 128 words (Your seeds, above). Make words 2 to 23 at random: 22 Entropia pill draws (toss each pill and take the word facing up), or dice or coins as the manual's \"Making a lettered seed\" page shows. Never choose them yourself. Then type word 1 and words 2 to 23 into the seed's file: run this command, type the 23 words, press Enter, then Ctrl-D:";
pub const S2A: &str = "List the 8 words that can end it:";
pub const S2B: &str = "It prints two warnings first; the 8 words follow. If it prints an error and no words, a word in the file is misspelled or missing (mnemonic counts positions from 0: position 0 is word 1): run the first command again and type the 23 words again. If it lists more than 8 words, the file holds fewer than 23: run the first command again and type all 23 words.";
pub const S2C: &str = "Flip a coin 3 times (heads 1, tails 0, first flip leftmost). The number, 0 to 7, picks your last word: 0 is the first word listed, 7 the last. Add it to the file: run this command, type that one word, press Enter, then Ctrl-D:";
pub const S3A: &str = "Check that the file holds 24 words; this prints 24:";
pub const S3B: &str = "If it prints any other number, the file is wrong: go back to the first command, type the 23 words again, and repeat the steps after it.";
pub const WRITE_THE_24_WORDS_ON_PAPER: &str = "Write the 24 words on paper for the plate, in order. The key for each of this seed's seats is made in Each seat's key, below.";
pub const SIGNER: &str = "Use a signer that can load this wallet's descriptor. For a Coldcard, that means EDGE firmware (6.6.1X or later on a Mk4 or Mk5, 6.6.1QX or later on a Q).";
pub const MAKE_THIS_SEATS_KEY_RECORD_FROM: &str = "Make this seat's key record from its seed's file, then paste the line it prints into the field above:";
pub const COPY_THE_COMMAND_THAT_CHECKS_MNEMONICS: &str =
    "Copy the command that checks mnemonic's version";

// Words of refugium-view `create/menu/seeds.rs` (Studio P0, B-18).
pub const THE_FIRST_WORD_OF_A_SEED: &str = "The first word of a seed identifies its backup label. Each label from A to P covers 128 words in the English seed word list. The sitting handles this when it creates a seed. When choosing a label, use one this person hasn’t used for another seed. The words below are possible first words for this label.";
pub fn s_emergency_key(t: impl std::fmt::Display) -> String {
    format!("{t}'s emergency key")
}
pub fn s_co_signer_seed(t: impl std::fmt::Display) -> String {
    format!("{t}'s Co-signer seed")
}
pub fn s_heir_seed(t: impl std::fmt::Display) -> String {
    format!("{t}'s Heir seed")
}
pub fn s_seed(t: impl std::fmt::Display) -> String {
    format!("{t}'s seed")
}

// Words of refugium-view `create/mod.rs` (Studio P0, B-18).
pub const CREATOR_2: &str = "Creator";
pub const EXECUTOR_2: &str = "Executor";
pub const MINTED_BUTTON: &str = "Minted";
pub const MINTED_BUTTON_WHY: &str = "Minted. Change the setup to mint again.";
pub fn remove_the_refuge_before_removing_this(p1: impl std::fmt::Display) -> String {
    format!("Remove the refuge {} before removing this signer.", p1)
}
pub fn is_now_only_an_executor_so(
    title: impl std::fmt::Display,
    n: impl std::fmt::Display,
    paths: impl std::fmt::Display,
    was: impl std::fmt::Display,
    where_: impl std::fmt::Display,
) -> String {
    format!(
        "{title} is now only an executor, so {n} spending {paths} {was} removed, from {where_}."
    )
}
pub fn removing_removed_spending_from(
    title: impl std::fmt::Display,
    n: impl std::fmt::Display,
    paths: impl std::fmt::Display,
    where_: impl std::fmt::Display,
) -> String {
    format!("Removing {title} removed {n} spending {paths}, from {where_}.")
}
pub const TICK_ONE_PERSON_AN_HEIR: &str = "Tick one person, an heir.";
pub fn is_the_creator_who_cannot_also(t: impl std::fmt::Display) -> String {
    format!(
        "{t} is the Creator, who cannot also be an heir: tick an heir instead, or add one at step 2."
    )
}
pub fn is_not_an_heir_tick_heir(t: impl std::fmt::Display) -> String {
    format!("{t} is not an heir: tick Heir for them at step 2.")
}
pub const TICK_AT_LEAST_ONE_PERSON: &str = "Tick at least one person.";
pub fn keys_on_this_path(name: impl std::fmt::Display) -> String {
    format!("Keys {name} holds on this path")
}
pub fn fewer_keys_for(name: impl std::fmt::Display) -> String {
    format!("Fewer keys for {name}")
}
pub fn more_keys_for(name: impl std::fmt::Display) -> String {
    format!("More keys for {name}")
}
pub const ONE_PATH_TAKES_AT_MOST_16_KEYS: &str = "One path takes at most 16 keys.";
pub fn each_of_the_keys_has_a_seed(
    name: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!(
        "Each of {name}'s {n} keys comes from a seed of its own. Keep these seeds on different signing devices and in different places, so that one theft or fire does not take them all."
    )
}
pub const CHOOSE_AT_LEAST_TWO_KEYS: &str =
    "Choose at least two keys: tick two people, or give one person two keys.";
pub const THIS_KIND_TAKES_ONE_KEY: &str =
    "This kind of path takes one key: set the keys to 1, or pick Multisig.";
pub fn person_one_key(name: impl std::fmt::Display) -> String {
    format!("{name} (1 key)")
}
pub fn person_keys(name: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{name} ({n} keys)")
}
pub fn one_persons_keys(name: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{name}'s {n} keys")
}
pub fn keys_held_by(n: impl std::fmt::Display, list: impl std::fmt::Display) -> String {
    format!("{n} keys held by {list}")
}
pub fn s_seed_n(t: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{t}'s seed {n}")
}
pub fn s_co_signer_seed_n(t: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{t}'s Co-signer seed {n}")
}
pub fn s_heir_seed_n(t: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{t}'s Heir seed {n}")
}
pub fn and_also_holds_one_other_key(holder: impl std::fmt::Display) -> String {
    format!(", and {holder} also holds 1 key that does not grow from root 1")
}
pub fn and_also_holds_other_keys(
    holder: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!(", and {holder} also holds {n} keys that do not grow from root 1")
}
pub fn grow_from_one_root(titles: impl std::fmt::Display) -> String {
    format!("{titles} grow from root 1: whoever holds root 1's plate holds all of these keys.")
}
pub const NO_PHONE_WALLET_FROM_TWO_BROUGHT: &str = "A phone wallet cannot be made from this seed: its holder brings more than one seed, and the sitting could not tell which of them the phone wallet grows from.";
pub fn keep_seed_plates_apart(letters: impl std::fmt::Display) -> String {
    format!(
        "Keep seed plates {letters} in different places, so that nobody who finds one finds them all."
    )
}
pub const KEEP_SEED_PLATE_E_FROM_SEVERAL: &str = "Keep seed plate <E> in a different place from seed plates <M>; an emergency key kept with your main seeds adds no safety.";
pub fn use_another_device_than_one(letter: impl std::fmt::Display) -> String {
    format!(
        " Use another device than the one for seed {letter}: two keys on one device protect no more than one."
    )
}
pub fn use_another_device_than(letters: impl std::fmt::Display) -> String {
    format!(
        " Use another device than the ones for seeds {letters}: two keys on one device protect no more than one."
    )
}
pub fn keep_root_and_seed_plate_apart(letter: impl std::fmt::Display) -> String {
    format!(
        "Keep root 1's plate and seed plate {letter} in different places, so that nobody who finds one finds them all."
    )
}
pub fn keep_root_and_seed_plates_apart(letters: impl std::fmt::Display) -> String {
    format!(
        "Keep root 1's plate and seed plates {letters} in different places, so that nobody who finds one finds them all."
    )
}
pub fn for_you_alone_tick_only(creator_title: impl std::fmt::Display) -> String {
    format!("For you alone: tick only {creator_title}.")
}
pub fn spending_path(p1: impl std::fmt::Display, j: impl std::fmt::Display) -> String {
    format!("Spending path {j}: {}", p1)
}
pub const THE_CREATOR: &str = "the creator";
pub const THE_ROOT_ALONE_MEETS_THE_THRESHOLD: &str = "the root alone meets the threshold";
/// In place of the sentence above when the root's holder has their own key on the path, not grown
/// from the root (PROPOSED wording, with [`and_also_holds_the_own_key`]).
pub fn alone_meets_the_threshold(holder: impl std::fmt::Display) -> String {
    format!("{holder} alone meets the threshold")
}
/// After the people root 1 can sign for: its holder's own key is on the path too.
pub fn and_also_holds_the_own_key(holder: impl std::fmt::Display) -> String {
    format!(", and {holder} also holds {holder}'s own key")
}
pub const ONE_ADDITIONAL_SIGNATURE_IS_NEEDED: &str = "one additional signature is needed";
pub fn additional_signatures_are_needed(n: impl std::fmt::Display) -> String {
    format!("{n} additional signatures are needed")
}
pub fn with_the_applicable_root_and_child(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    holder: impl std::fmt::Display,
) -> String {
    format!(
        "With the applicable root and child passphrases, root 1 ({holder}) can sign for {}. Once this path opens, {}.",
        p1, p2
    )
}
pub fn after_the_decay_wait(p1: impl std::fmt::Display) -> String {
    format!(" After the decay wait, {}.", p1)
}
pub const REOPEN_THE_PATH_EDITOR: &str = "Reopen the path editor.";
pub const UNKNOWN_CATALOG_PATH: &str = "Unknown catalog path.";
pub const ENTER_A_WHOLE_NUMBER: &str = "Enter a whole number.";
pub fn people_2(p1: impl std::fmt::Display) -> String {
    format!("People: {}", p1)
}
pub fn add_alone_any_time(p1: impl std::fmt::Display) -> String {
    format!("Add: {} alone, any time", p1)
}
pub fn add_alone_after_a_wait(p1: impl std::fmt::Display) -> String {
    format!("Add: {} alone after a wait", p1)
}
pub fn add_in_a_multisig(p1: impl std::fmt::Display) -> String {
    format!("Add: {} in a multisig", p1)
}
pub const ADD_A_MULTISIG_WITH_A_WAIT: &str = "Add: a multisig with a wait";
pub fn remove_2(p1: impl std::fmt::Display) -> String {
    format!("Remove {}", p1)
}
pub fn is_already_s_letter_the_letter(
    p1: impl std::fmt::Display,
    l: impl std::fmt::Display,
) -> String {
    format!(
        "{l} is already {}'s letter. The letter is engraved on each plate so people can tell plates apart; two seeds with one letter could be mixed up, the wrong plate picked up and the wrong seed restored, so a Refugium never holds two seeds with the same letter. Choose a free letter, and make this seed to fit it.",
        p1
    )
}
pub fn the_block_of_s_first_word(t: impl std::fmt::Display) -> String {
    format!("the block of {t}'s first word")
}
pub const W_1_ROOT_PLATE: &str = "1 root plate";
pub fn seed_plate(p1: impl std::fmt::Display, seeds: impl std::fmt::Display) -> String {
    format!("{seeds} seed plate{}", p1)
}
pub fn up_to_for_brought_seeds(brought: impl std::fmt::Display) -> String {
    format!("up to {brought} for brought seeds")
}
pub const W_1_PHONE_WALLET_PLATE: &str = "1 phone wallet plate";
pub fn s_backup_label_seed(p1: impl std::fmt::Display, l: impl std::fmt::Display) -> String {
    format!("{}’s backup label: Seed {l}", p1)
}
pub fn continue_to_5(p1: impl std::fmt::Display) -> String {
    format!("Continue to {}", p1)
}
pub const MINT: &str = "Mint";
pub fn copy_the_key_record_command_for(name: impl std::fmt::Display) -> String {
    format!("Copy the key record command for {name}")
}
pub fn is_s_emergency_key(p1: impl std::fmt::Display, i: impl std::fmt::Display) -> String {
    format!("; @{i} is {}'s emergency key", p1)
}
pub fn seed_held_by_key_record(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
    p4: impl std::fmt::Display,
) -> String {
    format!("{}: seed {}; held by {}; key record {}", p1, p2, p3, p4)
}

// Words of refugium-view `create/overview.rs` (Studio P0, B-18).
pub fn no_paths_yet(p1: impl std::fmt::Display) -> String {
    format!("{} . no paths yet", p1)
}
pub const W_1_KEY: &str = "1 key";
pub fn wait_3(
    p1: impl std::fmt::Display,
    keys: impl std::fmt::Display,
    w: impl std::fmt::Display,
) -> String {
    format!("{} . {keys} . {w} wait", p1)
}
pub fn not_before_2(
    p1: impl std::fmt::Display,
    keys: impl std::fmt::Display,
    nb: impl std::fmt::Display,
) -> String {
    format!("{} . {keys} . not before {nb}", p1)
}
pub fn no_wait_2(p1: impl std::fmt::Display, keys: impl std::fmt::Display) -> String {
    format!("{} . {keys} . no wait", p1)
}
pub const W_1_PERSON: &str = "1 person";
pub fn epoch_length_blocks_seconds(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    who: impl std::fmt::Display,
) -> String {
    format!("{who} . epoch length {} blocks ({} seconds)", p1, p2)
}
pub fn refuge_2(n: impl std::fmt::Display) -> String {
    format!("Refuge {n}")
}

// Words of refugium-view `create/phone.rs` (Studio P0, B-18).
pub const NO: &str = "No";
pub const YES: &str = "Yes";
pub const WHOSE: &str = "Whose";
pub const FROM_WHICH_SEED: &str = "From which seed";
pub const WORDS: &str = "Words";
pub const HOT_DECLINE: &str = "Make the card without a phone wallet";
pub fn s_phone(p1: impl std::fmt::Display) -> String {
    format!("{}'s phone", p1)
}
pub fn bip_2(account: impl std::fmt::Display, address: impl std::fmt::Display) -> String {
    format!("BIP {account}: {address}")
}
pub const SPEND_FROM_THIS_COMPUTER: &str = "Spend from this computer";
pub const WATCH_ONLY_MY_PHONE_SPENDS: &str = "Watch only; my phone spends";
pub fn physical_kit_inventory_unavailable_use_the(e: impl std::fmt::Display) -> String {
    format!("Physical kit inventory unavailable ({e}). Use the manual backup checks.")
}

// Words of refugium-view `create/public_kit.rs` (Studio P0, B-18).
pub const REFUGIUM_CARD_DIGEST: &str = "Refugium card digest";
pub const REFUGIUM_CARD: &str = "Refugium card";
pub fn key_seat(p1: impl std::fmt::Display, seat: impl std::fmt::Display) -> String {
    format!("Key {} · seat @{seat}", p1)
}
pub fn part_of_3(
    p1: impl std::fmt::Display,
    label: impl std::fmt::Display,
    parts: impl std::fmt::Display,
) -> String {
    format!("{label} · part {} of {parts}", p1)
}
pub fn public_seat_key(p1: impl std::fmt::Display) -> String {
    format!("Public seat key @{}", p1)
}
pub fn mint_issued_seat_check(p1: impl std::fmt::Display) -> String {
    format!("Mint-issued seat check @{}", p1)
}

// Words of refugium-view `create/public_kit/saved.rs` (Studio P0, B-18).
pub const REFUGIUM_CARD_DIGEST_2: &str = "Refugium card digest";
pub const REFUGIUM_CARD_2: &str = "Refugium card";
pub fn key_seat_2(seat: impl std::fmt::Display) -> String {
    format!("Key · seat @{seat}")
}
pub fn part_of_4(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    label: impl std::fmt::Display,
) -> String {
    format!("{label} · part {} of {}", p1, p2)
}

// Words of refugium-view `create/refusal.rs` (Studio P0, B-18).
pub const THIS_PRESET_FIXES_THE_HEIRS_LOCK: &str = "This preset fixes the heir’s lock at block 1,260,000. Choose Build my own to set an earlier lock, or reconnect to a synced node with a suitable height.";

// Words of refugium-view `create/run.rs` (Studio P0, B-18).
pub const SHAPES_FILE_TEXT: &str = "Refugium Wallet could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again.";
pub fn spending_path_of_its_date_must(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {} of {}: its date must be at least 456 days after the \
                         current block's time. Pick a later date at step 3.",
        p1, p2
    )
}
pub fn at_least_blocks_after(p1: impl std::fmt::Display) -> String {
    format!("at least {} blocks after", p1)
}
pub fn spending_path_of_its_earliest_spending(
    p1: impl std::fmt::Display,
    number: impl std::fmt::Display,
    name: impl std::fmt::Display,
    deadline: impl std::fmt::Display,
    how: impl std::fmt::Display,
) -> String {
    format!(
        "Spending path {number} of {name}: its earliest spending block {deadline} must be {how} the current block {}. Pick a later block.",
        p1
    )
}
pub const BLOCK_AFTER: &str = "block after";
pub const BLOCKS_AFTER: &str = "blocks after";

// Words of refugium-view `create/seats.rs` (Studio P0, B-18).
pub fn alone_from(p1: impl std::fmt::Display) -> String {
    format!("Alone, from {}", p1)
}
pub const ALONE_ANY_TIME: &str = "Alone, any time";
pub const WITH_ANY_1_OTHER_KEY_ANY: &str = "With any 1 other key, any time";
pub const WITH_ANY_2_OTHER_KEYS_ANY: &str = "With any 2 other keys, any time";
pub fn alone_after_each_deposit(p1: impl std::fmt::Display) -> String {
    format!("Alone, {} after each deposit", p1)
}

// Words of refugium-view `create/sitting.rs` (Studio P0, B-18).
pub const CHOOSE_THE_SITTING_FOLDER: &str = "Choose the sitting folder…";
/// After "Print wallet restore page" saved the page (SPEC_no_trace 4.8).
pub fn restore_page_saved(path: impl std::fmt::Display) -> String {
    format!(
        "The page was saved to {path}. Open it in a private window of your browser to print it: a normal window keeps it in the browser's history."
    )
}
/// Export asked for the sitting folder and got none (SPEC_no_trace 4.8).
pub const NO_SITTING_FOLDER: &str = "No folder was chosen, so nothing was exported. If no window opened to choose one, this desktop has no file chooser: install xdg-desktop-portal or zenity, then try again.";
pub const IT_HAS_NO_ROOT_1: &str = "it has no root 1";
pub const IT_HAS_A_ROOT_1_AND: &str = "it has a root 1, and the plan has none";
pub const ROOT_1S_LETTERS_DIFFER: &str = "root 1's letters differ";
pub fn its_number_of_keys_is_and(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("its number of keys is {}, and the plan's is {}", p1, p2)
}
pub fn key_s_person_differs(l: impl std::fmt::Display) -> String {
    format!("key {l}'s person differs")
}
pub fn key_s_role_differs(l: impl std::fmt::Display) -> String {
    format!("key {l}'s role differs")
}
pub fn key_s_letter_differs(l: impl std::fmt::Display) -> String {
    format!("key {l}'s letter differs")
}
pub fn two_keys_have_letter(l: impl std::fmt::Display) -> String {
    format!("two keys have letter {l}")
}
pub fn key_s_seats_or_their_paths(p1: impl std::fmt::Display) -> String {
    format!("key {}'s seats or their paths differ", p1)
}
pub const ITS_NUMBER_OF_ROOTS_DIFFERS_FROM: &str = "its number of roots differs from the plan";
pub fn root_s_child_records_differ_from(p1: impl std::fmt::Display) -> String {
    format!("root {}'s child records differ from its planned keys", p1)
}
pub const IT_HAS_A_PHONE_WALLET_AND: &str = "it has a phone wallet, and the plan has none";
pub const THE_PHONE_WALLETS_PARENT_DIFFERS: &str = "the phone wallet's parent differs";
pub const ROOT_1_OFFLINE_COMPUTER_ONLY: &str = "ROOT 1: OFFLINE COMPUTER ONLY";
pub fn hot_seed(p1: impl std::fmt::Display) -> String {
    format!("HOT SEED {}", p1)
}
pub const THE_PHONE_WALLET_SEED: &str = "the phone wallet seed";
pub const YOUR_CREATOR_RECOVERY_PHOTO_IS_VERIFIED: &str = "Your creator recovery photo is verified, so one backup of this wallet is known to work. Do you also want to verify another backup, such as the engraved plate set?";
pub fn holds_another_file(name: impl std::fmt::Display) -> String {
    format!("{name} holds another file")
}
pub const LABEL_OFFER_ACTION: &str = "Add root 1's label plate";
pub const LABEL_ADD_ACTION: &str = "Add the label plate";
pub const LABEL_CANCEL_ACTION: &str = "Cancel";
pub const THE_SET_ID_DIFFERS: &str = "the set id differs";
pub fn card_string_differs(p1: impl std::fmt::Display) -> String {
    format!("card string {} differs", p1)
}
pub const NOT_A_REGULAR_FILE: &str = "not a regular file";
pub const FILE_IS_LARGER_THAN_1_048: &str = "file is larger than 1,048,576 bytes";
pub fn file_is_larger_than_bytes(limit: impl std::fmt::Display) -> String {
    format!("file is larger than {limit} bytes")
}

// Words of refugium-view `create/sitting/offline.rs` (Studio P0, B-18).
pub const RESULT_CHECK_ASK: &str = "The wallet from the offline sitting is here and matches this approval. Compare its result check with the one on the offline sitting's last screen.";
pub const RF_G1: &str = "This Refugium has no approval for this result. Open the file you saved when you approved it (<file name>, or copy it from the computer that approved it), then read the result there.";
pub const RF_G1_NO_FILE: &str = "This Refugium has no approval for this result. Open the file you saved when you approved it (a .refugium file, or copy it from the computer that approved it), then read the result there.";
pub const EXPECTED_THE_COMPLETE_OFFLINE_RESULT_JSON: &str =
    "Expected the complete offline result JSON file.";
pub const RF_G2: &str = "This result comes from an older mr-sitting and carries no backup receipt, so it is not taken. Run the sitting again from the same approval with this version. Destroy every plate and paper of the seeds made in that sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it.";
pub const RF_G3: &str = "This result is for another approval, not the one this Refugium exported.";
pub const RF_G4: &str = "This result does not show every backup checked in the sitting, so it is not taken. Run the sitting again from the same approval. Destroy every plate and paper of the seeds made in that sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it.";
pub const RF_G4U: &str = "This result was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Keep mr-sitting's last screen open, or the recovery sheet, to compare the result check. Update Refugium Wallet, then import the same result file.";
pub const RF_G5: &str = "The sitting skipped backups on mainnet, which mr-sitting never allows: this result is not taken.";
pub const RF_G6: &str = "A different result or wallet is already associated with this approval. Keep the plates of the sitting this Refugium shows; destroy every plate and paper of seeds made in any other sitting of this approval, and its recovery sheet if one was made.";
pub const RF_G7: &str =
    "The returned card, public keys or holder kits differ from the locally reproduced wallet.";
pub const RF_G8: &str = "The local wallet settings changed after approval.";
pub const OP_KIT_NOTES: &str = " Each kit also needs its kit notes: press Print kit notes and put each kit's page in that kit (beside a sealed bag, never inside it) before you hand it over.";
pub const PRINT_KIT_NOTES_REASON: &str = "Import the sitting result first.";
pub const OP_SKIP: &str = "Backups were skipped in the sitting (test network). This wallet is not backed up: send it test coins only.";
pub const OP_SKIP_SEAT: &str = "Backup: skipped (test network)";
pub const AN_INVALID_DATE_2: &str = "an invalid date";
pub const THIS_DRAFT_HOLDS_AN_OFFLINE_APPROVAL: &str = "This draft holds an offline approval, and its sitting may already have made backups, so a changed plan is not exported over it. Undo the change to use that approval again, or set the approval aside first.";
pub const THE_WALLET_SETTINGS_CHANGED_AFTER_THE: &str = "The wallet settings changed after the approval was made. Undo the change to use that approval again, or set the approval aside first; backups already made from it could then not be imported.";
pub const NOTHING_TO_SET_ASIDE: &str = "There is no pending approval to set aside.";
pub fn a_conflicting_file_exists_at(p1: impl std::fmt::Display) -> String {
    format!("A conflicting file exists at {}.", p1)
}
pub fn a_conflicting_file_exists_at_2(p1: impl std::fmt::Display) -> String {
    format!("A conflicting file exists at {}.", p1)
}
pub const CHOOSE_THE_PEOPLE_SEATS_AND_SEED: &str =
    "Choose the people, seats and seed sources first.";
pub const USE_A_PARTICIPANT_NAME_OF_UP: &str =
    "Use a participant name of up to 64 letters, numbers, spaces or ordinary name punctuation.";
pub const THE_EXPORTED_SEATS_DIFFER_AT_THE: &str =
    "The exported seats differ at the approved chain reference. Export the plan again.";
pub const ENTER_A_VALID_BLOCK_HEIGHT_AND: &str =
    "Enter a valid block height and date for this network.";
pub fn this_sitting_is_approved_at_a(p1: impl std::fmt::Display) -> String {
    format!(
        "This sitting is approved at {}. A different chain reference would change its locks, so the approval is kept as it is. To use another one, set the approval aside first; backups already made from it could then not be imported.",
        p1
    )
}
pub fn is_this_a_typing_mistake_you(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "Is this a typing mistake? You typed {}. This computer's node says {}. Blocks come about every 10 minutes, so these two do not fit together. Correct the values, or say they are right and approve them as typed.",
        p1, p2
    )
}
pub fn block_at(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("block {} at {}", p1, p2)
}
pub const THIS_APPROVAL_HAS_NO_READABLE_CHAIN: &str =
    "This approval has no readable chain reference.";
pub fn chain_reference_at_approval_taken_from(at: impl std::fmt::Display) -> String {
    format!("Chain reference at approval: {at}, taken from this computer's synced node.")
}
pub fn chain_reference_at_approval_typed_by(at: impl std::fmt::Display) -> String {
    format!(
        "Chain reference at approval: {at}, typed by you. No synced node on this computer checked it."
    )
}
pub fn chain_reference_at_approval_typed_by_2(
    p1: impl std::fmt::Display,
    at: impl std::fmt::Display,
) -> String {
    format!(
        "Chain reference at approval: {at}, typed by you. This computer's node said {}; you confirmed that your values are no typing mistake.",
        p1
    )
}
pub fn chain_reference_at_approval_typed_by_3(
    p1: impl std::fmt::Display,
    at: impl std::fmt::Display,
) -> String {
    format!(
        "Chain reference at approval: {at}, typed by you. This computer's node said {}, and the two fit together.",
        p1
    )
}
pub const ITS_ABSOLUTE_LOCKS_STAY_THE_SAME: &str = "Its absolute locks stay the same.";
pub fn lock_becomes(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!("lock {}: {} becomes {}.", p1, p2, p3)
}
pub fn its_absolute_locks_were_and_become(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!("Its absolute locks were {} and become {}.", p1, p2)
}
pub const AN_UNREADABLE_REFERENCE: &str = "an unreadable reference";
pub fn this_replaces_the_approval_you_made(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    locks: impl std::fmt::Display,
) -> String {
    format!(
        "This replaces the approval you made earlier. Its chain reference was {}; the new one is {}. {locks} Backups already made from the earlier approval cannot be imported into the new wallet.",
        p1, p2
    )
}
pub const WALLET_SETTINGS_CHANGED_REVIEW_THE_PLAN: &str =
    "Wallet settings changed. Review the plan again.";
pub const THIS_SITTING_HAS_ALREADY_RETURNED_KEYS: &str = "This sitting has already returned keys.";
pub const THE_PUBLIC_KEYS_BELONG_TO_A: &str = "The public keys belong to a different sitting.";
pub const PHONE_SEED_LENGTH_DIFFERS_FROM_APPROVAL: &str =
    "Phone seed length differs from approval.";
pub const THE_PHONE_SIGNING_PATH_DIFFERS_FROM: &str =
    "The phone signing path differs from approval.";
pub const THE_RETURNED_PHONE_WALLET_OR_ITS: &str =
    "The returned phone wallet or its seat differs from approval.";
pub const THE_RETURNED_KEYS_NO_LONGER_FILL: &str =
    "The returned keys no longer fill the approved seats.";
pub fn seats_and_have_the_same_signing(
    first: impl std::fmt::Display,
    seat: impl std::fmt::Display,
) -> String {
    format!("Seats @{first} and @{seat} have the same signing public key.")
}
pub const THE_OFFLINE_WALLET_HAS_NO_CLOSING: &str = "The offline wallet has no closing record.";
pub const INCOMPLETE_ENGRAVING_INVENTORY: &str = "Incomplete engraving inventory.";
pub fn every_backup_of_this_wallet_was(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "Every backup of this wallet was read back in the sitting: {} backups in {} kits.",
        p1, p2
    )
}
pub fn backups_in_kits_were_made_in(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
) -> String {
    format!(
        "{} backups in {} kits were made in the sitting. Every one was read back except these printed public items, whose read-back was skipped: {}.",
        p1, p2, p3
    )
}
pub fn seeds_also_need_their_passphrases_which(p1: impl std::fmt::Display) -> String {
    format!(
        " Seeds {} also need their passphrases, which no backup holds.",
        p1
    )
}
pub fn seed_2(letter: impl std::fmt::Display) -> String {
    format!("Seed {letter}")
}

// Words of refugium-view `create/start.rs` (Studio P0, B-18).
pub fn no_refuge_is_called(name: impl std::fmt::Display) -> String {
    format!("No refuge is called {name}.")
}
pub const REFUGES_IN_THIS_REFUGIUM: &str = "Refuges in this Refugium";

// Words of refugium-view `create/summary.rs` (Studio P0, B-18).
pub const W_1_KIT: &str = "1 kit";

// Words of refugium-view `create/texts.rs` (Studio P0, B-18).
pub const W_8_3_PAGE_TITLES_0: &str = "§8.3 PAGE_TITLES[0]";
pub const W_8_3_PAGE_TITLES_1: &str = "§8.3 PAGE_TITLES[1]";
pub const W_8_3_PAGE_TITLES_2: &str = "§8.3 PAGE_TITLES[2]";
pub const W_8_3_PAGE_TITLES_3: &str = "§8.3 PAGE_TITLES[3]";
pub const W_8_3_PAGE_TITLES_4: &str = "§8.3 PAGE_TITLES[4]";
pub const W_8_3_PAGE_INTROS_0: &str = "§8.3 PAGE_INTROS[0]";
pub const W_8_3_PAGE_INTROS_1: &str = "§8.3 PAGE_INTROS[1]";
pub const W_8_3_PAGE_INTROS_2: &str = "§8.3 PAGE_INTROS[2]";
pub const W_8_3_PAGE_INTROS_3: &str = "§8.3 PAGE_INTROS[3]";
pub const W_8_3_PAGE_INTROS_4: &str = "§8.3 PAGE_INTROS[4]";
pub const W_8_3_KICKER: &str = "§8.3 KICKER";
pub const W_8_3_KICKER_SPOKEN: &str = "§8.3 KICKER_SPOKEN";
pub const W_8_3_PICK_SHAPE_FIRST: &str = "§8.3 PICK_SHAPE_FIRST";
pub const W_8_3_CARD_TITLES_0: &str = "§8.3 CARD_TITLES[0]";
pub const W_8_3_CARD_TITLES_1: &str = "§8.3 CARD_TITLES[1]";
pub const W_8_3_CARD_TITLES_2: &str = "§8.3 CARD_TITLES[2]";
pub const W_8_3_CARD_BLURBS_0: &str = "§8.3 CARD_BLURBS[0]";
pub const W_8_3_CARD_BLURBS_1: &str = "§8.3 CARD_BLURBS[1]";
pub const W_8_3_CARD_BLURBS_2: &str = "§8.3 CARD_BLURBS[2]";
pub const W_8_3_CARD_LINES_0_0: &str = "§8.3 CARD_LINES[0][0]";
pub const W_8_3_CARD_LINES_0_1: &str = "§8.3 CARD_LINES[0][1]";
pub const W_8_3_CARD_LINES_1_0: &str = "§8.3 CARD_LINES[1][0]";
pub const W_8_3_CARD_LINES_1_1: &str = "§8.3 CARD_LINES[1][1]";
pub const W_8_3_CARD_LINES_2_0: &str = "§8.3 CARD_LINES[2][0]";
pub const W_8_3_CARD_LINES_2_1: &str = "§8.3 CARD_LINES[2][1]";
pub const W_8_3_CARD_LINES_2_2: &str = "§8.3 CARD_LINES[2][2]";
pub const W_8_3_TAPROOT_SUFFIX: &str = "§8.3 TAPROOT_SUFFIX";
pub const W_8_3_HEIR1_NOTE: &str = "§8.3 HEIR1_NOTE";
pub const W_8_3_GLANCE_TITLE: &str = "§8.3 GLANCE_TITLE";
pub const W_8_3_GLANCE_HEADERS_0: &str = "§8.3 GLANCE_HEADERS[0]";
pub const W_8_3_GLANCE_HEADERS_1: &str = "§8.3 GLANCE_HEADERS[1]";
pub const W_8_3_GLANCE_HEADERS_2: &str = "§8.3 GLANCE_HEADERS[2]";
pub const W_8_3_GLANCE_HEADERS_3: &str = "§8.3 GLANCE_HEADERS[3]";
pub const W_8_3_NOT_CHOSEN: &str = "§8.3 NOT_CHOSEN";
pub const W_8_3_NOBODY_YET: &str = "§8.3 NOBODY_YET";
pub const W_8_3_GLANCE_GUIDED: &str = "§8.3 GLANCE_GUIDED";
pub const W_8_3_GLANCE_ADVANCED: &str = "§8.3 GLANCE_ADVANCED";
pub const W_8_3_COPY_LABEL: &str = "§8.3 COPY_LABEL";
pub const W_8_3_COPY_SPOKEN: &str = "§8.3 COPY_SPOKEN";
pub const W_8_3_PEOPLE_INSTRUCTION: &str = "§8.3 PEOPLE_INSTRUCTION";
pub const W_8_3_ROW_COSIGNER_DISABLED: &str = "§8.3 ROW_COSIGNER_DISABLED";
pub const W_8_3_LETTER_IN_OTHER_SET: &str = "§8.3 LETTER_IN_OTHER_SET";
pub const W_8_3_SET_LABEL_ROLE: &str = "§8.3 SET_LABEL_ROLE";
pub const W_8_3_SEEDS_ITEM_ROLE: &str = "§8.3 SEEDS_ITEM_ROLE";
pub const W_8_3_LETTER_ITEM_ROLE: &str = "§8.3 LETTER_ITEM_ROLE";
pub const W_8_3_LETTER_HELP: &str = "§8.3 LETTER_HELP";
pub const W_8_3_SHOW_LETTER_TABLE: &str = "§8.3 SHOW_LETTER_TABLE";
pub const W_8_3_HIDE_LETTER_TABLE: &str = "§8.3 HIDE_LETTER_TABLE";
pub const W_8_3_ROLE_LABEL: &str = "§8.3 ROLE_LABEL";
pub const W_8_3_NAME_LABEL: &str = "§8.3 NAME_LABEL";
pub const W_8_3_SEEDS_LABEL: &str = "§8.3 SEEDS_LABEL";
pub const W_8_3_HEIR_MODE_LABEL: &str = "§8.3 HEIR_MODE_LABEL";
pub const W_8_3_SEALED_LINE: &str = "§8.3 SEALED_LINE";
pub const W_8_3_OPEN_LINE: &str = "§8.3 OPEN_LINE";
pub const W_8_3_EXECUTOR_LINE: &str = "§8.3 EXECUTOR_LINE";
pub const W_8_3_REMOVE_SPOKEN: &str = "§8.3 REMOVE_SPOKEN";
pub const W_8_3_ADD_PARTICIPANT: &str = "§8.3 ADD_PARTICIPANT";
pub const W_8_3_NEW_PARTICIPANT: &str = "§8.3 NEW_PARTICIPANT";
pub const W_8_3_SEATS_INSTRUCTION: &str = "§8.3 SEATS_INSTRUCTION";
pub const W_8_3_NO_TICKED_LETTER: &str = "§8.3 NO_TICKED_LETTER";
pub const W_8_3_SEED_PILL: &str = "§8.3 SEED_PILL";
pub const W_8_3_SEED_PILL_SPOKEN: &str = "§8.3 SEED_PILL_SPOKEN";
pub const W_8_3_GUIDED_LETTER_REASON: &str = "§8.3 GUIDED_LETTER_REASON";
pub const W_8_3_ADD_PARTICIPANT_FIRST: &str = "§8.3 ADD_PARTICIPANT_FIRST";
pub const W_8_3_PICK_ROLE: &str = "§8.3 PICK_ROLE";
pub const W_8_3_MAKE_CREATOR: &str = "§8.3 MAKE_CREATOR";
pub const W_8_3_ONLY_ONE_CREATOR: &str = "§8.3 ONLY_ONE_CREATOR";
pub const W_8_3_TICK_SEEDS: &str = "§8.3 TICK_SEEDS";
pub const W_8_3_CHOOSE_SEED: &str = "§8.3 CHOOSE_SEED";
pub const W_8_3_LETTER_FILLS_NO_SEAT: &str = "§8.3 LETTER_FILLS_NO_SEAT";
pub const W_8_3_HEIR_ANY_TIME: &str = "§8.3 HEIR_ANY_TIME";
pub const W_8_3_CLEARED_STEP1: &str = "§8.3 CLEARED_STEP1";
pub const W_8_3_CLEARED_SEATS: &str = "§8.3 CLEARED_SEATS";
pub const W_8_3_KEY_RECORD_TEXT: &str = "§8.3 KEY_RECORD_TEXT";
pub const W_8_3_KEY_RECORD_LABEL: &str = "§8.3 KEY_RECORD_LABEL";
pub const W_8_3_KEY_RECORD_SPOKEN: &str = "§8.3 KEY_RECORD_SPOKEN";
pub const W_8_3_PATH_LABEL: &str = "§8.3 PATH_LABEL";
pub const W_8_3_SEAT_BLOCK_LINE: &str = "§8.3 SEAT_BLOCK_LINE";
pub const W_8_3_OTHER_CARDS_TITLE: &str = "§8.3 OTHER_CARDS_TITLE";
pub const W_8_3_OTHER_CARDS_TEXT: &str = "§8.3 OTHER_CARDS_TEXT";
pub const W_8_3_SIBLING_TICK: &str = "§8.3 SIBLING_TICK";
pub const W_8_3_RF_S4_OTHER_CARDS: &str = "§8.3 RF_S4_OTHER_CARDS";
pub const MR1_CARD_THIS_REFUGIUM_PLATES_STRINGS: &str = "MR1_CARD: this Refugium plate's strings, as Refugium plate shows them (a plate of several strings in one pair of quotes).";
pub const NEW_CARD_A_NEWER_REFUGIUM_PLATE: &str =
    "NEW_CARD: a newer Refugium plate of this Refugium, once one reaches a holder.";
pub const SEEDS_SEEDS_YOU_HOLD_THEIR_SEED: &str = "SEEDS, SEEDS_YOU_HOLD, THEIR_SEED, THEIR_OWN_SEED, THEIR_SEEDS: the seed words (or ms1 \
         plates) of whoever runs the command, typed only on their own offline computer, never on \
         this one.";
pub const THEIR_KIT_PLATES_THEIR_KIT_MK1: &str = "THEIR_KIT_PLATES, THEIR_KIT_MK1_PLATES: the mk1 plates in their kit (its notes list \
         them), or, before those plates are made, the key records of those seats, one quoted \
         value each.";
pub const EXECUTOR_KIT_PLATES_EXECUTOR_KIT_SEAT: &str = "EXECUTOR_KIT_PLATES, EXECUTOR_KIT_SEAT_CHECKS: the same, from the executor's kit, which \
         keeps them for the heir.";
pub const KEY_1_KEY_2_EACH_SEATS: &str = "KEY_1, KEY_2 …: each seat's key record or mk1 plate, in seat order, one quoted value \
         each.";
pub const THEIR_KIT_SEAT_CHECKS_THE_SEAT: &str = "THEIR_KIT_SEAT_CHECKS: the `--seat-check` values their kit notes give, each with its \
         flag.";
pub const THEIR_KIT_SEAT_LINES_THE_LINES: &str = "THEIR_KIT_SEAT_LINES: the lines of their kit notes that begin `seat key:`, or a file \
         that holds just those lines.";
pub const XPUB_FP_PATH_THE_EXTENDED_PUBLIC: &str = "XPUB, FP, PATH: the extended public key, master fingerprint and path of a seat's key \
         record, as mr's line around them says.";
pub const LANGUAGE_THE_WORD_LIST_A_KITS: &str =
    "LANGUAGE: the word list a kit's notes give for that plate's letter.";
pub const HEIGHT_TIME_THE_CHAIN_TIPS_HEIGHT: &str =
    "HEIGHT, TIME: the chain tip's height and time when the command is run.";
pub const LEAD_HOW_FAR_FROM_THE_TIP: &str = "LEAD: how far from the tip every lock must be when you receive, as `mr current` takes \
         it (for example 2y or 30d).";
pub const W_4_1_1_SHOW_DETAILS: &str = "§4.1.1 SHOW_DETAILS";
pub const W_4_1_1_HIDE_DETAILS: &str = "§4.1.1 HIDE_DETAILS";
pub const W_8_3_STEP1_DETAILS_LINE: &str = "§8.3 STEP1_DETAILS_LINE";
pub const W_8_3_HEIR1_WAIT_SENTENCE: &str = "§8.3 HEIR1_WAIT_SENTENCE";
pub const W_8_3_PATH_SEE_DETAILS: &str = "§8.3 PATH_SEE_DETAILS";
pub const W_8_3_SUMMARY_TITLE: &str = "§8.3 SUMMARY_TITLE";
pub const W_8_3_SUMMARY_HEADERS_0: &str = "§8.3 SUMMARY_HEADERS[0]";
pub const W_8_3_SUMMARY_HEADERS_1: &str = "§8.3 SUMMARY_HEADERS[1]";
pub const W_8_3_SUMMARY_HEADERS_2: &str = "§8.3 SUMMARY_HEADERS[2]";
pub const W_8_3_SUMMARY_HEADERS_3: &str = "§8.3 SUMMARY_HEADERS[3]";
pub const W_8_3_KEY_NOT_YET: &str = "§8.3 KEY_NOT_YET";
pub const W_8_3_KEY_MK1: &str = "§8.3 KEY_MK1";
pub const W_8_3_KEY_ENTERED: &str = "§8.3 KEY_ENTERED";
pub const W_8_3_HEIR_SEALED: &str = "§8.3 HEIR_SEALED";
pub const W_8_3_HEIR_OPEN: &str = "§8.3 HEIR_OPEN";
pub const W_8_3_HEIR_EXECUTOR: &str = "§8.3 HEIR_EXECUTOR";
pub const W_8_3_HEIR_NO_MODE: &str = "§8.3 HEIR_NO_MODE";
pub const W_8_3_SUMMARY_COPY_SPOKEN: &str = "§8.3 SUMMARY_COPY_SPOKEN";
pub const W_8_3_MINT_REFUSED: &str = "§8.3 MINT_REFUSED";
pub const W_8_3_LEAD_WRONG_PATH: &str = "§8.3 LEAD_WRONG_PATH";
pub const W_8_3_LEAD_ONE_SEED_TWO: &str = "§8.3 LEAD_ONE_SEED_TWO_LETTERS";
pub const W_8_3_LEAD_TWO_SEEDS_ONE: &str = "§8.3 LEAD_TWO_SEEDS_ONE_LETTER";
pub const W_8_3_LEAD_SAME_SEED: &str = "§8.3 LEAD_SAME_SEED";
pub const W_8_3_LEAD_UNUSED_LETTER: &str = "§8.3 LEAD_UNUSED_LETTER";
pub const W_8_3_CORRECT_AT_STEP: &str = "§8.3 CORRECT_AT_STEP";
pub const W_8_3_MINTED_HEADLINE: &str = "§8.3 MINTED_HEADLINE";
pub const W_8_3_SET_LINE: &str = "§8.3 SET_LINE";
pub const W_8_3_WHO_CAN_SPEND: &str = "§8.3 WHO_CAN_SPEND";
pub const W_8_3_TODO_TITLE: &str = "§8.3 TODO_TITLE";
pub const W_8_3_TODO_SAVE: &str = "§8.3 TODO_SAVE";
pub const W_8_3_TODO_SEAT: &str = "§8.3 TODO_SEAT";
pub const W_8_3_TODO_SPOKEN: &str = "§8.3 TODO_SPOKEN";
pub const W_8_3_KEEP_COPY_TITLE: &str = "§8.3 KEEP_COPY_TITLE";
pub const W_8_3_KEEP_COPY_TEXT: &str = "§8.3 KEEP_COPY_TEXT";
pub const W_8_3_SAVED_TO: &str = "§8.3 SAVED_TO";
pub const W_8_3_SAVE_DEFAULT_NAME: &str = "§8.3 SAVE_DEFAULT_NAME";
pub const W_8_3_PLACEHOLDER_INTRO: &str = "§8.3 PLACEHOLDER_INTRO";
pub const W_8_3_PLACEHOLDER_LINES_0: &str = "§8.3 PLACEHOLDER_LINES[0]";
pub const W_8_3_PLACEHOLDER_LINES_1: &str = "§8.3 PLACEHOLDER_LINES[1]";
pub const W_8_3_PLACEHOLDER_LINES_2: &str = "§8.3 PLACEHOLDER_LINES[2]";
pub const W_8_3_PLACEHOLDER_LINES_3: &str = "§8.3 PLACEHOLDER_LINES[3]";
pub const W_8_3_PLACEHOLDER_LINES_4: &str = "§8.3 PLACEHOLDER_LINES[4]";
pub const W_8_3_PLACEHOLDER_LINES_5: &str = "§8.3 PLACEHOLDER_LINES[5]";
pub const W_8_3_PLACEHOLDER_LINES_6: &str = "§8.3 PLACEHOLDER_LINES[6]";
pub const W_8_3_PLACEHOLDER_LINES_7: &str = "§8.3 PLACEHOLDER_LINES[7]";
pub const W_8_3_PLACEHOLDER_LINES_8: &str = "§8.3 PLACEHOLDER_LINES[8]";
pub const W_8_3_PLACEHOLDER_LINES_9: &str = "§8.3 PLACEHOLDER_LINES[9]";
pub const W_8_3_PLACEHOLDER_LINES_10: &str = "§8.3 PLACEHOLDER_LINES[10]";
pub const W_8_3_PLACEHOLDER_LINES_11: &str = "§8.3 PLACEHOLDER_LINES[11]";
pub const W_8_3_PLATES_TO_ENGRAVE: &str = "§8.3 PLATES_TO_ENGRAVE";
pub const W_8_3_KIT_TITLE: &str = "§8.3 KIT_TITLE";
pub const W_8_3_KIT_PLAIN_TITLE: &str = "§8.3 KIT_PLAIN_TITLE";
pub const W_8_3_KIT_ROLE_LINE: &str = "§8.3 KIT_ROLE_LINE";
pub const W_8_3_SEALED_TAG: &str = "§8.3 SEALED_TAG";
pub const W_8_3_NO_CARD_LINE: &str = "§8.3 NO_CARD_LINE";
pub const W_8_3_NO_CARD_LINE_EXECUTOR: &str = "§8.3 NO_CARD_LINE_EXECUTOR_KIT";
pub const W_8_3_SHOW_KIT_NOTES: &str = "§8.3 SHOW_KIT_NOTES";
pub const W_8_3_HIDE_KIT_NOTES: &str = "§8.3 HIDE_KIT_NOTES";
pub const W_8_3_CHECKLIST_SENTENCE: &str = "§8.3 CHECKLIST_SENTENCE";
pub const W_8_3_SHOW_CHECKLIST: &str = "§8.3 SHOW_CHECKLIST";
pub const W_8_3_HIDE_CHECKLIST: &str = "§8.3 HIDE_CHECKLIST";
pub const W_8_3_SHOW_OTHER_LINES: &str = "§8.3 SHOW_OTHER_LINES";
pub const W_8_3_HIDE_OTHER_LINES: &str = "§8.3 HIDE_OTHER_LINES";
pub const W_8_3_TILE_KINDS_0: &str = "§8.3 TILE_KINDS[0]";
pub const W_8_3_TILE_KINDS_1: &str = "§8.3 TILE_KINDS[1]";
pub const W_8_3_TILE_KINDS_2: &str = "§8.3 TILE_KINDS[2]";
pub const W_8_3_CARD_MARK: &str = "§8.3 CARD_MARK";
pub const GROWN_FROM_ROOT_1_THE_CREATORS: &str = "Grown from root 1, the Creator's root: whoever holds root 1's plate can make this seed again and sign as <row title>. A co-signer's seed is usually drawn.";
pub const L_FIRST_WORD_TO_LAST_WORD: &str = "<L>: <first word> to <last word>";
pub const NOT_KNOWN_YET_IF_THIS_SEEDS: &str = "Not known yet: if this seed's first word is in <list>, the sitting stops before any draw and this plan is made again with that letter.";
pub const LETTER_MOVED_FROM_L_TO_M: &str =
    "Letter moved from <L> to <M>: <L> is <brought seed title>'s letter, from its first word.";
pub const L_IS_ALREADY_OTHER_SEED_TITLE: &str = "<L> is already <other seed title>'s letter, from its first word, and two seeds of one Refugium cannot share a letter: the sitting would stop before any draw. If this seed's first word is in block <L> too, make one of the two seeds another way.";
pub const ROOT_1_CREATORS_ROW_TITLE_CREATOR: &str =
    "Root 1 (<Creator's row title>, Creator) grows the seeds with letters <letters>.";
pub const BLANK_PLATES_FOR_THE_SITTING_N: &str = "Blank plates for the sitting: <n> (<parts>).";
pub const HOLDER_BRINGS_THIS_PHONE_WALLETS_SEED: &str = "<holder> brings this phone wallet's seed to the sitting: the 12 or 24 words of a BIP-85 child of <parent title>, index 0 to 15. The sitting finds its index and records it on the card, with no passphrase of its own.";
pub const WATCHING_THE_PHONE_WALLET_ITS_FIRST: &str =
    "Watching the phone wallet: its first address matches <account>.";
pub const THE_SITTING_MADE_NO_PHONE_WALLET: &str = "The sitting made no phone wallet: every BIP-85 child of seed <L> that this card could use is taken. Make the card without one; a phone wallet can be added later, on a new card.";
pub const THE_SITTING_MADE_NO_PHONE_WALLET_2: &str = "The sitting made no phone wallet: seed <L> had made one for another card before, or the words typed there were not a BIP-85 child of seed <L> at index 0 to 15 with a letter free on this card, or none were typed. Make the card without one; a phone wallet can be added later, on a new card.";

// Words of refugium-view `create/walk.rs` (Studio P0, B-18).
pub fn only_the_first_address_is_shown(name: impl std::fmt::Display) -> String {
    format!(
        "Only the first address is shown: no signing device is registered for {name} yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices."
    )
}
pub const THIS_REFUGE: &str = "this refuge";
pub const CONNECT_YOUR_NODE: &str = "Connect your node";
pub const PRESS_WATCH_TO_READ: &str =
    "Press Watch this Refugium to read its payments. The devices are set up after that.";
pub const TO_SPEND_LOAD_EACH_SEED_INTO: &str = "Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. To spend, load each seed into a signing device and register this Refugium on it. Do it now or at your leisure: until the registered devices can spend from a refuge, Receive shows only that refuge's first address.";
pub fn backups_were_skipped_in_the_sitting(rest: impl std::fmt::Display) -> String {
    format!(
        "Backups were skipped in the sitting (test network): the only copy of each seed is the words written down there. {rest}"
    )
}
pub fn your_seeds_are_on_the_backups(rest: impl std::fmt::Display) -> String {
    format!("Your seeds are on the backups made in the sitting. {rest}")
}
pub fn seed_on_a_device_registered_for(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    l: impl std::fmt::Display,
) -> String {
    format!("Seed {l}, {}: on a device, registered for {}", p1, p2)
}
pub const REGISTER_ANOTHER_REFUGE: &str = "Register another refuge";
pub fn seed_loaded_in_the_sitting(p1: impl std::fmt::Display, l: impl std::fmt::Display) -> String {
    format!("Seed {l}, {}: loaded in the sitting", p1)
}
pub fn seed_loads_from_seed_s_backup(
    p1: impl std::fmt::Display,
    l: impl std::fmt::Display,
) -> String {
    format!("Seed {l}, {}: loads from seed {l}'s backup page", p1)
}
pub fn seed_typed_in_at_the_sitting(
    p1: impl std::fmt::Display,
    l: impl std::fmt::Display,
) -> String {
    format!(
        "Seed {l}, {}: typed in at the sitting. If its own device still holds it, choose Register.",
        p1
    )
}
pub fn seed_not_on_a_device_yet(p1: impl std::fmt::Display, l: impl std::fmt::Display) -> String {
    format!("Seed {l}, {}: not on a device yet", p1)
}
pub fn load_seed_into_s_signing_device(
    l: impl std::fmt::Display,
    person: impl std::fmt::Display,
) -> String {
    format!(
        "Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. Load seed {l} into {person}'s signing device from the words written down at the sitting (shown once there, never checked). If seed {l} has a passphrase, set it on the device too. Type the words only on the device."
    )
}
pub fn load_seed_into_s_signing_device_2(
    l: impl std::fmt::Display,
    person: impl std::fmt::Display,
    label: impl std::fmt::Display,
) -> String {
    format!(
        "Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. Load seed {l} into {person}'s signing device from its backup {label}. On the device, choose to restore an existing seed and type the words from the backup, in order, never its ms1 string; if the backup holds only its ms1 string, decode it to words on the offline computer first, as its kit note says. If seed {l} has a passphrase, set it on the device too. Type the words only on the device, never on this computer or a phone. This also tests the backup."
    )
}
pub fn on_the_device_show_its_master(fp: impl std::fmt::Display) -> String {
    format!("On the device, show its master key fingerprint. Does it show {fp}?")
}
pub fn register_on_the_device_save_the(name: impl std::fmt::Display) -> String {
    format!(
        "Register {name} on the device: save the registration file to its card, or show it as a QR code, and accept it on the device."
    )
}
pub fn on_the_device_show_the_first(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "On the device, show the first address of {} (index 0). Does it show this one? {}",
        p1, p2
    )
}
pub fn scan_the_compactseedqr_on_seed_s(l: impl std::fmt::Display) -> String {
    format!(
        "Use a new or empty device, and no other unless its own seed is backed up. Scan the CompactSeedQR on seed {l}'s backup page with the signing device, or type its 24 words."
    )
}
pub fn type_the_24_words_from_seed(l: impl std::fmt::Display) -> String {
    format!(
        "Use a new or empty device, and no other unless its own seed is backed up. Type the 24 words from seed {l}'s backup page into the signing device."
    )
}
pub fn on_the_offline_computer_regrow_seed(
    l: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!(
        "On the offline computer, regrow seed {l} from root {n}'s backup with this command. Load it on a new or empty device, and on no other unless its own seed is backed up."
    )
}
pub fn register_on_the_device_open_its(name: impl std::fmt::Display) -> String {
    format!("Register {name} on the device: open its registration file or QR code, and accept it.")
}
pub const DO_NOT_SEND_COINS_HERE_UNTIL: &str =
    "Do not send coins here until a kit page is made and checked.";
pub const NO_SIGNING_DEVICE_HAS_CONFIRMED_THIS: &str =
    "No signing device has confirmed this address yet. Check it on one before sending much.";
pub fn the_device_holds_another_seed_or(letter: impl std::fmt::Display) -> String {
    format!(
        "The device holds another seed or passphrase. If seed {letter} has a passphrase, type it on the device and look again. If not, load seed {letter} on a new or empty device. Do not wipe this one unless its own seed is backed up."
    )
}
pub fn the_device_holds_another_seed_or_2(letter: impl std::fmt::Display) -> String {
    format!(
        "The device holds another seed or passphrase. Load seed {letter} on a new or empty device. Do not wipe this one unless its own seed is backed up."
    )
}
pub fn this_devices_address_for_differs_so(
    name: impl std::fmt::Display,
    net: impl std::fmt::Display,
) -> String {
    format!(
        "This device's address for {name} differs, so it does not count toward spending. Its fingerprint matched. On the device, pick the registration of {name} made just now (not an older one, and on {net}), show its first address again and compare; if it still differs, register again. Send nothing to {name} until this device shows the same address."
    )
}
pub const IF_THIS_DEVICE_HELD_THIS_SEED: &str = " If this device held this seed before the sitting, the words typed in the sitting may differ from it: load the sitting's backup on a new or empty device, and not on this one unless its own seed is backed up.";
pub fn seed_3(p1: impl std::fmt::Display, l: impl std::fmt::Display) -> String {
    format!("seed {l} ({})", p1)
}
pub fn seed_s_device_is_registered_for(
    letter: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!("Seed {letter}'s device is registered for {name}.")
}
pub fn the_registered_devices_can_now_spend(
    head: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!("{head} The registered devices can now spend from {name}: Receive shows new addresses.")
}
pub fn the_registered_devices_can_spend_from(
    head: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{head} The registered devices can spend from {name} only after its time lock: Receive shows new addresses."
    )
}
pub fn to_spend_sooner_also_register(p1: impl std::fmt::Display) -> String {
    format!(" To spend sooner, also register {}.", p1)
}
pub fn every_way_to_spend_from_also(
    head: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{head} Every way to spend from {name} also needs the phone wallet's key, which Refugium Wallet cannot check as a signing device: send only to the first address Receive shows."
    )
}
pub fn not_enough_to_spend_from_yet(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "{head} Not enough to spend from {name} yet: also register {}.",
        p1
    )
}
pub fn moved_to_new_addresses_a_new(name: impl std::fmt::Display) -> String {
    format!(
        "{name} moved to new addresses (a new lock period). Register its new spending rules on your devices and match its new first address; until then only its new first address is shown."
    )
}
pub fn moved_press_back_to_register(name: impl std::fmt::Display) -> String {
    format!(
        "{name} moved to new addresses (a new lock period). Press Back and register {name} on this device again, with the registration file that page gives now. After that its new first address shows here."
    )
}
pub fn only_the_first_address_is_shown_2(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "Only the first address is shown: the devices registered for {name} so far ({}) cannot spend from it on their own. Also register {}.",
        p1, p2
    )
}
pub const BACKUPS_WERE_SKIPPED_IN_THE_SITTING: &str =
    "Backups were skipped in the sitting (test network).";
pub fn only_the_first_address_is_shown_3(name: impl std::fmt::Display) -> String {
    format!(
        "Only the first address is shown: every way to spend from {name} needs the phone wallet's key, and Refugium Wallet cannot check a phone wallet as a signing device for {name}. Send only to this first address."
    )
}
pub const TYPE_THE_PHONE_WALLETS_WORDS_WRITTEN: &str = "Type the phone wallet's words written down at the sitting into your phone wallet app, as a restored wallet.";
pub fn type_the_words_from_the_backup(label: impl std::fmt::Display) -> String {
    format!(
        "Type the words from the backup titled {label} into your phone wallet app, as a restored wallet."
    )
}
pub const PHONE_WALLET_2: &str = "Phone wallet";
pub fn which_of_these_does_the_app(first: impl std::fmt::Display) -> String {
    format!("{first} Which of these does the app show as its first receive address?")
}
pub fn this_devices_fingerprint_matched_so_its(name: impl std::fmt::Display) -> String {
    format!(
        " This device's fingerprint matched. If it says the policy is too large or not supported, this device type cannot hold {name}: register {name} on another type of device."
    )
}
pub const TEST_RECEIVE_AND_SPEND: &str = "Test receive and spend";
pub const AVAILABLE_ONCE_THE_REGISTERED_DEVICES_CAN: &str =
    "Available once the registered devices can spend from a refuge. Register them first.";
pub const CONNECT_A_NODE_FIRST: &str = "Connect a node first.";
pub fn send_a_small_amount_to_s(p1: impl std::fmt::Display) -> String {
    format!(
        "Send a small amount to {}'s first address from another wallet, then spend it back with your signing devices: that checks the whole way before a real deposit.",
        p1
    )
}
pub fn on_get_test_coins_from_a(p1: impl std::fmt::Display) -> String {
    format!(" On {}, get test coins from a faucet.", p1)
}

// Words of refugium-view `create/walk_address.rs` (Studio P0, B-18).
pub const CONNECT_TO_YOUR_NODE_TO_SEE: &str = "Connect to your node to see this address.";
pub const READING_THIS_ADDRESS_FROM_YOUR_NODE: &str = "Reading this address from your node.";
pub const SHOW_THE_FIRST_ADDRESS: &str = "Show the first address";

// Words of refugium-view `create/walk_registration.rs` (Studio P0, B-18).
pub const THE_TIP_IS_OUT_OF_RANGE_2: &str = "the tip is out of range";
pub const THE_TIP_IS_OUT_OF_RANGE_3: &str = "the tip is out of range";
pub const MR_REFUSED: &str = "mr refused";
pub const MR_DID_NOT_FINISH: &str = "mr did not finish";

// Words of refugium-view `create/walk_ui.rs` (Studio P0, B-18).
pub const SIGNING_DEVICES: &str = "Signing devices";
pub const SIGNING_DEVICES_2: &str = "Signing devices";
pub const NONE_OF_THESE: &str = "None of these";
pub const FINISH: &str = "Finish";

// The message of an `unreachable!` of refugium-view `create/preset_set.rs` (B-18).
#[track_caller]
pub fn only_named_preset_cards_have_signers() -> ! {
    unreachable!("only named preset cards have signers")
}

pub fn heir_date_far(when: impl std::fmt::Display) -> String {
    format!(
        "The heir's date is far away: {when}. Until then that heir cannot move the coins, even if Bitcoin by then needs a new kind of address."
    )
}
pub fn heir_date_nearer(when: impl std::fmt::Display) -> String {
    format!(
        "A nearer date is {when}. Then open the wallet once a year and choose Move forward: it moves the coins and sets the heir's date about a year later, with the same keys and backups. Each move costs a network fee. If you stop, the heir can spend each coin from that coin's own date. Coins received later can have an earlier date than coins you moved: Receive shows it."
    )
}
pub fn path_date_far(j: impl std::fmt::Display, phrase: impl std::fmt::Display) -> String {
    format!(
        "Spending path {j} opens far away: {phrase}. Until then nobody can use it to move the coins, even if Bitcoin by then needs a new kind of address."
    )
}
pub fn path_date_nearer(phrase: impl std::fmt::Display) -> String {
    format!(
        "You can choose a nearer one: {phrase}. Then open the wallet once a year and choose Move forward: it moves the coins and sets this date about a year later, with the same keys and backups. Each move costs a network fee. If you stop, the path opens for each coin at that coin's own date. Coins received later can have an earlier date than coins you moved: Receive shows it."
    )
}
/// Long-date reminder after Warning G.
pub const LOCKED_FAR: &str = " That holds even if Bitcoin by then needs a new kind of address.";
/// Warning F: the refuge's two people are both needed, always.
pub fn every_way_to_spend_needs_both(
    a: impl std::fmt::Display,
    b: impl std::fmt::Display,
) -> String {
    format!(
        "Every way to spend from this refuge needs both {a} and {b}. If one of them dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Decaying multisig avoids this: once the coins have waited, one of the two can spend alone, whichever it is."
    )
}
/// Warning F: one person is needed, always.
pub fn every_way_to_spend_needs_one(name: impl std::fmt::Display) -> String {
    format!(
        "Every way to spend from this refuge needs {name}. If {name} dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Ask for fewer signatures, choose Decaying multisig, or add an heir."
    )
}
/// Warning F in every other case: all of `names` are needed, always.
pub fn every_way_to_spend_needs(names: impl std::fmt::Display) -> String {
    format!(
        "Every way to spend from this refuge needs {names}. If one of them dies, disappears or refuses, and nobody has a plate of that person's seed, its coins can never be moved. Ask for fewer signatures, choose Decaying multisig, or add an heir."
    )
}
/// Warning F's tick.
pub fn i_understand_these_coins_need(names: impl std::fmt::Display) -> String {
    format!("I understand that these coins need {names}.")
}
/// Why Continue waits for Warning F's tick.
pub fn read_the_warning_and_tick(
    refuge: impl std::fmt::Display,
    tick: impl std::fmt::Display,
) -> String {
    format!("Read the warning of {refuge} and tick \"{tick}\"")
}
pub fn heir_from(when: impl std::fmt::Display) -> String {
    format!("Heir from {when}")
}
pub fn use_block(n: impl std::fmt::Display) -> String {
    format!("Use block {n}")
}
pub fn keep_block(n: impl std::fmt::Display) -> String {
    format!("Keep block {n}")
}
pub fn use_date(v: impl std::fmt::Display) -> String {
    format!("Use {v}")
}
pub fn keep_date(v: impl std::fmt::Display) -> String {
    format!("Keep {v}")
}
pub fn use_blocks(n: impl std::fmt::Display) -> String {
    format!("Use {n} blocks")
}
pub fn keep_blocks(n: impl std::fmt::Display) -> String {
    format!("Keep {n} blocks")
}

/// OP-RCV-NONE for another wallet than the walk's, with a device counted for an earlier one.
pub fn only_the_first_address_earlier_wallet(name: impl std::fmt::Display) -> String {
    format!(
        "Only the first address is shown: the signing devices registered so far were checked with an earlier wallet of {name}, not with the one it uses now. Register them again under Signing devices."
    )
}

/// T-RS-14.
pub fn only_the_first_address_other_wallet(
    name: impl std::fmt::Display,
    w: impl std::fmt::Display,
    e: impl std::fmt::Display,
) -> String {
    format!(
        "Only the first address is shown: your signing devices were checked with {w} of {name}, not with {e}. Save the policy on this screen, load it on the devices that can spend from this wallet, and compare this address with the one they show."
    )
}

/// T-RS-15.
pub const COMPARED_ON_THE_DEVICES: &str =
    "I compared this address on those devices, and it is the same.";

/// T-LW-20.
pub const LW_20: &str = "Nobody can spend from this refuge at first, not even you. The first who can: {firsts}. Until then the coins stay where they are, and nobody can make that sooner. To be able to spend at any time, add a spending path with no wait and no Not before.";

/// T-LW-21.
pub const LW_21: &str = "I understand: at first nobody can spend from this refuge, not even I.";

/// T-LW-22.
pub const LW_22: &str = "Tick on {refuge}'s card that at first nobody can spend from it.";

/// T-LW-23.
pub const LW_23: &str = "{name} can spend from {refuge} alone once their spending path opens, even while you live. You can keep that from happening only if a path of yours opens first: then send the money to a new wallet before {name}'s path opens.";

/// T-LW-24.
pub const LW_24: &str = "Send a small amount to {refuge}'s first address from another wallet and look whether it arrives. Spending cannot be tested yet: at first nobody can spend from {refuge}, and the small amount stays locked too.";

/// T-LW-25.
pub const LW_25: &str = "You can choose a nearer one: {phrase}.";

/// T-LW-26.
pub const LW_26: &str = "To be able to spend at any time, press Edit on spending path {n} and set \"Wait after each deposit (blocks)\" to 0.";

/// T-LW-68.
pub const LW_68: &str = "A nearer date is {when}.";

/// Warning: one person alone, and every key is needed.
#[must_use]
pub fn every_way_to_spend_needs_all_keys(
    name: impl std::fmt::Display,
    n: impl std::fmt::Display,
) -> String {
    format!(
        "Every way to spend from this refuge needs {n} keys that {name} holds, and none of these {n} can be missing. If the seed of one of them is lost, and nobody has a plate of it or of the root it grows from, its coins can never be moved. To be able to lose one, remove the spending path, add it again with one key more for {name}, and let {n} of them sign."
    )
}

/// From `create/k2.rs`.
pub const RECEIVE_AFTER_KIT_CHECK: &str =
    "Receive turns on when one kit's wallet restore page is made and checked. Open Kits.";

/// From `create/locked.rs`.
pub const FIRST_PATH_SUFFIX: &str = ", whichever comes first";

/// From `create/locked.rs`.
pub fn decaying_path_title(
    keys: impl std::fmt::Display,
    holders: impl std::fmt::Display,
    when: impl std::fmt::Display,
) -> String {
    format!("{} of {}, {}", keys, holders, when)
}

/// From `create/overview.rs`.
pub const PRESET_NOT_AVAILABLE_TO_ADD: &str =
    "This preset is not available to add. Choose another preset.";

/// From `create/sitting/offline.rs`.
pub const OFFLINE_APPROVAL_INCOMPLETE: &str = "The offline sitting approval is incomplete or differs from the wallet configuration. Check the plan and make sure the wallet and the offline stick use matching releases.";

/// From `create/texts.rs`.
pub const SITTING_OPENED_IN_TERMINAL: &str = "The sitting opened in a terminal. When it finishes, return here. Follow any comparison prompt before accepting the wallet.";
