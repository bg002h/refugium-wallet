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
    /// One of the preset cards (today's flow).
    #[default]
    Preset,
    /// The fourth card, Build my own.
    BuildMyOwn,
}

/// The name of the Build my own card in step 1's card list.
pub const BMO_CARD: &str = "build-my-own";

/// The Build my own card's title (S4-1).
pub const BMO_CARD_TITLE: &str = "Build my own";

/// The Build my own card's lines (S4-1), one per line.
pub const BMO_CARD_LINES: [&str; 2] = [
    "You choose the people first, then each refuge and who can spend from it.",
    "Up to 8 refuges in one Refugium.",
];

/// Build my own's rail titles, steps 1 to 10 (S4-2).
pub const BMO_STEP_TITLES: [&str; 10] = [
    "Start",
    "People and roles",
    "Refuges",
    "Seeds and keys",
    "Check and mint",
    "Backup kits",
    "Engrave",
    "Closing sitting",
    "Register signers",
    "First address",
];

/// Build my own's page titles, steps 1 to 6 (S4-2); steps 7 to 10 have none.
pub const BMO_PAGE_TITLES: [&str; 6] = [
    "Who can spend, and when?",
    "Who is in this Refugium?",
    "What goes in each refuge?",
    "Bring each seat's public key",
    "Check, then mint the Refugium",
    "Backup kits",
];

/// Step 2's instruction (S4-3), in place of today's.
pub const BMO_PEOPLE_INSTRUCTION: &str = "Add each person who will hold a key, starting with yourself. Tick their roles and type their name.";
/// The label over a person's role boxes (S4-3).
pub const ROLES_LABEL: &str = "Roles";
/// Step 2's "Add a person" button (S4-3).
pub const ADD_PERSON: &str = "Add a person";
/// Step 2's intro (S4-2).
pub const BMO_INTRO_2: &str = "Add everyone who will hold a key or be an executor, starting with yourself, and tick each one's roles. Names stay on this computer and never go on a plate.";

/// Step 3's intro (S4-2).
pub const BMO_INTRO_3: &str = "A refuge is one wallet with its own coins. Put each refuge where it fits: small and cheap to spend at the top, large and costlier to spend at the bottom. Then say who can spend from it, and when.";

/// Step 5's intro (S4-2): today's step 4 intro with "steps 1 to 4".
pub const BMO_INTRO_5: &str = "Mint reads the current block from your node, then makes the Refugium (mr1) and every kit's notes on this computer from what you entered at steps 1 to 4. Nothing is engraved, and nothing is sent to anyone.";

/// The cleared-keys notice after a step 1 change (S4-7 "Inherited texts").
pub const BMO_CLEARED_STEP1: &str =
    "A change at step 1 cleared every key record at step 4: paste each again there.";
/// The cleared-keys notice after a change to some seats (S4-7 "Inherited texts").
pub const BMO_CLEARED_SEATS: &str = "A change cleared the key record of <the seat names, by the \
current preset's names, in seat order, joined by ', '> at step 4: paste each again there.";
/// Mint's gate reason while the other-cards tick is unticked (S4-7 "Inherited texts").
pub const BMO_MINT_WAITS_OTHER_CARDS: &str =
    "Mint waits for your answer about other cards (step 4).";

/// The Creator's kit card's emergency plate line (S6-4), with `<E>` and `<M>` put in.
pub const KIT_EMERGENCY_LINE: &str = "Keep seed plate <E> in a different place from seed plate <M>; an emergency key kept with your main seed adds no safety.";
/// The whole-file Save's label once the kept card is saved (S6-T5).
pub const SAVED_AGAIN_WHOLE: &str = "Saved. Save again…";
/// A kit card's save button (S6-T6).
pub const SAVE_KIT_NOTES: &str = "Save this kit's notes";
/// A kit card's save button once its notes are saved (S6-T7).
pub const SAVED_AGAIN_KIT: &str = "Saved. Save again";
/// Step 6's closing line (S6-T8, walk K6), under the end note.
pub const KITS_CLOSING_LINE: &str = "Next, on the offline computer: engrave each plate, check each kit with `mr verify`, then hand each person their kit. The kit notes name the exact commands. `mr procedure` lists the procedure pages.";
/// Step 6's intro (S6-T2, walk K1).
pub const BMO_INTRO_6: &str = "Each person gets a kit made for them. A person's kit lets them recover what their own spending paths reach. Engrave these plates, then give each person their kit. Refugium Wallet does not engrave in this version.";

