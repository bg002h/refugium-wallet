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
    (refugium_words::create::W_8_3_PAGE_TITLES_0, PAGE_TITLES[0]),
    (refugium_words::create::W_8_3_PAGE_TITLES_1, PAGE_TITLES[1]),
    (refugium_words::create::W_8_3_PAGE_TITLES_2, PAGE_TITLES[2]),
    (refugium_words::create::W_8_3_PAGE_TITLES_3, PAGE_TITLES[3]),
    (refugium_words::create::W_8_3_PAGE_TITLES_4, PAGE_TITLES[4]),
    (refugium_words::create::W_8_3_PAGE_INTROS_0, PAGE_INTROS[0]),
    (refugium_words::create::W_8_3_PAGE_INTROS_1, PAGE_INTROS[1]),
    (refugium_words::create::W_8_3_PAGE_INTROS_2, PAGE_INTROS[2]),
    (refugium_words::create::W_8_3_PAGE_INTROS_3, PAGE_INTROS[3]),
    (refugium_words::create::W_8_3_PAGE_INTROS_4, PAGE_INTROS[4]),
    (refugium_words::create::W_8_3_KICKER, KICKER),
    (refugium_words::create::W_8_3_KICKER_SPOKEN, KICKER_SPOKEN),
    (
        refugium_words::create::W_8_3_PICK_SHAPE_FIRST,
        PICK_SHAPE_FIRST,
    ),
    (refugium_words::create::W_8_3_CARD_TITLES_0, CARD_TITLES[0]),
    (refugium_words::create::W_8_3_CARD_TITLES_1, CARD_TITLES[1]),
    (refugium_words::create::W_8_3_CARD_TITLES_2, CARD_TITLES[2]),
    (refugium_words::create::W_8_3_CARD_BLURBS_0, CARD_BLURBS[0]),
    (refugium_words::create::W_8_3_CARD_BLURBS_1, CARD_BLURBS[1]),
    (refugium_words::create::W_8_3_CARD_BLURBS_2, CARD_BLURBS[2]),
    (
        refugium_words::create::W_8_3_CARD_LINES_0_0,
        CARD_LINES[0][0],
    ),
    (
        refugium_words::create::W_8_3_CARD_LINES_0_1,
        CARD_LINES[0][1],
    ),
    (
        refugium_words::create::W_8_3_CARD_LINES_1_0,
        CARD_LINES[1][0],
    ),
    (
        refugium_words::create::W_8_3_CARD_LINES_1_1,
        CARD_LINES[1][1],
    ),
    (
        refugium_words::create::W_8_3_CARD_LINES_2_0,
        CARD_LINES[2][0],
    ),
    (
        refugium_words::create::W_8_3_CARD_LINES_2_1,
        CARD_LINES[2][1],
    ),
    (
        refugium_words::create::W_8_3_CARD_LINES_2_2,
        CARD_LINES[2][2],
    ),
    (refugium_words::create::W_8_3_TAPROOT_SUFFIX, TAPROOT_SUFFIX),
    (refugium_words::create::W_8_3_HEIR1_NOTE, HEIR1_NOTE),
    (refugium_words::create::W_8_3_GLANCE_TITLE, GLANCE_TITLE),
    (
        refugium_words::create::W_8_3_GLANCE_HEADERS_0,
        GLANCE_HEADERS[0],
    ),
    (
        refugium_words::create::W_8_3_GLANCE_HEADERS_1,
        GLANCE_HEADERS[1],
    ),
    (
        refugium_words::create::W_8_3_GLANCE_HEADERS_2,
        GLANCE_HEADERS[2],
    ),
    (
        refugium_words::create::W_8_3_GLANCE_HEADERS_3,
        GLANCE_HEADERS[3],
    ),
    (refugium_words::create::W_8_3_NOT_CHOSEN, NOT_CHOSEN),
    (refugium_words::create::W_8_3_NOBODY_YET, NOBODY_YET),
    (refugium_words::create::W_8_3_GLANCE_GUIDED, GLANCE_GUIDED),
    (
        refugium_words::create::W_8_3_GLANCE_ADVANCED,
        GLANCE_ADVANCED,
    ),
    (refugium_words::create::W_8_3_COPY_LABEL, COPY_LABEL),
    (refugium_words::create::W_8_3_COPY_SPOKEN, COPY_SPOKEN),
    (
        refugium_words::create::W_8_3_PEOPLE_INSTRUCTION,
        PEOPLE_INSTRUCTION,
    ),
    (
        refugium_words::create::W_8_3_ROW_COSIGNER_DISABLED,
        ROW_COSIGNER_DISABLED,
    ),
    (
        refugium_words::create::W_8_3_LETTER_IN_OTHER_SET,
        LETTER_IN_OTHER_SET,
    ),
    (refugium_words::create::W_8_3_SET_LABEL_ROLE, SET_LABEL_ROLE),
    (
        refugium_words::create::W_8_3_SEEDS_ITEM_ROLE,
        SEEDS_ITEM_ROLE,
    ),
    (
        refugium_words::create::W_8_3_LETTER_ITEM_ROLE,
        LETTER_ITEM_ROLE,
    ),
    (refugium_words::create::W_8_3_LETTER_HELP, LETTER_HELP),
    (
        refugium_words::create::W_8_3_SHOW_LETTER_TABLE,
        SHOW_LETTER_TABLE,
    ),
    (
        refugium_words::create::W_8_3_HIDE_LETTER_TABLE,
        HIDE_LETTER_TABLE,
    ),
    (refugium_words::create::W_8_3_ROLE_LABEL, ROLE_LABEL),
    (refugium_words::create::W_8_3_NAME_LABEL, NAME_LABEL),
    (refugium_words::create::W_8_3_SEEDS_LABEL, SEEDS_LABEL),
    (
        refugium_words::create::W_8_3_HEIR_MODE_LABEL,
        HEIR_MODE_LABEL,
    ),
    (refugium_words::create::W_8_3_SEALED_LINE, SEALED_LINE),
    (refugium_words::create::W_8_3_OPEN_LINE, OPEN_LINE),
    (refugium_words::create::W_8_3_EXECUTOR_LINE, EXECUTOR_LINE),
    (refugium_words::create::W_8_3_REMOVE_SPOKEN, REMOVE_SPOKEN),
    (
        refugium_words::create::W_8_3_ADD_PARTICIPANT,
        ADD_PARTICIPANT,
    ),
    (
        refugium_words::create::W_8_3_NEW_PARTICIPANT,
        NEW_PARTICIPANT,
    ),
    (
        refugium_words::create::W_8_3_SEATS_INSTRUCTION,
        SEATS_INSTRUCTION,
    ),
    (
        refugium_words::create::W_8_3_NO_TICKED_LETTER,
        NO_TICKED_LETTER,
    ),
    (refugium_words::create::W_8_3_SEED_PILL, SEED_PILL),
    (
        refugium_words::create::W_8_3_SEED_PILL_SPOKEN,
        SEED_PILL_SPOKEN,
    ),
    (
        refugium_words::create::W_8_3_GUIDED_LETTER_REASON,
        GUIDED_LETTER_REASON,
    ),
    (
        refugium_words::create::W_8_3_ADD_PARTICIPANT_FIRST,
        ADD_PARTICIPANT_FIRST,
    ),
    (refugium_words::create::W_8_3_PICK_ROLE, PICK_ROLE),
    (refugium_words::create::W_8_3_MAKE_CREATOR, MAKE_CREATOR),
    (
        refugium_words::create::W_8_3_ONLY_ONE_CREATOR,
        ONLY_ONE_CREATOR,
    ),
    (refugium_words::create::W_8_3_TICK_SEEDS, TICK_SEEDS),
    (refugium_words::create::W_8_3_CHOOSE_SEED, CHOOSE_SEED),
    (
        refugium_words::create::W_8_3_LETTER_FILLS_NO_SEAT,
        LETTER_FILLS_NO_SEAT,
    ),
    (refugium_words::create::W_8_3_HEIR_ANY_TIME, HEIR_ANY_TIME),
    (refugium_words::create::W_8_3_CLEARED_STEP1, CLEARED_STEP1),
    (refugium_words::create::W_8_3_CLEARED_SEATS, CLEARED_SEATS),
    (
        refugium_words::create::W_8_3_KEY_RECORD_TEXT,
        KEY_RECORD_TEXT,
    ),
    (
        refugium_words::create::W_8_3_KEY_RECORD_LABEL,
        KEY_RECORD_LABEL,
    ),
    (
        refugium_words::create::W_8_3_KEY_RECORD_SPOKEN,
        KEY_RECORD_SPOKEN,
    ),
    (refugium_words::create::W_8_3_PATH_LABEL, PATH_LABEL),
    (
        refugium_words::create::W_8_3_SEAT_BLOCK_LINE,
        SEAT_BLOCK_LINE,
    ),
    (
        refugium_words::create::W_8_3_OTHER_CARDS_TITLE,
        OTHER_CARDS_TITLE,
    ),
    (
        refugium_words::create::W_8_3_OTHER_CARDS_TEXT,
        OTHER_CARDS_TEXT,
    ),
    (refugium_words::create::W_8_3_SIBLING_TICK, SIBLING_TICK),
    (
        refugium_words::create::W_8_3_RF_S4_OTHER_CARDS,
        RF_S4_OTHER_CARDS,
    ),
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
        refugium_words::create::MR1_CARD_THIS_REFUGIUM_PLATES_STRINGS,
    ),
    (
        &["NEW_CARD"],
        refugium_words::create::NEW_CARD_A_NEWER_REFUGIUM_PLATE,
    ),
    (
        &[
            "SEEDS",
            "SEEDS_YOU_HOLD",
            "THEIR_SEED",
            "THEIR_OWN_SEED",
            "THEIR_SEEDS",
        ],
        refugium_words::create::SEEDS_SEEDS_YOU_HOLD_THEIR_SEED,
    ),
    (
        &["THEIR_KIT_PLATES", "THEIR_KIT_MK1_PLATES"],
        refugium_words::create::THEIR_KIT_PLATES_THEIR_KIT_MK1,
    ),
    (
        &["EXECUTOR_KIT_PLATES", "EXECUTOR_KIT_SEAT_CHECKS"],
        refugium_words::create::EXECUTOR_KIT_PLATES_EXECUTOR_KIT_SEAT,
    ),
    (
        &["KEY_1", "KEY_2"],
        refugium_words::create::KEY_1_KEY_2_EACH_SEATS,
    ),
    (
        &["THEIR_KIT_SEAT_CHECKS"],
        refugium_words::create::THEIR_KIT_SEAT_CHECKS_THE_SEAT,
    ),
    (
        &["THEIR_KIT_SEAT_LINES"],
        refugium_words::create::THEIR_KIT_SEAT_LINES_THE_LINES,
    ),
    (
        &["XPUB", "FP", "PATH"],
        refugium_words::create::XPUB_FP_PATH_THE_EXTENDED_PUBLIC,
    ),
    (
        &["LANGUAGE"],
        refugium_words::create::LANGUAGE_THE_WORD_LIST_A_KITS,
    ),
    (
        &["HEIGHT", "TIME"],
        refugium_words::create::HEIGHT_TIME_THE_CHAIN_TIPS_HEIGHT,
    ),
    (&["LEAD"], refugium_words::create::LEAD_HOW_FAR_FROM_THE_TIP),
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
    (refugium_words::create::W_4_1_1_SHOW_DETAILS, SHOW_DETAILS),
    (refugium_words::create::W_4_1_1_HIDE_DETAILS, HIDE_DETAILS),
    (
        refugium_words::create::W_8_3_STEP1_DETAILS_LINE,
        STEP1_DETAILS_LINE,
    ),
    (
        refugium_words::create::W_8_3_HEIR1_WAIT_SENTENCE,
        HEIR1_WAIT_SENTENCE,
    ),
    (
        refugium_words::create::W_8_3_PATH_SEE_DETAILS,
        PATH_SEE_DETAILS,
    ),
    (refugium_words::create::W_8_3_SUMMARY_TITLE, SUMMARY_TITLE),
    (
        refugium_words::create::W_8_3_SUMMARY_HEADERS_0,
        SUMMARY_HEADERS[0],
    ),
    (
        refugium_words::create::W_8_3_SUMMARY_HEADERS_1,
        SUMMARY_HEADERS[1],
    ),
    (
        refugium_words::create::W_8_3_SUMMARY_HEADERS_2,
        SUMMARY_HEADERS[2],
    ),
    (
        refugium_words::create::W_8_3_SUMMARY_HEADERS_3,
        SUMMARY_HEADERS[3],
    ),
    (refugium_words::create::W_8_3_KEY_NOT_YET, KEY_NOT_YET),
    (refugium_words::create::W_8_3_KEY_MK1, KEY_MK1),
    (refugium_words::create::W_8_3_KEY_ENTERED, KEY_ENTERED),
    (refugium_words::create::W_8_3_HEIR_SEALED, HEIR_SEALED),
    (refugium_words::create::W_8_3_HEIR_OPEN, HEIR_OPEN),
    (refugium_words::create::W_8_3_HEIR_EXECUTOR, HEIR_EXECUTOR),
    (refugium_words::create::W_8_3_HEIR_NO_MODE, HEIR_NO_MODE),
    (
        refugium_words::create::W_8_3_SUMMARY_COPY_SPOKEN,
        SUMMARY_COPY_SPOKEN,
    ),
    (refugium_words::create::W_8_3_MINT_REFUSED, MINT_REFUSED),
    (
        refugium_words::create::W_8_3_LEAD_WRONG_PATH,
        LEAD_WRONG_PATH,
    ),
    (
        refugium_words::create::W_8_3_LEAD_ONE_SEED_TWO,
        LEAD_ONE_SEED_TWO_LETTERS,
    ),
    (
        refugium_words::create::W_8_3_LEAD_TWO_SEEDS_ONE,
        LEAD_TWO_SEEDS_ONE_LETTER,
    ),
    (refugium_words::create::W_8_3_LEAD_SAME_SEED, LEAD_SAME_SEED),
    (
        refugium_words::create::W_8_3_LEAD_UNUSED_LETTER,
        LEAD_UNUSED_LETTER,
    ),
    (
        refugium_words::create::W_8_3_CORRECT_AT_STEP,
        CORRECT_AT_STEP,
    ),
    (
        refugium_words::create::W_8_3_MINTED_HEADLINE,
        MINTED_HEADLINE,
    ),
    (refugium_words::create::W_8_3_SET_LINE, SET_LINE),
    (refugium_words::create::W_8_3_WHO_CAN_SPEND, WHO_CAN_SPEND),
    (refugium_words::create::W_8_3_TODO_TITLE, TODO_TITLE),
    (refugium_words::create::W_8_3_TODO_SAVE, TODO_SAVE),
    (refugium_words::create::W_8_3_TODO_SEAT, TODO_SEAT),
    (refugium_words::create::W_8_3_TODO_SPOKEN, TODO_SPOKEN),
    (
        refugium_words::create::W_8_3_KEEP_COPY_TITLE,
        KEEP_COPY_TITLE,
    ),
    (refugium_words::create::W_8_3_KEEP_COPY_TEXT, KEEP_COPY_TEXT),
    (refugium_words::create::W_8_3_SAVED_TO, SAVED_TO),
    (
        refugium_words::create::W_8_3_SAVE_DEFAULT_NAME,
        SAVE_DEFAULT_NAME,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_INTRO,
        PLACEHOLDER_INTRO,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_0,
        PLACEHOLDER_LINES[0].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_1,
        PLACEHOLDER_LINES[1].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_2,
        PLACEHOLDER_LINES[2].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_3,
        PLACEHOLDER_LINES[3].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_4,
        PLACEHOLDER_LINES[4].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_5,
        PLACEHOLDER_LINES[5].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_6,
        PLACEHOLDER_LINES[6].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_7,
        PLACEHOLDER_LINES[7].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_8,
        PLACEHOLDER_LINES[8].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_9,
        PLACEHOLDER_LINES[9].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_10,
        PLACEHOLDER_LINES[10].1,
    ),
    (
        refugium_words::create::W_8_3_PLACEHOLDER_LINES_11,
        PLACEHOLDER_LINES[11].1,
    ),
    (
        refugium_words::create::W_8_3_PLATES_TO_ENGRAVE,
        PLATES_TO_ENGRAVE,
    ),
    (refugium_words::create::W_8_3_KIT_TITLE, KIT_TITLE),
    (
        refugium_words::create::W_8_3_KIT_PLAIN_TITLE,
        KIT_PLAIN_TITLE,
    ),
    (refugium_words::create::W_8_3_KIT_ROLE_LINE, KIT_ROLE_LINE),
    (refugium_words::create::W_8_3_SEALED_TAG, SEALED_TAG),
    (refugium_words::create::W_8_3_NO_CARD_LINE, NO_CARD_LINE),
    (
        refugium_words::create::W_8_3_NO_CARD_LINE_EXECUTOR,
        NO_CARD_LINE_EXECUTOR_KIT,
    ),
    (refugium_words::create::W_8_3_SHOW_KIT_NOTES, SHOW_KIT_NOTES),
    (refugium_words::create::W_8_3_HIDE_KIT_NOTES, HIDE_KIT_NOTES),
    (
        refugium_words::create::W_8_3_CHECKLIST_SENTENCE,
        CHECKLIST_SENTENCE,
    ),
    (refugium_words::create::W_8_3_SHOW_CHECKLIST, SHOW_CHECKLIST),
    (refugium_words::create::W_8_3_HIDE_CHECKLIST, HIDE_CHECKLIST),
    (
        refugium_words::create::W_8_3_SHOW_OTHER_LINES,
        SHOW_OTHER_LINES,
    ),
    (
        refugium_words::create::W_8_3_HIDE_OTHER_LINES,
        HIDE_OTHER_LINES,
    ),
    (refugium_words::create::W_8_3_TILE_KINDS_0, TILE_KINDS[0]),
    (refugium_words::create::W_8_3_TILE_KINDS_1, TILE_KINDS[1]),
    (refugium_words::create::W_8_3_TILE_KINDS_2, TILE_KINDS[2]),
    (refugium_words::create::W_8_3_CARD_MARK, CARD_MARK),
];

