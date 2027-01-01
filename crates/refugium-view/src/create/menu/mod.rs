//! The "Build my own" entry of Create (design/SPEC_w14s2_s4_create.md, S4):
//! its texts, its rail and its state. A pure model, like [`super::CreateModel`],
//! which holds it and switches on [`Entry`].

pub mod checks;
pub mod consent;
pub mod derive;
pub mod mint;
pub mod path;
pub mod people;
pub mod plane;
pub mod seedpage;
pub mod seeds;

/// Which entry the setup was started from (S4-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Entry {
    /// Every Shape: the people and refuges are the plane (SH-1a).
    #[default]
    BuildMyOwn,
}

/// The name of the Build my own card in step 1's card list.
pub const BMO_CARD: &str = "build-my-own";

/// The Build my own card's title (S4-1).
pub const BMO_CARD_TITLE: &str = refugium_words::create::BUILD_MY_OWN;

/// The Build my own card's lines (S4-1), one per line.
pub const BMO_CARD_LINES: [&str; 2] = [
    "You choose the people first, then each refuge and who can spend from it.",
    "Up to 8 refuges in one Refugium.",
];

/// The rail titles, steps 1 to 6 (DS-1).
pub const BMO_STEP_TITLES: [&str; 6] = [
    "Start",
    "People and roles",
    "Refuges",
    "Seeds",
    "Sitting",
    "Open",
];

/// The page titles, steps 1 to 6 (S4-2, DS-1).
pub const BMO_PAGE_TITLES: [&str; 6] = [
    "Who can spend, and when?",
    "Who is in this Refugium?",
    "What goes in each refuge?",
    "How each seed is made",
    "Sitting",
    "Open",
];

/// Step 2's instruction (S4-3), in place of today's.
pub const BMO_PEOPLE_INSTRUCTION: &str = refugium_words::create::ADD_EACH_PERSON_WHO_WILL_HOLD;
/// The label over a person's role boxes (S4-3).
pub const ROLES_LABEL: &str = refugium_words::create::ROLES;
/// Step 2's "Add a person" button (S4-3).
pub const ADD_PERSON: &str = refugium_words::create::ADD_A_PERSON;
/// Step 2's intro (S4-2).
pub const BMO_INTRO_2: &str = refugium_words::create::ADD_EVERYONE_WHO_WILL_HOLD_A;

/// Step 3's intro (S4-2).
pub const BMO_INTRO_3: &str = refugium_words::create::A_REFUGE_IS_ONE_WALLET_WITH;

/// Step 5's intro (S4-2): today's step 4 intro with "steps 1 to 4".
pub const BMO_INTRO_5: &str = refugium_words::create::MINT_READS_THE_CURRENT_BLOCK_FROM;

/// The cleared-keys notice after a step 1 change (S4-7 "Inherited texts").
pub const BMO_CLEARED_STEP1: &str = refugium_words::create::A_CHANGE_AT_STEP_1_CLEARED;
/// The cleared-keys notice after a change to some seats (S4-7 "Inherited texts").
pub const BMO_CLEARED_SEATS: &str = refugium_words::create::A_CHANGE_CLEARED_THE_KEY_RECORD;

/// The Creator's kit card's emergency plate line (S6-4), with `<E>` and `<M>` put in.
pub const KIT_EMERGENCY_LINE: &str = refugium_words::create::KEEP_SEED_PLATE_E_IN_A;
/// The whole-file Save's label once the kept card is saved (S6-T5).
pub const SAVED_AGAIN_WHOLE: &str = refugium_words::create::SAVED_SAVE_AGAIN;
/// A kit card's save button (S6-T6).
pub const SAVE_KIT_NOTES: &str = refugium_words::create::SAVE_THIS_KITS_NOTES;
/// A kit card's save button once its notes are saved (S6-T7).
pub const SAVED_AGAIN_KIT: &str = refugium_words::create::SAVED_SAVE_AGAIN_2;
/// Build my own step 6's closing line (T-CE-42, in place of S6-T8).
pub const KITS_CLOSING_LINE: &str = refugium_words::create::NEXT_VERIFY_EACH_SELECTED_BACKUP_CHECK;