/// The kicker (S4-2): "STEP <n in Roman> OF X".
pub const BMO_KICKER: &str = "STEP <n in Roman> OF X";

/// The kicker, spoken (S4-2).
pub const BMO_KICKER_SPOKEN: &str = "Step <n> of 10";

/// Build my own's Continue texts for steps 1 to 4 (S4-2).
pub fn continue_label(to: u8) -> String {
    format!("Continue to {}", BMO_STEP_TITLES[usize::from(to - 1)])
}

/// Build my own's Back texts for steps 2 to 5 (S4-2).
pub fn back_label(to: u8) -> String {
    super::texts::back_to(to, BMO_STEP_TITLES[usize::from(to - 1)])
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
pub const GATE_CREATOR_ONLY: &str =
    "<row title> is the Creator, who holds no other role: untick their other roles.";

/// Gate item 6 (S4-3), titles equal.
pub const GATE_DUPLICATE_EQUAL: &str =
    "Two people are called \"<row title>\": give each their own name.";

/// Gate item 6 (S4-3), titles that differ only in letter case.
pub const GATE_DUPLICATE_CASE: &str = "Two people are called \"<earlier row title>\" and \"<later row title>\": names that differ only in capitals count as one. Give each their own name.";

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
            Band::Everyday => {
                "Small amounts you spend often: one key, no wait, the cheapest to spend."
            }
            Band::Middle => "Savings: a wait, a multisig, or both.",
            Band::Vault => {
                "Most of your coins: heirs, an emergency key and long waits. The costliest to spend."
            }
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
            Band::Everyday => "Everyday",
            Band::Middle => "Middle",
            Band::Vault => "Vault",
        }
    }
}

/// A refuge's id (stable while it exists).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RefugeId(pub u32);

/// Refuge name refusal 1 (S4-4).
pub const NAME_EMPTY: &str = "Type a name for this refuge.";
/// Refuge name refusal 2.
pub const NAME_LONG: &str = "A refuge name has at most 40 characters.";
/// Refuge name refusal 3.
pub const NAME_OUTER_SPACE: &str = "A refuge name cannot start or end with a space.";
/// Refuge name refusal 4.
pub const NAME_CONTROL: &str =
    "A refuge name cannot hold a tab, a line break or another control character.";
/// Refuge name refusal 5.
pub const NAME_DUPLICATE: &str = "Another refuge is named \"<name>\": give each its own name.";

/// The axis line above the Everyday band (S4-4).
pub const AXIS_ABOVE: &str = "Smaller pool, cheaper to spend";
/// The axis line below the Vault band (S4-4).
pub const AXIS_BELOW: &str = "Larger pool, costlier to spend";
/// W22's warning (S4-4), shown once on the page.
pub const W22_WARNING: &str =
    "Dates are estimates: a block height can be reached earlier or later than the date shown.";
/// The reason the offers and "Add a refuge here" are disabled at 8 refuges (S4-4).
pub const CAP_REASON: &str = "A Refugium holds at most 8 refuges.";
/// S4-8 (§PM-13 A2): why a refuge's classic Slot table pill is disabled.
pub const CLASSIC_NEEDS_LOCK: &str =
    "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.";
/// The wait, in blocks, that M1 and M3 give (U12).
pub const OFFER_WAIT: u32 = 13_140;
/// "Add a refuge here" (S4-4).
pub const ADD_REFUGE_HERE: &str = "Add a refuge here";
/// The refuge name field's label (S4-4).
pub const REFUGE_NAME_LABEL: &str = "Refuge name";
/// A refuge with no path: its add button (W72).
pub const ADD_FIRST_PATH: &str = "Add the first spending path";
/// A refuge with a path: its add button.
pub const ADD_PATH: &str = "Add a spending path";
/// A refuge's remove button.
pub const REMOVE_REFUGE: &str = "Remove refuge";
/// A path row's buttons.
pub const PATH_EDIT: &str = "Edit";
/// A path row's remove button.
pub const PATH_REMOVE: &str = "Remove";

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
