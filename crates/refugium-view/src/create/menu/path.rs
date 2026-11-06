//! Build my own's spending paths (S4-5): the five types, their defaults, the
//! editor's fields and their refusals, and the path's summary.
#![allow(unused_imports, dead_code)]


use crate::create::RowId;
use crate::dashboard::format::wait_text;
use crate::wizard::texts::fill;

/// Δ, one epoch, in blocks: fixed, with no field (U18).
pub const DELTA_BLOCKS: u32 = 52_560;

/// The last day a date lock may name: 2038-01-19, as days since 1970-01-01.
pub const LAST_DATE_DAYS: i64 = 24_855;

/// The longest "Not before" in blocks after Mint: ten Δ.
pub const NB_MAX_BLOCKS: u64 = 525_600;

/// The picker's title (S4-5).
pub const PICKER_TITLE: &str = "Who can sign this path?";

/// The picker's hint while a row holds only the Executor role (S4-5).
pub const PICKER_EXECUTOR_HINT: &str =
    "A person who is only an executor keeps no seed, so they are not listed.";

/// Why "Add this path" is disabled (S4-5).
pub const PICKER_ADD_REASON: &str = "Tick who signs, then pick a kind of path.";

/// The editor's note under "People:" (S4-5).
pub const EDITOR_PEOPLE_HINT: &str =
    "To change who signs, remove this path and add it again.";

/// The hint under a Secondary heir's always-ticked Not before (S4-5).
pub const NB_LOCKED_HINT: &str = "A secondary heir's path always has a Not before.";

const WAIT_HINT_DAYS: &str = "Bitcoin counts a wait in days in steps of 512 seconds, so up to 388 days.";
const NB_DATE_HINT: &str = "Bitcoin's date locks end at 2038-01-19. Block heights have no such limit.";
const WAIT_BLOCKS_REFUSAL: &str = "Enter a whole number of blocks from 1 to 65,535.";
const WAIT_DAYS_REFUSAL: &str = "Enter a whole number of days from 1 to 388.";
const NB_BLOCKS_REFUSAL: &str = "Enter a whole number of blocks from 1 to 525,600.";
const NB_BLOCKS_REFUSAL_SECONDARY: &str = "Enter a whole number of blocks from 65,535 to 525,600: a secondary heir's date is at least 65,535 blocks after Mint.";
const NB_DATE_REFUSAL: &str =
    "Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.";
const NB_DATE_REFUSAL_SECONDARY: &str = "Enter a date as YYYY-MM-DD, from <today + 457 days> to 2038-01-19: a secondary heir's date is at least 455 days after Mint.";

/// A path's id (stable while it exists, unique on the card).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PathId(pub u32);

/// The five types of path (S4-5), in the pills' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PathKind {
    /// An heir, alone, after a wait.
    PrimaryHeir,
    /// An heir, alone, from a set block and after the longest wait.
    SecondaryHeir,
    /// People signing together.
    Multisig,
    /// A multisig whose keys needed fall after a wait.
    Decaying,
    /// The Creator's second key.
    Emergency,
}

impl PathKind {
    /// The pills, in order.
    pub const ALL: [PathKind; 5] = [
        PathKind::PrimaryHeir,
        PathKind::SecondaryHeir,
        PathKind::Multisig,
        PathKind::Decaying,
        PathKind::Emergency,
    ];

    /// The pill's label, also the summary's `<type>`.
    #[allow(unused_variables, dead_code)]
    pub fn label(self) -> &'static str {
        unimplemented!()
    }

    /// The type's info text (S4-5, body role).
    #[allow(unused_variables, dead_code)]
    pub fn info(self) -> &'static str {
        unimplemented!()
    }
}

/// The unit one path counts all its waits in (S4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Blocks.
    Blocks,
    /// Days (BIP 68's 512-second units).
    Days,
}

/// The pill of a "Not before" (S4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NbMode {
    /// "Blocks after Mint".
    Blocks,
    /// "Date (UTC)".
    Date,
}

/// A number or date field of the editor, in the editor's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// "Wait before fewer keys are needed" (Decaying multisig only).
    DecayWait,
    /// "Wait after each deposit".
    Wait,
    /// "Not before".
    NotBefore,
}

/// One part of the editor, in order (S4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorPart {
    /// "People:" and its hint.
    People,
    /// "Keys needed" (or "at first" and "after the wait").
    Keys,
    /// "Waits counted in".
    Units,
    /// "Wait before fewer keys are needed".
    DecayWait,
    /// "Wait after each deposit".
    Wait,
    /// "Not before".
    NotBefore,
}

/// The majority of `n` people: floor(n / 2) + 1 (S4-5 "Defaults").
#[allow(unused_variables, dead_code)]
pub fn majority(n: usize) -> u32 {
    unimplemented!()
}

/// `older(...)` for a wait of `d` days: BIP 68's type flag plus 512-second
/// units, rounded up (S4-5 "What a lock becomes").
#[allow(unused_variables, dead_code)]
pub fn older_for_days(d: u32) -> u32 {
    unimplemented!()
}

/// `n` with thousands commas.
#[allow(unused_variables, dead_code)]
pub fn commas(n: u64) -> String {
    unimplemented!()
}

/// Row titles joined by ", " with " and " before the last.
#[allow(unused_variables, dead_code)]
pub fn join_names(names: &[String]) -> String {
    unimplemented!()
}

/// Days since 1970-01-01 of a civil date (proleptic Gregorian).
#[allow(unused_variables, dead_code)]
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    unimplemented!()
}

/// The civil date of days since 1970-01-01, `YYYY-MM-DD`.
#[allow(unused_variables, dead_code)]
pub fn date_text(days: i64) -> String {
    unimplemented!()
}

