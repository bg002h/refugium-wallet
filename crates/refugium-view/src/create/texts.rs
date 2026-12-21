//! The round's Create texts, verbatim from UI spec §8.3 and §4.1.1 (and the
//! D23 rulings the plan names). The save dialog's texts are D23-3 STOP 7's
//! provisional build (`design/agent-reports/gui-d23-3-stop-7.md`).

pub use refugium_words::create::*;

/// T-CE-07: step 7 part 2's tick.
pub const CLOSING_DONE: &str = "Done";

// ---- walk-2 PR 2: step 2 (§8.3 "Step 2's page", "Step 2's gate", "Cleared
// keys notice" [D24-E23]; PROVISIONAL P-8, P-8b, P-8c, P-9, P-10, P-18c).
// Templates keep the spec's placeholders, filled with `wizard::texts::fill`.

/// The glance card's column headers (shown in capitals).
pub const GLANCE_HEADERS: [&str; 4] = ["Seat", "Spends", "Seed", "Held by"];

/// §8.3 "The path for each seat" [D24-E24]: the key-record text (P-12).
pub const KEY_RECORD_TEXT: &str = "A key record looks like `[9a6a2580/270028h/1h/0h]tpubDCCa6we…`: the seed's master fingerprint, the path (`h` or `'` marks each hardened step), then the extended public key (tpub on signet). Export it from the hardware wallet that holds the seat's seed, at the seat's path. Refugium Wallet cannot talk to a hardware wallet in this version.";

/// The path line mr prints for keys left empty (`crates/mr-cli/src/create.rs:1330`).
pub const PATH_LINE_PREFIX: &str = "mr: create needs a key for every seat:";

/// §8.3 Minted.
pub const CLOSE_LABEL: &str = "Close";

/// mr's checklist line (`crates/mr-cli/src/create.rs:5017`).
pub const CHECKLIST_LINE: &str = "closing checklist:";

/// PMD-4, ruling R3 and [D24-E27] (P-16): the save dialog's default file
/// name.
pub const SAVE_DEFAULT_NAME: &str = "kit-notes-<set id>.txt";

// ---- walk-2 PR 2: numerals, page heads, rail, bar, step 1's cards (§8.3
// [D24-E18, D24-E21, D24-E22]; PROVISIONAL P-6, P-7, P-19, P-21).

/// Each step's page title, steps 1 to 5 (P-6).
pub const PAGE_TITLES: [&str; 5] = [
    "Who can spend, and when?",
    "Who holds each seat?",
    "How each seed is made",
    "Check, then mint the Refugium",
    "What each kit gets",
];
/// Each step's page intro, steps 1 to 5 (P-6).
pub const PAGE_INTROS: [&str; 5] = [
    "Pick a ready-made refuge, or build your own. One Refugium can hold several, mixed: each refuge has its own addresses and its own rules for who can spend. Up to 8 refuges in one Refugium.",
    "Each seat of this refuge is filled by a seed phrase. Each holder makes their seed phrase on their own hardware wallet, outside Refugium Wallet. Add the people who keep the seeds, then choose which seed fills each seat. Names stay on this computer and never go on a plate.",
    "Each holder exports a key record from the hardware wallet that holds their seed, at the path shown for their seat, and gives it to you. A key record holds no secret and cannot spend: Refugium Wallet builds the wallet from it.",
    "Mint reads the current block from your node, then makes the Refugium (mr1) and every kit's notes on this computer from what you entered at steps 1 to 3. Nothing is engraved, and nothing is sent to anyone.",
    "Each person gets a kit. These are the plates to engrave for each kit, and its notes. Refugium Wallet does not engrave in this version.",
];
/// The cards' titles, by `wsh` preset (`owner-heir`, `2of3-heir`,
/// `3of5-2heirs`; P-7).
pub const CARD_TITLES: [&str; 3] = ["Owner and heir", "2-of-3 and heir", "3-of-5 and two heirs"];
/// The cards' blurbs, by `wsh` preset (P-7).
pub const CARD_BLURBS: [&str; 3] = [
    "One seed for you, one for your heir. Simple, and a good first Refugium.",
    "Any two of three keys spend. An heir steps in if the keys are lost.",
    "Five key holders, and two heirs with different waits.",
];
/// The cards' lines, by `wsh` preset: the first the owner's or the
/// quorum's (`ice`), the others an heir's (`heir`; P-7).
pub const CARD_LINES: [&[&str]; 3] = [
    &["You: any time", "Your heir: from <D>"],
    &["Any 2 of 3 keys: any time", "Your heir: from <D>"],
    &[
        "Any 3 of 5 keys: any time",
        "Heir 1 alone: <W> after each deposit",
        "Heir 2 alone: from <D>",
    ],
];
/// A `-tr` card's title suffix.
pub const TAPROOT_SUFFIX: &str = " (taproot)";

