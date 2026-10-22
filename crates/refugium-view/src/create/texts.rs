//! The round's Create texts, verbatim from UI spec §8.3 and §4.1.1 (and the
//! D23 rulings the plan names). The save dialog's texts are D23-3 STOP 7's
//! provisional build (`design/agent-reports/gui-d23-3-stop-7.md`).

/// §8.3 step 1 (MD23-18): why Manual is disabled.
pub const MANUAL_REASON: &str = "Manual (your own template) is not part of this version.";

/// §8.3: why steps 6 to 9 are disabled.
pub const STEPS_6_TO_9_REASON: &str = "Engraving, the closing sitting, signer registration and the \
first address are not part of this version.";

// ---- walk-2 PR 2: step 2 (§8.3 "Step 2's page", "Step 2's gate", "Cleared
// keys notice" [D24-E23]; PROVISIONAL P-8, P-8b, P-8c, P-9, P-10, P-18c).
// Templates keep the spec's placeholders, filled with `wizard::texts::fill`.

/// "Your setup at a glance": the card's title.
pub const GLANCE_TITLE: &str = "Your setup at a glance";
/// The glance card's column headers (shown in capitals).
pub const GLANCE_HEADERS: [&str; 4] = ["Seat", "Spends", "Seed", "Held by"];
/// A seat with no seed, in the glance card.
pub const NOT_CHOSEN: &str = "not chosen";
/// A seat whose seed no kit holds yet, in the glance card.
pub const NOBODY_YET: &str = "nobody yet";
/// The sentence under the glance card's rows, Guided.
pub const GLANCE_GUIDED: &str =
    "This shape has <n> seats. In Guided each seat needs its own seed phrase.";
/// The sentence under the glance card's rows, Advanced.
pub const GLANCE_ADVANCED: &str =
    "This shape has <n> seats. One seed may fill several seats, with mr's consent at step 4.";
/// The glance card's Copy button.
pub const COPY_LABEL: &str = "Copy";
/// The glance card's Copy button, spoken.
pub const COPY_SPOKEN: &str = "Copy Your setup at a glance";
/// Step 2's people instruction.
pub const PEOPLE_INSTRUCTION: &str = "Add each person who keeps a seed, starting with yourself. Pick their role and type their name.";
/// Step 2's letter help (hint role).
pub const LETTER_HELP: &str = "Tick the letter of each seed phrase this person keeps in their \
kit. A seed's letter is the block of the word list its first word falls in: B for a seed whose \
first word is between avoid and cable. Refugium cannot see your seed, so it cannot check the \
letter. Not made the seed yet? Make it on the hardware wallet first, then come back: what you \
entered here is kept. A wrong letter mints a card that names the wrong seed: the check each \
holder runs with their own seed before the first deposit refuses it, and the card must be \
minted again.";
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
pub const HEIR_MODE_LABEL: &str = "How this heir's card is kept";
/// The Sealed mode's line (P-9).
pub const SEALED_LINE: &str = "The heir's kit keeps the card and its key plates in a sealed, \
tamper-evident bag until they are needed. The heir checks their own seed without opening the \
bag, and a broken seal shows that someone looked.";
/// The Open mode's line (P-9).
pub const OPEN_LINE: &str = "The heir's kit holds the card unsealed. The heir can check it at \
any time, and can see every address and balance of this setup.";
/// The Executor mode's line (P-9).
pub const EXECUTOR_LINE: &str = "<that row's title> keeps the heir's card in their kit and gives \
it to the heir when it is needed. Until then the heir's kit holds their seed's plates and a note \
naming <that row's title>, and the heir cannot see this setup's balances.";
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
    "Make one person the Creator: the one making this setup, who keeps a seed of it.";
