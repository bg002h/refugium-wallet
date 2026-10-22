//! The round's Create texts, verbatim from UI spec §8.3 and §4.1.1 (and the
//! D23 rulings the plan names). The save dialog's texts are D23-3 STOP 7's
//! provisional build (`design/agent-reports/gui-d23-3-stop-7.md`).

/// §8.3 step 1 (MD23-18): why Manual is disabled.
pub const MANUAL_REASON: &str = "Manual (your own template) is not part of this version.";

/// §8.3: why steps 6 to 9 are disabled.
pub const STEPS_6_TO_9_REASON: &str = "Engraving, the closing sitting, signer registration and the \
first address are not part of this version.";

/// §8.3 "The seed's letter": the refusal.
pub const LETTER_REFUSAL: &str = "A seed's letter is one letter, A to P.";

/// §8.3 "The seed's letter": the hint above the table.
pub const LETTER_HINT: &str =
    "Your seed's letter is the block its first word falls in. Refugium cannot check it.";

/// §8.3 "Step 2's page": the letter help (P-8).
pub const LETTER_HELP: &str = "";

/// mr's seed-letter table's header line (`crates/mr-cli/src/create/seedrun.rs:241`).
pub const LETTER_TABLE_HEADER: &str =
    "seed letters (a seed's letter is its word 1's block of 128 in the English list):";

/// §8.3 step 2: the sibling tick.
pub const SIBLING_TICK: &str = "No other card of mine uses these keys";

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