/// Every walk-2 PR 2 text: (its § and name, its text), which
/// `create_texts_are_the_specs` finds in the spec.
pub const WALK2_SPEC: &[(&str, &str)] = &[
    ("§8.3 PAGE_TITLES[0]", PAGE_TITLES[0]),
    ("§8.3 PAGE_TITLES[1]", PAGE_TITLES[1]),
    ("§8.3 PAGE_TITLES[2]", PAGE_TITLES[2]),
    ("§8.3 PAGE_TITLES[3]", PAGE_TITLES[3]),
    ("§8.3 PAGE_TITLES[4]", PAGE_TITLES[4]),
    ("§8.3 PAGE_INTROS[0]", PAGE_INTROS[0]),
    ("§8.3 PAGE_INTROS[1]", PAGE_INTROS[1]),
    ("§8.3 PAGE_INTROS[2]", PAGE_INTROS[2]),
    ("§8.3 PAGE_INTROS[3]", PAGE_INTROS[3]),
    ("§8.3 PAGE_INTROS[4]", PAGE_INTROS[4]),
    ("§8.3 KICKER", KICKER),
    ("§8.3 KICKER_SPOKEN", KICKER_SPOKEN),
    ("§8.3 PICK_SHAPE_FIRST", PICK_SHAPE_FIRST),
    ("§8.3 CARD_TITLES[0]", CARD_TITLES[0]),
    ("§8.3 CARD_TITLES[1]", CARD_TITLES[1]),
    ("§8.3 CARD_TITLES[2]", CARD_TITLES[2]),
    ("§8.3 CARD_BLURBS[0]", CARD_BLURBS[0]),
    ("§8.3 CARD_BLURBS[1]", CARD_BLURBS[1]),
    ("§8.3 CARD_BLURBS[2]", CARD_BLURBS[2]),
    ("§8.3 CARD_LINES[0][0]", CARD_LINES[0][0]),
    ("§8.3 CARD_LINES[0][1]", CARD_LINES[0][1]),
    ("§8.3 CARD_LINES[1][0]", CARD_LINES[1][0]),
    ("§8.3 CARD_LINES[1][1]", CARD_LINES[1][1]),
    ("§8.3 CARD_LINES[2][0]", CARD_LINES[2][0]),
    ("§8.3 CARD_LINES[2][1]", CARD_LINES[2][1]),
    ("§8.3 CARD_LINES[2][2]", CARD_LINES[2][2]),
    ("§8.3 TAPROOT_SUFFIX", TAPROOT_SUFFIX),
    ("§8.3 HEIR1_NOTE", HEIR1_NOTE),
    ("§8.3 GLANCE_TITLE", GLANCE_TITLE),
    ("§8.3 GLANCE_HEADERS[0]", GLANCE_HEADERS[0]),
    ("§8.3 GLANCE_HEADERS[1]", GLANCE_HEADERS[1]),
    ("§8.3 GLANCE_HEADERS[2]", GLANCE_HEADERS[2]),
    ("§8.3 GLANCE_HEADERS[3]", GLANCE_HEADERS[3]),
    ("§8.3 NOT_CHOSEN", NOT_CHOSEN),
    ("§8.3 NOBODY_YET", NOBODY_YET),
    ("§8.3 GLANCE_GUIDED", GLANCE_GUIDED),
    ("§8.3 GLANCE_ADVANCED", GLANCE_ADVANCED),
    ("§8.3 COPY_LABEL", COPY_LABEL),
    ("§8.3 COPY_SPOKEN", COPY_SPOKEN),
    ("§8.3 PEOPLE_INSTRUCTION", PEOPLE_INSTRUCTION),
    ("§8.3 ROW_COSIGNER_DISABLED", ROW_COSIGNER_DISABLED),
    ("§8.3 LETTER_IN_OTHER_SET", LETTER_IN_OTHER_SET),
    ("§8.3 SET_LABEL_ROLE", SET_LABEL_ROLE),
    ("§8.3 SEEDS_ITEM_ROLE", SEEDS_ITEM_ROLE),
    ("§8.3 LETTER_ITEM_ROLE", LETTER_ITEM_ROLE),
    ("§8.3 LETTER_HELP", LETTER_HELP),
    ("§8.3 SHOW_LETTER_TABLE", SHOW_LETTER_TABLE),
    ("§8.3 HIDE_LETTER_TABLE", HIDE_LETTER_TABLE),
    ("§8.3 ROLE_LABEL", ROLE_LABEL),
    ("§8.3 NAME_LABEL", NAME_LABEL),
    ("§8.3 SEEDS_LABEL", SEEDS_LABEL),
    ("§8.3 HEIR_MODE_LABEL", HEIR_MODE_LABEL),
    ("§8.3 SEALED_LINE", SEALED_LINE),
    ("§8.3 OPEN_LINE", OPEN_LINE),
    ("§8.3 EXECUTOR_LINE", EXECUTOR_LINE),
    ("§8.3 REMOVE_SPOKEN", REMOVE_SPOKEN),
    ("§8.3 ADD_PARTICIPANT", ADD_PARTICIPANT),
    ("§8.3 NEW_PARTICIPANT", NEW_PARTICIPANT),
    ("§8.3 SEATS_INSTRUCTION", SEATS_INSTRUCTION),
    ("§8.3 NO_TICKED_LETTER", NO_TICKED_LETTER),
    ("§8.3 SEED_PILL", SEED_PILL),
    ("§8.3 SEED_PILL_SPOKEN", SEED_PILL_SPOKEN),
    ("§8.3 GUIDED_LETTER_REASON", GUIDED_LETTER_REASON),
    ("§8.3 ADD_PARTICIPANT_FIRST", ADD_PARTICIPANT_FIRST),
    ("§8.3 PICK_ROLE", PICK_ROLE),
    ("§8.3 MAKE_CREATOR", MAKE_CREATOR),
    ("§8.3 ONLY_ONE_CREATOR", ONLY_ONE_CREATOR),
    ("§8.3 TICK_SEEDS", TICK_SEEDS),
    ("§8.3 CHOOSE_SEED", CHOOSE_SEED),
    ("§8.3 LETTER_FILLS_NO_SEAT", LETTER_FILLS_NO_SEAT),
    ("§8.3 HEIR_ANY_TIME", HEIR_ANY_TIME),
    ("§8.3 CLEARED_STEP1", CLEARED_STEP1),
    ("§8.3 CLEARED_SEATS", CLEARED_SEATS),
    ("§8.3 KEY_RECORD_TEXT", KEY_RECORD_TEXT),
    ("§8.3 KEY_RECORD_LABEL", KEY_RECORD_LABEL),
    ("§8.3 KEY_RECORD_SPOKEN", KEY_RECORD_SPOKEN),
    ("§8.3 PATH_LABEL", PATH_LABEL),
    ("§8.3 SEAT_BLOCK_LINE", SEAT_BLOCK_LINE),
    ("§8.3 OTHER_CARDS_TITLE", OTHER_CARDS_TITLE),
    ("§8.3 OTHER_CARDS_TEXT", OTHER_CARDS_TEXT),
    ("§8.3 SIBLING_TICK", SIBLING_TICK),
    ("§8.3 RF_S4_OTHER_CARDS", RF_S4_OTHER_CARDS),
];