/// The kicker (S4-2): "STEP <n> OF 6".
pub const BMO_KICKER: &str = refugium_words::create::CREATE_A_REFUGIUM_STEP_N_OF;

/// The kicker, spoken (S4-2).
pub const BMO_KICKER_SPOKEN: &str = refugium_words::create::STEP_N_OF_6;

/// Build my own's Continue texts for steps 1 to 4 (S4-2).
pub fn continue_label(to: u8) -> String {
    refugium_words::create::continue_to_4(
        BMO_STEP_TITLES
            .get(usize::from(to - 1))
            .copied()
            .unwrap_or_default(),
    )
}

/// Build my own's Back texts for steps 2 to 5 (S4-2).
pub fn back_label(to: u8) -> String {
    super::texts::back_to(
        to,
        BMO_STEP_TITLES
            .get(usize::from(to - 1))
            .copied()
            .unwrap_or_default(),
    )
}

/// One pill of "How this heir's card is kept" (S4-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeirPill {
    /// The mode the pill sets.
    pub card: super::HeirCard,
    /// Its label: "Sealed", "Open" or "Executor: <row title>".
    pub label: String,
}

/// Gate item 5 (S4-3): a Creator row with another role ticked.
pub const GATE_CREATOR_ONLY: &str = refugium_words::create::ROW_TITLE_IS_THE_CREATOR_WHO;

/// Gate item 6 (S4-3), titles equal.
pub const GATE_DUPLICATE_EQUAL: &str = refugium_words::create::TWO_PEOPLE_ARE_CALLED_ROW_TITLE;

/// Gate item 6 (S4-3), titles that differ only in letter case.
pub const GATE_DUPLICATE_CASE: &str = refugium_words::create::TWO_PEOPLE_ARE_CALLED_EARLIER_ROW;

/// A band of the plane (S4-4), top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Band {
    /// Small amounts spent often.
    Everyday,
    /// Savings.
    Middle,
    /// Most of the coins.
    Vault,
}

impl Band {
    /// The bands, top to bottom.
    pub const ALL: [Band; 3] = [Band::Everyday, Band::Middle, Band::Vault];

    /// The band's caption (S4-4 table, PROVISIONAL, Q11).
    pub fn caption(self) -> &'static str {
        match self {
            Band::Everyday => refugium_words::create::SMALL_AMOUNTS_YOU_SPEND_OFTEN_ONE,
            Band::Middle => refugium_words::create::SAVINGS_A_WAIT_A_MULTISIG_OR,
            Band::Vault => refugium_words::create::MOST_OF_YOUR_COINS_HEIRS_AN,
        }
    }

    /// The band's offers, top to bottom (S4-4 table).
    pub fn offers(self) -> &'static [Offer] {
        match self {
            Band::Everyday => &[Offer::Everyday],
            Band::Middle => &[Offer::M1, Offer::M2, Offer::M3],
            Band::Vault => &[],
        }
    }

    /// The band's title, also the first default refuge name.
    pub fn title(self) -> &'static str {
        match self {
            Band::Everyday => refugium_words::create::EVERYDAY,
            Band::Middle => refugium_words::create::MIDDLE,
            Band::Vault => refugium_words::create::VAULT,
        }
    }
}

/// A refuge's id (stable while it exists).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RefugeId(pub u32);

/// Refuge name refusal 1 (S4-4).
pub const NAME_EMPTY: &str = refugium_words::create::TYPE_A_NAME_FOR_THIS_REFUGE;
/// Refuge name refusal 2.
pub const NAME_LONG: &str = refugium_words::create::A_REFUGE_NAME_HAS_AT_MOST;
/// Refuge name refusal 3.
pub const NAME_OUTER_SPACE: &str = refugium_words::create::A_REFUGE_NAME_CANNOT_START_OR;
/// Refuge name refusal 4.
pub const NAME_CONTROL: &str = refugium_words::create::A_REFUGE_NAME_CANNOT_HOLD_A;
/// Refuge name refusal 5.
pub const NAME_DUPLICATE: &str = refugium_words::create::ANOTHER_REFUGE_IS_NAMED_NAME_GIVE;