// ---- W2 (design/SPEC_w2_mr_gui_sitting.md §W2-17): step 4's sitting page. Each
// constant is the text of the id in its name; a text with `<...>` fills is a
// function that takes each fill. Phase A step A1 uses these.

/// W2-S-04 (warning): a Co-signer seed grown from root 1; `row_title` is `<row title>`.
pub fn w2_s_04(row_title: &str) -> String {
    refugium_words::create::GROWN_FROM_ROOT_1_THE_CREATORS.replace("<row title>", row_title)
}
/// W2-S-10 (radio): one block of the BIP-39 English list.
pub fn w2_s_10(l: char, first: &str, last: &str) -> String {
    refugium_words::create::L_FIRST_WORD_TO_LAST_WORD
        .replace("<L>", &l.to_string())
        .replace("<first word>", first)
        .replace("<last word>", last)
}
/// W2-S-12 (warning): a brought seed not known yet; `list` is `<list>`.
pub fn w2_s_12(list: &str) -> String {
    refugium_words::create::NOT_KNOWN_YET_IF_THIS_SEEDS.replace("<list>", list)
}
/// W2-S-14 (hint): a seed's letter moved for a brought seed's answer.
pub fn w2_s_14(from: char, to: char, brought: &str) -> String {
    refugium_words::create::LETTER_MOVED_FROM_L_TO_M
        .replace("<L>", &from.to_string())
        .replace("<M>", &to.to_string())
        .replace("<brought seed title>", brought)
}
/// W2-S-15 (description): a letter another brought seed's answer holds.
pub fn w2_s_15(l: char, other: &str) -> String {
    refugium_words::create::L_IS_ALREADY_OTHER_SEED_TITLE
        .replace("<L>", &l.to_string())
        .replace("<other seed title>", other)
}
/// W2-R-01 (body): the root's line; `creator_title` is `<Creator's row title>`, `letters` is `<letters>`.
pub fn w2_r_01(creator_title: &str, letters: &str) -> String {
    refugium_words::create::ROOT_1_CREATORS_ROW_TITLE_CREATOR
        .replace("<Creator's row title>", creator_title)
        .replace("<letters>", letters)
}
/// W2-PC-01 (body): the plate count; `n` is `<n>`, `parts` is `<parts>`.
pub fn w2_pc_01(n: &str, parts: &str) -> String {
    refugium_words::create::BLANK_PLATES_FOR_THE_SITTING_N
        .replace("<n>", n)
        .replace("<parts>", parts)
}