/// The kicker of Create's step `n`: "STEP 2 OF 9".
pub fn kicker(n: u8) -> String {
    crate::wizard::texts::fill(KICKER, &[("<n>", &n.to_string())])
}

/// The kicker of Create's step `n`, spoken: "Step 2 of 9".
pub fn kicker_spoken(n: u8) -> String {
    crate::wizard::texts::fill(KICKER_SPOKEN, &[("<n>", &n.to_string())])
}

/// §8 step titles, in the rail's order.
pub const STEP_TITLES: [&str; 9] = [
    "Start",
    "People and roles",
    "Seeds and keys",
    "Check and mint",
    "Plate plan",
    "Engrave",
    "Closing sitting",
    "Register signers",
    "First address",
];

// ---- walk-2 PR 3: plain summaries (§4.1.1, §8.3 [D24-E20, D24-E25 to
// D24-E29, D24-E34]; PROVISIONAL P-7b, P-14 to P-17, P-18d, P-20, P-22 to
// P-24). Templates keep the spec's placeholders, filled with
// `wizard::texts::fill`.

/// §8.3 "Step 1's details" [D24-E34 (1)]: heir 1's wait, shown as written
/// between its outer quotes (P-7b).
pub const HEIR1_WAIT_SENTENCE: &str = "Heir 1's wait is 65,535 blocks (`older(65535)`): \"<W>\" as Refugium Wallet writes it, rounded down, and \"about 410 days\" as mr writes it; at 9 minutes per block it is 409.6 days.";

