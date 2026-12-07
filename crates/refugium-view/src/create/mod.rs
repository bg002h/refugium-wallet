//! Create this round (plan lane D23, D23-3; UI spec §8.3, §8.4): steps 1 to
//! 5 on the real `api::create`, steps 6 to 9 shown disabled. A pure model:
//! the screens show what it gives and forward the holder's edits; it reads
//! no clock and has no timer. Its two calls ([`run`]) run on a thread the
//! caller gives `mr_codec::par::STACK_BYTES` of stack, and Mint is a job of
//! the session's [`Node`] (§4.2.1 "One Core job at a time").
//!
//! This phase's STOPs, as decided (`design/agent-reports/
//! gui-d23-3-stops-decided.md`; the PROVISIONAL ones are FOLLOWUPS
//! `gui-d23-3-provisional-stops`, owed to Brian): 1 (the consent tick takes
//! Mint's gate; ratified), 2 (switched by Brian 2026-10-20 to A′, spec
//! [D24-E3]: an untick, or Advanced to Guided dropping a ticked consent,
//! keeps a Minted card, and Save waits, [`CreateModel::save_gate`], until
//! every consent the card was minted under is ticked again; that re-tick
//! runs no job), 3 (the refusal panel goes when a Mint job starts or the
//! card clears; ratified), 4 (the sibling question is always answered;
//! bound), 6 (switched by Brian 2026-10-20 to B, spec [D24-E4]: a row keeps
//! the number it took with its role, and a newly roled row takes the lowest
//! free one), 7 (the save dialog's texts; "Go back" bound, the rest
//! ratified) and 8 (steps 1 to 3's inputs are disabled while a Mint runs,
//! [`CreateModel::inputs_gate`]; ratified; a Mint whose inputs changed while
//! it ran still shows no result, as a defence). The FOLLOWUPS sections
//! `gui-d23-3-provisional-stops` and `gui-d23-2-provisional-stops` record
//! Brian's rulings.

mod backups;
pub mod cards;
mod draft;
pub mod finish;
pub mod first_address;
mod keys;
pub mod kits;
pub mod late;
pub mod menu;
pub mod minted;
mod overview;
pub mod phone;
mod preset_set;
pub mod public_kit;
pub mod refusal;
pub mod register;
pub mod replay;
pub mod run;
pub mod seats;
pub mod sitting;
pub mod summary;
pub mod texts;
pub mod warnings;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use mr_codec::api::MintedCard;
use mr_codec::app::create::TEMPLATE_PRESETS;
use refugium_node::node::{Node, NodeState, Tip};

use crate::dashboard::format::Dating;
use crate::mr_panel::{LegendContext, Panel, Shown};
use crate::wizard::texts::fill;

pub use keys::KeyField;
pub use menu::Entry;
pub use overview::{
    CheckItem, DELETE_LAST_REASON, GoesTo, PRESET_CANNOT_ADD, RefugeRow, StartFrom,
};

/// The Create draft's schema number (refuges live in the draft's plane; unchanged).
pub const DRAFT_SCHEMA: u64 = draft::SCHEMA;
pub use register::{
    RefugeChoice, RegisterView, Registration, RegistrationFile, SeatView, TickView,
};
pub use replay::{MintReplay, ReplayCall, ReplayDone, run_replay};
pub use run::{
    CreateApi, MintCall, MintDone, NETWORK, PathCall, PathDone, RealApi, run_mint, run_path_call,
};
pub use texts::*;

/// The header switch (§8): Guided by default; Manual is not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// The three `wsh` presets, slot table `none`.
    Guided,
    /// Adds the `-tr` forms and the slot table `classic`.
    Advanced,
}

/// The slot table (`preset`): `none`, or `classic` in Advanced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotTable {
    /// `none`.
    None,
    /// `classic`.
    Classic,
}

impl SlotTable {
    /// mr's name.
    pub fn name(self) -> &'static str {
        match self {
            SlotTable::None => "none",
            SlotTable::Classic => "classic",
        }
    }
}

/// A participant's role (§8 step 2; the helper is shown as "Executor").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The creator.
    Creator,
    /// A co-signer.
    Cosigner,
    /// An heir.
    Heir,
    /// mr's helper, shown as "Executor".
    Helper,
}

impl Role {
    /// Every role, in step 2's order.
    pub const ALL: [Role; 4] = [Role::Creator, Role::Cosigner, Role::Heir, Role::Helper];

    /// mr's name (`<token>=<name>:<L,…>`).
    pub fn name(self) -> &'static str {
        match self {
            Role::Creator => "creator",
            Role::Cosigner => "cosigner",
            Role::Heir => "heir",
            Role::Helper => "helper",
        }
    }

    /// As step 2 shows it (§8).
    pub fn label(self) -> &'static str {
        match self {
            Role::Creator => "Creator",
            Role::Cosigner => "Co-signer",
            Role::Heir => "Heir",
            Role::Helper => "Executor",
        }
    }

    /// The role of mr's name.
    pub fn from_name(name: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// A participant row's id (stable across edits).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RowId(pub u32);

/// An heir's card mode (mr1 §5c; §9: sealed by default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeirCard {
    /// `sealed`.
    Sealed,
    /// `executor:<helper token>`: the helper row named.
    Executor(Option<RowId>),
    /// `open`.
    Open,
}

/// The four consents this round offers (§8.3 "Consents at step 4").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consent {
    /// `same_seed`.
    SameSeed,
    /// `reorder_slot`.
    ReorderSlot,
    /// `lockup_slot`.
    LockupSlot,
    /// `lockup_no_window`.
    LockupNoWindow,
    /// `hot_cold_seed` (Build my own, S4-8).
    HotColdSeed,
}

impl Consent {
    /// The four, in the request's order.
    pub const ALL: [Consent; 4] = [
        Consent::SameSeed,
        Consent::ReorderSlot,
        Consent::LockupSlot,
        Consent::LockupNoWindow,
    ];

    /// mr's flag: a refusal "names" the consent when its `mr: ` line or its
    /// `override: ` line holds it (UI §8.3); the tick's label.
    pub fn flag(self) -> &'static str {
        match self {
            Consent::SameSeed => "--same-seed",
            Consent::ReorderSlot => "--reorder-slot",
            Consent::LockupSlot => "--lockup-slot",
            Consent::LockupNoWindow => "--lockup-no-window",
            Consent::HotColdSeed => "--hot-cold-seed",
        }
    }

    /// The five, in the request's order.
    pub const EVERY: [Consent; 5] = [
        Consent::SameSeed,
        Consent::ReorderSlot,
        Consent::LockupSlot,
        Consent::LockupNoWindow,
        Consent::HotColdSeed,
    ];

    /// The consent of mr's flag.
    pub fn from_flag(flag: &str) -> Option<Consent> {
        Consent::EVERY.into_iter().find(|c| c.flag() == flag)
    }

    fn index(self) -> usize {
        match self {
            Consent::SameSeed => 0,
            Consent::ReorderSlot => 1,
            Consent::LockupSlot => 2,
            Consent::LockupNoWindow => 3,
            Consent::HotColdSeed => 4,
        }
    }
}

/// Whether an input that starts a job may be pressed, and why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    /// Enabled.
    pub enabled: bool,
    /// The reason shown beside it while disabled.
    pub reason: Option<String>,
}

impl Gate {
    pub(crate) fn on() -> Gate {
        Gate {
            enabled: true,
            reason: None,
        }
    }
    pub(crate) fn off(reason: impl Into<String>) -> Gate {
        Gate {
            enabled: false,
            reason: Some(reason.into()),
        }
    }
}

/// Step 3's path line (§8.3 "The path for each seat").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathLine {
    /// The node is not Synced, or no call has given a result yet.
    Waiting(String),
    /// mr's path line, with the call's panel and its legend, shown under
    /// step 3's "Show details" [D24-E20].
    Paths {
        /// The line beginning `mr: create needs a key for every seat:`.
        line: String,
        /// The call's panel "What mr printed": every line it printed.
        panel: Panel,
        /// The panel's legend lines, the `Create` context's [D24-E29].
        legend: Vec<&'static str>,
        /// The panel's warning lines, shown above "Show details" [D24-E35 (a)].
        warnings: Vec<warnings::WarningLine>,
    },
    /// Any other result, shown as step 4 shows a refusal or usage result.
    Other {
        /// "Correct what mr names before the paths can be shown."
        heading: &'static str,
        /// The result's state and panel.
        shown: Shown,
        /// The legend lines its panel names.
        legend: Vec<&'static str>,
        /// The panel's warning lines, shown above "Show details" [D24-E35 (a)].
        warnings: Vec<warnings::WarningLine>,
    },
}

/// One "Show details" disclosure of Create (§4.1.1 "\"Show details\""
/// [D24-E20]; PROVISIONAL P-23): each keeps its own state for the session
/// and makes no call (R-2). A kit's notes keep theirs by the kit's token
/// and role word (§PM-6).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Disclosure {
    /// Step 1's details.
    Step1,
    /// Step 3's path call panel.
    Step3,
    /// Step 4's refusal or usage result before Minted.
    Step4Result,
    /// The Minted section's.
    Minted,
    /// "This Mint was refused"'s.
    Refused,
    /// Step 5: one kit's notes, by its token and mr's role word.
    KitNotes(String, String),
    /// Step 5: the closing checklist.
    Checklist,
    /// Step 5: mr's other plate lines.
    OtherLines,
}

/// The Minted state (§8.3 "What step 4 shows from the `Outcome`").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MintedView {
    /// "Set id".
    pub set_id: String,
    /// "Card digest".
    pub digest: String,
    /// "Card": each string on its own line.
    pub strings: Vec<String>,
    /// The panel "What mr printed".
    pub panel: Panel,
    /// The panel's legend lines, the Minted context's.
    pub legend: Vec<&'static str>,
    /// The tip of the Mint request that gave this card [D24-E27].
    pub tip: Tip,
    /// "Set <set id>, minted at block <h>."
    pub set_line: String,
    /// "Who can spend, and when": its lines, dated at the Mint's tip.
    pub who_can_spend: Vec<String>,
    /// The panel's `warning: ` lines but mr's set-end line, each with
    /// whether the tip note stands under it (`warnings::warning_lines`).
    pub warnings: Vec<warnings::WarningLine>,
    /// The placeholder legend (R-6).
    pub placeholders: Vec<&'static str>,
}

/// What step 5 shows (§8.3 "What step 5 shows" [D24-E28]; P-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step5 {
    /// The closing checklist (item 4), under its disclosure.
    pub checklist: Vec<String>,
    /// "Plates to engrave: <total>" (item 1).
    pub total: Option<String>,
    /// One card per kit (item 2).
    pub cards: Vec<kits::KitCard>,
    /// The `mk encode` note (item 3).
    pub mk_note: &'static str,
    /// The plate lines that belong to no kit card (item 5).
    pub other_lines: Vec<String>,
    /// Build my own's closing line (T-CE-42); none on the Preset entry.
    pub closing_line: Option<&'static str>,
    /// mr's card check, before engraving (C9-3 item 7); none when mr printed no card-check line.
    pub card_check: Option<CardCheck>,
}

/// Step 5's card check (C9-3 item 7): mr's card-check line (errata E101), mr's role table and
/// T-CE-53 as step 7's row shows them, and a tick that opens Engrave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardCheck {
    /// T-CE-54.
    pub heading: &'static str,
    /// mr's line, verbatim, without its `  - ` prefix.
    pub line: String,
    /// mr's role table ([`late::role_table`]).
    pub role_table: Vec<String>,
    /// [`late::card_check_note`] of the line.
    pub note: &'static str,
    /// Ticked; always on a live setup.
    pub ticked: bool,
    /// Whether the tick can be pressed: not on a live setup (re-review 2 M1).
    pub enabled: bool,
    /// Why it cannot: T-CE-25 on a live setup.
    pub reason: Option<&'static str>,
    /// The tick's label, T-CE-55.
    pub tick_label: &'static str,
    /// The tick's accessible name: "<the line>, <T-CE-55>".
    pub tick_name: String,
}

/// A consent tick offered at step 4, in Advanced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentOffer {
    /// The consent.
    pub consent: Consent,
    /// Its label: mr's flag, or for `hot_cold_seed` its sentence naming the seeds.
    pub label: String,
    /// Ticked.
    pub ticked: bool,
    /// Whether the box may be pressed (Mint's gate: STOP 1, provisional).
    pub gate: Gate,
}

/// A reached step's status on the rail (§8.3 "The rail" [D24-E21]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailStatus {
    /// No status.
    None,
    /// Done: a check mark.
    Done,
    /// Needs attention: a warning icon.
    Attention,
}

/// H-14: the label of Mint's button once a card is Minted and nothing since needs a new Mint.
pub const MINTED_BUTTON: &str = "Minted";
/// H-14: why that button is off (its accessible description and the bar's reason).
pub const MINTED_BUTTON_WHY: &str = "Minted. Change the setup to mint again.";

/// One button of the action bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarButton {
    /// Its label.
    pub label: String,
    /// The step it opens; `None` for Mint.
    pub opens: Option<u8>,
    /// Enabled.
    pub enabled: bool,
}

/// The action bar (§8.3 "The action bar" [D24-E21]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionBar {
    /// "Back to …".
    pub back: Option<BarButton>,
    /// "Continue to …", or Mint.
    pub primary: Option<BarButton>,
    /// Mint, left of "Continue to Plate plan" once Minted.
    pub mint_secondary: Option<BarButton>,
    /// "Save as text file…", left of "Continue to Engrave" on the last step before Engrave (C9-3 item 3).
    pub save_secondary: Option<BarButton>,
    /// The reason shown while the primary button or Mint is disabled.
    pub reason: Option<String>,
}

/// One step on the rail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailItem {
    /// 1 to 9.
    pub number: u8,
    /// Its disc's numeral, Arabic (§8.3 "Numerals" [D24-E37]).
    pub numeral: String,
    /// Its status (§8.3 "The rail").
    pub status: RailStatus,
    /// Its title.
    pub title: &'static str,
    /// Whether it can be opened now.
    pub open: bool,
    /// The step shown.
    pub current: bool,
    /// Why it cannot be opened, where the spec gives a text.
    pub reason: Option<String>,
}

/// What "Save" did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveResult {
    /// Written; the card counts as saved.
    Saved,
    /// A file is there: asked before replacing it; nothing written.
    AskReplace,
    /// The write failed (STOP 7's text); the card does not count as saved.
    Failed(String),
    /// No Minted card.
    NothingToSave,
    /// Save's gate is off ([`CreateModel::save_gate`], STOP 2): nothing
    /// written.
    Waits,
}

/// One seed pill of a seat block (§8.3 "Step 2's page", item 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatChoice {
    /// The letter.
    pub letter: char,
    /// "<L> · <row titles>".
    pub label: String,
    /// "Seed <L>, kept by <row titles>".
    pub spoken: String,
    /// The seat's seed.
    pub chosen: bool,
    /// Whether it may be pressed.
    pub enabled: bool,
    /// Why not (Guided), naming the first seat that chose it.
    pub reason: Option<String>,
}

/// Step 2's gate notices under one row (§8.3 "Step 2's gate").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowNotices {
    /// Under the row's card.
    pub card: Vec<String>,
    /// One entry per set the row shows, in the order Creator, Co-signer, Heir.
    pub sets: Vec<SetNotes>,
}

/// The hint lines and gate notices under one tick set (§PM-1, §PM-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetNotes {
    /// The set's role.
    pub role: Role,
    /// PT-2 lines, directly under the set's ticks, in letter order.
    pub hints: Vec<String>,
    /// The set's gate notices.
    pub notices: Vec<String>,
}

/// "Your setup at a glance" (§8.3 "Step 2's page", item 1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Glance {
    /// One row per seat: Seat, Spends, Seed, Held by.
    pub rows: Vec<[String; 4]>,
    /// The sentence under the rows.
    pub sentence: String,
    /// What "Copy" puts on the clipboard.
    pub copy_text: String,
}

/// One seat block of step 3 (§8.3 "The path for each seat" [D24-E24]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatBlock {
    /// "<seat name> · seed <L> · <row titles>".
    pub line: String,
    /// The seat's path, when mr's line gives it.
    pub path: Option<String>,
    /// The key field's spoken label, "Key record for <seat name>".
    pub key_spoken: String,
    /// Build my own's Spends line, "Signs: <refuge name> path <j>, ..."
    /// (S4-7); `None` for a preset.
    pub spends: Option<String>,
    /// "Path: see Show details": mr's line is shown but gives no path for
    /// this seat [D24-E20].
    pub see_details: bool,
    /// Build my own's record command (S5-7); `None` for a preset.
    pub record: Option<String>,
    /// The record command's Copy button's spoken label (S5-E9).
    pub record_spoken: Option<String>,
    /// The lead above the record command (S5-7).
    pub record_lead: Option<&'static str>,
    /// The text under the record command (S5-7).
    pub record_remedy: Option<String>,
    /// A sitting seed's seat (W2-8): the key field is read-only; its record comes
    /// from the hand-back.
    pub key_readonly: bool,
    /// A sitting seed's seat before a hand-back is read: W2-K-02 (hint role).
    pub key_hint: Option<&'static str>,
}

/// A brought seed's letter question (W2-2 item 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BroughtLetter {
    /// W2-S-08.
    pub label: &'static str,
    /// W2-S-11.
    pub hint: &'static str,
    /// W2-S-09, then W2-S-10 for A to P.
    pub choices: Vec<BroughtChoice>,
    /// W2-S-12 while not known yet (with a clash to name).
    pub warning: Option<String>,
    /// W2-S-13 while not known yet (with a record seed to name).
    pub record_warning: Option<String>,
}

/// One radio of a brought seed's letter question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BroughtChoice {
    /// `None`: W2-S-09.
    pub letter: Option<char>,
    /// Its label.
    pub label: String,
    /// Whether it is the answer.
    pub chosen: bool,
    /// Why it is disabled (W2-S-15, W2-S-16).
    pub refusal: Option<String>,
}

/// One radio of a seed's "How it is made" (W2-2 item 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MakeChoice {
    /// The choice.
    pub make: menu::seeds::Make,
    /// Its label (W2-S-01, -02, -03 or -00).
    pub label: &'static str,
    /// Whether it is the seed's.
    pub chosen: bool,
}

/// "The root" section (W2-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootSection {
    /// W2-R-01.
    pub line: String,
    /// W2-R-02, once.
    pub hint: String,
}

/// "Plates" section (W2-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatesSection {
    /// W2-PC-01.
    pub line: String,
    /// W2-PC-02.
    pub hint: String,
}

/// One first-word check of step 4 (§8.3 "First-word checks" [D24-E25]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FirstWordCheck {
    /// The seed's letter.
    pub letter: char,
    /// "Seed <L> (<row titles>): its first word is between … and …".
    pub label: String,
    /// Ticked.
    pub ticked: bool,
}

#[derive(Clone, Debug)]
struct Row {
    id: RowId,
    /// Which roles are ticked, in the order of `Role::ALL`.
    ticks: [bool; 4],
    /// The token's number for each ticked role, fixed when the role was
    /// ticked (STOP 6); 0 while it is not ticked.
    numbers: [u32; 4],
    name: String,
    /// The tick set of each seat-holding role: Creator, Co-signer, Heir.
    sets: [BTreeSet<char>; 3],
    heir_card: HeirCard,
}

/// A role's place in `Role::ALL`.
fn role_index(role: Role) -> usize {
    match role {
        Role::Creator => 0,
        Role::Cosigner => 1,
        Role::Heir => 2,
        Role::Helper => 3,
    }
}

impl Row {
    fn new(id: RowId) -> Row {
        Row {
            id,
            ticks: [false; 4],
            numbers: [0; 4],
            name: String::new(),
            sets: Default::default(),
            heir_card: HeirCard::Sealed,
        }
    }

    fn has(&self, role: Role) -> bool {
        self.ticks[role_index(role)]
    }

    /// The first ticked role, in the order Creator, Co-signer, Heir, Executor.
    fn first(&self) -> Option<Role> {
        Role::ALL.into_iter().find(|r| self.has(*r))
    }

    /// The tick set of a seat-holding role; none for the Executor.
    fn set(&self, role: Role) -> Option<&BTreeSet<char>> {
        (role != Role::Helper).then(|| &self.sets[role_index(role)])
    }

    /// Every letter ticked in any set.
    fn all_letters(&self) -> BTreeSet<char> {
        self.sets.iter().flatten().copied().collect()
    }

    /// The ticked seat-holding roles, in order.
    fn holding(&self) -> Vec<Role> {
        [Role::Creator, Role::Cosigner, Role::Heir]
            .into_iter()
            .filter(|r| self.has(*r))
            .collect()
    }
}

/// The cleared-keys notice's state (§8.3 "Cleared keys notice").
#[derive(Clone, Debug, PartialEq, Eq)]
enum ClearedNotice {
    /// A step 1 change cleared a key field that held text.
    Step1,
    /// Step 2 changes cleared these seats' fields, each holding text.
    Seats(BTreeSet<usize>),
}

#[derive(Clone, Debug)]
struct Minted {
    view: MintedView,
    stdout: Vec<String>,
    /// The `keys.keys` of the Mint request that gave this card, pinned when the Mint landed
    /// (`take_result`): never re-read from Create's fields (Create's finish, D1b Q2).
    keys: Vec<String>,
    saved: bool,
    /// The path the latest save wrote ("Saved to <path>.").
    saved_path: Option<PathBuf>,
    /// The path each kit's latest per-kit save wrote, by the kit's header token and role
    /// (S6-6); it goes and stays as `saved_path` does.
    kit_saved: BTreeMap<(String, String), PathBuf>,
    /// The consents the card was minted under (STOP 2: Save waits while
    /// any of them is unticked).
    consents: [bool; 5],
    /// The Creator's seed letter M and emergency key letter E as the Mint's request had
    /// them (S6-4); never re-read from the live model.
    creator_letters: Option<(Option<char>, Option<char>)>,
    /// The clock (Unix seconds) the Mint's request was built with (the replay record's).
    now: u64,
    /// What steps 6 and 7 keep for this card (C9-3 item 6: a new Mint starts it empty).
    late: late::Late,
    /// Step 6's list, built once per card (cleared when the card's plate lines or the plate
    /// source change).
    rows: std::cell::RefCell<Option<Result<Vec<late::EngraveGroup>, String>>>,
    inventory_id: std::cell::OnceCell<(String, usize)>,
}