// ---- W2 phase A, steps A3 to A6: the sitting's texts (§W2-17), verbatim; a `<...>` is filled by the caller.
/// W2-SI-01 (body).
pub const W2_SI_01: &str = "Approve, then run the sitting from the approval file (refugium-approval-<id>.json; on a USB drive for an offline computer). Every holder whose seed is drawn or brought types it there, with no one else looking.";
/// W2-SI-02 (body).
pub const W2_SI_02: &str = "The sitting opened in a terminal. When it finishes, return here. Follow any comparison prompt before accepting the wallet.";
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
    refugium_words::create::HOLDER_BRINGS_THIS_PHONE_WALLETS_SEED
        .replace("<holder>", holder)
        .replace("<parent title>", parent_title)
}

// ---- W2 phase B, step B4: spend or watch (§W2-13, §W2-17).
/// W2-W-04 (body); `account` is `<account>`, `BIP <n>`.
pub fn w2_w_04(account: &str) -> String {
    refugium_words::create::WATCHING_THE_PHONE_WALLET_ITS_FIRST.replace("<account>", account)
}

// ---- W2 phase B, step B3: the closing check (§W2-12, W1T §T19.3 items 4 and 8).

// ---- W2 phase B, step B2: no phone wallet from the sitting (§W2-12, §W2-17).
/// W2-H-03 (warning); `l` is `<L>`.
pub fn w2_h_03(l: char) -> String {
    refugium_words::create::THE_SITTING_MADE_NO_PHONE_WALLET.replace("<L>", &l.to_string())
}
/// W2-H-07 (warning); `l` is `<L>`.
pub fn w2_h_07(l: char) -> String {
    refugium_words::create::THE_SITTING_MADE_NO_PHONE_WALLET_2.replace("<L>", &l.to_string())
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

/// W2-V-04 (body).
pub const W2_V_04: &str =
    "Type exactly: <holder> checked plate <TITLE> at their kit and it matched";