/// Its column headers (shown in capitals).
pub const SUMMARY_HEADERS: [&str; 4] = ["Seat", "Seed", "Held by", "Key record"];

/// The placeholder legend's lines, each with its words, in the legend's order.
pub const PLACEHOLDER_LINES: [(&[&str], &str); 12] = [
    (
        &["MR1_CARD"],
        "MR1_CARD: this Refugium plate's strings, as Refugium plate shows them (a plate of several strings in one pair of quotes).",
    ),
    (
        &["NEW_CARD"],
        "NEW_CARD: a newer Refugium plate of this Refugium, once one reaches a holder.",
    ),
    (
        &[
            "SEEDS",
            "SEEDS_YOU_HOLD",
            "THEIR_SEED",
            "THEIR_OWN_SEED",
            "THEIR_SEEDS",
        ],
        "SEEDS, SEEDS_YOU_HOLD, THEIR_SEED, THEIR_OWN_SEED, THEIR_SEEDS: the seed words (or ms1 \
         plates) of whoever runs the command, typed only on their own offline computer, never on \
         this one.",
    ),
    (
        &["THEIR_KIT_PLATES", "THEIR_KIT_MK1_PLATES"],
        "THEIR_KIT_PLATES, THEIR_KIT_MK1_PLATES: the mk1 plates in their kit (its notes list \
         them), or, before those plates are made, the key records of those seats, one quoted \
         value each.",
    ),
    (
        &["EXECUTOR_KIT_PLATES", "EXECUTOR_KIT_SEAT_CHECKS"],
        "EXECUTOR_KIT_PLATES, EXECUTOR_KIT_SEAT_CHECKS: the same, from the executor's kit, which \
         keeps them for the heir.",
    ),
    (
        &["KEY_1", "KEY_2"],
        "KEY_1, KEY_2 …: each seat's key record or mk1 plate, in seat order, one quoted value \
         each.",
    ),
    (
        &["THEIR_KIT_SEAT_CHECKS"],
        "THEIR_KIT_SEAT_CHECKS: the `--seat-check` values their kit notes give, each with its \
         flag.",
    ),
    (
        &["THEIR_KIT_SEAT_LINES"],
        "THEIR_KIT_SEAT_LINES: the lines of their kit notes that begin `seat key:`, or a file \
         that holds just those lines.",
    ),
    (
        &["XPUB", "FP", "PATH"],
        "XPUB, FP, PATH: the extended public key, master fingerprint and path of a seat's key \
         record, as mr's line around them says.",
    ),
    (
        &["LANGUAGE"],
        "LANGUAGE: the word list a kit's notes give for that plate's letter.",
    ),
    (
        &["HEIGHT", "TIME"],
        "HEIGHT, TIME: the chain tip's height and time when the command is run.",
    ),
    (
        &["LEAD"],
        "LEAD: how far from the tip every lock must be when you receive, as `mr current` takes \
         it (for example 2y or 30d).",
    ),
];