/// The round's Create, this session (nothing is stored).
#[derive(Clone, Debug)]
pub struct CreateModel {
    /// Which card started the setup (S4-1).
    entry: Entry,
    /// Build my own's people (S4-3), kept apart from the preset entry's rows.
    people: menu::people::People,
    /// Build my own's refuges (S4-4).
    plane: menu::plane::Plane,
    /// This computer's clock, for the editor's date fields (S4-5).
    now: u64,
    /// Build my own's seed letters (S4-7).
    letters: menu::seeds::Letters,
    /// How each seed is made (W2-2 item 2).
    makes: menu::seeds::Makes,
    /// The brought seeds whose letter is the holder's answer (W2-2 item 4).
    brought_known: Vec<menu::seeds::SeedId>,
    /// The last letter move an answer made: (moved seed, from, to, brought seed).
    letter_moved: Option<(menu::seeds::SeedId, char, char, menu::seeds::SeedId)>,
    /// The tip of the latest refusal that named `hot_cold_seed`, for its label.
    refusal_tip: Option<Tip>,
    /// The open person picker (S4-5).
    picker: Option<menu::path::Picker>,
    /// The path whose editor is open (one at a time).
    editor: Option<menu::path::PathId>,
    /// Step 3's amber notices about paths a step 2 change removed (S4-3).
    plane_notices: Vec<String>,
    level: Level,
    preset: Option<&'static str>,
    extra_presets: Vec<&'static str>,
    /// The named-preset card selected for the shared sitting workflow.
    sitting_preset: bool,
    slot: SlotTable,
    rows: Vec<Row>,
    next_id: u32,
    seats: Vec<Option<char>>,
    sibling: bool,
    cleared: Option<ClearedNotice>,
    /// The first-word checks ticked, by letter (§8.3 "First-word checks").
    first_words: BTreeSet<char>,
    keys: Vec<KeyField>,
    /// Build my own: each seat's seed and letter as its key field was last
    /// synced; a field is kept only while its seat's entry is unchanged (S4-7).
    key_ids: Vec<(menu::seeds::SeedId, Option<char>)>,
    current: u8,
    path: Option<run::Called>,
    /// A path line call that was not made, with its text (Build my own: the
    /// shapes file could not be written).
    path_text: Option<String>,
    /// W2: the sitting's folder, exported plan and anchor call (§W2-5, §W2-6).
    sitting: sitting::State,
    /// Moves on every change to steps 1 to 3 and on a dropped consent; a
    /// call made before a change gives no result (STOP 8's defence for a
    /// Mint).
    generation: u64,
    path_generation: u64,
    consents: [bool; 5],
    named: [bool; 5],
    latest_names_consent: bool,
    minted: Option<Minted>,
    /// Where step 6 gets each seat's plate (C9-4 item 2); the default calls mr.
    plate_source: std::sync::Arc<dyn late::PlateSource>,
    /// How step 7 picks its ranges (C9-5 item 4); the default is the OS random source.
    range_picker: std::sync::Arc<dyn late::RangePicker>,
    /// Whether the finish's run stands at Watching (set by the screen before it draws, C9-8).
    run_watching: bool,
    /// Whether Restore holds the finish's inputs, so Create's finish block shows the wallet-file
    /// question's buttons below (set by the screen before it draws; fold rw181 I-1).
    finish_holds: bool,
    /// The epoch seam of step 8 (C9-6 item 8); the default calls mr.
    epoch_api: register::EpochApi,
    /// The `api::export` seam of step 9's job; the default calls mr.
    export_api: first_address::ExportApi,
    /// A change cleared a Minted card; reset by the next Minted (the rail's
    /// step 4 needs attention meanwhile).
    mint_cleared: bool,
    shown: Option<Shown>,
    refused: Option<Shown>,
    job_text: Option<String>,
    /// The open "Show details" disclosures (each closed at start).
    open_details: BTreeSet<Disclosure>,
    /// The Mints that gave a card this session.
    mints_minted: u64,
    /// The Mints that gave a card other than the one kept (SL-11's setup key).
    cards_minted: u64,
    /// The Preset entry's seat letters and first-word ticks while Build my own
    /// is the entry (S4-1: each entry's inputs are kept separately).
    preset_kept: Option<(Vec<Option<char>>, BTreeSet<char>)>,
    /// Build my own's first-word ticks while a preset is the entry (the same
    /// rule, the other way round).
    bmo_first_words: Option<BTreeSet<char>>,
}

impl Default for CreateModel {
    fn default() -> Self {
        CreateModel::new()
    }
}