/// Step 2's gate: a second Creator.
pub const ONLY_ONE_CREATOR: &str =
    "Only one person can be the Creator: pick another role for <row title>.";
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
its seed (the paths above), so mr asks whether you already have another mr1 or md1 card on these \
paths, from any seeds. A second card on keys that are already backed up can be lost: whoever \
holds the plates may recover one card's funds and never learn of the other. This version cannot \
take a list of your other cards, so it can mint this card only when you have none.";
/// §8.3 "Gating this round" [D24-E24]: Mint waits for the tick.
pub const MINT_WAITS_OTHER_CARDS: &str = "Mint waits for your answer about other cards (step 3).";

/// §8.3 "The path for each seat" [D24-E24]: the key-record text (P-12).
pub const KEY_RECORD_TEXT: &str = "A key record looks like \
`[9a6a2580/270028h/1h/0h]tpubDCCa6we…`: the seed's master fingerprint, the path (`h` or `'` \
marks each hardened step), then the extended public key (tpub on signet). Export it from the \
hardware wallet that holds the seat's seed, at the seat's path. Refugium cannot talk to a \
hardware wallet in this version.";
/// A seat's key field's label at step 3.
pub const KEY_RECORD_LABEL: &str = "Key record";
/// A seat's key field, spoken.
pub const KEY_RECORD_SPOKEN: &str = "Key record for <seat name>";
/// A seat block's Path line's label ([D24-E33 (12)]).
pub const PATH_LABEL: &str = "Path:";
/// A seat block's first line at step 3.
pub const SEAT_BLOCK_LINE: &str =
    "<seat name> · seed <L> · <the row titles of the kits that hold L, joined by ', '>";

/// §8.3 "First-word checks" [D24-E25]: the text above the ticks (P-13).
pub const FIRST_WORD_TEXT: &str = "Refugium cannot see your seeds, so it cannot check their \
letters. Tick each line once that seed's holder has checked that its first word falls between \
the two words shown:";
/// §8.3 "First-word checks": one tick's label (P-13).
pub const FIRST_WORD_LABEL: &str = "Seed <L> (<the row titles of the kits that hold L, joined by \
', '>): its first word is between <first> and <last>";
/// §8.3 "Gating this round" [D24-E25]: Mint waits for the ticks.
pub const MINT_WAITS_FIRST_WORDS: &str = "Mint waits until you tick each seed's first-word check.";

/// §8.3 "The path for each seat": the heading over mr's path line.
pub const PATH_HEADING: &str = "Export each seat's key at this path";

/// §8.3 "The path for each seat": the heading over any other result.
pub const PATH_OTHER_HEADING: &str = "Correct what mr names before the paths can be shown.";

/// The path line mr prints for keys left empty (`crates/mr-cli/src/create.rs:1330`).
pub const PATH_LINE_PREFIX: &str = "mr: create needs a key for every seat:";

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
pub const CLEARED: &str = "Cleared: the setup changed. Paste this seat's key record again, \
exported at the path shown.";

/// §8.3 "Gating this round".
pub fn mint_waits(state: &str) -> String {
    format!("Mint waits for a key record for every seat and a synced node (Node: {state}).")
}

/// §8.3 "Consents at step 4", in Guided.
pub const GUIDED_CONSENT: &str = "Switch to Advanced to consent, or change the setup.";

/// §8.3 Minted: the labels.
pub const SET_ID_LABEL: &str = "Set id";
/// §8.3 Minted.
pub const DIGEST_LABEL: &str = "Card digest";
/// §8.3 Minted.
pub const CARD_LABEL: &str = "Card";

/// §8.3 Minted: the only record of the setup this round.
pub const MINTED_TEXT: &str = "This card and its kit notes exist only on this screen. Save them, \
print them or write them down before you close Refugium.";

/// §8.3 Minted: the two buttons.
pub const SAVE_LABEL: &str = "Save as text file…";
/// §8.3 Minted.
pub const PRINT_LABEL: &str = "Print…";
/// §8.3 Minted (PMD-3): why "Print…" is disabled.
pub const PRINT_REASON: &str =
    "Printing is not part of this version: save the text file and print it.";