/// The bag's tag.
pub const SEALED_TAG: &str = "SEALED";
/// The tiles' kinds: card, seed, key.
pub const TILE_KINDS: [&str; 3] = ["MR1", "MS1", "MK1"];
/// The card tile's mark (D24-E34 (2)): "◊", U+25CA.
pub const CARD_MARK: &str = "\u{25CA}";

/// Every walk-2 PR 3 text: (its § and name, its text), which
/// `create_pr3_texts_are_the_specs` finds in the spec.
pub const WALK2_PR3_SPEC: &[(&str, &str)] = &[
    ("§4.1.1 SHOW_DETAILS", SHOW_DETAILS),
    ("§4.1.1 HIDE_DETAILS", HIDE_DETAILS),
    ("§8.3 STEP1_DETAILS_LINE", STEP1_DETAILS_LINE),
    ("§8.3 HEIR1_WAIT_SENTENCE", HEIR1_WAIT_SENTENCE),
    ("§8.3 PATH_SEE_DETAILS", PATH_SEE_DETAILS),
    ("§8.3 SUMMARY_TITLE", SUMMARY_TITLE),
    ("§8.3 SUMMARY_HEADERS[0]", SUMMARY_HEADERS[0]),
    ("§8.3 SUMMARY_HEADERS[1]", SUMMARY_HEADERS[1]),
    ("§8.3 SUMMARY_HEADERS[2]", SUMMARY_HEADERS[2]),
    ("§8.3 SUMMARY_HEADERS[3]", SUMMARY_HEADERS[3]),
    ("§8.3 KEY_NOT_YET", KEY_NOT_YET),
    ("§8.3 KEY_MK1", KEY_MK1),
    ("§8.3 KEY_ENTERED", KEY_ENTERED),
    ("§8.3 HEIR_SEALED", HEIR_SEALED),
    ("§8.3 HEIR_OPEN", HEIR_OPEN),
    ("§8.3 HEIR_EXECUTOR", HEIR_EXECUTOR),
    ("§8.3 HEIR_NO_MODE", HEIR_NO_MODE),
    ("§8.3 SUMMARY_COPY_SPOKEN", SUMMARY_COPY_SPOKEN),
    ("§8.3 MINT_REFUSED", MINT_REFUSED),
    ("§8.3 LEAD_WRONG_PATH", LEAD_WRONG_PATH),
    ("§8.3 LEAD_ONE_SEED_TWO_LETTERS", LEAD_ONE_SEED_TWO_LETTERS),
    ("§8.3 LEAD_TWO_SEEDS_ONE_LETTER", LEAD_TWO_SEEDS_ONE_LETTER),
    ("§8.3 LEAD_SAME_SEED", LEAD_SAME_SEED),
    ("§8.3 LEAD_UNUSED_LETTER", LEAD_UNUSED_LETTER),
    ("§8.3 CORRECT_AT_STEP", CORRECT_AT_STEP),
    ("§8.3 MINTED_HEADLINE", MINTED_HEADLINE),
    ("§8.3 SET_LINE", SET_LINE),
    ("§8.3 WHO_CAN_SPEND", WHO_CAN_SPEND),
    ("§8.3 TODO_TITLE", TODO_TITLE),
    ("§8.3 TODO_SAVE", TODO_SAVE),
    ("§8.3 TODO_SEAT", TODO_SEAT),
    ("§8.3 TODO_SPOKEN", TODO_SPOKEN),
    ("§8.3 KEEP_COPY_TITLE", KEEP_COPY_TITLE),
    ("§8.3 KEEP_COPY_TEXT", KEEP_COPY_TEXT),
    ("§8.3 SAVED_TO", SAVED_TO),
    ("§8.3 SAVE_DEFAULT_NAME", SAVE_DEFAULT_NAME),
    ("§8.3 PLACEHOLDER_INTRO", PLACEHOLDER_INTRO),
    ("§8.3 PLACEHOLDER_LINES[0]", PLACEHOLDER_LINES[0].1),
    ("§8.3 PLACEHOLDER_LINES[1]", PLACEHOLDER_LINES[1].1),
    ("§8.3 PLACEHOLDER_LINES[2]", PLACEHOLDER_LINES[2].1),
    ("§8.3 PLACEHOLDER_LINES[3]", PLACEHOLDER_LINES[3].1),
    ("§8.3 PLACEHOLDER_LINES[4]", PLACEHOLDER_LINES[4].1),
    ("§8.3 PLACEHOLDER_LINES[5]", PLACEHOLDER_LINES[5].1),
    ("§8.3 PLACEHOLDER_LINES[6]", PLACEHOLDER_LINES[6].1),
    ("§8.3 PLACEHOLDER_LINES[7]", PLACEHOLDER_LINES[7].1),
    ("§8.3 PLACEHOLDER_LINES[8]", PLACEHOLDER_LINES[8].1),
    ("§8.3 PLACEHOLDER_LINES[9]", PLACEHOLDER_LINES[9].1),
    ("§8.3 PLACEHOLDER_LINES[10]", PLACEHOLDER_LINES[10].1),
    ("§8.3 PLACEHOLDER_LINES[11]", PLACEHOLDER_LINES[11].1),
    ("§8.3 PLATES_TO_ENGRAVE", PLATES_TO_ENGRAVE),
    ("§8.3 KIT_TITLE", KIT_TITLE),
    ("§8.3 KIT_PLAIN_TITLE", KIT_PLAIN_TITLE),
    ("§8.3 KIT_ROLE_LINE", KIT_ROLE_LINE),
    ("§8.3 SEALED_TAG", SEALED_TAG),
    ("§8.3 NO_CARD_LINE", NO_CARD_LINE),
    ("§8.3 NO_CARD_LINE_EXECUTOR_KIT", NO_CARD_LINE_EXECUTOR_KIT),
    ("§8.3 SHOW_KIT_NOTES", SHOW_KIT_NOTES),
    ("§8.3 HIDE_KIT_NOTES", HIDE_KIT_NOTES),
    ("§8.3 CHECKLIST_SENTENCE", CHECKLIST_SENTENCE),
    ("§8.3 SHOW_CHECKLIST", SHOW_CHECKLIST),
    ("§8.3 HIDE_CHECKLIST", HIDE_CHECKLIST),
    ("§8.3 SHOW_OTHER_LINES", SHOW_OTHER_LINES),
    ("§8.3 HIDE_OTHER_LINES", HIDE_OTHER_LINES),
    ("§8.3 TILE_KINDS[0]", TILE_KINDS[0]),
    ("§8.3 TILE_KINDS[1]", TILE_KINDS[1]),
    ("§8.3 TILE_KINDS[2]", TILE_KINDS[2]),
    ("§8.3 CARD_MARK", CARD_MARK),
];