/// The seat count of a template: one more than its highest `@<j>`.
fn seat_count_of(template: &str) -> usize {
    let mut max = None;
    let mut rest = template;
    while let Some(at) = rest.find('@') {
        rest = &rest[at + 1..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        if let Ok(j) = rest[..end].parse::<usize>() {
            max = Some(max.map_or(j, |m: usize| m.max(j)));
        }
    }
    max.map_or(0, |m| m + 1)
}

fn preset_entry(name: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    TEMPLATE_PRESETS.iter().find(|(n, _, _)| *n == name)
}

/// The record command of seat `seat` made from the seed of letter `letter` on
/// `net` (S5-7).
pub fn record_command(seat: usize, letter: char, net: mr_codec::api::Network) -> String {
    let c = net.coin_type();
    let net = match net {
        mr_codec::api::Network::Main => "mainnet",
        other => other.as_str(),
    };
    let p = mr_codec::layout::PURPOSE_NUMBER;
    format!(
        "[ \"$(wc -w < seed-{letter}.txt)\" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path \"m/{p}'/{c}'/{seat}'\" --network {net} < seed-{letter}.txt | awk '/^fingerprint:/{{f=$2}} /^xpub:/{{x=$2}} END{{if(f==\"\"||x==\"\"){{exit 1}}; print \"[\" f \"/{p}h/{c}h/{seat}h]\" x}}'"
    )
}

/// The seed-letter table step 2 shows: mr's header line and its 16 lines
/// from `mr_codec::seeds::block_table()`, each indented two spaces.
pub fn letter_table() -> Vec<String> {
    std::iter::once(LETTER_TABLE_HEADER.to_owned())
        .chain(
            mr_codec::seeds::block_table()
                .into_iter()
                .map(|l| format!("  {l}")),
        )
        .collect()
}

/// The `wsh` form of a `-tr` preset.
fn wsh_form(name: &'static str) -> &'static str {
    let Some(base) = name.strip_suffix("-tr") else {
        return name;
    };
    preset_entry(base).map_or(name, |(n, _, _)| n)
}

impl CreateModel {
    /// A new Create: Guided, no preset, slot table `none`, and one row whose
    /// role is Creator (§8.3 "Step 2's page" [D24-E23]; nothing cleared).
    pub fn new() -> Self {
        CreateModel {
            entry: Entry::Preset,
            people: menu::people::People::new(),
            plane: menu::plane::Plane::default(),
            now: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs()),
            letters: menu::seeds::Letters::default(),
            makes: menu::seeds::Makes::default(),
            brought_known: Vec::new(),
            letter_moved: None,
            refusal_tip: None,
            picker: None,
            editor: None,
            plane_notices: Vec::new(),
            level: Level::Guided,
            preset: None,
            extra_presets: Vec::new(),
            sitting_preset: false,
            slot: SlotTable::None,
            rows: vec![{
                let mut r = Row::new(RowId(0));
                r.ticks[role_index(Role::Creator)] = true;
                r
            }],
            next_id: 1,
            seats: Vec::new(),
            sibling: false,
            cleared: None,
            key_ids: Vec::new(),
            first_words: BTreeSet::new(),
            keys: Vec::new(),
            current: 1,
            path: None,
            path_text: None,
            sitting: sitting::State::default(),
            generation: 0,
            path_generation: 0,
            consents: [false; 5],
            named: [false; 5],
            latest_names_consent: false,
            minted: None,
            plate_source: std::sync::Arc::new(late::MrPlates),
            range_picker: std::sync::Arc::new(late::OsPicker),
            run_watching: false,
            finish_holds: false,
            epoch_api: register::EpochApi(std::sync::Arc::new(crate::balance::RealAddressApi)),
            export_api: first_address::ExportApi(std::sync::Arc::new(
                crate::restore::check::RealApi,
            )),
            mint_cleared: false,
            shown: None,
            refused: None,
            job_text: None,
            open_details: BTreeSet::new(),
            mints_minted: 0,
            cards_minted: 0,
            preset_kept: None,
            bmo_first_words: None,
        }
    }

    // ---- changes --------------------------------------------------------------

    /// A change to steps 1 to 3 (§8.3 Gating: "Any change after Minted
    /// returns the wizard to step 4 and clears the card"); `paths` for a
    /// change to steps 1 or 2, after which step 3 calls again.
    fn changed(&mut self, paths: bool) {
        if self.entry == Entry::BuildMyOwn {
            // A chosen classic whose refuge lost its last lock becomes none
            // (§PM-13 A2), as a disabled type pill stops being chosen.
            for r in self.plane.ids() {
                if self.plane.classic(r) && self.refuge_classic_reason(r).is_some() {
                    self.plane.set_classic(r, false);
                }
            }
            self.sync_seeds();
            self.sync_menu_seats();
            // A change at steps 1 to 3 also clears a refused Mint's result;
            // a key field edit (`paths` false) keeps it (S4-7).
            if paths {
                self.shown = None;
            }
        }
        // A first-word tick belongs to its letter: it goes when the letter
        // fills no seat any longer.
        let seats = self.seats.clone();
        self.first_words.retain(|l| seats.contains(&Some(*l)));
        self.generation += 1;
        if paths {
            self.path_generation += 1;
            self.sitting.anchor = None;
            self.path = None;
            self.path_text = None;
        }
        self.clear_card();
        self.sanitize_picker();
        self.sync_seeds();
        self.fall_back();
        self.refresh_handback();
    }

    /// Each seed's make and letter (W2-2): a new seed takes its default make and the
    /// first free letter from B, or A when B to P are taken; a grown seed that takes
    /// A that way is drawn instead (W2-2 item 4: A is a root's letter).
    fn sync_seeds(&mut self) {
        use menu::seeds::Make;
        let seeds = self.build_seeds();
        self.makes.sync(&seeds);
        self.letters.sync(&seeds);
        for s in seeds {
            if self.letters.get(s) == Some('A') && self.makes.get(s) == Some(Make::Grown) {
                self.makes.set(s, Make::Draws);
            }
        }
    }

    /// Build my own: size the seats and their key fields to S4-8's seats. A
    /// field is kept while its seat's index has the same seed and letter,
    /// else cleared (S4-7 "Key fields after a change").
    fn sync_menu_seats(&mut self) {
        let ids: Vec<(menu::seeds::SeedId, Option<char>)> =
            menu::derive::seats(&self.people, &self.plane)
                .seats
                .into_iter()
                .map(|s| (s, self.letters.get(s)))
                .collect();
        let new_seeds = self.build_seeds();
        let old_seeds: Vec<menu::seeds::SeedId> = self.key_ids.iter().map(|(s, _)| *s).collect();
        // The seeds whose record a field held, as they are after the change: a record is
        // noted by its seed, so one that moved off its seat index is named too.
        let had: Vec<menu::seeds::SeedId> = self
            .key_ids
            .iter()
            .zip(&self.keys)
            .filter(|(_, k)| !k.text.is_empty() || k.record.is_some())
            .filter_map(|((o, _), _)| menu::seeds::carry(&old_seeds, &new_seeds, *o))
            .collect();
        for (i, (s, l)) in ids.iter().enumerate() {
            // The same seed (S5-3's Identity) under the same letter keeps its field.
            let same = self.key_ids.get(i).is_some_and(|(o, ol)| {
                ol == l && menu::seeds::carry(&old_seeds, &new_seeds, *o) == Some(*s)
            });
            if !same && let Some(k) = self.keys.get_mut(i) {
                k.clear();
            }
        }
        self.keys.resize_with(ids.len(), KeyField::default);
        let held: Vec<usize> = ids
            .iter()
            .enumerate()
            .filter(|(j, (s, _))| {
                had.contains(s) && self.keys[*j].text.is_empty() && self.keys[*j].record.is_none()
            })
            .map(|(j, _)| j)
            .collect();
        self.seats = ids.iter().map(|(_, l)| *l).collect();
        let n = ids.len();
        self.key_ids = ids;
        self.note_cleared(held);
        // A seat that is gone has nothing to paste again; the notice goes when
        // it names no seat (architect s4-build-choices-6 Q2).
        if let Some(ClearedNotice::Seats(set)) = &mut self.cleared {
            set.retain(|s| *s < n);
            if set.is_empty() {
                self.cleared = None;
            }
        }
    }

    fn clear_card(&mut self) {
        if self.minted.is_some() {
            self.mint_cleared = true;
            self.drop_creator_photo();
        }
        self.minted = None;
        self.refused = None;
    }

    /// The step shown is always an open one.
    fn fall_back(&mut self) {
        while self.current > 1 && !self.step_open(self.current) {
            self.current -= 1;
        }
    }

    /// Clear every key field; the seats whose field held text.
    fn clear_all_keys(&mut self) -> Vec<usize> {
        let mut held = Vec::new();
        for (s, k) in self.keys.iter_mut().enumerate() {
            if k.clear() {
                held.push(s);
            }
        }
        held
    }

    /// Step 2 changes cleared these seats' fields, each holding text: the
    /// notice names them, unless it holds the step 1 text, which stays.
    fn note_cleared(&mut self, seats: Vec<usize>) {
        if seats.is_empty() {
            return;
        }
        match &mut self.cleared {
            Some(ClearedNotice::Step1) => {}
            Some(ClearedNotice::Seats(set)) => set.extend(seats),
            None => self.cleared = Some(ClearedNotice::Seats(seats.into_iter().collect())),
        }
    }

    fn resize_seats(&mut self) {
        let n = self.seat_count();
        self.seats.resize(n, None);
        self.keys.resize_with(n, KeyField::default);
    }

    /// A step 1 change: every key field cleared, and a refused Mint's
    /// result. Only one that cleared a field holding text sets the step 1
    /// notice ([D24-E33 (10)]).
    fn step1_changed(&mut self) {
        self.resize_seats();
        if !self.clear_all_keys().is_empty() {
            self.cleared = Some(ClearedNotice::Step1);
        }
        // A preset with no Co-signer seats unticks Co-signer on every row
        // (§PM-2); the keys are cleared already, so no seat notice follows.
        if self.role_disabled(Role::Cosigner).is_some() {
            for r in &mut self.rows {
                r.ticks[role_index(Role::Cosigner)] = false;
                r.numbers[role_index(Role::Cosigner)] = 0;
                r.sets[role_index(Role::Cosigner)].clear();
            }
            self.letter_loss();
        }
        // Brian 2026-10-23 (plan r1 M-4): a refused Mint's result goes too,
        // so its lead never names the new setup's seats for mr's old line.
        self.shown = None;
        self.changed(true);
    }

    /// Whether some kit holds `letter`.
    fn held(&self, letter: char) -> bool {
        self.rows
            .iter()
            .any(|r| r.sets.iter().any(|s| s.contains(&letter)))
    }

    /// A letter no kit holds any longer leaves every seat that chose it
    /// with no seed, its key field cleared (§8.3 "Step 2's page", item 3).
    fn letter_loss(&mut self) {
        let mut held_text = Vec::new();
        for s in 0..self.seats.len() {
            if let Some(l) = self.seats[s]
                && !self.held(l)
            {
                self.seats[s] = None;
                if self.keys.get_mut(s).is_some_and(KeyField::clear) {
                    held_text.push(s);
                }
            }
        }
        self.note_cleared(held_text);
    }

    // ---- step 1 ---------------------------------------------------------------

    /// The header switch's level.
    pub fn level(&self) -> Level {
        self.level
    }

    /// Switch the level. Advanced to Guided (PMD-7i): a `-tr` preset becomes
    /// its `wsh` form and `classic` becomes `none` (each a step 1 change),
    /// and ticked consents drop.
    pub fn set_level(&mut self, level: Level) {
        if level == self.level {
            return;
        }
        self.level = level;
        if level == Level::Guided {
            let mut step1 = false;
            if let Some(p) = self.preset {
                let w = wsh_form(p);
                if w != p {
                    self.preset = Some(w);
                    step1 = true;
                }
            }
            let mut guided = Vec::new();
            for &extra in &self.extra_presets {
                let p = wsh_form(extra);
                if Some(p) != self.preset && !guided.contains(&p) {
                    guided.push(p);
                }
            }
            if guided != self.extra_presets {
                self.extra_presets = guided;
                step1 = true;
            }
            if self.slot != SlotTable::None {
                self.slot = SlotTable::None;
                step1 = true;
            }
            // Every refuge's Slot table becomes none (architect
            // s4-build-choices-4 Q3.2): a step 3 change when one was classic.
            let plane = self.plane.clear_classic();
            // STOP 2 (Brian 2026-10-20, A′): a dropped tick is not a change
            // after Minted; a kept card's Save waits ([`Self::save_gate`]).
            for c in Consent::ALL {
                self.consents[c.index()] = false;
            }
            if step1 {
                self.step1_changed();
            }
            if plane {
                self.changed(true);
            }
        }
    }

    /// Whether Manual can be picked: never this round.
    pub fn manual_enabled(&self) -> bool {
        false
    }

    /// Why Manual is disabled.
    pub fn manual_reason(&self) -> &'static str {
        MANUAL_REASON
    }

    /// The presets this level offers.
    pub fn offered_presets(&self) -> Vec<&'static str> {
        TEMPLATE_PRESETS
            .iter()
            .map(|(n, _, _)| *n)
            .filter(|n| self.level == Level::Advanced || !n.ends_with("-tr"))
            .collect()
    }

    /// Step 1's details (§8.3 "Step 1's details" [D24-E20]; P-7b): per
    /// offered preset, in the cards' order, "<mr's name>: <mr's
    /// description>", then, while a `3of5-2heirs` card is offered, heir 1's
    /// wait sentence, `<W>` filled [D24-E34 (1)].
    pub fn step1_details(&self) -> Vec<String> {
        let offered = self.offered_presets();
        let mut v: Vec<String> = offered
            .iter()
            .filter_map(|p| preset_entry(p).map(|(n, _, d)| format!("{n}: {d}")))
            .collect();
        if offered.iter().any(|p| wsh_form(p) == "3of5-2heirs") {
            v.push(fill(
                HEIR1_WAIT_SENTENCE,
                &[("<W>", &seats::heir1_wait_text())],
            ));
        }
        v
    }

    /// Whether disclosure `d` is open (§4.1.1 "\"Show details\""; P-23).
    pub fn details_open(&self, d: &Disclosure) -> bool {
        self.open_details.contains(d)
    }

    /// Open or close disclosure `d`. It makes no call and is no change
    /// (R-2): no generation moves and no card is cleared, also while a Mint
    /// runs.
    pub fn toggle_details(&mut self, d: Disclosure) {
        if !self.open_details.remove(&d) {
            self.open_details.insert(d);
        }
    }

    /// Open or close the notes of step 5's card `card` (either entry); no such
    /// card, nothing. As `toggle_details` (R-2).
    pub fn toggle_kit_notes(&mut self, card: usize) {
        let Some(card) = self.step5().and_then(|s| s.cards.into_iter().nth(card)) else {
            return;
        };
        self.toggle_details(card.notes_disclosure());
    }

    /// Which entry the setup was started from (S4-1).
    pub fn entry(&self) -> Entry {
        self.entry
    }

    /// Pick the Build my own card (S4-1): the setup's entry becomes Build my
    /// own and every key field is cleared. `true` always.
    pub fn choose_build_my_own(&mut self) -> bool {
        self.sitting_preset = false;
        if self.entry != Entry::BuildMyOwn {
            // Every key field goes with the switch; the notice is the step 1
            // one when a field held text.
            self.preset_kept = Some((std::mem::take(&mut self.seats), self.first_words.clone()));
            // Back from a preset: the ticks Build my own kept, or none (a
            // draft keeps one entry's ticks only; S4-1 is for the session).
            self.first_words = self.bmo_first_words.take().unwrap_or_default();
            let held = self.clear_all_keys();
            self.entry = Entry::BuildMyOwn;
            self.step1_changed();
            if !held.is_empty() {
                self.cleared = Some(ClearedNotice::Step1);
            }
        }
        true
    }

    /// Step 1's cards in order: the offered presets, then Build my own (S4-1).
    pub fn step1_cards(&self, dating: Dating) -> Vec<cards::Step1Card> {
        let mut v: Vec<cards::Step1Card> = self
            .preset_cards(dating)
            .into_iter()
            .map(|(c, selected)| cards::Step1Card {
                name: c.name,
                title: c.title,
                blurb: c.blurb,
                lines: c.lines,
                heir_note: c.heir_note,
                spoken: c.spoken,
                selected,
            })
            .collect();
        v.push(cards::build_my_own_card(
            self.entry == Entry::BuildMyOwn && self.shared_starting_policy().is_none(),
        ));
        v
    }

    /// The kicker of step `n` for this entry (S4-2).
    pub fn kicker(&self, n: u8) -> String {
        match self.entry {
            Entry::Preset => kicker(n),
            Entry::BuildMyOwn => fill(menu::BMO_KICKER, &[("<n>", &n.to_string())]),
        }
    }

    /// Step `n`'s Back and Continue texts for this entry (S4-2); `None` where
    /// the step has none.
    pub fn bar_labels(&self, n: u8) -> (Option<String>, Option<String>) {
        match self.entry {
            Entry::Preset => (
                (2..=5)
                    .contains(&n)
                    .then(|| back_to(n - 1, STEP_TITLES[usize::from(n) - 2])),
                [1, 2, 3, 5]
                    .contains(&n)
                    .then(|| format!("Continue to {}", STEP_TITLES[usize::from(n)])),
            ),
            Entry::BuildMyOwn => (
                (2..=6).contains(&n).then(|| menu::back_label(n - 1)),
                [1, 2, 3, 4, 6]
                    .contains(&n)
                    .then(|| menu::continue_label(n + 1)),
            ),
        }
    }

    /// The kicker of step `n`, spoken (S4-2).
    pub fn kicker_spoken(&self, n: u8) -> String {
        match self.entry {
            Entry::Preset => kicker_spoken(n),
            Entry::BuildMyOwn => fill(menu::BMO_KICKER_SPOKEN, &[("<n>", &n.to_string())]),
        }
    }

    // ---- Build my own: step 2, people and roles (S4-3) -------------------------

    /// The people rows of Build my own, in the order added.
    pub fn people(&self) -> Vec<RowId> {
        self.people.ids()
    }

    /// Add a person with no role (S4-3 "Add a person").
    pub fn add_person(&mut self) -> RowId {
        let id = self.people.add();
        let held = self.clear_all_keys();
        self.note_cleared(held);
        self.changed(true);
        id
    }

    /// A named policy keeps the people assigned to its signing seats.
    pub fn remove_person_reason(&self, id: RowId) -> Option<String> {
        self.plane
            .ordered()
            .into_iter()
            .find(|r| r.catalog.is_some() && r.paths.iter().any(|p| p.people().contains(&id)))
            .map(|r| format!("Remove the refuge {} before removing this signer.", r.name))
    }

    /// Remove a person (S4-3).
    pub fn remove_person(&mut self, id: RowId) {
        if self.remove_person_reason(id).is_some() {
            return;
        }
        let title = self.people.title(id);
        if self.people.remove(id) {
            let held = self.clear_all_keys();
            self.note_cleared(held);
            self.drop_person_paths(id, &title, false);
            self.changed(true);
        }
    }

    /// The roles ticked on a person's row, in the order Creator, Co-signer,
    /// Heir, Executor.
    pub fn person_roles(&self, id: RowId) -> Vec<Role> {
        self.people.roles(id)
    }

    /// Tick or untick one role of a person (S4-3).
    pub fn tick_role(&mut self, id: RowId, role: Role, on: bool) {
        let title = self.people.title(id);
        if self.people.tick(id, role, on) {
            let only_exec = self.people.roles(id) == [Role::Helper];
            if only_exec {
                self.drop_person_paths(id, &title, true);
            }
            self.changed(true);
        }
    }

    /// A person's name as typed.
    pub fn set_person_name(&mut self, id: RowId, name: &str) {
        if self.people.set_name(id, name) {
            self.changed(true);
        }
    }

    /// A person's name as typed (S4-3).
    pub fn person_name(&self, id: RowId) -> String {
        self.people.name(id)
    }

    /// A person's row title (S4-3 "Rows and titles").
    pub fn person_title(&self, id: RowId) -> String {
        self.people.title(id)
    }

    /// Step 2's gate for Build my own (S4-3).
    pub fn people_gate(&self) -> Gate {
        self.people.gate()
    }

    /// The amber notices under a person's row (gate items 2, 4, 5, 6).
    pub fn person_notices(&self, id: RowId) -> Vec<String> {
        self.people.notices(id)
    }

    /// An Heir row's chosen card mode (S4-3).
    pub fn person_heir_card(&self, id: RowId) -> HeirCard {
        self.people.heir_card(id)
    }

    /// The pills of "How this heir's card is kept" for an Heir row.
    pub fn person_heir_pills(&self, id: RowId) -> Vec<menu::HeirPill> {
        self.people.heir_pills(id)
    }

    // ---- Build my own: step 3, the plane (S4-4) ------------------------------------

    /// The refuges in plane order: the Everyday band's first, then the
    /// Middle's, then the Vault's, each in the order added.
    pub fn refuges(&self) -> Vec<menu::RefugeId> {
        self.plane.ids()
    }

    /// "Add a refuge here": an empty refuge in `band`, named by default.
    /// `None` when the card already holds its most.
    pub fn add_refuge(&mut self, band: menu::Band) -> Option<menu::RefugeId> {
        let id = self.plane.add(band)?;
        self.plane_changed();
        Some(id)
    }

    /// A refuge's name as typed.
    pub fn refuge_name(&self, id: menu::RefugeId) -> String {
        self.plane.name(id)
    }

    /// Type a refuge's name.
    pub fn set_refuge_name(&mut self, id: menu::RefugeId, name: &str) {
        if self.plane.set_name(id, name) {
            self.plane_changed();
        }
    }

    /// The first name rule a refuge's name breaks (S4-4 "Refuge names").
    pub fn refuge_name_refusal(&self, id: menu::RefugeId) -> Option<String> {
        self.plane.name_refusal(id)
    }

    // G3B-BEGIN
    // ---- Build my own: spending paths (S4-5) ---------------------------------------

    /// Pass this computer's clock (Unix seconds); the editor's date fields
    /// read today's UTC date from it, never from the tip.
    pub fn set_now(&mut self, now: u64) {
        self.now = now;
    }

    fn plane_changed(&mut self) {
        self.plane_notices.clear();
        self.changed(true);
    }

    fn eligible(&self, id: RowId) -> bool {
        self.people.roles(id).iter().any(|r| *r != Role::Helper)
    }

    fn sanitize_picker(&mut self) {
        let Some(pk) = self.picker.take() else {
            return;
        };
        let ids = self.people.ids();
        let refuge_ok = pk.refuge.is_some_and(|r| self.plane.ids().contains(&r));
        if !refuge_ok {
            return;
        }
        let ticked: Vec<RowId> = ids
            .into_iter()
            .filter(|i| pk.ticked.contains(i) && self.eligible(*i))
            .collect();
        let mut pk = menu::path::Picker { ticked, ..pk };
        if pk
            .chosen
            .is_some_and(|k| self.pill_reason(&pk, k).is_some())
        {
            pk.chosen = None;
        }
        self.picker = Some(pk);
    }

    fn drop_person_paths(&mut self, id: RowId, title: &str, only_executor: bool) {
        let (n, refuges) = self.plane.remove_paths_of(id);
        if n == 0 {
            return;
        }
        let where_ = refuges.join(", ");
        let paths = if n == 1 { "path" } else { "paths" };
        let text = if only_executor {
            let was = if n == 1 { "was" } else { "were" };
            format!(
                "{title} is now only an executor, so {n} spending {paths} {was} removed, from {where_}."
            )
        } else {
            format!("Removing {title} removed {n} spending {paths}, from {where_}.")
        };
        self.plane_notices.push(text);
    }

    /// Step 3's amber notices about paths a change at step 2 removed, in the
    /// order made; they go at the next change at step 3.
    pub fn plane_notices(&self) -> Vec<String> {
        self.plane_notices.clone()
    }

    /// "Add the first spending path" / "Add a spending path": open the
    /// picker in a refuge. No person is ticked and no pill chosen. An open
    /// picker in another refuge is cancelled first; reopening where it is open
    /// changes nothing.
    pub fn open_picker(&mut self, refuge: menu::RefugeId) {
        if self.plane.ids().contains(&refuge) && !self.refuge_is_preset(refuge) {
            if self.picker_refuge() == Some(refuge) {
                return;
            }
            self.picker_cancel();
            self.picker = Some(menu::path::Picker {
                refuge: Some(refuge),
                ..Default::default()
            });
        }
    }

    /// The refuge the open picker adds to.
    pub fn picker_refuge(&self) -> Option<menu::RefugeId> {
        self.picker.as_ref().and_then(|p| p.refuge)
    }

    /// The people the picker lists: a role other than Executor, in step 2's
    /// row order.
    pub fn picker_people(&self) -> Vec<RowId> {
        self.people
            .ids()
            .into_iter()
            .filter(|i| self.eligible(*i))
            .collect()
    }

    /// Whether the picker's hint about executors shows.
    pub fn picker_hint(&self) -> Option<&'static str> {
        self.people
            .ids()
            .into_iter()
            .any(|i| self.people.roles(i) == [Role::Helper])
            .then_some(menu::path::PICKER_EXECUTOR_HINT)
    }

    /// Tick or untick a person in the picker. A chosen pill that becomes
    /// disabled is unchosen.
    pub fn picker_tick(&mut self, id: RowId, on: bool) {
        if !self.eligible(id) {
            return;
        }
        if let Some(pk) = self.picker.as_mut() {
            pk.ticked.retain(|i| *i != id);
            if on {
                pk.ticked.push(id);
            }
        }
        self.sanitize_picker();
    }

    /// Who is ticked, in step 2's row order.
    pub fn picker_ticked(&self) -> Vec<RowId> {
        let Some(pk) = &self.picker else {
            return Vec::new();
        };
        self.people
            .ids()
            .into_iter()
            .filter(|i| pk.ticked.contains(i))
            .collect()
    }

    fn pill_reason(&self, pk: &menu::path::Picker, kind: menu::path::PathKind) -> Option<String> {
        use menu::path::PathKind as K;
        let n = pk.ticked.len();
        let creator = self
            .people
            .ids()
            .into_iter()
            .find(|i| self.people.has(*i, Role::Creator));
        let creator_title = creator.map(|c| self.people.title(c)).unwrap_or_default();
        match kind {
            K::PrimaryHeir | K::SecondaryHeir => {
                if n != 1 {
                    return Some("Tick one person, an heir.".to_owned());
                }
                let one = pk.ticked[0];
                if self.people.has(one, Role::Heir) {
                    return None;
                }
                let t = self.people.title(one);
                Some(if self.people.has(one, Role::Creator) {
                    format!(
                        "{t} is the Creator, who cannot also be an heir: tick an heir instead, or add one at step 2."
                    )
                } else {
                    format!("{t} is not an heir: tick Heir for them at step 2.")
                })
            }
            K::Multisig => (n < 1).then(|| "Tick at least one person.".to_owned()),
            K::Decaying => (n < 2).then(|| "Tick at least two people.".to_owned()),
            K::Emergency => {
                let ok = n == 1 && self.people.has(pk.ticked[0], Role::Creator);
                (!ok).then(|| format!("For you alone: tick only {creator_title}."))
            }
        }
    }

    /// Why a pill is disabled; `None` when it is enabled.
    pub fn picker_pill_reason(&self, kind: menu::path::PathKind) -> Option<String> {
        self.pill_reason(self.picker.as_ref()?, kind)
    }

    /// Choose a pill; ignored while it is disabled.
    pub fn picker_choose(&mut self, kind: menu::path::PathKind) {
        if self.picker_pill_reason(kind).is_none()
            && let Some(pk) = self.picker.as_mut()
        {
            pk.chosen = Some(kind);
        }
    }

    /// The chosen pill.
    pub fn picker_chosen(&self) -> Option<menu::path::PathKind> {
        self.picker.as_ref().and_then(|p| p.chosen)
    }

    /// Whether "Add this path" is enabled.
    pub fn picker_add_enabled(&self) -> bool {
        self.picker_chosen().is_some()
    }

    /// The reason "Add this path" is disabled.
    pub fn picker_add_reason(&self) -> Option<&'static str> {
        (self.picker.is_some() && !self.picker_add_enabled())
            .then_some(menu::path::PICKER_ADD_REASON)
    }

    /// "Add this path": the path with its type's defaults, numbered next in
    /// the refuge; the panel closes and the path's editor opens.
    pub fn picker_add(&mut self) -> Option<menu::path::PathId> {
        let pk = self.picker.clone()?;
        let kind = pk.chosen?;
        let refuge = pk.refuge?;
        let wait = (pk.offer == Some(menu::Offer::M3)).then_some(menu::OFFER_WAIT);
        let id = self
            .plane
            .add_path(refuge, kind, self.picker_ticked(), wait)?;
        self.picker = None;
        self.editor = Some(id);
        self.plane_changed();
        Some(id)
    }

    /// "Cancel": close the panel and change nothing.
    pub fn picker_cancel(&mut self) {
        if let Some(pk) = self.picker.take()
            && pk.offer.is_some()
            && let Some(r) = pk.refuge
            && self.plane.remove(r)
        {
            self.plane_changed();
        }
    }

    /// A refuge's paths, numbered from 1 in the order added.
    pub fn paths(&self, refuge: menu::RefugeId) -> Vec<menu::path::PathId> {
        self.plane.paths(refuge)
    }

    /// Whether the refuge uses a named policy with fixed spending terms.
    pub fn refuge_is_preset(&self, refuge: menu::RefugeId) -> bool {
        self.plane.get(refuge).is_some_and(|r| r.catalog.is_some())
    }

    /// A path's type.
    pub fn path_kind(&self, p: menu::path::PathId) -> Option<menu::path::PathKind> {
        self.plane.path(p).map(|x| x.kind)
    }

    /// A path's people, in step 2's row order.
    pub fn path_people(&self, p: menu::path::PathId) -> Vec<RowId> {
        self.plane
            .path(p)
            .map(|x| x.people.clone())
            .unwrap_or_default()
    }

    /// The row text after "Spending path <j>: " (S4-5 "The path's summary").
    pub fn path_summary(&self, p: menu::path::PathId) -> String {
        let title = |i: RowId| self.people.title(i);
        self.plane
            .path(p)
            .map(|x| x.summary(&title, self.now))
            .unwrap_or_default()
    }

    /// The path's row: "Spending path <j>: <summary>".
    pub fn path_row(&self, p: menu::path::PathId) -> String {
        let j = self.plane.path_number(p).unwrap_or(0);
        let summary = format!("Spending path {j}: {}", self.path_summary(p));
        match self.root_custody(p) {
            Some(custody) => format!("{summary}. {custody}"),
            None => summary,
        }
    }

    /// What a single root can contribute, assuming the holder also knows the
    /// applicable passphrases. Other signatures may themselves share custody.
    fn root_custody(&self, id: menu::path::PathId) -> Option<String> {
        let path = self.plane.path(id)?;
        let grown: Vec<_> = path
            .people()
            .iter()
            .copied()
            .filter(|person| {
                let seed = menu::seeds::SeedId {
                    person: *person,
                    kind: menu::seeds::kind_on(&self.people, path.kind(), *person),
                };
                self.makes.get(seed) == Some(menu::seeds::Make::Grown)
            })
            .map(|person| self.people.title(person))
            .collect();
        if grown.is_empty() {
            return None;
        }
        let count = u32::try_from(grown.len()).ok()?;
        let holder = self
            .people
            .ids()
            .into_iter()
            .find(|p| self.people.has(*p, Role::Creator))
            .map(|p| self.people.title(p))
            .unwrap_or_else(|| "the creator".to_owned());
        let extra = |threshold: u32| match threshold.saturating_sub(count) {
            0 => "the root alone meets the threshold".to_owned(),
            1 => "one additional signature is needed".to_owned(),
            n => format!("{n} additional signatures are needed"),
        };
        let mut note = format!(
            "With the applicable root and child passphrases, root 1 ({holder}) can sign for {}. Once this path opens, {}.",
            grown.join(", "),
            extra(path.keys())
        );
        if path.kind() == menu::path::PathKind::Decaying {
            note.push_str(&format!(
                " After the decay wait, {}.",
                extra(path.keys_after())
            ));
        }
        Some(note)
    }

    /// "Remove" on a path's row.
    pub fn remove_path(&mut self, p: menu::path::PathId) {
        if self.plane.remove_path(p) {
            if self.editor == Some(p) {
                self.editor = None;
            }
            self.plane_changed();
        }
    }

    /// "Edit": open a path's editor, closing any other.
    pub fn open_editor(&mut self, p: menu::path::PathId) {
        if self.plane.path(p).is_some() {
            self.editor = Some(p);
        }
    }

    /// Editable policy term of a path in a named catalog template.
    pub fn catalog_field(&self, p: menu::path::PathId) -> Option<(&'static str, u32)> {
        self.plane
            .refuge_of(p)
            .filter(|r| self.refuge_is_preset(*r))?;
        Some(self.plane.path(p)?.catalog_field())
    }

    /// Apply only the selected catalog term, preserving the wrapper and other branches.
    pub fn set_catalog_field(
        &mut self,
        p: menu::path::PathId,
        text: &str,
    ) -> Result<(), &'static str> {
        if self.editor != Some(p) || self.is_live() {
            return Err("Reopen the path editor.");
        }
        let path = self
            .plane
            .refuges
            .iter_mut()
            .filter(|r| r.catalog.is_some())
            .flat_map(|r| &mut r.paths)
            .find(|path| path.id == p)
            .ok_or("Unknown catalog path.")?;
        let value = text
            .trim()
            .parse::<u32>()
            .map_err(|_| "Enter a whole number.")?;
        if path.catalog_field().1 != value {
            path.apply_catalog_value(value)?;
            self.plane_changed();
        }
        Ok(())
    }

    /// "Done": close the editor.
    pub fn close_editor(&mut self) {
        self.editor = None;
    }

    /// The path whose editor is open.
    pub fn editor_open(&self) -> Option<menu::path::PathId> {
        self.editor
    }

    /// The editor's parts, in order.
    pub fn editor_parts(&self, p: menu::path::PathId) -> Vec<menu::path::EditorPart> {
        self.plane.path(p).map(|x| x.parts()).unwrap_or_default()
    }

    /// The editor's "People:" line.
    pub fn editor_people_line(&self, p: menu::path::PathId) -> String {
        let names: Vec<String> = self
            .path_people(p)
            .into_iter()
            .map(|i| self.people.title(i))
            .collect();
        format!("People: {}", menu::path::join_names(&names))
    }

    /// Keys needed (at first): its stepper range, when it has one.
    pub fn keys_range(&self, p: menu::path::PathId) -> Option<(u32, u32)> {
        self.plane.path(p)?.keys_range()
    }

    /// Keys needed after the wait: its stepper range (Decaying only).
    pub fn keys_after_range(&self, p: menu::path::PathId) -> Option<(u32, u32)> {
        self.plane.path(p)?.keys_after_range()
    }

    /// Keys needed (at first).
    pub fn path_keys(&self, p: menu::path::PathId) -> u32 {
        self.plane.path(p).map_or(0, |x| x.keys)
    }

    /// Keys needed after the wait (Decaying only).
    pub fn path_keys_after(&self, p: menu::path::PathId) -> u32 {
        self.plane.path(p).map_or(0, |x| x.keys_after)
    }

    /// Set keys needed (at first); a value outside its range is ignored.
    pub fn set_path_keys(&mut self, p: menu::path::PathId, k: u32) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_keys(k)) {
            self.plane_changed();
        }
    }

    /// Set keys needed after the wait.
    pub fn set_path_keys_after(&mut self, p: menu::path::PathId, k: u32) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_keys_after(k)) {
            self.plane_changed();
        }
    }

    /// The unit a path counts its waits in.
    pub fn path_unit(&self, p: menu::path::PathId) -> menu::path::Unit {
        self.plane
            .path(p)
            .map_or(menu::path::Unit::Blocks, |x| x.unit)
    }

    /// Choose "Blocks" or "Days": every wait field of the path is emptied.
    pub fn set_path_unit(&mut self, p: menu::path::PathId, u: menu::path::Unit) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_unit(u)) {
            self.plane_changed();
        }
    }

    /// A field's text as typed.
    pub fn field_text(&self, p: menu::path::PathId, f: menu::path::Field) -> String {
        self.plane
            .path(p)
            .map(|x| x.field_text(f).to_owned())
            .unwrap_or_default()
    }

    /// Type into a field.
    pub fn set_field(&mut self, p: menu::path::PathId, f: menu::path::Field, text: &str) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_field(f, text)) {
            self.plane_changed();
        }
    }

    /// Whether the editor shows a field.
    pub fn field_shown(&self, p: menu::path::PathId, f: menu::path::Field) -> bool {
        self.plane.path(p).is_some_and(|x| x.shows(f))
    }

    /// A shown field's refusal.
    pub fn field_refusal(&self, p: menu::path::PathId, f: menu::path::Field) -> Option<String> {
        self.plane.path(p)?.field_refusal(f, self.now)
    }

    /// A shown field's hint (none while it is refused).
    pub fn field_hint(&self, p: menu::path::PathId, f: menu::path::Field) -> Option<String> {
        self.plane.path(p)?.field_hint(f, self.now)
    }

    /// Tick or untick "Wait after each deposit".
    pub fn set_wait_on(&mut self, p: menu::path::PathId, on: bool) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_wait_on(on)) {
            self.plane_changed();
        }
    }

    /// Tick or untick "Not before"; unticking does nothing on a Secondary heir.
    pub fn set_nb_on(&mut self, p: menu::path::PathId, on: bool) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_nb_on(on)) {
            self.plane_changed();
        }
    }

    /// Whether Not before is drawn ticked and disabled (Secondary heir).
    pub fn nb_locked(&self, p: menu::path::PathId) -> bool {
        self.plane.path(p).is_some_and(|x| x.nb_locked())
    }

    /// Whether the wait box is ticked.
    pub fn wait_on(&self, p: menu::path::PathId) -> bool {
        self.plane.path(p).is_some_and(|x| x.wait_on)
    }

    /// Whether the Not before box is ticked.
    pub fn nb_on(&self, p: menu::path::PathId) -> bool {
        self.plane.path(p).is_some_and(|x| x.nb_on)
    }

    /// The Not before pill.
    pub fn nb_mode(&self, p: menu::path::PathId) -> menu::path::NbMode {
        self.plane
            .path(p)
            .map_or(menu::path::NbMode::Blocks, |x| x.nb_mode)
    }

    /// Choose Not before's pill; the field is emptied.
    pub fn set_nb_mode(&mut self, p: menu::path::PathId, m: menu::path::NbMode) {
        if self.plane.path_mut(p).is_some_and(|x| x.set_nb_mode(m)) {
            self.plane_changed();
        }
    }
    // G3B-END

    // G3C-BEGIN
    // ---- Build my own: bands, offers, cap (S4-4) -----------------------------------

    /// The Creator row's title; `None` while no row is the Creator.
    fn creator_title(&self) -> Option<String> {
        self.people
            .ids()
            .into_iter()
            .find(|i| self.people.roles(*i).contains(&Role::Creator))
            .map(|i| self.people.title(i))
    }

    /// The refuges of a band, in the order added.
    pub fn band_refuges(&self, band: menu::Band) -> Vec<menu::RefugeId> {
        self.plane.band_ids(band)
    }

    /// A refuge's band.
    pub fn refuge_band(&self, id: menu::RefugeId) -> Option<menu::Band> {
        self.plane.band(id)
    }

    /// Whether the card holds its most refuges.
    pub fn refuges_full(&self) -> bool {
        self.plane.ids().len() >= menu::plane::MAX_REFUGES
    }

    /// The reason every offer and "Add a refuge here" is disabled, shown once
    /// under the plane's first band.
    pub fn refuge_cap_reason(&self) -> Option<&'static str> {
        self.refuges_full().then_some(menu::CAP_REASON)
    }

    /// W22's warning, shown once on the page.
    pub fn w22_warning(&self) -> &'static str {
        menu::W22_WARNING
    }

    /// An offer's button text; `None` for an offer naming the Creator while no
    /// row is the Creator (step 3 cannot be reached then).
    pub fn offer_label(&self, offer: menu::Offer) -> Option<String> {
        Some(match offer {
            menu::Offer::Everyday => format!("Add: {} alone, any time", self.creator_title()?),
            menu::Offer::M1 => format!("Add: {} alone after a wait", self.creator_title()?),
            menu::Offer::M2 => format!("Add: {} in a multisig", self.creator_title()?),
            menu::Offer::M3 => "Add: a multisig with a wait".to_owned(),
        })
    }

    /// Whether "Add a refuge here" is enabled.
    pub fn add_refuge_enabled(&self) -> bool {
        !self.refuges_full()
    }

    /// Whether an offer is enabled.
    pub fn offer_enabled(&self, offer: menu::Offer) -> bool {
        !self.refuges_full() && self.creator_id().is_some() && self.offer_label(offer).is_some()
    }

    fn creator_id(&self) -> Option<RowId> {
        self.people
            .ids()
            .into_iter()
            .find(|i| self.people.roles(*i).contains(&Role::Creator))
    }

    /// Press an offer in a band: add its refuge and fill its first path (the
    /// Creator alone, 1 key). M2 and M3 open the picker on the refuge with the
    /// Creator ticked and Multisig chosen. `None` while disabled.
    pub fn offer_press(&mut self, offer: menu::Offer) -> Option<menu::RefugeId> {
        if !self.offer_enabled(offer) {
            return None;
        }
        let creator = self.creator_id()?;
        let band = match offer {
            menu::Offer::Everyday => menu::Band::Everyday,
            _ => menu::Band::Middle,
        };
        // M2 and M3 open a picker: an open one first does its Cancel (choices-3 Q5).
        if matches!(offer, menu::Offer::M2 | menu::Offer::M3) {
            self.picker_cancel();
        }
        let refuge = self.plane.add(band)?;
        match offer {
            menu::Offer::Everyday | menu::Offer::M1 => {
                let wait = (offer == menu::Offer::M1).then_some(menu::OFFER_WAIT);
                self.plane
                    .add_path(refuge, menu::path::PathKind::Multisig, vec![creator], wait);
            }
            menu::Offer::M2 | menu::Offer::M3 => {
                self.picker = Some(menu::path::Picker {
                    refuge: Some(refuge),
                    ticked: vec![creator],
                    chosen: Some(menu::path::PathKind::Multisig),
                    offer: Some(offer),
                });
            }
        }
        self.plane_changed();
        Some(refuge)
    }

    /// "Remove refuge": the refuge and its paths go.
    pub fn remove_refuge(&mut self, id: menu::RefugeId) {
        let paths = self.plane.paths(id);
        if self.plane.remove(id) {
            if self.picker_refuge() == Some(id) {
                self.picker = None;
            }
            if self.editor.is_some_and(|e| paths.contains(&e)) {
                self.editor = None;
            }
            self.plane_changed();
        }
    }

    /// The parts of a refuge's card, in order.
    pub fn refuge_parts(&self, id: menu::RefugeId) -> Vec<menu::RefugePart> {
        use menu::RefugePart as P;
        let mut v = vec![P::Name];
        if !self.plane.paths(id).is_empty() {
            v.push(P::Paths);
        }
        if !self.refuge_warnings(id).is_empty() {
            v.push(P::Warnings);
        }
        v.push(P::AddPath);
        v.push(P::Remove);
        v
    }

    /// A refuge's warnings (S4-6 A, B and D), in amber on its card.
    pub fn refuge_warnings(&self, id: menu::RefugeId) -> Vec<String> {
        self.plane
            .ordered()
            .into_iter()
            .find(|r| r.id == id)
            .map(|r| menu::checks::warnings(r, &self.people, self.now))
            .unwrap_or_default()
    }

    /// Every item of step 3's gate that applies, in the gate's order (S4-6).
    pub fn refuges_gate_items(&self) -> Vec<menu::checks::Item> {
        menu::checks::items(
            &self.people,
            &self.plane,
            self.level == Level::Advanced,
            self.now,
        )
    }

    /// Step 3's gate (S4-6): off with the first item's text.
    pub fn refuges_gate(&self) -> Gate {
        match self.refuges_gate_items().into_iter().next() {
            Some(i) => Gate::off(i.text),
            None => Gate::on(),
        }
    }

    /// The text of a refuge's add button.
    pub fn add_path_label(&self, id: menu::RefugeId) -> &'static str {
        if self.plane.paths(id).is_empty() {
            menu::ADD_FIRST_PATH
        } else {
            menu::ADD_PATH
        }
    }

    /// What "Remove refuge" is spoken as.
    pub fn remove_refuge_spoken(&self, id: menu::RefugeId) -> String {
        format!("Remove {}", self.plane.name(id))
    }
    // G3C-END

    // ---- Build my own: step 4's seeds and the derivation (S4-7, S4-8) -----------------

    /// The seeds in order (S4-7): each person's main seed, then each emergency key.
    pub fn build_seeds(&self) -> Vec<menu::seeds::SeedId> {
        menu::seeds::seeds(&self.people, &self.plane)
    }

    /// A seed's title: "<row title>'s seed" or "<row title>'s emergency key".
    pub fn seed_title(&self, s: menu::seeds::SeedId) -> String {
        menu::seeds::title(&self.people, &self.plane, s)
    }

    /// A seed's letter.
    pub fn seed_letter(&self, s: menu::seeds::SeedId) -> Option<char> {
        self.letters.get(s)
    }

    /// Give a seed a letter no other seed has; whether it changed.
    pub fn set_seed_letter(&mut self, s: menu::seeds::SeedId, l: char) -> bool {
        if !self.seed_pills_shown(s) || self.seed_letter_refusal(s, l).as_deref() == Some(W2_S_05) {
            return false;
        }
        let changed = self.letters.set(s, l);
        if changed {
            self.letter_moved = None;
            self.changed(false);
        }
        changed
    }

    /// Why `l` is disabled for `s` (S5-4): the letter is another seed's.
    pub fn seed_letter_refusal(&self, s: menu::seeds::SeedId, l: char) -> Option<String> {
        if l == 'A' && self.makes.get(s) == Some(menu::seeds::Make::Grown) {
            return Some(W2_S_05.to_owned());
        }
        let other = self.letters.other_with(s, l)?;
        Some(format!(
            "{l} is already {}'s letter. The letter is engraved on each plate so people can tell plates apart; two seeds with one letter could be mixed up, the wrong plate picked up and the wrong seed restored, so a Refugium never holds two seeds with the same letter. Choose a free letter, and make this seed to fit it.",
            menu::seeds::title(&self.people, &self.plane, other)
        ))
    }

    /// The help under each seed block.
    pub fn seed_letter_help(&self) -> &'static str {
        menu::seeds::LETTER_HELP
    }

    /// Each seat's seed, in seat order (S4-8 "Seats").
    pub fn seat_seeds(&self) -> Vec<menu::seeds::SeedId> {
        menu::derive::seats(&self.people, &self.plane).seats
    }

    /// Step 4's page parts (W2-1); `None` on a preset card.
    pub fn step4_page(&self) -> Option<menu::seedpage::Step4Page> {
        use menu::seedpage as sp;
        if self.entry != Entry::BuildMyOwn {
            return None;
        }
        let st = menu::derive::seats(&self.people, &self.plane);
        let mut headings = vec![sp::heading::LETTERS, sp::heading::SEEDS];
        if self.any_make(|m| m == menu::seeds::Make::Record) {
            headings.push(sp::heading::MAKE);
        }
        if self.any_make(|m| m == menu::seeds::Make::Grown) {
            headings.push(sp::heading::ROOT);
        }
        if self.phone_section().is_some() {
            headings.push(sp::heading::PHONE);
        }
        if self.any_make(menu::seeds::Make::is_sitting) {
            headings.push(sp::heading::PLATES);
            headings.push(sp::heading::SITTING);
        }
        headings.push(sp::heading::KEYS);
        Some(sp::Step4Page {
            intro: sp::INTRO,
            headings,
            explanation: sp::Explanation {
                paragraphs: sp::PARAGRAPHS,
                refuges: sp::refuge_lines(&self.people, &self.plane, &st, self.now),
                closing: sp::CLOSING,
            },
        })
    }

    /// A planned wallet sitting collects private material before returning its wallet.
    pub fn needs_wallet_sitting(&self) -> bool {
        self.entry == Entry::BuildMyOwn
            && self.any_make(menu::seeds::Make::is_sitting)
            && self.sitting.read.is_none()
            && self.minted.is_none()
    }

    fn any_make(&self, f: impl Fn(menu::seeds::Make) -> bool) -> bool {
        self.build_seeds()
            .into_iter()
            .filter_map(|s| self.makes.get(s))
            .any(f)
    }

    /// How a seed is made (W2-2 item 2).
    pub fn seed_make(&self, s: menu::seeds::SeedId) -> Option<menu::seeds::Make> {
        self.makes.get(s)
    }

    /// Choose how a seed is made; whether it changed. A seed holding letter A
    /// does not become a grown seed (STOP-Q1: undecided, see the build report).
    pub fn set_seed_make(&mut self, s: menu::seeds::SeedId, m: menu::seeds::Make) -> bool {
        if m == menu::seeds::Make::Grown && self.letters.get(s) == Some('A') {
            return false;
        }
        let changed = self.makes.set(s, m);
        if changed {
            self.brought_known.retain(|x| *x != s);
            self.letter_moved = None;
            // W2-8: a sitting seed's seats hold no typed record (the hand-back fills
            // them); emptied with no "paste again" text, as the field is read-only.
            if m.is_sitting() {
                let st = menu::derive::seats(&self.people, &self.plane).seats;
                for (k, sd) in self.keys.iter_mut().zip(st) {
                    if sd == s {
                        *k = KeyField::default();
                    }
                }
            }
            self.changed(false);
        }
        changed
    }

    /// A seed's four radios, in their fixed order (W2-2 item 2).
    pub fn seed_make_choices(&self, s: menu::seeds::SeedId) -> Vec<MakeChoice> {
        let cur = self.makes.get(s);
        menu::seeds::Make::RADIOS
            .into_iter()
            .map(|make| MakeChoice {
                make,
                label: make.label(),
                chosen: cur == Some(make),
            })
            .collect()
    }

    /// W2-S-04 under a Co-signer seed grown from root 1 (W2-2 item 3).
    pub fn seed_warning(&self, s: menu::seeds::SeedId) -> Option<String> {
        (s.kind == menu::seeds::SeedKind::Cosigner
            && self.makes.get(s) == Some(menu::seeds::Make::Grown))
        .then(|| w2_s_04(&self.people.title(s.person)))
    }

    /// Whether a seed block shows the letter pills: not a brought seed's (W2-2 item 4).
    pub fn seed_pills_shown(&self, s: menu::seeds::SeedId) -> bool {
        self.makes.get(s) != Some(menu::seeds::Make::Existing)
    }

    /// The line in place of a brought seed's pills, W2-S-06 (W2-2 item 4).
    pub fn seed_letter_line(&self, s: menu::seeds::SeedId) -> Option<&'static str> {
        (self.makes.get(s) == Some(menu::seeds::Make::Existing)).then_some(W2_S_06)
    }

    /// A brought seed's letter question (W2-2 item 4); `None` for any other seed.
    pub fn brought_letter(&self, s: menu::seeds::SeedId) -> Option<BroughtLetter> {
        use menu::seeds::Make;
        if self.makes.get(s) != Some(Make::Existing) || self.letter_read(s) {
            return None;
        }
        let known = self.brought_known.contains(&s);
        let cur = self.letters.get(s);
        let mut choices = vec![BroughtChoice {
            letter: None,
            label: W2_S_09.to_owned(),
            chosen: !known,
            refusal: None,
        }];
        for (i, l) in menu::seeds::LETTERS.into_iter().enumerate() {
            let (first, last) = mr_codec::seeds::block_bounds(i as u8);
            choices.push(BroughtChoice {
                letter: Some(l),
                label: w2_s_10(l, first, last),
                chosen: known && cur == Some(l),
                refusal: self.brought_refusal(s, l),
            });
        }
        let (mut warning, mut record_warning) = (None, None);
        if !known {
            let join = |v: Vec<String>| -> String {
                match v.len() {
                    0 => String::new(),
                    1 => v[0].clone(),
                    n => format!("{} or {}", v[..n - 1].join(", "), v[n - 1]),
                }
            };
            let mut lettered: Vec<(char, String)> = Vec::new();
            let mut unknown: Vec<String> = Vec::new();
            let mut records: Vec<(char, String)> = Vec::new();
            for o in self.build_seeds() {
                if o == s {
                    continue;
                }
                let (Some(m), Some(l)) = (self.makes.get(o), self.letters.get(o)) else {
                    continue;
                };
                let t = self.seed_title(o);
                match m {
                    Make::Record => records.push((l, t)),
                    Make::Existing if !self.brought_known.contains(&o) => unknown.push(t),
                    _ => lettered.push((l, t)),
                }
            }
            lettered.sort();
            records.sort();
            let mut items: Vec<String> =
                lettered.iter().map(|(l, t)| format!("{l} ({t})")).collect();
            if !items.is_empty() {
                items[0] = format!("block {}", items[0]);
            }
            items.extend(
                unknown
                    .iter()
                    .map(|t| format!("the block of {t}'s first word")),
            );
            if !items.is_empty() {
                warning = Some(w2_s_12(&join(items)));
            }
            let mut r: Vec<String> = records.iter().map(|(l, t)| format!("{l} ({t})")).collect();
            if !r.is_empty() {
                r[0] = format!("block {}", r[0]);
                record_warning = Some(w2_s_13(&join(r)));
            }
        }
        Some(BroughtLetter {
            label: W2_S_08,
            hint: W2_S_11,
            choices,
            warning,
            record_warning,
        })
    }

    fn brought_refusal(&self, s: menu::seeds::SeedId, l: char) -> Option<String> {
        use menu::seeds::Make;
        let o = self.letters.other_with(s, l)?;
        match self.makes.get(o) {
            Some(Make::Existing) if self.brought_known.contains(&o) => {
                Some(w2_s_15(l, &self.seed_title(o)))
            }
            Some(Make::Record) => Some(w2_s_16(l, &self.seed_title(o))),
            _ => None,
        }
    }

    /// Answer a brought seed's letter question (`None`: not known yet); whether it changed.
    pub fn set_brought_letter(&mut self, s: menu::seeds::SeedId, l: Option<char>) -> bool {
        use menu::seeds::Make;
        if self.makes.get(s) != Some(Make::Existing) {
            return false;
        }
        let Some(l) = l else {
            let had = self.brought_known.contains(&s);
            self.brought_known.retain(|x| *x != s);
            if had {
                self.letter_moved = None;
                self.changed(false);
            }
            return had;
        };
        if self.brought_known.contains(&s) && self.letters.get(s) == Some(l) {
            return false;
        }
        if !menu::seeds::LETTERS.contains(&l) || self.brought_refusal(s, l).is_some() {
            return false;
        }
        self.letter_moved = None;
        let other = self.letters.other_with(s, l);
        if let Some(o) = other {
            self.letters.held.retain(|(h, _)| *h != o);
        }
        if let Some((_, x)) = self.letters.held.iter_mut().find(|(h, _)| *h == s) {
            *x = l;
        }
        if !self.brought_known.contains(&s) {
            self.brought_known.push(s);
        }
        self.changed(false);
        if let Some(o) = other
            && matches!(self.makes.get(o), Some(Make::Draws | Make::Grown))
            && let Some(to) = self.letters.get(o)
        {
            self.letter_moved = Some((o, l, to, s));
        }
        true
    }

    /// W2-S-14 under a seed whose letter an answer moved.
    pub fn seed_letter_notice(&self, s: menu::seeds::SeedId) -> Option<String> {
        let (o, from, to, b) = self.letter_moved?;
        (o == s).then(|| w2_s_14(from, to, &self.seed_title(b)))
    }

    /// Whether a kept hand-back, current or stale (W2-HB-06 shows), gave this seed's letter
    /// (§W2-7): the question is hidden. A stale hand-back is dropped from `read`, so the
    /// `stale` flag stands for it until a new export or read.
    fn letter_read(&self, s: menu::seeds::SeedId) -> bool {
        self.sitting.stale
            || self
                .sitting
                .read
                .as_ref()
                .is_some_and(|r| r.letters.iter().any(|(x, _)| *x == s))
    }

    /// The letters of the grown seeds, ascending: root 1's mask (W2-3).
    pub fn root_mask(&self) -> Vec<char> {
        let mut v: Vec<char> = self
            .build_seeds()
            .into_iter()
            .filter(|s| self.makes.get(*s) == Some(menu::seeds::Make::Grown))
            .filter_map(|s| self.letters.get(s))
            .collect();
        v.sort_unstable();
        v
    }

    /// "The root" (W2-3): shown when a seed is grown.
    pub fn root_section(&self) -> Option<RootSection> {
        if self.entry != Entry::BuildMyOwn {
            return None;
        }
        let mask = self.root_mask();
        if mask.is_empty() {
            return None;
        }
        let creator = self
            .people
            .ids()
            .into_iter()
            .find(|p| self.people.has(*p, Role::Creator))?;
        let letters: Vec<String> = mask.iter().map(char::to_string).collect();
        Some(RootSection {
            line: w2_r_01(&self.people.title(creator), &letters.join(", ")),
            hint: W2_R_02.to_owned(),
        })
    }

    /// "Plates" (W2-4): the seed plates the sitting engraves, exactly (W1 §11.1).
    pub fn plates_section(&self) -> Option<PlatesSection> {
        use menu::seeds::{Make, SeedKind};
        if self.entry != Entry::BuildMyOwn || !self.any_make(Make::is_sitting) {
            return None;
        }
        let root = usize::from(self.any_make(|m| m == Make::Grown));
        let (mut seeds, mut brought) = (0usize, 0usize);
        for s in self.build_seeds() {
            match self.makes.get(s) {
                Some(Make::Draws) => seeds += 1,
                // The Creator's seed and the emergency key, grown, are the root plate's.
                Some(Make::Grown) if !matches!(s.kind, SeedKind::Creator | SeedKind::Emergency) => {
                    seeds += 1;
                }
                Some(Make::Existing) => brought += 1,
                _ => {}
            }
        }
        let mut parts: Vec<String> = Vec::new();
        if root > 0 {
            parts.push("1 root plate".to_owned());
        }
        if seeds > 0 {
            parts.push(format!(
                "{seeds} seed plate{}",
                if seeds == 1 { "" } else { "s" }
            ));
        }
        if brought > 0 {
            parts.push(format!("up to {brought} for brought seeds"));
        }
        let phone = usize::from(self.phone_plate_counts());
        if phone > 0 {
            parts.push("1 phone wallet plate".to_owned());
        }
        let n = root + seeds + brought + phone;
        Some(PlatesSection {
            line: w2_pc_01(&n.to_string(), &parts.join(", ")),
            hint: w2_pc_02(root > 0),
        })
    }

    /// The "Make each seed" section (S5-6); `None` on a preset card.
    pub fn make_section(&self) -> Option<menu::seedpage::MakeSection> {
        use menu::seedpage as sp;
        if self.entry != Entry::BuildMyOwn {
            return None;
        }
        let seeds: Vec<sp::MakeSeed> = self
            .build_seeds()
            .into_iter()
            .filter(|s| self.makes.get(*s) == Some(menu::seeds::Make::Record))
            .filter_map(|s| {
                let l = self.letters.get(s)?;
                Some(sp::MakeSeed {
                    heading: format!("{} (letter {l})", self.seed_title(s)),
                    pieces: sp::seed_pieces(l),
                })
            })
            .collect();
        if seeds.is_empty() {
            return None;
        }
        Some(sp::MakeSection {
            lead: sp::LEAD,
            program: sp::program(),
            seeds,
        })
    }

    /// The signer line (S5-7), once on the page; `None` on a preset card.
    pub fn signer_line(&self) -> Option<&'static str> {
        (self.entry == Entry::BuildMyOwn && self.any_make(|m| m == menu::seeds::Make::Record))
            .then_some(menu::seedpage::SIGNER)
    }

    /// A seed block's word-list disclosure (S5-5); `None` for a seed not on the card.
    pub fn seed_words(&self, s: menu::seeds::SeedId) -> Option<menu::seedpage::SeedWords> {
        if self.makes.get(s) == Some(menu::seeds::Make::Existing) {
            return None;
        }
        let l = self.letters.get(s)?;
        Some(menu::seedpage::SeedWords {
            title: format!("{}’s backup label: Seed {l}", self.person_title(s.person)),
            flip: if self.seed_make(s) == Some(menu::seeds::Make::Record) {
                menu::seedpage::FLIP
            } else {
                ""
            },
            lines: menu::seedpage::words_lines(l),
        })
    }

    /// The seat map: each seat's seed letter, comma-separated.
    pub fn seat_map_text(&self) -> String {
        menu::derive::seat_map(
            &menu::derive::seats(&self.people, &self.plane),
            &self.letters,
        )
    }

    /// A refuge's template at a Mint whose tip is `tip` (empty with no path).
    pub fn template_text(&self, r: menu::RefugeId, tip: Tip) -> String {
        let st = menu::derive::seats(&self.people, &self.plane);
        let mut first = 0;
        for rf in self.plane.ordered() {
            if rf.id == r {
                return menu::derive::template(rf, &st, first, tip.blocks, self.now);
            }
            first += rf.paths.len();
        }
        String::new()
    }

    /// The shapes file at `tip`.
    pub fn shapes_text(&self, tip: Tip) -> String {
        menu::derive::shapes_file(
            &self.people,
            &self.plane,
            self.level == Level::Advanced,
            tip.blocks,
            self.now,
        )
    }

    /// The seeds mr's hot/cold rule names at a Mint whose tip is `tip` (S4-8).
    pub fn hot_cold_seeds(&self, tip: Tip) -> Vec<menu::seeds::SeedId> {
        menu::consent::hot_cold_seeds(
            &self.people,
            &self.plane,
            tip.blocks,
            tip.mediantime,
            self.now,
        )
    }

    /// The `hot_cold_seed` tick's label at `tip`; `None` when no seed is named.
    pub fn hot_cold_label(&self, tip: Tip) -> Option<String> {
        let seeds = self.hot_cold_seeds(tip);
        (!seeds.is_empty())
            .then(|| menu::consent::hot_cold_label(&self.people, &self.plane, &seeds))
    }

    /// A refusal's lines at `tip`: each consent whose flag a line holds is
    /// named (its tick is offered). Only the four consents Guided does not
    /// show make the "Switch to Advanced" text.
    pub fn note_refusal(&mut self, lines: &[String], tip: Tip) {
        let mut names = false;
        for c in Consent::EVERY {
            if lines.iter().any(|l| l.contains(c.flag())) {
                self.named[c.index()] = true;
                if c == Consent::HotColdSeed {
                    self.refusal_tip = Some(tip);
                } else {
                    names = true;
                }
            }
        }
        self.latest_names_consent = names;
    }

    /// Set a refuge's Slot table (Advanced's pills none and classic).
    pub fn set_refuge_classic(&mut self, r: menu::RefugeId, on: bool) {
        if on && self.refuge_classic_reason(r).is_some() {
            return;
        }
        if self.plane.set_classic(r, on) {
            self.plane_changed();
        }
    }

    /// Why a refuge's classic Slot table pill is disabled (§PM-13 A2); `None`
    /// when it is enabled.
    pub fn refuge_classic_reason(&self, r: menu::RefugeId) -> Option<&'static str> {
        if !self.plane.ids().contains(&r) {
            return None;
        }
        let locked = self.plane.paths(r).into_iter().any(|p| {
            self.plane
                .path(p)
                .is_some_and(|x| x.kind() == menu::path::PathKind::Decaying || x.wait_on || x.nb_on)
        });
        (!locked).then_some(menu::CLASSIC_NEEDS_LOCK)
    }

    /// The disabled type pills' reasons, one line per distinct reason (§PM-13 A15).
    pub fn picker_reason_lines(&self) -> Vec<String> {
        let mut groups: Vec<(Vec<&'static str>, String)> = Vec::new();
        for kind in menu::path::PathKind::ALL {
            let Some(reason) = self.picker_pill_reason(kind) else {
                continue;
            };
            match groups.iter_mut().find(|(_, r)| *r == reason) {
                Some((labels, _)) => labels.push(kind.label()),
                None => groups.push((vec![kind.label()], reason)),
            }
        }
        groups
            .into_iter()
            .map(|(labels, reason)| {
                let joined = match labels.split_last() {
                    Some((last, rest)) if !rest.is_empty() => {
                        format!("{} and {last}", rest.join(", "))
                    }
                    _ => labels.join(""),
                };
                format!("{joined}: {reason}")
            })
            .collect()
    }

    /// Whether a refuge's Slot table is classic.
    pub fn refuge_classic(&self, r: menu::RefugeId) -> bool {
        self.plane.classic(r)
    }

    /// Set an heir's card mode (S4-3).
    pub fn set_person_heir_card(&mut self, id: RowId, mode: HeirCard) {
        if self.people.set_heir_card(id, mode) {
            self.changed(true);
        }
    }

    /// The preset picked.
    pub fn preset(&self) -> Option<&'static str> {
        self.preset
    }

    /// Pick a preset this level offers.
    pub fn choose_preset(&mut self, name: &str) -> bool {
        let Some(&p) = self.offered_presets().iter().find(|p| **p == name) else {
            return false;
        };
        if self.preset != Some(p) || self.entry != Entry::Preset {
            // Back from Build my own: the Preset seats it kept, or none (a
            // draft keeps one entry's seats only; S4-1 is for the session).
            if self.entry == Entry::BuildMyOwn {
                self.bmo_first_words = Some(std::mem::take(&mut self.first_words));
                let (seats, ticks) = self.preset_kept.take().unwrap_or_default();
                self.seats = seats;
                self.first_words = ticks;
            }
            // H-11: rows the holder has not touched are replaced by the new
            // preset's People; rows with edits stay as they are.
            let untouched = self.rows_untouched();
            if !self.extra_presets.is_empty() && self.preset != Some(p) {
                let old = self.layout();
                if let Some(pos) = self.extra_presets.iter().position(|x| *x == p)
                    && let Some(primary) = self.preset
                {
                    self.extra_presets[pos] = primary;
                }
                self.preset = Some(p);
                self.entry = Entry::Preset;
                self.apply_selection_change(old, untouched);
                return true;
            }
            self.preset = Some(p);
            self.entry = Entry::Preset;
            if untouched {
                self.prefill_rows();
            }
            self.step1_changed();
        }
        true
    }

    /// The roles a preset's People start with, one per row: the Creator,
    /// then a Co-signer for each other owner seat, then an Heir for each
    /// heir seat. A seat is an heir's when the template gates it as
    /// `and_v(v:pk(@j),after(..))` or `older(..)` (the pk or pkh form).
    fn preset_roles(name: &str) -> Vec<Role> {
        let Some((_, template, _)) = preset_entry(name) else {
            return vec![Role::Creator];
        };
        let seats = seat_count_of(template);
        let heirs = (0..seats)
            .filter(|j| {
                ["v:pk(@", "v:pkh(@"].iter().any(|k| {
                    template.contains(&format!("and_v({k}{j}),after("))
                        || template.contains(&format!("and_v({k}{j}),older("))
                })
            })
            .count();
        let mut roles = vec![Role::Creator];
        roles.extend((1..seats.saturating_sub(heirs)).map(|_| Role::Cosigner));
        roles.extend((0..heirs).map(|_| Role::Heir));
        roles
    }

    /// Whether the rows are exactly what the chosen preset (or, with none
    /// chosen, a new Create) starts with, and the holder has typed nothing
    /// into them: no name, no letter, no card mode.
    fn rows_untouched(&self) -> bool {
        let start = self.initial_preset_roles();
        self.rows.len() == start.len()
            && self.rows.iter().zip(&start).all(|(r, role)| {
                r.name.is_empty()
                    && r.heir_card == HeirCard::Sealed
                    && r.sets.iter().all(BTreeSet::is_empty)
                    && Role::ALL.into_iter().all(|x| r.has(x) == (x == *role))
            })
    }

    /// Replace the rows by the preset's People: one row per participant, its
    /// role ticked, the name blank, no letters.
    fn prefill_rows(&mut self) {
        self.rows.clear();
        for role in self.initial_preset_roles() {
            let id = RowId(self.next_id);
            self.next_id += 1;
            self.rows.push(Row::new(id));
            self.tick_row_role(id, role, true);
        }
        self.letter_loss();
    }

    /// The slot tables this level offers.
    pub fn offered_slot_tables(&self) -> Vec<SlotTable> {
        match self.level {
            Level::Guided => vec![SlotTable::None],
            Level::Advanced => vec![SlotTable::None, SlotTable::Classic],
        }
    }

    /// The slot table.
    pub fn slot_table(&self) -> SlotTable {
        self.slot
    }

    /// Pick a slot table this level offers.
    pub fn choose_slot_table(&mut self, t: SlotTable) -> bool {
        if !self.offered_slot_tables().contains(&t) {
            return false;
        }
        if self.slot != t {
            self.slot = t;
            self.step1_changed();
        }
        true
    }

    /// The template's seats.
    pub fn seat_count(&self) -> usize {
        if self.entry == Entry::BuildMyOwn {
            return menu::derive::seats(&self.people, &self.plane).seats.len();
        }
        if !self.extra_presets.is_empty() {
            return self.layout().len();
        }
        self.preset
            .and_then(preset_entry)
            .map_or(0, |(_, t, _)| seat_count_of(t))
    }

    // ---- step 2 ---------------------------------------------------------------

    /// The rows, in the order they were added.
    pub fn participants(&self) -> Vec<RowId> {
        self.rows.iter().map(|r| r.id).collect()
    }

    fn row(&self, id: RowId) -> Option<&Row> {
        self.rows.iter().find(|r| r.id == id)
    }

    fn row_mut(&mut self, id: RowId) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.id == id)
    }

    /// Add a participant row (no role yet): every key field is cleared.
    pub fn add_participant(&mut self) -> RowId {
        let id = RowId(self.next_id);
        self.next_id += 1;
        self.rows.push(Row::new(id));
        let held = self.clear_all_keys();
        self.note_cleared(held);
        self.changed(true);
        id
    }

    /// Remove a participant row: every key field is cleared.
    pub fn remove_participant(&mut self, id: RowId) {
        let before = self.rows.len();
        self.rows.retain(|r| r.id != id);
        if self.rows.len() != before {
            let held = self.clear_all_keys();
            self.note_cleared(held);
            self.letter_loss();
            self.changed(true);
        }
    }

    /// A row's ticked roles, in the order Creator, Co-signer, Heir, Executor.
    pub fn roles(&self, id: RowId) -> Vec<Role> {
        self.row(id)
            .map(|r| Role::ALL.into_iter().filter(|x| r.has(*x)).collect())
            .unwrap_or_default()
    }

    /// Tick or untick a role on a row; whether anything changed. Ticking
    /// takes the role's lowest number no other row holds (STOP 6) and adds
    /// its empty set; unticking unticks the set's letters, each with an
    /// untick's effects, and frees the number (§PM-2). A disabled role
    /// cannot be ticked.
    pub fn tick_row_role(&mut self, id: RowId, role: Role, on: bool) -> bool {
        if on && self.role_disabled(role).is_some() {
            return false;
        }
        if self.row(id).is_none_or(|r| r.has(role) == on) {
            return false;
        }
        let number = if on {
            self.lowest_free_number(role, id)
        } else {
            0
        };
        if let Some(r) = self.row_mut(id) {
            let i = role_index(role);
            r.ticks[i] = on;
            r.numbers[i] = number;
            if !on && role != Role::Helper {
                r.sets[i].clear();
            }
        }
        if !on {
            self.letter_loss();
        }
        self.changed(true);
        true
    }

    /// Why `role`'s checkbox is disabled in the chosen preset (PT-1): the
    /// presets with no Key seat have no Co-signer.
    pub fn role_disabled(&self, role: Role) -> Option<String> {
        (role == Role::Cosigner
            && self.preset.is_some()
            && self.preset_names().all(|p| wsh_form(p) == "owner-heir"))
        .then(|| ROW_COSIGNER_DISABLED.to_owned())
    }

    /// The lowest number from 1 that no row but `except` holds for `role`.
    fn lowest_free_number(&self, role: Role, except: RowId) -> u32 {
        let mut n = 1;
        while self
            .rows
            .iter()
            .any(|r| r.id != except && r.has(role) && r.numbers[role_index(role)] == n)
        {
            n += 1;
        }
        n
    }

    /// A row's name.
    pub fn name(&self, id: RowId) -> &str {
        self.row(id).map_or("", |r| r.name.as_str())
    }

    /// Set a row's name (kept on screen and in memory only).
    pub fn set_name(&mut self, id: RowId, name: &str) {
        let changed = self.row_mut(id).is_some_and(|r| {
            if r.name == name {
                false
            } else {
                r.name = name.to_owned();
                true
            }
        });
        if changed {
            self.changed(true);
        }
    }

    /// The letters of the seeds in the set of `role` on a row (none for the
    /// Executor or an unticked role).
    pub fn kit_letters(&self, id: RowId, role: Role) -> Vec<char> {
        self.row(id)
            .and_then(|r| r.set(role))
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Add or remove one letter (A to P) of the set of `role` on a row; the
    /// Executor has no set, and a letter ticked in another set of the row
    /// cannot be ticked (§PM-1). A letter no kit holds any longer leaves
    /// its seats.
    pub fn toggle_kit_letter(&mut self, id: RowId, role: Role, letter: char) {
        let l = letter.to_ascii_uppercase();
        if !('A'..='P').contains(&l) || self.row(id).is_none_or(|r| !r.has(role)) {
            return;
        }
        let ticked = self
            .row(id)
            .and_then(|r| r.set(role))
            .is_some_and(|s| s.contains(&l));
        if !ticked && self.letter_disabled_reason(id, role, l).is_some() {
            return;
        }
        let changed = self.row_mut(id).is_some_and(|r| {
            if role == Role::Helper {
                return false;
            }
            let set = &mut r.sets[role_index(role)];
            if !set.remove(&l) {
                set.insert(l);
            }
            true
        });
        if changed {
            self.letter_loss();
            self.changed(true);
        }
    }

    /// Why `letter` is disabled in the set of `role` on a row (PT-2): it is
    /// ticked in another set of the same row.
    pub fn letter_disabled_reason(&self, id: RowId, role: Role, letter: char) -> Option<String> {
        let r = self.row(id)?;
        let l = letter.to_ascii_uppercase();
        let holder = [Role::Creator, Role::Cosigner, Role::Heir]
            .into_iter()
            .find(|o| *o != role && r.set(*o).is_some_and(|s| s.contains(&l)))?;
        Some(fill(
            LETTER_IN_OTHER_SET,
            &[
                ("<L>", &l.to_string()),
                ("<row title>", &self.row_title(id)),
                ("<Role>", holder.label()),
            ],
        ))
    }

    /// The label of the set of `role` on a row: "Seeds this person keeps"
    /// for a row with one set, PT-3 otherwise.
    pub fn set_label(&self, id: RowId, role: Role) -> String {
        if self.row(id).is_some_and(|r| r.holding().len() >= 2) {
            fill(SET_LABEL_ROLE, &[("<Role>", role.label())])
        } else {
            SEEDS_LABEL.to_owned()
        }
    }

    /// The other rows with Executor ticked, in row order.
    pub fn executors_for(&self, id: RowId) -> Vec<RowId> {
        self.rows
            .iter()
            .filter(|r| r.id != id && r.has(Role::Helper))
            .map(|r| r.id)
            .collect()
    }

    /// A row's card mode (heirs only).
    pub fn heir_card(&self, id: RowId) -> HeirCard {
        self.row(id).map_or(HeirCard::Sealed, |r| r.heir_card)
    }

    /// Set an heir's card mode.
    pub fn set_heir_card(&mut self, id: RowId, mode: HeirCard) {
        let changed = self.row_mut(id).is_some_and(|r| {
            let c = r.heir_card != mode;
            r.heir_card = mode;
            c
        });
        if changed {
            self.changed(true);
        }
    }

    /// A row's token (§8.3 "Tokens, not names" [D24-E4]): `creator`;
    /// `cosigner<n>`, `heir<n>`, `helper<n>` with the number the row took
    /// with its role (STOP 6, Brian 2026-10-20: removing a row renumbers no
    /// other).
    pub fn token(&self, id: RowId) -> Option<String> {
        let row = self.row(id)?;
        let role = row.first()?;
        if role == Role::Creator {
            return Some("creator".to_owned());
        }
        Some(format!("{}{}", role.name(), row.numbers[role_index(role)]))
    }

    /// Seat `seat`'s seed letter.
    pub fn seat_letter(&self, seat: usize) -> Option<char> {
        if self.entry == Entry::BuildMyOwn {
            let st = menu::derive::seats(&self.people, &self.plane).seats;
            return self.letters.get(*st.get(seat)?);
        }
        self.seats.get(seat).copied().flatten()
    }

    /// The other-cards tick (step 3, §8.3 "Other Refugium cards"
    /// [D24-E24]): Mint waits for it. It runs no call and is no change.
    pub fn set_sibling_tick(&mut self, ticked: bool) {
        self.sibling = ticked;
    }

    /// The sibling tick.
    pub fn sibling_tick(&self) -> bool {
        self.sibling
    }

    /// A row's title (§8.3): the name as typed; while it is empty, the
    /// role's label with the row's number ("Creator", "Co-signer <n>",
    /// "Heir <n>", "Executor <n>"), or "New participant" with no role.
    pub fn row_title(&self, id: RowId) -> String {
        let Some(r) = self.row(id) else {
            return String::new();
        };
        if !r.name.is_empty() {
            return r.name.clone();
        }
        match r.first() {
            None => NEW_PARTICIPANT.to_owned(),
            Some(Role::Creator) => Role::Creator.label().to_owned(),
            Some(role) => format!("{} {}", role.label(), r.numbers[role_index(role)]),
        }
    }

    /// The row titles of the kits that hold `letter`, joined by ", ".
    fn holders(&self, letter: char) -> String {
        if self.entry == Entry::BuildMyOwn {
            // A seed has one holder (S4-7): the person it belongs to.
            return menu::seeds::seeds(&self.people, &self.plane)
                .into_iter()
                .filter(|sd| self.letters.get(*sd) == Some(letter))
                .map(|sd| self.people.title(sd.person))
                .collect::<Vec<_>>()
                .join(", ");
        }
        self.rows
            .iter()
            .filter(|r| r.sets.iter().any(|s| s.contains(&letter)))
            .map(|r| self.row_title(r.id))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Every letter ticked in any kit, in letter order.
    fn ticked_letters(&self) -> BTreeSet<char> {
        self.rows.iter().flat_map(|r| r.all_letters()).collect()
    }

    /// The first seat in seat order other than `seat` that chose `letter`.
    fn other_seat_with(&self, seat: usize, letter: char) -> Option<usize> {
        (0..self.seats.len()).find(|s| *s != seat && self.seats[*s] == Some(letter))
    }

    /// Choose seat `seat`'s seed among the letters the kits hold: false, and
    /// nothing changed, for a letter no kit holds or, in Guided, one another
    /// seat chose. The seat's own letter again is true and no change
    /// ([D24-E33 (16)]). A changed letter clears the seat's key field.
    pub fn choose_seat_seed(&mut self, seat: usize, letter: char) -> bool {
        if seat >= self.seats.len() {
            return false;
        }
        if self.seats[seat] == Some(letter) {
            return true;
        }
        if !self.held(letter)
            || (self.level == Level::Guided && self.other_seat_with(seat, letter).is_some())
        {
            return false;
        }
        self.seats[seat] = Some(letter);
        if self.keys.get_mut(seat).is_some_and(KeyField::clear) {
            self.note_cleared(vec![seat]);
        }
        self.changed(true);
        true
    }

    /// Seat `seat`'s seed pills: one per letter ticked in any kit, in letter
    /// order. In Guided a letter another seat chose is disabled, its reason
    /// naming the first such seat in seat order ([D24-E33 (9)]).
    pub fn seat_choices(&self, seat: usize) -> Vec<SeatChoice> {
        if seat >= self.seats.len() {
            return Vec::new();
        }
        self.ticked_letters()
            .into_iter()
            .map(|l| {
                let letter = l.to_string();
                let holders = self.holders(l);
                let chosen = self.seats[seat] == Some(l);
                let taken = if chosen || self.level == Level::Advanced {
                    None
                } else {
                    self.other_seat_with(seat, l)
                };
                let reason = taken.map(|s| {
                    fill(
                        GUIDED_LETTER_REASON,
                        &[
                            ("<L>", &letter),
                            ("<that seat's name>", &self.seat_name_of(s)),
                        ],
                    )
                });
                SeatChoice {
                    letter: l,
                    label: fill(
                        SEED_PILL,
                        &[
                            ("<L>", &letter),
                            (
                                "<the row titles of the kits that hold L, joined by ', '>",
                                &holders,
                            ),
                        ],
                    ),
                    spoken: fill(
                        SEED_PILL_SPOKEN,
                        &[("<L>", &letter), ("<those row titles>", &holders)],
                    ),
                    chosen,
                    enabled: taken.is_none(),
                    reason,
                }
            })
            .collect()
    }

    /// Seat `seat`'s name by the current preset.
    pub fn seat_name_of(&self, seat: usize) -> String {
        if self.entry == Entry::BuildMyOwn {
            return menu::derive::seat_name(
                &self.people,
                &self.plane,
                &menu::derive::seats(&self.people, &self.plane),
                seat,
            );
        }
        if !self.extra_presets.is_empty() {
            return self.layout().name(seat).unwrap_or_default();
        }
        self.preset
            .and_then(|p| seats::seat_name(p, seat))
            .unwrap_or_default()
            .to_owned()
    }

    /// The current preset's seat names, in seat order.
    pub fn seat_names(&self) -> Vec<String> {
        (0..self.seat_count())
            .map(|s| self.seat_name_of(s))
            .collect()
    }

    /// The seats the letters of `set` fill, in seat order.
    fn filled_by(&self, set: &BTreeSet<char>) -> Vec<usize> {
        (0..self.seats.len())
            .filter(|s| self.seats[*s].is_some_and(|l| set.contains(&l)))
            .collect()
    }

    /// The heir rule's refusal for row `r` ("An heir's seeds", §PM-4), if
    /// any, with the role of the set it stands under: the first of Co-signer,
    /// Heir whose letters fill a seat the text names. A row with Creator
    /// ticked is passed over (item 5 refuses it first).
    fn heir_text(&self, r: &Row) -> Option<(Role, String)> {
        if !r.has(Role::Heir) || r.has(Role::Creator) {
            return None;
        }
        let preset = self.preset?;
        let union: BTreeSet<char> = [Role::Cosigner, Role::Heir]
            .into_iter()
            .flat_map(|role| r.sets[role_index(role)].iter().copied())
            .collect();
        let bad = if self.extra_presets.is_empty() {
            seats::heir_any_time_seats(preset, &self.filled_by(&union))
        } else {
            self.layout().heir_refusal(&self.filled_by(&union))
        };
        if bad.is_empty() {
            return None;
        }
        let under = [Role::Cosigner, Role::Heir]
            .into_iter()
            .find(|role| {
                let own = self.filled_by(&r.sets[role_index(*role)]);
                bad.iter().any(|s| own.contains(s))
            })
            .unwrap_or(Role::Heir);
        let names = bad
            .iter()
            .map(|s| self.seat_name_of(*s))
            .collect::<Vec<_>>()
            .join(", ");
        let title = self.row_title(r.id);
        Some((
            under,
            fill(
                HEIR_ANY_TIME,
                &[("<row title>", &title), ("<seat names>", &names)],
            ),
        ))
    }

    /// The number of roles ticked on row `r`, Executor included.
    fn ticked(r: &Row) -> usize {
        r.ticks.iter().filter(|t| **t).count()
    }

    /// The letters of row `r`'s sets that fill no seat, in letter order, each
    /// with the role of the set that holds it and its text (S4's for a row
    /// with one ticked role, PT-5 for two or more).
    fn unused_letter_texts(&self, r: &Row) -> Vec<(Role, String)> {
        let title = self.row_title(r.id);
        let many = Self::ticked(r) >= 2;
        let mut out: Vec<(char, Role, String)> = Vec::new();
        for role in r.holding() {
            for l in &r.sets[role_index(role)] {
                if !self.seats.contains(&Some(*l)) {
                    let text = if many {
                        fill(
                            LETTER_ITEM_ROLE,
                            &[
                                ("<L>", &l.to_string()),
                                ("<row title>", &title),
                                ("<Role>", role.label()),
                            ],
                        )
                    } else {
                        fill(
                            LETTER_FILLS_NO_SEAT,
                            &[("<L>", &l.to_string()), ("<row title>", &title)],
                        )
                    };
                    out.push((*l, role, text));
                }
            }
        }
        out.sort_by_key(|(l, _, _)| *l);
        out.into_iter().map(|(_, role, t)| (role, t)).collect()
    }

    /// The seeds item's text for the set of `role` on row `r`.
    fn seeds_text(&self, r: &Row, role: Role) -> String {
        let title = self.row_title(r.id);
        if Self::ticked(r) >= 2 {
            fill(
                SEEDS_ITEM_ROLE,
                &[("<row title>", &title), ("<Role>", role.label())],
            )
        } else {
            fill(TICK_SEEDS, &[("<row title>", &title)])
        }
    }

    /// The seat-holding roles of row `r` whose set has no letter, in order.
    fn empty_sets(r: &Row) -> Vec<Role> {
        r.holding()
            .into_iter()
            .filter(|role| r.sets[role_index(*role)].is_empty())
            .collect()
    }

    /// The rows whose Creator is ticked after the first.
    fn later_creators(&self) -> Vec<RowId> {
        self.rows
            .iter()
            .filter(|r| r.has(Role::Creator))
            .skip(1)
            .map(|r| r.id)
            .collect()
    }

    /// The rows with Creator and another role ticked.
    fn creator_with_others(&self) -> Vec<RowId> {
        self.rows
            .iter()
            .filter(|r| r.has(Role::Creator) && Self::ticked(r) >= 2)
            .map(|r| r.id)
            .collect()
    }

    /// Step 2's gate (§PM-3, nine items), the first of: no row, no role, no
    /// Creator, second Creator, Creator with another role, seeds, seat,
    /// letter, heir.
    pub fn step2_gate(&self) -> Gate {
        if self.rows.is_empty() {
            return Gate::off(ADD_PARTICIPANT_FIRST);
        }
        if let Some(r) = self.rows.iter().find(|r| r.first().is_none()) {
            return Gate::off(fill(PICK_ROLE, &[("<row title>", &self.row_title(r.id))]));
        }
        if !self.rows.iter().any(|r| r.has(Role::Creator)) {
            return Gate::off(MAKE_CREATOR);
        }
        if let Some(id) = self.later_creators().first() {
            return Gate::off(fill(
                ONLY_ONE_CREATOR,
                &[("<row title>", &self.row_title(*id))],
            ));
        }
        if let Some(id) = self.creator_with_others().first() {
            return Gate::off(fill(
                menu::GATE_CREATOR_ONLY,
                &[("<row title>", &self.row_title(*id))],
            ));
        }
        if let Some((r, role)) = self
            .rows
            .iter()
            .find_map(|r| Self::empty_sets(r).first().map(|role| (r, *role)))
        {
            return Gate::off(self.seeds_text(r, role));
        }
        if let Some(s) = (0..self.seats.len()).find(|s| self.seats[*s].is_none()) {
            return Gate::off(fill(CHOOSE_SEED, &[("<seat name>", &self.seat_name_of(s))]));
        }
        if let Some(t) = self
            .rows
            .iter()
            .find_map(|r| self.unused_letter_texts(r).into_iter().next())
        {
            return Gate::off(t.1);
        }
        if let Some(t) = self.rows.iter().find_map(|r| self.heir_text(r)) {
            return Gate::off(t.1);
        }
        Gate::on()
    }

    /// The gate notices under row `id`: under its card, the role text, the
    /// second-Creator text and the Creator-only text (items 2, 4, 5); under
    /// each set, its hints, then the seeds, letter and heir texts. One per
    /// item that fails.
    pub fn row_notices(&self, id: RowId) -> RowNotices {
        let Some(r) = self.row(id) else {
            return RowNotices::default();
        };
        let title = self.row_title(id);
        let mut n = RowNotices::default();
        if r.first().is_none() {
            n.card.push(fill(PICK_ROLE, &[("<row title>", &title)]));
        }
        if self.later_creators().contains(&id) {
            n.card
                .push(fill(ONLY_ONE_CREATOR, &[("<row title>", &title)]));
        }
        if self.creator_with_others().contains(&id) {
            n.card
                .push(fill(menu::GATE_CREATOR_ONLY, &[("<row title>", &title)]));
        }
        let empty = Self::empty_sets(r);
        let unused = self.unused_letter_texts(r);
        let heir = self.heir_text(r);
        for role in r.holding() {
            let mut hints = Vec::new();
            for l in 'A'..='P' {
                hints.extend(self.letter_disabled_reason(id, role, l));
            }
            let mut notices = Vec::new();
            if empty.contains(&role) {
                notices.push(self.seeds_text(r, role));
            }
            notices.extend(
                unused
                    .iter()
                    .filter(|(o, _)| *o == role)
                    .map(|(_, t)| t.clone()),
            );
            if let Some((_, t)) = heir.as_ref().filter(|(under, _)| *under == role) {
                notices.push(t.clone());
            }
            n.sets.push(SetNotes {
                role,
                hints,
                notices,
            });
        }
        n
    }

    /// The gate notice under seat `seat`'s block: "Choose the seed for …"
    /// while it has none.
    pub fn seat_notice(&self, seat: usize) -> Option<String> {
        (seat < self.seats.len() && self.seats[seat].is_none())
            .then(|| fill(CHOOSE_SEED, &[("<seat name>", &self.seat_name_of(seat))]))
    }

    /// "Your setup at a glance": one row per seat, the sentence, and the
    /// text "Copy" puts on the clipboard (P-18c).
    pub fn glance(&self, dating: Dating) -> Glance {
        let rows: Vec<[String; 4]> = (0..self.seat_count())
            .map(|s| {
                let (seed, held) = match self.seat_letter(s) {
                    Some(l) => {
                        let h = self.holders(l);
                        let h = if h.is_empty() {
                            NOBODY_YET.to_owned()
                        } else {
                            h
                        };
                        (l.to_string(), h)
                    }
                    None => (NOT_CHOSEN.to_owned(), NOBODY_YET.to_owned()),
                };
                [
                    self.seat_name_of(s),
                    self.preset_spends(s, dating).unwrap_or_default(),
                    seed,
                    held,
                ]
            })
            .collect();
        let sentence = fill(
            if self.level == Level::Guided {
                GLANCE_GUIDED
            } else {
                GLANCE_ADVANCED
            },
            &[("<n>", &self.seat_count().to_string())],
        );
        let mut copy = vec![GLANCE_TITLE.to_owned()];
        copy.extend(
            rows.iter().map(|[n, sp, seed, held]| {
                format!("{n}: spends {sp}; seed {seed}; held by {held}")
            }),
        );
        copy.push(sentence.clone());
        Glance {
            rows,
            sentence,
            copy_text: copy.join("\n"),
        }
    }

    /// The seats whose key record a change cleared, in seat order, joined by ", " (the names the
    /// cleared-keys notice gives); `None` when no change cleared a seat's record.
    pub fn cleared_seat_names(&self) -> Option<String> {
        let Some(ClearedNotice::Seats(set)) = self.cleared.as_ref() else {
            return None;
        };
        Some(
            set.iter()
                .filter(|s| **s < self.seat_count())
                .map(|s| self.seat_name_of(*s))
                .collect::<Vec<_>>()
                .join(", "),
        )
    }

    /// The cleared-keys notice: from a change that cleared a key field
    /// holding text until step 3 is next opened (P-8, P-8b).
    pub fn cleared_notice(&self) -> Option<String> {
        // W2-9: a stale hand-back's cleared keys show W2-HB-06 in this notice's place.
        if self.sitting.stale {
            return Some(W2_HB_06.to_owned());
        }
        match self.cleared.as_ref()? {
            ClearedNotice::Step1 if self.entry == Entry::BuildMyOwn => {
                Some(menu::BMO_CLEARED_STEP1.to_owned())
            }
            ClearedNotice::Step1 => Some(CLEARED_STEP1.to_owned()),
            ClearedNotice::Seats(_) => {
                let names = self.cleared_seat_names().unwrap_or_default();
                let text = if self.entry == Entry::BuildMyOwn {
                    menu::BMO_CLEARED_SEATS
                } else {
                    CLEARED_SEATS
                };
                Some(fill(
                    text,
                    &[(
                        "<the seat names, by the current preset's names, in seat order, joined \
                         by ', '>",
                        &names,
                    )],
                ))
            }
        }
    }

    // ---- step 3 ---------------------------------------------------------------

    /// Seat `seat`'s key field.
    pub fn key_field(&self, seat: usize) -> &KeyField {
        self.keys.get(seat).unwrap_or(&keys::EMPTY)
    }

    /// The holder edited seat `seat`'s key field. Returns whether the seed
    /// rule refused it (§4.6.1).
    pub fn edit_key(&mut self, seat: usize, raw: &str) -> bool {
        // W2-8: a sitting seed's key field is read-only; the hand-back fills it.
        if self.seat_is_sitting(seat) {
            return false;
        }
        let Some(k) = self.keys.get_mut(seat) else {
            return false;
        };
        let before = k.record();
        let refused = k.edit(seat, raw);
        if k.record() != before {
            self.changed(false);
        }
        refused
    }

    /// Whether seat `seat`'s seed is a sitting seed (W2-8).
    fn seat_is_sitting(&self, seat: usize) -> bool {
        self.entry == Entry::BuildMyOwn
            && menu::derive::seats(&self.people, &self.plane)
                .seats
                .get(seat)
                .and_then(|sd| self.makes.get(*sd))
                .is_some_and(menu::seeds::Make::is_sitting)
    }

    /// `keys.keys`: one `@<j>=<record>` per seat that has one, in seat order.
    pub fn keys_values(&self) -> Vec<String> {
        self.keys.iter().filter_map(KeyField::record).collect()
    }

    fn all_records(&self) -> bool {
        self.seat_count() > 0 && self.keys.iter().all(|k| k.record().is_some())
    }

    // ---- the request -----------------------------------------------------------

    /// Build my own: the Creator's seed letter M and emergency key letter E, as the
    /// request's seat map has them (S6-4).
    fn creator_letters(&self) -> Option<(Option<char>, Option<char>)> {
        let creator = self
            .people
            .ids()
            .into_iter()
            .find(|id| self.people.roles(*id).contains(&Role::Creator))?;
        let letter = |emergency: bool| {
            self.build_seeds()
                .into_iter()
                .find(|s| s.person == creator && s.is_emergency() == emergency)
                .and_then(|s| self.letters.get(s))
        };
        Some((letter(false), letter(true)))
    }

    fn inputs(&self) -> run::Inputs {
        if self.entry == Entry::BuildMyOwn {
            return run::Inputs {
                template_preset: None,
                preset: None,
                role: self.role_values_with_hot(),
                seat_map: self.seat_map_text(),
                heir_card: menu::derive::heir_card_values(&self.people),
                keys: self.keys_values(),
                consents: self.consents,
                creator_letters: self.creator_letters(),
                named_shapes: None,
                shapes: Some(run::ShapesSource {
                    people: self.people.clone(),
                    plane: self.plane.clone(),
                    advanced: self.level == Level::Advanced,
                    now: self.now,
                }),
                root_record: self.root_record_bytes(),
                accept_grown_cosigner: self.grown_cosigner(),
                hot: self.hot_request(),
            };
        }
        let mut role = Vec::new();
        let mut heir_card = Vec::new();
        for r in &self.rows {
            let (Some(_), Some(token)) = (r.first(), self.token(r.id)) else {
                continue;
            };
            for kind in Role::ALL.into_iter().filter(|k| r.has(*k)) {
                if kind == Role::Helper {
                    role.push(format!("{token}=helper"));
                } else {
                    let letters: Vec<String> = r
                        .set(kind)
                        .into_iter()
                        .flatten()
                        .map(char::to_string)
                        .collect();
                    role.push(format!("{token}={}:{}", kind.name(), letters.join(",")));
                }
            }
            if r.has(Role::Heir) {
                let mode = match r.heir_card {
                    HeirCard::Sealed => "sealed".to_owned(),
                    HeirCard::Open => "open".to_owned(),
                    HeirCard::Executor(h) => {
                        let helper = h
                            .filter(|h| self.roles(*h).contains(&Role::Helper))
                            .and_then(|h| self.token(h))
                            .unwrap_or_default();
                        format!("executor:{helper}")
                    }
                };
                heir_card.push(format!("{token}={mode}"));
            }
        }
        let seat_map = (0..self.seat_count())
            .map(|s| self.seat_letter(s).map(String::from).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(",");
        run::Inputs {
            template_preset: self
                .preset
                .filter(|_| self.extra_presets.is_empty())
                .map(str::to_owned),
            preset: self
                .extra_presets
                .is_empty()
                .then(|| self.slot.name().to_owned()),
            named_shapes: self.named_shapes(),
            role,
            seat_map,
            heir_card,
            keys: self.keys_values(),
            // Build my own's `hot_cold_seed` tick stays with that entry.
            consents: {
                let mut c = self.consents;
                c[Consent::HotColdSeed.index()] = false;
                c
            },
            creator_letters: None,
            shapes: None,
            root_record: None,
            accept_grown_cosigner: false,
            hot: None,
        }
    }

    /// The request a Mint at `tip` sends.
    pub fn mint_request(&self, tip: Tip) -> mr_codec::api::CreateRequest {
        self.inputs().request(Some(tip), true)
    }

    /// The request step 3's path line sends at `tip` (`keys.keys` empty).
    pub fn path_request(&self, tip: Tip) -> mr_codec::api::CreateRequest {
        self.inputs().request(Some(tip), false)
    }

    // ---- the steps ---------------------------------------------------------------

    /// The step shown.
    pub fn current_step(&self) -> u8 {
        self.current
    }

    /// Whether step `n` can be opened (§8.3 "Gating this round"): 2 after 1
    /// (a preset picked), 3 after 2 (PMD-7d), 4 after 3, 5 once Minted; each of steps 6
    /// to 9 once the step before it is done (C9-3 item 2).
    pub fn step_open(&self, n: u8) -> bool {
        if self.entry == Entry::Preset && self.sitting_preset && n > 2 {
            return false;
        }
        if self.entry == Entry::BuildMyOwn {
            // The pages after step 2 arrive with their groups (S4-3 on).
            return match n {
                1 | 2 => true,
                3 => self.people.gate().enabled,
                4 => self.people.gate().enabled && self.refuges_gate().enabled,
                5 => {
                    self.step_open(4)
                        && (!self.needs_wallet_sitting()
                            || self.retained_offline_approval().is_some())
                }
                6 => self.step_open(5) && self.minted.is_some(),
                _ => n > 6 && n <= 10 && self.step_done(n - 1),
            };
        }
        match n {
            1 => true,
            2 => self.preset.is_some(),
            3 | 4 => self.step_open(2) && self.step2_gate().enabled,
            5 => self.step_open(4) && self.minted.is_some(),
            _ => n > 5 && n <= 9 && self.step_done(n - 1),
        }
    }

    /// The first of steps 6 to 9: step 6 (preset) or step 7 (Build my own).
    fn first_late(&self) -> u8 {
        match self.entry {
            Entry::Preset => 6,
            Entry::BuildMyOwn => 7,
        }
    }

    /// The last step of the rail: 9, or 10 for Build my own.
    fn last_step(&self) -> u8 {
        match self.entry {
            Entry::Preset => 9,
            Entry::BuildMyOwn => 10,
        }
    }

    /// Whether step `n` is done (C9-3 item 2). Steps before the first of steps 6 to 9 use the
    /// built rail rules, and the step just before them (Plate plan; Backup kits) is done
    /// once a card is Minted; each of steps 6 to 9 is done when its own rule (`late_done`)
    /// holds and the step before it is done, so the last step done means every step is.
    fn step_done(&self, n: u8) -> bool {
        let first = self.first_late();
        if n >= first {
            self.late_done(n) && self.step_done(n - 1)
        } else if n + 1 == first {
            // C9-3 item 7: mr's card check is ticked before any engraving.
            self.minted.is_some() && self.step_open(n) && self.card_check_done()
        } else {
            self.rail_status(n) == RailStatus::Done
        }
    }

    /// Whether one of steps 6 to 9 (step `n`, 6 to 10 by entry) is done by its own rule.
    fn late_done(&self, n: u8) -> bool {
        match n - self.first_late() {
            0 => self.engrave_done(),
            1 => self.closing_done(),
            2 => self.register_done(),
            3 => self.first_address_done(),
            _ => false,
        }
    }

    /// Why step `n`, one of steps 6 to 9, is locked: T-CE-40 with the rail title of the first
    /// step before it that is not done (C9-3 item 2). `None` for a step that opens.
    fn locked_reason(&self, n: u8) -> Option<String> {
        if n < self.first_late() || self.step_open(n) {
            return None;
        }
        let first = (1..n).find(|m| !self.step_done(*m))?;
        Some(fill(LOCKED_STEP, &[("<step>", self.step_title(first))]))
    }

    /// Open step `n`, when it can be opened.
    pub fn open_step(&mut self, n: u8) -> bool {
        if n == 2
            && self.entry == Entry::Preset
            && self.sitting_preset
            && self.materialize_preset().is_none()
        {
            return false;
        }
        if self.step_open(n) {
            if n != self.seat_step() {
                self.sitting.advance_after_read = false;
            }
            self.current = n;
            if n == self.first_late() + 1 {
                // C9-5 item 4: the ranges are chosen when step 7 first opens for the card.
                self.ensure_spot();
            }
            if n == self.first_late() + 2 {
                // C9-6 item 8: e is computed when step 8 first opens for the card.
                self.ensure_epoch();
            }
            if n == self.seat_step() {
                // The cleared-keys notice shows until the seat step is next opened.
                self.cleared = None;
            }
            true
        } else {
            false
        }
    }

    /// The rail: steps 1 to 9, or 1 to 10 for Build my own (S4-2).
    pub fn rail(&self) -> Vec<RailItem> {
        let last = self.last_step();
        (1u8..=last)
            .map(|n| RailItem {
                number: n,
                numeral: n.to_string(),
                status: self.rail_status(n),
                title: self.step_title(n),
                open: self.step_open(n),
                current: self.current == n,
                reason: self.locked_reason(n),
            })
            .collect()
    }

    /// Step `n`'s rail title for this entry.
    fn step_title(&self, n: u8) -> &'static str {
        if n == 5 && self.needs_wallet_sitting() {
            return "Sitting";
        }
        if n == self.first_late() && self.has_copy_checks() {
            return "Backup status";
        }
        match self.entry {
            Entry::Preset => STEP_TITLES[usize::from(n - 1)],
            Entry::BuildMyOwn => menu::BMO_STEP_TITLES[usize::from(n - 1)],
        }
    }

    /// A reached step's status (§8.3 "The rail", P-19): step 1 done while a
    /// preset is chosen; step 2 while its gate passes; step 3 needs
    /// attention while a key field shows the Cleared text, else is done
    /// with every record and the other-cards tick; step 4 done while
    /// Minted, needing attention from a change that cleared a Minted card
    /// until the next Minted. Steps that cannot be opened have none.
    fn rail_status(&self, n: u8) -> RailStatus {
        if n >= self.first_late() {
            // Steps 6 to 9 are done, or need attention, or have no status (C9-3 item 2).
            let l = n - self.first_late();
            return if self.step_done(n) {
                RailStatus::Done
            } else if (l <= 1 && self.misengraved()) || (l == 2 && self.register_refused()) {
                RailStatus::Attention
            } else {
                RailStatus::None
            };
        }
        if self.entry == Entry::BuildMyOwn {
            // Step 1 is done while a card is chosen; the later statuses
            // arrive with their groups (S4-2).
            return match n {
                1 => RailStatus::Done,
                2 if self.people.gate().enabled => RailStatus::Done,
                3 if self.step_open(3) && self.refuges_gate().enabled => RailStatus::Done,
                // Steps 4 and 5 follow today's step 3 and 4 rules (S4-2).
                4 if self.step_open(4) => {
                    if self.keys.iter().any(|k| k.cleared_text().is_some()) {
                        RailStatus::Attention
                    } else if self.all_records()
                        && (self.sibling
                            || self.sitting.read.is_some()
                                && self.phone_notice().is_none_or(|n| n.action.is_none()))
                    {
                        RailStatus::Done
                    } else {
                        RailStatus::None
                    }
                }
                5 if self.step_open(5) && self.minted.is_some() => RailStatus::Done,
                5 if self.step_open(5) && self.mint_cleared => RailStatus::Attention,
                _ => RailStatus::None,
            };
        }
        if !(1..=5).contains(&n) || !self.step_open(n) {
            return RailStatus::None;
        }
        let done = |b: bool| {
            if b {
                RailStatus::Done
            } else {
                RailStatus::None
            }
        };
        match n {
            1 => done(self.preset.is_some()),
            2 => done(self.step2_gate().enabled),
            3 if self.keys.iter().any(|k| k.cleared_text().is_some()) => RailStatus::Attention,
            3 => done(self.all_records() && self.sibling),
            4 if self.minted.is_some() => RailStatus::Done,
            4 if self.mint_cleared => RailStatus::Attention,
            // G5-5 (architect Q21): step 5 is done once a later step is reached.
            5 if self.current > 5 => RailStatus::Done,
            _ => RailStatus::None,
        }
    }

    /// Step `n`'s page title (§8.3 "Each step's page", P-6).
    pub fn page_title(&self, n: u8) -> &'static str {
        if n >= self.first_late() && n <= self.last_step() {
            // C9-3 item 4: the page title of steps 6 to 9 is the rail title.
            return self.step_title(n);
        }
        let titles: &[&'static str] = match self.entry {
            Entry::Preset => &PAGE_TITLES,
            Entry::BuildMyOwn => &menu::BMO_PAGE_TITLES,
        };
        titles
            .get(usize::from(n).wrapping_sub(1))
            .copied()
            .unwrap_or_default()
    }

    /// Step `n`'s page intro (P-6).
    pub fn page_intro(&self, n: u8) -> &'static str {
        if n >= self.first_late() && n <= self.last_step() {
            return match n - self.first_late() {
                0 if self.has_copy_checks() => {
                    "The offline sitting checks each physical copy. Its results appear here as you work."
                }
                0 => ENGRAVE_INTRO,
                1 if self.has_copy_checks() => {
                    "Finish the remaining custody and wallet checks before the first deposit."
                }
                1 => CLOSING_INTRO,
                2 => REGISTER_INTRO,
                3 => FIRST_ADDRESS_INTRO,
                _ => "",
            };
        }
        let i = usize::from(n).wrapping_sub(1);
        if self.entry == Entry::BuildMyOwn {
            // Step 4 keeps today's step 3 intro (S4-2); step 6's is S6-T2 (S6-2).
            return match n {
                2 => menu::BMO_INTRO_2,
                3 => menu::BMO_INTRO_3,
                5 => menu::BMO_INTRO_5,
                6 => menu::BMO_INTRO_6,
                4 => PAGE_INTROS[i - 1],
                1 => PAGE_INTROS[0],
                _ => "",
            };
        }
        PAGE_INTROS.get(i).copied().unwrap_or_default()
    }

    /// The action bar of the step shown (§8.3 "The action bar", P-21).
    pub fn action_bar(&self, node: &Node) -> ActionBar {
        let n = self.current;
        let bmo = self.entry == Entry::BuildMyOwn;
        let title = |k: u8| self.step_title(k);
        let back = (2..=self.last_step()).contains(&n).then(|| BarButton {
            label: back_to(n - 1, title(n - 1)),
            opens: Some(n - 1),
            enabled: self.step_open(n - 1),
        });
        let next = |k: u8| BarButton {
            label: format!("Continue to {}", title(k)),
            opens: Some(k),
            enabled: self.step_open(k),
        };
        let mint = |gate: &Gate| BarButton {
            label: "Mint".to_owned(),
            opens: None,
            enabled: gate.enabled,
        };
        // Build my own's steps 4 to 6 act as today's steps 3 to 5 (S4-2).
        let nx = |k: u8| next(if bmo && k >= 4 { k + 1 } else { k });
        let q = if bmo && n >= 4 { n - 1 } else { n };
        let first_late = self.first_late();
        let mut save_secondary = None;
        let (primary, mint_secondary, reason) = match q {
            _ if n == self.seat_step() && self.needs_wallet_sitting() => {
                if self.retained_offline_approval().is_some() {
                    (Some(next(5)), None, None)
                } else {
                    (
                        Some(BarButton {
                            label: sitting::EXPORT_BUTTON.into(),
                            opens: None,
                            enabled: self.inputs_gate(node).enabled,
                        }),
                        None,
                        None,
                    )
                }
            }
            _ if n == 5 && self.needs_wallet_sitting() => (None, None, None),
            _ if bmo && n == 3 => (Some(next(4)), None, self.refuges_gate().reason),
            1 => {
                let b = next(2);
                let mut reason = (!b.enabled).then(|| PICK_SHAPE_FIRST.to_owned());
                if !bmo
                    && self.preset.is_some()
                    && let Some(warning) = seats::preset_deadline_warning(cards::dating(node))
                {
                    reason = Some(warning.to_owned());
                }
                (Some(b), None, reason)
            }
            2 => {
                let b = next(3);
                let reason = if b.enabled {
                    None
                } else if bmo {
                    self.people.gate().reason
                } else {
                    self.step2_gate().reason
                };
                (Some(b), None, reason)
            }
            3 => (Some(nx(4)), None, None),
            4 => {
                let gate = self.mint_gate(node);
                if self.minted.is_some() {
                    if self.mint_stands() {
                        // H-14: the card stands until something needs a new Mint.
                        let minted = BarButton {
                            label: MINTED_BUTTON.to_owned(),
                            opens: None,
                            enabled: false,
                        };
                        let why = gate.reason.or_else(|| Some(MINTED_BUTTON_WHY.to_owned()));
                        (Some(nx(5)), Some(minted), why)
                    } else {
                        (Some(nx(5)), Some(mint(&gate)), gate.reason)
                    }
                } else {
                    (Some(mint(&gate)), None, gate.reason)
                }
            }
            // C9-3 item 3: "Continue to Engrave" is the primary and the Save of "What each
            // kit gets" (R-7) is the secondary left of it, its gate and reason Save's.
            _ if n + 1 == first_late => {
                let gate = self.save_gate();
                save_secondary = Some(BarButton {
                    label: self.save_label().to_owned(),
                    opens: None,
                    enabled: gate.enabled,
                });
                let cont = next(first_late);
                let reason = if cont.enabled {
                    gate.reason
                } else if self.minted.is_some() && !self.card_check_done() {
                    // Save's own reason first: the bar has one reason line.
                    gate.reason.or_else(|| {
                        Some(
                            if self.paper_backups() {
                                "Complete the card check above before continuing."
                            } else {
                                CARD_CHECK_FIRST
                            }
                            .to_owned(),
                        )
                    })
                } else {
                    Some(MINT_FIRST.to_owned())
                };
                (Some(cont), None, reason)
            }
            // Steps 6 to 8 (7 to 9): "Continue to <next>", enabled when this step is done,
            // else disabled with T-CE-40 naming this step. The last step's button is T-EN-01.
            _ if n >= first_late && n < self.last_step() => {
                let cont = next(n + 1);
                let reason = (!cont.enabled).then(|| fill(LOCKED_STEP, &[("<step>", title(n))]));
                (Some(cont), None, reason)
            }
            // The last step's primary is T-EN-01 (C9-8): enabled exactly while the ready note shows.
            _ if n == self.last_step() => {
                let open = BarButton {
                    label: OPEN_YOUR_REFUGIUM.to_owned(),
                    opens: None,
                    enabled: self.ready_note().is_some() && self.finish_gate(node).enabled,
                };
                // W-A2-4 (b): enabled gate but no ready note (after a Check, before a run
                // stands at Watching): Restore's own line for the same state.
                let reason = if self.step_done(n) {
                    let gate = self.finish_gate(node);
                    match gate.reason {
                        None if !open.enabled => {
                            Some(crate::restore::texts::CONTINUE_WAITS.to_owned())
                        }
                        r => r,
                    }
                } else {
                    Some(fill(LOCKED_STEP, &[("<step>", title(n))]))
                };
                (Some(open), None, reason)
            }
            _ => (None, None, None),
        };
        ActionBar {
            back,
            primary,
            mint_secondary,
            save_secondary,
            reason,
        }
    }

    /// The offered presets' cards, in mr's order, each with whether it is
    /// chosen (§8.3 "Step 1's cards").
    pub fn preset_cards(&self, dating: Dating) -> Vec<(cards::PresetCard, bool)> {
        self.offered_presets()
            .into_iter()
            .filter_map(|p| {
                cards::preset_card(p, dating).map(|c| {
                    (
                        c,
                        (self.entry == Entry::Preset && self.preset == Some(p))
                            || self.shared_starting_policy() == Some(p),
                    )
                })
            })
            .collect()
    }

    /// Every fixed text the steps show.
    pub fn texts(&self) -> Vec<String> {
        let mut v: Vec<String> = STEP_TITLES.iter().map(|s| (*s).to_owned()).collect();
        v.extend(
            [
                MANUAL_REASON,
                LOCKED_STEP,
                MINT_FIRST,
                LETTER_HELP,
                SIBLING_TICK,
                PATH_OTHER_HEADING,
                SET_ID_LABEL,
                DIGEST_LABEL,
                CARD_LABEL,
                SAVE_LABEL,
                SAVE_WAITS_CONSENT,
                SAVE_WAITS_CONSENT_GUIDED,
                PRINT_LABEL,
                PRINT_REASON,
                REFUSED_HEADING,
                MK_ENCODE_NOTE,
                GUIDED_CONSENT,
            ]
            .map(str::to_owned),
        );
        v.extend(letter_table());
        v
    }

    // ---- step 3's path line -----------------------------------------------------

    /// The path line call step 3 makes when it opens: none while the node is
    /// not Synced (§8.3); otherwise at the session tip, with no Core call.
    pub fn path_call(&self, node: &Node) -> Option<PathCall> {
        if node.state() != &NodeState::Synced || self.step3_gate_off().is_some() {
            return None;
        }
        Some(PathCall {
            inputs: self.inputs(),
            tip: node.session_tip()?,
            generation: self.path_generation,
        })
    }

    /// The path line call due without step 3 being opened again (whole-diff
    /// r1 I-3; §8.3 Gating: "step 3's path line … also waits for a Synced
    /// node"): step 3 is shown, the node is Synced and there is no result
    /// for steps 1 and 2 as they are. The screens make it when the node
    /// changes.
    pub fn path_call_due(&self, node: &Node) -> Option<PathCall> {
        if self.current != self.seat_step() || self.path.is_some() {
            return None;
        }
        self.path_call(node)
    }

    /// A path line call's result. One made before a later change to steps
    /// 1 or 2 is dropped (the next opening calls again).
    pub fn finish_path_call(&mut self, done: PathDone) {
        if done.generation == self.path_generation {
            self.path = done.result;
            self.path_text = done.refusal;
            self.refresh_handback();
        }
    }

    /// The step that holds the seat blocks: 3, or 4 for Build my own.
    pub fn seat_step(&self) -> u8 {
        if self.entry == Entry::BuildMyOwn {
            4
        } else {
            3
        }
    }

    /// Open the step that holds the seat blocks (step 3; step 4 for Build my
    /// own) and make its path line call on this thread (which the caller
    /// gives `STACK_BYTES` of stack).
    pub fn open_seat_step(&mut self, node: &Node, api: &dyn CreateApi) -> bool {
        if !self.open_step(self.seat_step()) {
            return false;
        }
        if let Some(c) = self.path_call(node) {
            let done = run_path_call(c, api);
            self.finish_path_call(done);
        }
        true
    }

    /// Open step 3 and make its path line call on this thread (which the
    /// caller gives `STACK_BYTES` of stack).
    pub fn open_step3(&mut self, node: &Node, api: &dyn CreateApi) -> bool {
        if !self.open_step(3) {
            return false;
        }
        if let Some(c) = self.path_call(node) {
            let done = run_path_call(c, api);
            self.finish_path_call(done);
        }
        true
    }

    /// What step 3 shows for the path line. Build my own: while step 3's
    /// gate is off, its reason (S4-9 "Step 3's gate at steps 4 and 5").
    pub fn path_line(&self, node: &Node) -> PathLine {
        if let Some(Gate {
            reason: Some(r), ..
        }) = self.step3_gate_off()
        {
            return PathLine::Waiting(r);
        }
        if node.state() != &NodeState::Synced {
            return PathLine::Waiting(path_waits(node.state().name()));
        }
        if let Some(t) = &self.path_text {
            return PathLine::Waiting(t.clone());
        }
        let Some(r) = &self.path else {
            return PathLine::Waiting(path_waits(node.state().name()));
        };
        let line = r
            .panel
            .top()
            .into_iter()
            .find(|l| l.starts_with(PATH_LINE_PREFIX));
        match (r.is_path_refusal(), line) {
            (true, Some(line)) => PathLine::Paths {
                line: line.to_owned(),
                panel: r.panel.clone(),
                legend: r.panel.legend(LegendContext::Create),
                warnings: warnings::warning_lines(&r.panel),
            },
            _ => {
                let shown = Shown::new(r.shown_code(), r.panel.clone());
                let legend = shown.panel().legend(LegendContext::Create);
                PathLine::Other {
                    heading: PATH_OTHER_HEADING,
                    warnings: warnings::warning_lines(shown.panel()),
                    shown,
                    legend,
                }
            }
        }
    }

    /// Whether steps 1 to 3's inputs may be edited (STOP 8, provisional):
    /// not while a Mint job runs, with its line; while any other job runs,
    /// or none, they may.
    pub fn inputs_gate(&self, node: &Node) -> Gate {
        if self.is_live() {
            return Gate::off(LIVE_NOTE);
        }
        match node.running() {
            Some(refugium_node::job::JobKind::Mint) => {
                Gate::off(refugium_node::job::JobKind::Mint.line())
            }
            _ => Gate::on(),
        }
    }

    /// Step 3's seat blocks: each seat's line, its path when mr's path line
    /// (shown now) gives it, "Path: see Show details" when that line is
    /// shown but gives no path for it, and its key field's spoken label.
    pub fn seat_blocks(&self, node: &Node) -> Vec<SeatBlock> {
        let line = match self.path_line(node) {
            PathLine::Paths { line, .. } => Some(line),
            _ => None,
        };
        let bmo = self.entry == Entry::BuildMyOwn;
        let bmo_seats = menu::derive::seats(&self.people, &self.plane);
        let spends = menu::derive::spends(&self.plane, &bmo_seats);
        (0..self.seat_count())
            .map(|s| {
                let name = self.seat_name_of(s);
                let letter = self.seat_letter(s).map(String::from).unwrap_or_default();
                let holders = if bmo {
                    bmo_seats
                        .seats
                        .get(s)
                        .map(|sd| self.people.title(sd.person))
                        .unwrap_or_default()
                } else {
                    self.seat_letter(s)
                        .map(|l| self.holders(l))
                        .unwrap_or_default()
                };
                let path = line.as_deref().and_then(|l| seats::seat_path(l, s));
                // W2-8: a sitting seed's seat has no record command and a read-only key.
                let sitting = bmo
                    && bmo_seats
                        .seats
                        .get(s)
                        .and_then(|sd| self.makes.get(*sd))
                        .is_some_and(menu::seeds::Make::is_sitting);
                let record = if bmo && !sitting {
                    self.seat_letter(s)
                        .map(|l| record_command(s, l, crate::restore::session_network()))
                } else {
                    None
                };
                SeatBlock {
                    see_details: line.is_some() && path.is_none(),
                    line: fill(
                        SEAT_BLOCK_LINE,
                        &[
                            ("<seat name>", &name),
                            ("<L>", &letter),
                            (
                                "<the row titles of the kits that hold L, joined by ', '>",
                                &holders,
                            ),
                        ],
                    ),
                    path,
                    key_spoken: fill(KEY_RECORD_SPOKEN, &[("<seat name>", &name)]),
                    spends: bmo.then(|| spends[s].clone()),
                    record: record.clone(),
                    record_spoken: record
                        .as_ref()
                        .map(|_| format!("Copy the key record command for {name}")),
                    record_lead: record.as_ref().map(|_| menu::seedpage::RLEAD),
                    record_remedy: record
                        .as_ref()
                        .and(self.seat_letter(s))
                        .map(|l| menu::seedpage::RREM.replace("<L>", &l.to_string())),
                    key_readonly: sitting,
                    key_hint: sitting.then(|| {
                        if self.keys.get(s).is_some_and(|k| k.record().is_some()) {
                            W2_K_01
                        } else {
                            W2_K_02
                        }
                    }),
                }
            })
            .collect()
    }

    // ---- step 4 -------------------------------------------------------------------

    /// Mint's gate (§8.3 Gating), the first that applies of: while a job
    /// runs, that job's line; the other-cards tick unticked [D24-E24]; a
    /// first-word check unticked [D24-E25]; a seat without a key record or
    /// a node not Synced ("Mint waits for …").
    pub fn mint_gate(&self, node: &Node) -> Gate {
        if self.is_live() {
            return Gate::off(LIVE_NOTE);
        }
        // W2-9: a sitting seed with no hand-back read (or a stale one) waits, before
        // today's reasons.
        if self.entry == Entry::BuildMyOwn
            && self.any_make(menu::seeds::Make::is_sitting)
            && self.sitting.read.is_none()
        {
            return Gate::off(W2_M_01);
        }
        // Step 4 shows no wallet-file buttons: the node's own line, which names Restore's step 6.
        if let Some(line) = node.job_line() {
            return Gate::off(line);
        }
        if let Some(g) = self.step3_gate_off() {
            return g;
        }
        if !self.sibling {
            return Gate::off(if self.entry == Entry::BuildMyOwn {
                menu::BMO_MINT_WAITS_OTHER_CARDS
            } else {
                MINT_WAITS_OTHER_CARDS
            });
        }
        if self.first_word_checks().iter().any(|c| !c.ticked) {
            return Gate::off(MINT_WAITS_FIRST_WORDS);
        }
        if !self.all_records() || node.state() != &NodeState::Synced {
            return Gate::off(mint_waits(node.state().name()));
        }
        Gate::on()
    }

    /// Build my own: step 3's gate when it is off now. A date can start to
    /// refuse while step 4 or 5 is open (the clock passes it); the lock must
    /// then not be dropped from the template, so Mint and the path call
    /// refuse with step 3's reason.
    fn step3_gate_off(&self) -> Option<Gate> {
        if self.entry != Entry::BuildMyOwn {
            return None;
        }
        let g = self.refuges_gate();
        (!g.enabled).then_some(g)
    }

    /// Start a Mint job: it holds the job lock until [`Self::finish_mint`].
    pub fn begin_mint(&mut self, node: &mut Node) -> Result<MintCall, Gate> {
        let gate = self.mint_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let ticket = node
            .begin_job(refugium_node::job::JobKind::Mint)
            .map_err(|_| self.mint_gate(node))?;
        // STOP 3, provisional: the refusal panel goes when a Mint starts.
        self.refused = None;
        Ok(MintCall {
            ticket,
            inputs: self.inputs(),
            generation: self.generation,
            now: self.now,
        })
    }

    /// A Mint job ended: the node takes its end (row N6 and the session
    /// tip), and step 4 its result.
    pub fn finish_mint(&mut self, node: &mut Node, done: MintDone) {
        let reply = done.end.reply.clone();
        node.finish_job(done.ticket, done.end);
        if done.generation != self.generation {
            // STOP 8, provisional: the inputs changed while it ran.
            self.job_text = None;
            return;
        }
        if let (None, Some(text)) = (&reply, done.refusal) {
            // Build my own, S4-9: refused before the call; a Minted card
            // stays, as for a reply that ends the job.
            self.job_text = Some(text);
            self.shown = None;
            return;
        }
        match (reply, done.result) {
            (Some(r), _) => {
                // In place of that job's result; a Minted card stays (MR-2).
                self.job_text = r.text();
                self.shown = None;
            }
            (None, Some(result)) => {
                self.job_text = None;
                let has_card = result.code == 0 && result.card.is_some();
                self.take_result(result, done.consents, done.creator_letters, done.now);
                if has_card && self.entry == Entry::BuildMyOwn {
                    self.publish_prepared_closing();
                }
            }
            (None, None) => self.job_text = None,
        }
    }

    /// Build my own, "Who can spend, and when" (S4-9), from mr's lines.
    fn bmo_who_can_spend(&self, panel: &crate::mr_panel::Panel) -> Vec<String> {
        let mut out = Vec::new();
        let refuges = self.plane.ordered();
        for b in menu::mint::mr_blocks(panel) {
            out.push(b.header.clone());
            out.extend(b.paths.iter().cloned());
            out.extend(b.epoch.iter().cloned());
            let Some(r) = refuges.get(b.index) else {
                continue;
            };
            let mut named: Vec<RowId> = Vec::new();
            for p in &r.paths {
                if p.nb_counts(self.now).is_none() {
                    continue;
                }
                for h in menu::checks::heirs_alone(p, &self.people) {
                    if !named.contains(&h) {
                        named.push(h);
                    }
                }
            }
            for id in self.people.ids() {
                if named.contains(&id) {
                    out.push(menu::mint::w84(
                        &self.people.title(id),
                        &r.name,
                        b.epoch.is_some(),
                    ));
                }
            }
        }
        out.push(self.bmo_who_is_who());
        out.push(menu::W22_WARNING.to_owned());
        out
    }

    /// "In mr's lines: <token> is <row title>, ...; @<i> is <row title>'s
    /// emergency key" (S4-9 "Who is who").
    fn bmo_who_is_who(&self) -> String {
        let on_path = |id: RowId| {
            self.plane
                .ordered()
                .iter()
                .any(|r| r.paths.iter().any(|p| p.people().contains(&id)))
        };
        let pairs: Vec<String> = self
            .people
            .ids()
            .into_iter()
            .filter(|id| on_path(*id))
            .filter_map(|id| {
                let t = menu::derive::token(&self.people, id)?;
                Some(format!("{t} is {}", self.people.title(id)))
            })
            .collect();
        let mut s = format!("In mr's lines: {}", pairs.join(", "));
        let seats = menu::derive::seats(&self.people, &self.plane);
        for (i, sd) in seats.seats.iter().enumerate() {
            if sd.is_emergency() {
                s.push_str(&format!(
                    "; @{i} is {}'s emergency key",
                    self.people.title(sd.person)
                ));
            }
        }
        s.push('.');
        s
    }

    fn take_result(
        &mut self,
        r: run::Called,
        consents: [bool; 5],
        creator_letters: Option<(Option<char>, Option<char>)>,
        now: u64,
    ) {
        let shown_code = r.shown_code();
        match (r.code, r.card) {
            (0, Some(card)) => {
                let same = self.minted.as_ref().filter(|m| same_card(&m.view, &card));
                if same.is_none() {
                    self.cards_minted += 1;
                }
                let saved = same.is_some_and(|m| m.saved);
                // "Saved to" goes when a Mint gives another card.
                let saved_path = same.and_then(|m| m.saved_path.clone());
                let kit_saved = same.map(|m| m.kit_saved.clone()).unwrap_or_default();
                let tip = r.tip.unwrap_or(Tip {
                    blocks: 0,
                    mediantime: 0,
                });
                let set_line = fill(
                    SET_LINE,
                    &[
                        ("<set id>", &card.set_id),
                        ("<h>", &mr_codec::tip::fmt_int(i128::from(tip.blocks))),
                    ],
                );
                let dating = Dating::Live(crate::dashboard::format::Tip {
                    height: i64::try_from(tip.blocks).unwrap_or(i64::MAX),
                    time: i64::try_from(tip.mediantime).unwrap_or(i64::MAX),
                });
                let bmo = self.entry == Entry::BuildMyOwn;
                if bmo {
                    // W2-11: this card's Mint (the label run's "first Mint"): its tip and
                    // clock; its kits are this run's, so no label plate is added yet.
                    self.sitting.mint_at = Some((tip.blocks, tip.mediantime, now));
                    self.sitting.label = false;
                    self.sitting.label_refusal = None;
                }
                let who_can_spend = if bmo {
                    self.bmo_who_can_spend(&r.panel)
                } else if !self.extra_presets.is_empty() {
                    menu::mint::mr_blocks(&r.panel)
                        .into_iter()
                        .flat_map(|b| std::iter::once(b.header).chain(b.paths).chain(b.epoch))
                        .collect()
                } else {
                    minted::who_can_spend(self.preset.unwrap_or_default(), dating)
                };
                let mut warnings = if bmo {
                    menu::mint::warnings(&r.panel)
                } else {
                    warnings::warning_lines(&r.panel)
                };
                // A preset heir deadline close to the tip is warned at Mint (Brian 2026-12-06).
                warnings.extend(
                    self.inputs()
                        .catalog_deadline_warnings(tip)
                        .into_iter()
                        .map(|text| warnings::WarningLine {
                            text,
                            tip_note: false,
                        }),
                );
                let placeholders = minted::placeholder_legend(&r.panel.copy_all());

                let legend = r.panel.legend(LegendContext::Minted);
                self.sitting.kept_card.clone_from(&card.strings);
                self.minted = Some(Minted {
                    view: MintedView {
                        set_id: card.set_id,
                        digest: card.digest,
                        strings: card.strings,
                        panel: r.panel,
                        legend,
                        tip,
                        set_line,
                        who_can_spend,
                        warnings,
                        placeholders,
                    },
                    stdout: r.stdout,
                    keys: r.keys,
                    saved,
                    saved_path,
                    kit_saved,
                    consents,
                    creator_letters,
                    now,
                    late: late::Late::default(),
                    rows: std::cell::RefCell::new(None),
                    inventory_id: Default::default(),
                });
                self.shown = None;
                self.refused = None;
                self.latest_names_consent = false;
                self.mint_cleared = false;
                self.mints_minted += 1;
                if bmo {
                    // §W2-12, W1T §T19.3: I8 for the card just minted.
                    self.prepare_closing();
                }
            }
            _ => {
                let shown = Shown::new(shown_code, r.panel);
                // mr names a guardrail's flag on its own `override: ` line.
                let lines: Vec<String> = shown
                    .panel()
                    .lines()
                    .iter()
                    .filter(|l| {
                        l.mark == crate::mr_panel::Mark::Failure || l.text.starts_with("override: ")
                    })
                    .map(|l| l.text.clone())
                    .collect();
                self.note_refusal(
                    &lines,
                    r.tip.unwrap_or(Tip {
                        blocks: 0,
                        mediantime: 0,
                    }),
                );
                if self.minted.is_some() {
                    self.refused = Some(shown);
                } else {
                    self.shown = Some(shown);
                }
            }
        }
    }

    /// Press Mint and run its job on this thread (which the caller gives
    /// `STACK_BYTES` of stack).
    pub fn mint(
        &mut self,
        node: &mut Node,
        core: &mut dyn refugium_node::core::Core,
        clock: &dyn refugium_node::node::Clock,
        api: &dyn CreateApi,
    ) -> Result<(), Gate> {
        let call = self.begin_mint(node)?;
        let done = run_mint(call, core, clock, api);
        self.finish_mint(node, done);
        Ok(())
    }

    /// Tick a consent: it runs a Mint job with the field set (§8.3 [D24-E1]),
    /// gated as Mint is (STOP 1). Re-ticking a consent the kept card was
    /// minted under runs no job and gives `None` (STOP 2, Brian 2026-10-20,
    /// A′ [D24-E3]): the inputs are then the card's again.
    pub fn begin_consent(&mut self, c: Consent, node: &mut Node) -> Result<Option<MintCall>, Gate> {
        let gate = self.mint_gate(node);
        if !gate.enabled {
            return Err(gate);
        }
        let i = c.index();
        let retick = !self.consents[i] && self.minted.as_ref().is_some_and(|m| m.consents[i]);
        self.consents[i] = true;
        if retick {
            return Ok(None);
        }
        self.begin_mint(node).map(Some)
    }

    /// Tick a consent and run its Mint job on this thread.
    pub fn tick_consent(
        &mut self,
        c: Consent,
        node: &mut Node,
        core: &mut dyn refugium_node::core::Core,
        clock: &dyn refugium_node::node::Clock,
        api: &dyn CreateApi,
    ) -> Result<(), Gate> {
        if let Some(call) = self.begin_consent(c, node)? {
            let done = run_mint(call, core, clock, api);
            self.finish_mint(node, done);
        }
        Ok(())
    }

    /// Untick a consent: the field is unset for the next Mint and no job
    /// runs. It is not a change after Minted (STOP 2, Brian 2026-10-20, A′
    /// [D24-E3]): a kept card, step 5 and the key fields stay, and Save
    /// waits while the card was minted under it ([`Self::save_gate`]).
    pub fn untick_consent(&mut self, c: Consent) {
        self.consents[c.index()] = false;
    }

    /// Whether a consent is ticked.
    pub fn consent_ticked(&self, c: Consent) -> bool {
        self.consents[c.index()]
    }

    /// The consent ticks Advanced shows: each consent a refusal named this
    /// session, or ticked. None in Guided.
    pub fn consent_offers(&self, node: &Node) -> Vec<ConsentOffer> {
        let gate = self.mint_gate(node);
        Consent::EVERY
            .into_iter()
            .filter(|c| self.level == Level::Advanced || *c == Consent::HotColdSeed)
            // `hot_cold_seed` is Build my own's (UI §8.3 "Fields left at
            // their default"): a preset neither offers nor sends it.
            .filter(|c| *c != Consent::HotColdSeed || self.entry == Entry::BuildMyOwn)
            .filter(|c| self.named[c.index()] || self.consents[c.index()])
            .map(|c| ConsentOffer {
                consent: c,
                label: self.consent_label(c),
                ticked: self.consents[c.index()],
                gate: gate.clone(),
            })
            .collect()
    }

    /// A consent tick's label: mr's flag, but for `hot_cold_seed`, whose label
    /// names the seeds (S4-8) when it can.
    fn consent_label(&self, c: Consent) -> String {
        if c == Consent::HotColdSeed
            && let Some(l) = self.refusal_tip.and_then(|t| self.hot_cold_label(t))
        {
            return l;
        }
        c.flag().to_owned()
    }

    /// In Guided, after a refusal that names a consent: "Switch to Advanced
    /// to consent, or change the setup."
    pub fn guided_consent_text(&self) -> Option<&'static str> {
        (self.level == Level::Guided
            && self.latest_names_consent
            && (self.shown.is_some() || self.refused.is_some()))
        .then_some(GUIDED_CONSENT)
    }

    /// "What Mint makes" (§8.3 "The summary before Mint" [D24-E25];
    /// P-22): `None` while a card is Minted. It makes no call.
    pub fn mint_summary(&self, dating: Dating) -> Option<summary::MintSummary> {
        if self.minted.is_some() {
            return None;
        }
        let bmo = self.entry == Entry::BuildMyOwn;
        let (card_title, card_lines) = if bmo {
            (String::new(), Vec::new())
        } else if !self.extra_presets.is_empty() {
            (
                self.preset_names().collect::<Vec<_>>().join(" + "),
                self.combined_lines(dating),
            )
        } else {
            let c = cards::preset_card(self.preset?, dating)?;
            (c.title, c.lines)
        };
        let bmo_seats = menu::derive::seats(&self.people, &self.plane);
        let rows: Vec<summary::SummaryRow> = (0..self.seat_count())
            .map(|s| {
                let (seed, held_by) = match self.seat_letter(s) {
                    Some(l) if bmo => (
                        l.to_string(),
                        bmo_seats
                            .seats
                            .get(s)
                            .map(|sd| self.people.title(sd.person))
                            .unwrap_or_default(),
                    ),
                    Some(l) => {
                        let h = self.holders(l);
                        let h = if h.is_empty() {
                            NOBODY_YET.to_owned()
                        } else {
                            h
                        };
                        (l.to_string(), h)
                    }
                    None => (NOT_CHOSEN.to_owned(), NOBODY_YET.to_owned()),
                };
                let record = self.key_field(s).record();
                let record = record
                    .as_deref()
                    .map(|r| r.split_once('=').map_or(r, |(_, v)| v));
                let (key_record, key_kind) = summary::key_record_cell(record);
                summary::SummaryRow {
                    seat: self.seat_name_of(s),
                    seed,
                    held_by,
                    key_record,
                    key_kind,
                }
            })
            .collect();
        let bmo_heirs: Vec<String> = self
            .people
            .ids()
            .into_iter()
            .filter(|id| bmo && self.people.has(*id, Role::Heir))
            .map(|id| {
                let title = self.people.title(id);
                let t = [("<row title>", title.as_str())];
                match self.people.heir_card(id) {
                    HeirCard::Sealed => fill(HEIR_SEALED, &t),
                    HeirCard::Open => fill(HEIR_OPEN, &t),
                    HeirCard::Executor(Some(h)) if self.people.has(h, Role::Helper) => fill(
                        HEIR_EXECUTOR,
                        &[
                            ("<row title>", title.as_str()),
                            ("<that Executor row's title>", &self.people.title(h)),
                        ],
                    ),
                    HeirCard::Executor(_) => fill(HEIR_NO_MODE, &t),
                }
            })
            .collect();
        let heirs: Vec<String> = self
            .rows
            .iter()
            .filter(|r| !bmo && r.has(Role::Heir))
            .map(|r| {
                let title = self.row_title(r.id);
                let t = [("<row title>", title.as_str())];
                match r.heir_card {
                    HeirCard::Sealed => fill(HEIR_SEALED, &t),
                    HeirCard::Open => fill(HEIR_OPEN, &t),
                    HeirCard::Executor(Some(h)) if self.roles(h).contains(&Role::Helper) => fill(
                        HEIR_EXECUTOR,
                        &[
                            ("<row title>", title.as_str()),
                            ("<that Executor row's title>", &self.row_title(h)),
                        ],
                    ),
                    // D24-E34 (6): a mode naming no Executor row, or none.
                    HeirCard::Executor(_) => fill(HEIR_NO_MODE, &t),
                }
            })
            .chain(bmo_heirs)
            .collect();
        let refuges: Vec<summary::RefugeSummary> = if bmo {
            self.plane
                .ordered()
                .iter()
                .map(|r| summary::RefugeSummary {
                    name: r.name.clone(),
                    rows: self
                        .plane
                        .paths(r.id)
                        .into_iter()
                        .map(|p| self.path_row(p))
                        .collect(),
                })
                .collect()
        } else {
            Vec::new()
        };
        let kits = summary::kits_sentence(self.inputs().role.len());
        let mut copy = vec![SUMMARY_TITLE.to_owned()];
        if bmo {
            for r in &refuges {
                copy.push(r.name.clone());
                copy.extend(r.rows.iter().cloned());
            }
        } else {
            copy.push(card_title.clone());
            copy.extend(card_lines.iter().map(|l| l.text.clone()));
        }
        copy.extend(rows.iter().map(|r| {
            format!(
                "{}: seed {}; held by {}; key record {}",
                r.seat, r.seed, r.held_by, r.key_record
            )
        }));
        copy.extend(heirs.iter().cloned());
        copy.push(kits.clone());
        Some(summary::MintSummary {
            title: card_title,
            lines: card_lines,
            refuges,
            rows,
            heirs,
            kits,
            copy_text: copy.join("\n"),
        })
    }

    /// Step 4's first-word checks: one per distinct seat letter, in the
    /// order the seats first use them (P-13).
    pub fn first_word_checks(&self) -> Vec<FirstWordCheck> {
        let mut seen = Vec::new();
        for l in self.seats.iter().flatten() {
            if !seen.contains(l) && !self.sitting_letter(*l) {
                seen.push(*l);
            }
        }
        seen.into_iter()
            .map(|l| {
                let (first, last) = block_words(l);
                FirstWordCheck {
                    letter: l,
                    label: fill(
                        FIRST_WORD_LABEL,
                        &[
                            ("<L>", &l.to_string()),
                            (
                                "<the row titles of the kits that hold L, joined by ', '>",
                                &self.holders(l),
                            ),
                            ("<first>", &first),
                            ("<last>", &last),
                        ],
                    ),
                    ticked: self.first_words.contains(&l),
                }
            })
            .collect()
    }

    /// Acknowledgments for material supplied by the user, after an approved sitting.
    pub fn return_seed_checks(&self) -> Vec<FirstWordCheck> {
        let mut checks = self.first_word_checks();
        if self.retained_offline_approval().is_some() {
            for check in &mut checks {
                check
                    .label
                    .push_str(" I have a backup of the external seed and its key derivation path.");
            }
            for seed in self.build_seeds() {
                if self.makes.get(seed) == Some(menu::seeds::Make::Existing)
                    && let Some(letter) = self.letters.get(seed)
                {
                    checks.push(FirstWordCheck { letter, label: format!("I have a backup of the seed I supplied for {letter} and its key derivation path."), ticked: self.first_words.contains(&letter) });
                }
            }
        }
        checks
    }

    /// Build my own: whether `letter` is a seed's that the sitting makes (drawn,
    /// grown or brought). The sitting sets or reads that letter from the seed's
    /// own words and checks its plate against them, so it has no first-word check.
    fn sitting_letter(&self, letter: char) -> bool {
        self.entry == Entry::BuildMyOwn
            && self.build_seeds().into_iter().any(|s| {
                self.letters.get(s) == Some(letter)
                    && self.makes.get(s).is_some_and(menu::seeds::Make::is_sitting)
            })
    }

    /// Tick or untick seed `letter`'s first-word check: no call, and no
    /// change after Minted (mr never sees these ticks).
    pub fn set_first_word_tick(&mut self, letter: char, ticked: bool) {
        if !self.seats.contains(&Some(letter)) {
            return;
        }
        if ticked {
            self.first_words.insert(letter);
        } else {
            self.first_words.remove(&letter);
        }
    }

    /// The Minted state.
    pub fn minted(&self) -> Option<&MintedView> {
        self.minted.as_ref().map(|m| &m.view)
    }

    /// The Mint that gave the Minted card, for Create's finish (SP-4 item 3): its keys were
    /// pinned when it landed, never read from the fields as they are now.
    pub fn finish_source(&self) -> Option<finish::FinishSource> {
        let m = self.minted.as_ref()?;
        Some(finish::FinishSource {
            card: m.view.strings.clone(),
            digest: m.view.digest.clone(),
            set_id: m.view.set_id.clone(),
            keys: m.keys.clone(),
            stdout: m.stdout.clone(),
        })
    }

    /// Create's finish button (SP-4 item 3): enabled when a card is Minted, the node is Synced
    /// and no job runs, and the card has no phone wallet or its exchange is complete (SPEC_w2
    /// W2-13, last paragraph); otherwise disabled with the first applicable reason: the job's
    /// line, Restore's Check gate's line for a node that is not Synced, then T-EN-03. A preset
    /// card has no phone wallet.
    pub fn finish_gate(&self, node: &Node) -> Gate {
        if self.minted.is_none() {
            return Gate {
                enabled: false,
                reason: None,
            };
        }
        if let Some(line) = texts::job_line_on_create(node, self.finish_holds) {
            return Gate::off(line);
        }
        if node.state() != &NodeState::Synced {
            return Gate::off(crate::restore::check_waits(node.state().name()));
        }
        if self.entry == Entry::BuildMyOwn && !self.exchange_complete() {
            return Gate::off(T_EN_03.to_owned());
        }
        Gate::on()
    }

    /// The latest Mint's refusal or usage state, when no card is Minted.
    pub fn mint_shown(&self) -> Option<&Shown> {
        self.shown.as_ref()
    }

    /// A re-Mint's refusal below a kept card ("This Mint was refused").
    pub fn refused(&self) -> Option<&Shown> {
        self.refused.as_ref()
    }

    /// The warning lines of `mint_shown()`'s panel (places 3 and 4,
    /// [D24-E35 (a)]); empty when none is shown.
    pub fn shown_warnings(&self) -> Vec<warnings::WarningLine> {
        self.mint_shown()
            .map_or_else(Vec::new, |s| warnings::warning_lines(s.panel()))
    }

    /// The warning lines of `refused()`'s panel (place 5, [D24-E35 (a)]);
    /// empty when none is shown.
    pub fn refused_warnings(&self) -> Vec<warnings::WarningLine> {
        self.refused()
            .map_or_else(Vec::new, |s| warnings::warning_lines(s.panel()))
    }

    /// The text a Mint job's reply gave in place of its result (rows R10,
    /// R14 and the others).
    pub fn job_text(&self) -> Option<&str> {
        self.job_text.as_deref()
    }

    /// A consent the kept card was minted under is unticked now: that is no change that
    /// clears the card, but it needs a new Mint (STOP 2 [D24-E3]).
    fn consent_unticked_since_mint(&self) -> bool {
        self.minted.as_ref().is_some_and(|m| {
            Consent::EVERY
                .into_iter()
                .any(|c| m.consents[c.index()] && !self.consents[c.index()])
        })
    }

    /// H-14: a card is Minted and nothing since needs a new Mint: no change cleared it
    /// (`clear_card`), no consent it was minted under is unticked, no re-Mint was refused.
    fn mint_stands(&self) -> bool {
        self.minted.is_some() && self.refused.is_none() && !self.consent_unticked_since_mint()
    }

    // ---- saving and closing ---------------------------------------------------------

    /// Whether "Save as text file…" may be pressed (STOP 2, Brian
    /// 2026-10-20, A′ [D24-E3]): not while a consent the kept card was
    /// minted under is unticked, with "Tick the consent again to save this
    /// card." (in Guided, which shows no tick, "Switch to Advanced and tick
    /// the consent again to save this card.": ratification batch item 34,
    /// [D24-E12]); otherwise enabled (with no card there is nothing to save, and
    /// [`Self::save`] says so).
    pub fn save_gate(&self) -> Gate {
        let waits = self.consent_unticked_since_mint();
        if waits && self.level == Level::Guided {
            Gate::off(SAVE_WAITS_CONSENT_GUIDED)
        } else if waits {
            Gate::off(SAVE_WAITS_CONSENT)
        } else {
            Gate::on()
        }
    }

    /// The whole-file Save's label (S6-6): on Build my own, "Saved. Save again…" while the
    /// kept card is saved, else today's.
    pub fn save_label(&self) -> &'static str {
        if self.entry == Entry::BuildMyOwn && self.minted.as_ref().is_some_and(|m| m.saved) {
            menu::SAVED_AGAIN_WHOLE
        } else {
            SAVE_LABEL
        }
    }

    /// Build my own: step 6's card number `card`, once Minted.
    fn kit_card(&self, card: usize) -> Option<kits::KitCard> {
        if self.entry != Entry::BuildMyOwn {
            return None;
        }
        self.step5()?.cards.into_iter().nth(card)
    }

    /// A kit card's save button (S6-6): "Save this kit's notes", or "Saved. Save again"
    /// once that kit's notes were saved.
    pub fn kit_save_label(&self, card: usize) -> &'static str {
        if self.kit_saved_to(card).is_some() {
            menu::SAVED_AGAIN_KIT
        } else {
            menu::SAVE_KIT_NOTES
        }
    }

    /// The per-kit Save's gate: the whole-file Save's.
    pub fn kit_save_gate(&self) -> Gate {
        self.save_gate()
    }

    /// What card `card`'s "Save this kit's notes" writes: what "Show this kit's notes"
    /// shows, each line ended by a line break.
    pub fn kit_save_text(&self, card: usize) -> Option<String> {
        let c = self.kit_card(card)?;
        Some(c.notes.iter().map(|l| format!("{l}\n")).collect())
    }

    /// Card `card`'s save dialog starts at `kit-notes-<set id>-<token>.txt` in `home`, or
    /// `kit-notes-<set id>-<token>-<role>.txt` for a person with more than one kit.
    pub fn kit_save_dialog_path(&self, home: &Path, card: usize) -> Option<PathBuf> {
        let c = self.kit_card(card)?;
        let set = &self.minted.as_ref()?.view.set_id;
        let name = if c.multi {
            format!("kit-notes-{set}-{}-{}.txt", c.token, c.role)
        } else {
            format!("kit-notes-{set}-{}.txt", c.token)
        };
        Some(home.join(name))
    }

    /// "Save" (and, with `replace`, the replace question's "Replace") in card `card`'s
    /// dialog. It does not save the card.
    pub fn save_kit(&mut self, card: usize, path: &Path, replace: bool) -> SaveResult {
        let (Some(text), Some(c)) = (self.kit_save_text(card), self.kit_card(card)) else {
            return SaveResult::NothingToSave;
        };
        if !self.kit_save_gate().enabled {
            return SaveResult::Waits;
        }
        if !replace && path.exists() {
            return SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, text.as_bytes()) {
            Ok(()) => {
                if let Some(m) = &mut self.minted {
                    m.kit_saved.insert((c.token, c.role), path.to_path_buf());
                }
                SaveResult::Saved
            }
            Err(e) => SaveResult::Failed(save_failed(&path.display().to_string(), &e.to_string())),
        }
    }

    /// "Saved to `<path>`." on card `card`, after its own save.
    pub fn kit_saved_to(&self, card: usize) -> Option<String> {
        let c = self.kit_card(card)?;
        let p = self.minted.as_ref()?.kit_saved.get(&(c.token, c.role))?;
        Some(fill(SAVED_TO, &[("<path>", &p.display().to_string())]))
    }

    /// What "Save as text file…" writes: the kept card's panel lines, in
    /// order, each ended by a line break, as UTF-8.
    pub fn save_text(&self) -> Option<String> {
        let m = self.minted.as_ref()?;
        Some(
            m.view
                .panel
                .lines()
                .iter()
                .map(|l| format!("{}\n", l.text))
                .collect(),
        )
    }

    /// The save dialog's starting path: `kit-notes-<set id>.txt` in `home`
    /// [D24-E27]; `None` with no card.
    pub fn save_dialog_path(&self, home: &Path) -> Option<PathBuf> {
        let m = self.minted.as_ref()?;
        Some(home.join(fill(SAVE_DEFAULT_NAME, &[("<set id>", &m.view.set_id)])))
    }

    /// "To do before the first deposit" (§8.3 Minted, item 4; P-15): the
    /// save line while the kept card is not saved, one line per "Minted's
    /// seat lines" in mr's order ([`minted::todo_line`]), then the engraving
    /// line. Empty with no card.
    pub fn todo(&self) -> Vec<String> {
        let Some(m) = self.minted.as_ref() else {
            return Vec::new();
        };
        let mut v = Vec::new();
        if !m.saved {
            v.push(TODO_SAVE.to_owned());
        }
        let names = self.seat_names();
        let holders = |l: char| self.holders(l);
        v.extend(
            m.stdout
                .iter()
                .filter(|l| {
                    l.starts_with("seat ") && l.contains("typed, not checked against a seed")
                })
                .map(|l| minted::todo_line(l, &names, &holders)),
        );
        v.push(TODO_ENGRAVE.to_owned());
        v
    }

    /// "Saved to <path>." after a save that wrote its file (the path as the
    /// dialog gave it); it goes with the kept card or a Mint giving another.
    pub fn saved_to(&self) -> Option<String> {
        let p = self.minted.as_ref()?.saved_path.as_ref()?;
        Some(fill(SAVED_TO, &[("<path>", &p.display().to_string())]))
    }

    /// The number of Mints that gave a card this session: the screen scrolls
    /// to where the step opens when it moves (D24-E34 (9)).
    pub fn mints_minted(&self) -> u64 {
        self.mints_minted
    }

    /// The Mints that gave a card other than the one kept: a Mint again that
    /// gives the same card is the same finished setup (SL-11, SL-E31).
    pub fn cards_minted(&self) -> u64 {
        self.cards_minted
    }

    /// "Save" (and, with `replace`, the replace question's "Replace").
    pub fn save(&mut self, path: &Path, replace: bool) -> SaveResult {
        let Some(text) = self.save_text() else {
            return SaveResult::NothingToSave;
        };
        if !self.save_gate().enabled {
            return SaveResult::Waits;
        }
        if !replace && path.exists() {
            return SaveResult::AskReplace;
        }
        match crate::saveload::file::write_private(path, text.as_bytes()) {
            Ok(()) => {
                if let Some(m) = &mut self.minted {
                    m.saved = true;
                    m.saved_path = Some(path.to_path_buf());
                }
                SaveResult::Saved
            }
            Err(e) => SaveResult::Failed(save_failed(&path.display().to_string(), &e.to_string())),
        }
    }

    /// Whether closing Refugium asks the close question: a Minted card not
    /// saved (only a save counts).
    pub fn needs_close_question(&self) -> bool {
        self.minted.as_ref().is_some_and(|m| !m.saved)
    }

    // ---- step 5 ---------------------------------------------------------------------

    /// The rows' (token, row title) pairs step 5 reads mr's kit lines with.
    pub(super) fn kit_titles(&self) -> Vec<(String, String)> {
        if self.entry == Entry::BuildMyOwn {
            self.people
                .ids()
                .into_iter()
                .filter_map(|id| {
                    menu::derive::token(&self.people, id).map(|t| (t, self.people.title(id)))
                })
                .collect()
        } else {
            self.rows
                .iter()
                .filter_map(|r| self.token(r.id).map(|t| (t, self.row_title(r.id))))
                .collect()
        }
    }

    /// What step 5 shows, once Minted.
    pub fn step5(&self) -> Option<Step5> {
        self.kit_step(self.paper_backups())
    }

    // The backup inventory also reads these cards, before it can validate the
    // receipt that selects medium-specific wording for the screen.
    fn kit_step(&self, paper: bool) -> Option<Step5> {
        let m = self.minted.as_ref()?;
        let out = &m.stdout;
        let start = out.iter().position(|l| l.starts_with("kit "));
        let end = out.iter().position(|l| l == CHECKLIST_LINE);
        let checklist = end.map_or_else(Vec::new, |e| {
            std::iter::once(out[e].clone())
                .chain(
                    out[e + 1..]
                        .iter()
                        .take_while(|l| l.starts_with(' '))
                        .cloned(),
                )
                .collect()
        });
        // §8.3 "What step 5 shows" [D24-E28]: the plate lines run from the
        // first line that begins `kit ` up to `closing checklist:`.
        let plate_lines = match (start, end) {
            (Some(s), Some(e)) if s < e => &out[s..e],
            (Some(s), None) => &out[s..],
            _ => &[][..],
        };
        let ctx = kits::KitContext {
            titles: self.kit_titles(),
            seat_names: self.seat_names(),
            seat_letters: (0..self.seat_count())
                .map(|s| self.seat_letter(s))
                .collect(),
        };
        let mut k = if self.entry == Entry::BuildMyOwn {
            kits::read_owning_extras(plate_lines, &ctx)
        } else {
            kits::read(plate_lines, &ctx)
        };
        // A holder already receives the xpub for each of these seats. Pair it with
        // its original mint-issued check, so a watch-only restore can use the kit alone.
        let checks = finish::seat_checks(out, &m.view.set_id);
        for card in &mut k.cards {
            let existing = finish::seat_checks(&card.notes, &m.view.set_id);
            let seats = card
                .notes
                .iter()
                .filter(|line| line.trim_start().starts_with(mr_codec::seatkey::PREFIX))
                .filter_map(|line| mr_codec::seatkey::parse(line).ok())
                .flatten()
                .map(|line| u32::from(line.seat))
                .collect::<std::collections::BTreeSet<_>>();
            for check in &checks {
                if !existing.contains(check)
                    && let Ok(arg) = mr_codec::seatcheck::parse(check)
                    && seats.contains(&arg.seat)
                    && !arg.former
                {
                    card.notes.push(format!(
                        "Wallet recovery, seat @{}: `--seat-check {check}`",
                        arg.seat
                    ));
                }
            }
        }
        // S6-4: the Creator's kit card, when its `ms1 plates:` line lists both letters.
        if let Some((Some(main), Some(emergency))) = m.creator_letters
            && let Some(card) = k
                .cards
                .iter_mut()
                .find(|c| c.token == "creator" && c.role == "creator" && !c.plain)
        {
            let has = |l: char| {
                card.tiles
                    .iter()
                    .any(|t| t.kind == kits::TileKind::Seed && t.mark == l.to_string())
            };
            if has(main) && has(emergency) {
                let line = fill(
                    menu::KIT_EMERGENCY_LINE,
                    &[("<E>", &emergency.to_string()), ("<M>", &main.to_string())],
                );
                card.spoken = format!("{}\n{line}", card.spoken);
                card.emergency_line = Some(line);
            }
        }
        let checklist = if paper {
            checklist
                .into_iter()
                .map(|line| late::paper_checklist_line(&line))
                .collect()
        } else {
            checklist
        };
        Some(Step5 {
            checklist,
            total: k.total.map(|line| {
                if paper {
                    line.replacen("Plates to engrave:", "Backup items in the kits:", 1)
                } else {
                    line
                }
            }),
            cards: k.cards,
            mk_note: MK_ENCODE_NOTE,
            other_lines: k.other_lines,
            closing_line: (self.entry == Entry::BuildMyOwn).then_some(menu::KITS_CLOSING_LINE),
            card_check: self.card_check_line().map(|original| {
                let line = if paper {
                    late::paper_checklist_line(&original)
                } else {
                    original
                };
                let tick = if paper {
                    "I checked the paper card against my plan or original kit digest"
                } else {
                    CARD_CHECK_TICK
                };
                CardCheck {
                    heading: if paper {
                        "Check the paper card"
                    } else {
                        CARD_CHECK_HEADING
                    },
                    role_table: late::role_table(out),
                    note: if paper {
                        PAPER_CARD_CHECK_NOTE
                    } else {
                        late::card_check_note(&line)
                    },
                    ticked: m.late.card_checked || m.late.live,
                    enabled: !m.late.live,
                    reason: m.late.live.then_some(LIVE_NOTE),
                    tick_label: tick,
                    tick_name: format!("{line}, {tick}"),
                    line,
                }
            }),
        })
    }
}