/// STOP 2 (Brian 2026-10-20, A′; spec [D24-E3]): Save's gate text while a
/// consent the kept card was minted under is unticked.
pub const SAVE_WAITS_CONSENT: &str = "Tick the consent again to save this card.";
/// Ratification batch item 34 (erratum D24-E12): the same gate's text in
/// Guided, which shows no consent tick.
pub const SAVE_WAITS_CONSENT_GUIDED: &str =
    "Switch to Advanced and tick the consent again to save this card.";

/// §8.3 Minted: the close question and its buttons.
pub const CLOSE_QUESTION: &str = "Close Refugium? The card is not saved anywhere.";
/// §8.3 Minted.
pub const CLOSE_LABEL: &str = "Close";
/// §8.3 Minted (and the save dialog's way back, STOP 7).
pub const GO_BACK: &str = "Go back";

/// §8.3 [D24-E2]: the heading of a re-Mint's refusal below a kept card.
pub const REFUSED_HEADING: &str = "This Mint was refused";

/// §8.3 "What step 5 shows".
pub const KITS_HEADING: &str = "Kits";
/// §8.3 "What step 5 shows".
pub const CHECKLIST_HEADING: &str = "Closing checklist";
/// §8.3 "What step 5 shows" (MD23-4).
pub const MK_ENCODE_NOTE: &str =
    "Make each mk1 plate's strings with the `mk encode` command shown, on the offline computer.";
/// mr's checklist line (`crates/mr-cli/src/create.rs:5017`).
pub const CHECKLIST_LINE: &str = "closing checklist:";

/// PMD-4 and ruling R3: the save dialog's default file name.
pub const SAVE_DEFAULT_NAME: &str = "kit-notes.txt";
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
    format!("Refugium could not write {path}: {error}.")
}

// ---- walk-2 PR 2: numerals, page heads, rail, bar, step 1's cards (§8.3
// [D24-E18, D24-E21, D24-E22]; PROVISIONAL P-6, P-7, P-19, P-21).

/// Each step's page title, steps 1 to 5 (P-6).
pub const PAGE_TITLES: [&str; 5] = [""; 5];
/// Each step's page intro, steps 1 to 5 (P-6).
pub const PAGE_INTROS: [&str; 5] = [""; 5];
/// The step kicker.
pub const KICKER: &str = "";
/// The step kicker, spoken.
pub const KICKER_SPOKEN: &str = "";
/// The rail's note (P-19).
pub const RAIL_NOTE: &str = "";
/// The bar's reason on step 1 while no preset is chosen (P-21).
pub const PICK_SHAPE_FIRST: &str = "";
/// The cards' titles, by `wsh` preset (P-7).
pub const CARD_TITLES: [&str; 3] = [""; 3];
/// The cards' blurbs, by `wsh` preset (P-7).
pub const CARD_BLURBS: [&str; 3] = [""; 3];
/// The cards' lines, by `wsh` preset (P-7).
pub const CARD_LINES: [&[&str]; 3] = [&[]; 3];
/// A `-tr` card's title suffix.
pub const TAPROOT_SUFFIX: &str = "";
/// `3of5-2heirs`' heir-1 line (P-7).
pub const HEIR1_NOTE: &str = "";
/// Every walk-2 PR 2 text: (its § and name, its text).
pub const WALK2_SPEC: &[(&str, &str)] = &[];

/// The kicker of Create's step `n`.
pub fn kicker(_n: u8) -> String {
    String::new()
}

/// The kicker of Create's step `n`, spoken.
pub fn kicker_spoken(_n: u8) -> String {
    String::new()
}

/// §8 step titles, in the rail's order.
pub const STEP_TITLES: [&str; 9] = [
    "Setup",
    "People and roles",
    "Seeds and keys",
    "Check and mint",
    "Plate plan",
    "Engrave",
    "Closing sitting",
    "Register signers",
    "First address",
];