/// The axis line above the Everyday band (S4-4).
pub const AXIS_ABOVE: &str = refugium_words::create::SMALLER_POOL_CHEAPER_TO_SPEND;
/// The axis line below the Vault band (S4-4).
pub const AXIS_BELOW: &str = refugium_words::create::LARGER_POOL_COSTLIER_TO_SPEND;
/// W22's warning (S4-4), shown once on the page.
pub const W22_WARNING: &str = refugium_words::create::DATES_ARE_ESTIMATES_A_BLOCK_HEIGHT;
/// The reason the offers and "Add a refuge here" are disabled at 8 refuges (S4-4).
pub const CAP_REASON: &str = refugium_words::create::A_REFUGIUM_HOLDS_AT_MOST_8;
/// S4-8 (§PM-13 A2): why a refuge's classic Slot table pill is disabled.
pub const CLASSIC_NEEDS_LOCK: &str = refugium_words::create::CLASSIC_NEEDS_A_LOCK_GIVE_ONE;
/// The wait, in blocks, that M1 and M3 give (U12).
pub const OFFER_WAIT: u32 = 13_140;
/// "Add a refuge here" (S4-4).
pub const ADD_REFUGE_HERE: &str = refugium_words::create::ADD_REFUGE_HERE;
/// The refuge name field's label (S4-4).
pub const REFUGE_NAME_LABEL: &str = refugium_words::create::REFUGE_NAME_LABEL;
/// A refuge with no path: its add button (W72).
pub const ADD_FIRST_PATH: &str = refugium_words::create::ADD_THE_FIRST_SPENDING_PATH;
/// A refuge with a path: its add button.
pub const ADD_PATH: &str = refugium_words::create::ADD_A_SPENDING_PATH;
/// A refuge's remove button.
pub const REMOVE_REFUGE: &str = refugium_words::create::REMOVE_REFUGE;

/// One offer of a band (S4-4): a button that adds a refuge with its first path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Everyday: "Add: <creator> alone, any time".
    Everyday,
    /// M1: "Add: <creator> alone after a wait".
    M1,
    /// M2: "Add: <creator> in a multisig".
    M2,
    /// M3: "Add: a multisig with a wait".
    M3,
}

impl Offer {
    /// Every offer, in the order of the S4-4 table.
    pub const ALL: [Offer; 4] = [Offer::Everyday, Offer::M1, Offer::M2, Offer::M3];
}

/// One part of a refuge's card, in order (S4-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefugePart {
    /// "Refuge name" and its field.
    Name,
    /// The spending path rows (shown while the refuge has a path).
    Paths,
    /// The refuge's warnings (S4-6), when it has any.
    Warnings,
    /// "Add the first spending path" or "Add a spending path".
    AddPath,
    /// "Remove refuge".
    Remove,
}

/// Seed groups in the exact request that made a set of kit cards.
#[derive(Clone, Debug, Default)]
pub(crate) struct SeedLetters {
    pub emergency: Option<(Vec<char>, char)>,
    pub several: Vec<(String, &'static str, Vec<char>)>,
}

pub(crate) fn plate_letters(letters: &[char]) -> String {
    path::join_names(&letters.iter().map(char::to_string).collect::<Vec<_>>())
}

/// Use the same words on a card and the corresponding printed page.
pub(crate) fn separation_line(letters: &[char], with_root: bool) -> Option<String> {
    use refugium_words::create as text;
    match (letters, with_root) {
        ([], _) | ([_], false) => None,
        ([one], true) => Some(text::keep_root_and_seed_plate_apart(one)),
        (_, true) => Some(text::keep_root_and_seed_plates_apart(plate_letters(
            letters,
        ))),
        (_, false) => Some(text::keep_seed_plates_apart(plate_letters(letters))),
    }
}