/// The first and last words of seed letter `l`'s block
/// (`mr_codec::seeds::block_table()`, "L: <first> … <last>").
fn block_words(l: char) -> (String, String) {
    mr_codec::seeds::block_table()
        .into_iter()
        .find_map(|line| {
            let rest = line.strip_prefix(&format!("{l}: "))?;
            let (first, last) = rest.split_once(" … ")?;
            Some((first.to_owned(), last.to_owned()))
        })
        .unwrap_or_default()
}

fn same_card(v: &MintedView, c: &MintedCard) -> bool {
    v.set_id == c.set_id && v.digest == c.digest && v.strings == c.strings
}

impl CreateModel {
    /// mr's card-check line of the Minted card's closing checklist (errata E101), without its
    /// `  - ` prefix; none with no card or no such line.
    fn card_check_line(&self) -> Option<String> {
        let m = self.minted.as_ref()?;
        late::closing_rows(&m.stdout)
            .0
            .into_iter()
            .find(|l| late::is_card_check(l))
    }

    /// Whether step 5's card check is done (C9-3 item 7): ticked, the setup live (a live
    /// setup's steps 1 to 5 cannot change, re-review 2 M1), or mr printed none.
    fn card_check_done(&self) -> bool {
        self.minted
            .as_ref()
            .is_some_and(|m| m.late.card_checked || m.late.live)
            || self.card_check_line().is_none()
    }

    /// Tick or untick step 5's card check (T-CE-55). Ignored with no card, no card-check line,
    /// or a live setup.
    pub fn set_card_checked(&mut self, on: bool) {
        if self.card_check_line().is_none() || self.is_live() {
            return;
        }
        if let Some(m) = self.minted.as_mut() {
            m.late.card_checked = on;
        }
    }
}
