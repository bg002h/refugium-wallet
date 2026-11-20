//! W2 phase B (design/SPEC_w2_mr_gui_sitting.md §W2-12): the phone wallet question of
//! step 4, the `hot` block of the plan (I1) and the draft's `hot` object.

use super::menu::seeds::SeedId;
use super::{CreateModel, RowId};

/// The two radios of W2-H-01.
pub const PHONE_NO: &str = "No";
/// The two radios of W2-H-01.
pub const PHONE_YES: &str = "Yes";
/// The "Whose" select's label (§W2-12).
pub const PHONE_WHOSE: &str = "Whose";
/// The "From which seed" select's label (§W2-12).
pub const PHONE_FROM: &str = "From which seed";
/// The "Words" select's label (§W2-12).
pub const PHONE_WORDS: &str = "Words";
/// The plate tick's label (§W2-12).
pub const PHONE_PLATE: &str = "A plate for it";

/// The closing check's result kept in the draft (§W2-15 `hot.closing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    /// `result pass`.
    Pass,
    /// `result fail`.
    Fail,
}

/// The phone wallet answers (§W2-15 `hot`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hot {
    pub(super) on: bool,
    pub(super) holder: Option<RowId>,
    pub(super) parent: Option<SeedId>,
    pub(super) words: u8,
    pub(super) plate: bool,
    pub(super) declined: bool,
    pub(super) closing: Option<Closing>,
    pub(super) watch: bool,
    pub(super) account: Option<u16>,
}

impl Default for Hot {
    fn default() -> Self {
        Hot {
            on: false,
            holder: None,
            parent: None,
            words: 24,
            plate: true,
            declined: false,
            closing: None,
            watch: false,
            account: None,
        }
    }
}

/// One entry of a select: its id, label and whether it is the chosen one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick<T> {
    /// What the entry stands for.
    pub id: T,
    /// Its label.
    pub label: String,
    /// It is the chosen entry.
    pub chosen: bool,
}

/// The "Phone wallet" section (§W2-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhoneSection {
    /// W2-H-01.
    pub question: &'static str,
    /// The answer is Yes.
    pub on: bool,
    /// "Whose": the persons offered.
    pub whose: Vec<Pick<RowId>>,
    /// "From which seed": the chosen person's seeds offered.
    pub parents: Vec<Pick<SeedId>>,
    /// "Words": 24 and 12; empty for a brought parent or with the answer No.
    pub words: Vec<Pick<u8>>,
    /// The plate tick.
    pub plate: bool,
    /// W2-H-06; empty with the answer No.
    pub plate_hint: String,
    /// W2-H-02, or W2-H-08 for a brought parent; empty with the answer No.
    pub hint: String,
}

impl CreateModel {
    /// "Phone wallet" (§W2-12); `None` when no person is eligible.
    pub fn phone_section(&self) -> Option<PhoneSection> {
        None
    }

    /// The seed chosen as the phone wallet's parent; `None` with the answer No.
    pub fn phone_parent(&self) -> Option<SeedId> {
        None
    }

    /// Answer W2-H-01; whether the answer changed.
    pub fn set_phone_wallet(&mut self, _on: bool) -> bool {
        false
    }

    /// Choose whose phone wallet; whether it changed.
    pub fn set_phone_holder(&mut self, _p: RowId) -> bool {
        false
    }

    /// Choose the parent seed; whether it changed.
    pub fn set_phone_parent(&mut self, _s: SeedId) -> bool {
        false
    }

    /// Choose 12 or 24 words; whether it changed.
    pub fn set_phone_words(&mut self, _w: u8) -> bool {
        false
    }

    /// Tick or untick the phone wallet's plate; whether it changed.
    pub fn set_phone_plate(&mut self, _on: bool) -> bool {
        false
    }
}