// ---- W2 (design/SPEC_w2_mr_gui_sitting.md §W2-17): step 4's sitting page. Each
// constant is the text of the id in its name; a text with `<...>` fills is a
// function that takes each fill. Phase A step A1 uses these.

/// W2-S-04 (warning): a Co-signer seed grown from root 1; `row_title` is `<row title>`.
pub fn w2_s_04(row_title: &str) -> String {
    "Grown from root 1, the Creator's root: whoever holds root 1's plate can make this seed again and sign as <row title>. A co-signer's seed is usually drawn.".replace("<row title>", row_title)
}
/// W2-S-10 (radio): one block of the BIP-39 English list.
pub fn w2_s_10(l: char, first: &str, last: &str) -> String {
    "<L>: <first word> to <last word>"
        .replace("<L>", &l.to_string())
        .replace("<first word>", first)
        .replace("<last word>", last)
}
/// W2-S-12 (warning): a brought seed not known yet; `list` is `<list>`.
pub fn w2_s_12(list: &str) -> String {
    "Not known yet: if this seed's first word is in <list>, the sitting stops before any draw and this plan is made again with that letter.".replace("<list>", list)
}
/// W2-S-14 (hint): a seed's letter moved for a brought seed's answer.
pub fn w2_s_14(from: char, to: char, brought: &str) -> String {
    "Letter moved from <L> to <M>: <L> is <brought seed title>'s letter, from its first word."
        .replace("<L>", &from.to_string())
        .replace("<M>", &to.to_string())
        .replace("<brought seed title>", brought)
}
/// W2-S-15 (description): a letter another brought seed's answer holds.
pub fn w2_s_15(l: char, other: &str) -> String {
    "<L> is already <other seed title>'s letter, from its first word, and two seeds of one Refugium cannot share a letter: the sitting would stop before any draw. If this seed's first word is in block <L> too, make one of the two seeds another way.".replace("<L>", &l.to_string()).replace("<other seed title>", other)
}
/// W2-R-01 (body): the root's line; `creator_title` is `<Creator's row title>`, `letters` is `<letters>`.
pub fn w2_r_01(creator_title: &str, letters: &str) -> String {
    "Root 1 (<Creator's row title>, Creator) grows the seeds with letters <letters>."
        .replace("<Creator's row title>", creator_title)
        .replace("<letters>", letters)
}
/// W2-PC-01 (body): the plate count; `n` is `<n>`, `parts` is `<parts>`.
pub fn w2_pc_01(n: &str, parts: &str) -> String {
    "Blank plates for the sitting: <n> (<parts>)."
        .replace("<n>", n)
        .replace("<parts>", parts)
}