/// `YYYY-MM-DD` as days since 1970-01-01; `None` unless a real date written
/// exactly so.
#[allow(unused_variables, dead_code)]
pub fn parse_date(s: &str) -> Option<i64> {
    unimplemented!()
}

/// A whole number written with or without commas.
#[allow(unused_variables, dead_code)]
fn parse_whole(s: &str) -> Option<u64> {
    unimplemented!()
}

/// One spending path.
#[derive(Clone, Debug)]
pub struct Path {
    pub(crate) id: PathId,
    pub(crate) kind: PathKind,
    /// The people, in step 2's row order.
    pub(crate) people: Vec<RowId>,
    pub(crate) keys: u32,
    pub(crate) keys_after: u32,
    pub(crate) unit: Unit,
    pub(crate) decay: String,
    pub(crate) wait_on: bool,
    pub(crate) wait: String,
    pub(crate) nb_on: bool,
    pub(crate) nb_mode: NbMode,
    pub(crate) nb: String,
}

impl Path {
    /// A path with its type's defaults (S4-5 "Defaults"); `wait` overrides a
    /// Multisig's wait (M3's 13,140).
    #[allow(unused_variables, dead_code)]
    pub fn new(id: PathId, kind: PathKind, people: Vec<RowId>, wait: Option<u32>) -> Path {
        unimplemented!()
    }

    /// The first stepper's range, when the editor has one.
    #[allow(unused_variables, dead_code)]
    pub fn keys_range(&self) -> Option<(u32, u32)> {
        unimplemented!()
    }

    /// The second stepper's range (Decaying multisig only).
    #[allow(unused_variables, dead_code)]
    pub fn keys_after_range(&self) -> Option<(u32, u32)> {
        unimplemented!()
    }

    /// Set the first stepper; a value outside its range changes nothing.
    #[allow(unused_variables, dead_code)]
    pub fn set_keys(&mut self, k: u32) -> bool {
        unimplemented!()
    }

    /// Set the second stepper.
    #[allow(unused_variables, dead_code)]
    pub fn set_keys_after(&mut self, k: u32) -> bool {
        unimplemented!()
    }

    /// Switch the unit of every wait: the wait fields are emptied.
    #[allow(unused_variables, dead_code)]
    pub fn set_unit(&mut self, u: Unit) -> bool {
        unimplemented!()
    }

    /// Tick or untick the wait box; a Secondary heir's Not before cannot be
    /// unticked.
    #[allow(unused_variables, dead_code)]
    pub fn set_wait_on(&mut self, on: bool) -> bool {
        unimplemented!()
    }

    /// Whether the Not before box is drawn ticked and disabled.
    #[allow(unused_variables, dead_code)]
    pub fn nb_locked(&self) -> bool {
        unimplemented!()
    }

    /// Tick or untick Not before; unticking does nothing on a Secondary heir.
    #[allow(unused_variables, dead_code)]
    pub fn set_nb_on(&mut self, on: bool) -> bool {
        unimplemented!()
    }

    /// Choose Not before's pill; the field is emptied.
    #[allow(unused_variables, dead_code)]
    pub fn set_nb_mode(&mut self, m: NbMode) -> bool {
        unimplemented!()
    }

    /// A field's text as typed.
    #[allow(unused_variables, dead_code)]
    pub fn field_text(&self, f: Field) -> &str {
        unimplemented!()
    }

    /// Type into a field; whether it changed.
    #[allow(unused_variables, dead_code)]
    pub fn set_field(&mut self, f: Field, text: &str) -> bool {
        unimplemented!()
    }

    /// Whether the editor shows the field.
    #[allow(unused_variables, dead_code)]
    pub fn shows(&self, f: Field) -> bool {
        unimplemented!()
    }

    /// The editor's parts, in order, for this path.
    #[allow(unused_variables, dead_code)]
    pub fn parts(&self) -> Vec<EditorPart> {
        unimplemented!()
    }

    #[allow(unused_variables, dead_code)]
    fn wait_refusal(&self, text: &str) -> Option<String> {
        unimplemented!()
    }

    /// A shown field's refusal, in amber; `now` is this computer's clock.
    #[allow(unused_variables, dead_code)]
    pub fn field_refusal(&self, f: Field, now: u64) -> Option<String> {
        unimplemented!()
    }

    #[allow(unused_variables, dead_code)]
    fn nb_refusal(&self, now: u64) -> Option<String> {
        unimplemented!()
    }

    /// A shown field's hint, when it is not refused.
    #[allow(unused_variables, dead_code)]
    pub fn field_hint(&self, f: Field, now: u64) -> Option<String> {
        unimplemented!()
    }

    #[allow(unused_variables, dead_code)]
    fn wait_value(&self, f: Field, now: u64) -> Option<u32> {
        unimplemented!()
    }

    #[allow(unused_variables, dead_code)]
    fn wait_phrase(&self, v: u32) -> String {
        unimplemented!()
    }

    #[allow(unused_variables, dead_code)]
    fn nb_phrase(&self, now: u64) -> Option<String> {
        unimplemented!()
    }

    /// The row text after "Spending path <j>: " (S4-5 "The path's summary").
    /// A field that is empty or refused counts as absent.
    #[allow(unused_variables, dead_code)]
    pub fn summary(&self, title: &dyn Fn(RowId) -> String, now: u64) -> String {
        unimplemented!()
    }
}

/// The open person picker (S4-5).
#[derive(Clone, Debug, Default)]
pub struct Picker {
    /// The refuge it adds to.
    pub(crate) refuge: Option<super::RefugeId>,
    /// Who is ticked, in step 2's row order.
    pub(crate) ticked: Vec<RowId>,
    /// The chosen pill.
    pub(crate) chosen: Option<PathKind>,
}