// ---- W2 phase A, steps A3 to A6: the sitting's texts (§W2-17), verbatim; a `<...>` is filled by the caller.
/// W2-SI-01 (body).
pub const W2_SI_01: &str = "Approve, then run the sitting from the approval file (refugium-approval-<id>.json; on a USB drive for an offline computer). Every holder whose seed is drawn or brought types it there, with no one else looking.";
/// W2-SI-02 (body).
pub const W2_SI_02: &str = "The sitting opened in a terminal. When it delivers the wallet, return here: Refugium Wallet reads it by itself.";
/// W2-SI-04 (body).
pub const W2_SI_04: &str =
    "Run this command in a terminal on this computer (x-terminal-emulator was not found):";
/// W2-SI-05 (body).
pub const W2_SI_05: &str = "mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the approval file there, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";
/// W2-SI-08 (body).
pub const W2_SI_08: &str = "mr-sitting was not found on this computer. Copy the approval file to the mr-sitting-stick, or to a Linux computer that has mr-sitting, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";
/// W2-HB-05 (body).
pub const W2_HB_05: &str = "Public keys received from the sitting.";

// ---- W2 phase A, step A7: plates not checked in the sitting (§W2-10, §W2-17).

// ---- W2 phase A, step A8: the label texts (§W2-11, §W2-17); A9 uses them.

// ---- W2 phase B, step B1: the phone wallet question (§W2-12, §W2-17).
/// W2-H-02 (hint); `<index>` stays as written (the sitting finds it).
pub fn w2_h_02(parent_title: &str, l: char, len: u8) -> String {
    "The phone wallet's seed is a BIP-85 child of <parent title> (seed <L>), at m/83696968'/39'/0'/<len>'/<index>', the index found in the sitting. More phone wallets can be added later, each on a new card, in another sitting with <parent title>."
        .replace("<parent title>", parent_title)
        .replace("<L>", &l.to_string())
        .replace("<len>", &len.to_string())
}
/// W2-H-08 (hint).
pub fn w2_h_08(holder: &str, parent_title: &str) -> String {
    "<holder> brings this phone wallet's seed to the sitting: the 12 or 24 words of a BIP-85 child of <parent title>, index 0 to 15. The sitting finds its index and records it on the card, with no passphrase of its own."
        .replace("<holder>", holder)
        .replace("<parent title>", parent_title)
}

// ---- W2 phase B, step B4: spend or watch (§W2-13, §W2-17).
/// W2-W-04 (body); `account` is `<account>`, `BIP <n>`.
pub fn w2_w_04(account: &str) -> String {
    "Watching the phone wallet: its first address matches <account>.".replace("<account>", account)
}

// ---- W2 phase B, step B3: the closing check (§W2-12, W1T §T19.3 items 4 and 8).

// ---- W2 phase B, step B2: no phone wallet from the sitting (§W2-12, §W2-17).
/// W2-H-03 (warning); `l` is `<L>`.
pub fn w2_h_03(l: char) -> String {
    "The sitting made no phone wallet: every BIP-85 child of seed <L> that this card could use is taken. Make the card without one; a phone wallet can be added later, on a new card."
        .replace("<L>", &l.to_string())
}
/// W2-H-07 (warning); `l` is `<L>`.
pub fn w2_h_07(l: char) -> String {
    "The sitting made no phone wallet: seed <L> had made one for another card before, or the words typed there were not a BIP-85 child of seed <L> at index 0 to 15 with a letter free on this card, or none were typed. Make the card without one; a phone wallet can be added later, on a new card."
        .replace("<L>", &l.to_string())
}

// ---- step 8 Register signers (the Create 6-9 spec C9-6; T-CE-17 to T-CE-25, T-CE-45 to T-CE-51) ----

/// T-CE-19: the file button.
pub const REGISTER_SAVE_FILE: &str = "Save the registration file…";

// ---- step 9 First address (C9-7; T-CE-26 to T-CE-28, T-CE-31, T-CE-32, T-CE-44) ----

// ---- the ready note and the finish (C9-8; T-CE-29, T-CE-30, T-EN-01) ----

/// T-EN-01: the finish button.
pub const OPEN_YOUR_REFUGIUM: &str = "Open your Refugium";

/// A run line as Create's finish shows it: the run's waiting line worded for Create when the
/// buttons are below, any other line as it is.
pub fn on_create(line: &str) -> String {
    if line == refugium_node::job::RUN_WAITS_LINE {
        RUN_WAITS_LINE_CREATE.to_owned()
    } else {
        line.to_owned()
    }
}

/// The node's running-job line as Create shows it. `buttons_below` is true when Create's finish
/// block shows the wallet-file question's buttons (Restore holds the finish's inputs): the run's
/// waiting line is worded for Create then; otherwise it keeps its own sense, "open Restore,
/// step 6", where the buttons are.
pub fn job_line_on_create(node: &refugium_node::node::Node, buttons_below: bool) -> Option<String> {
    node.job_line().map(|l| {
        if buttons_below {
            on_create(l)
        } else {
            l.to_owned()
        }
    })
}
