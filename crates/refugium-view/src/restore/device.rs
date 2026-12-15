//! MOH R5 (spec 5.3): a restored owner-heir wallet's signing-device setup, built from its card.
//! RED stub: the real implementation arrives with the GREEN commit.

/// What a seat spends (the card's paths).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spends {
    /// Any time.
    Any,
    /// After this block height.
    After(u64),
}

/// One seat of the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSeat {
    /// Its place in the card.
    pub seat: u8,
    /// Its letter, from the card's seat map.
    pub letter: char,
    /// Its fingerprint, 8 lowercase hex.
    pub fp: String,
    /// What it spends.
    pub spends: Spends,
}

/// What W2r finds in the 8 characters typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fp {
    /// Not 8 characters 0-9 or A-F.
    Format(String),
    /// No seat has it: the two lines.
    NoMatch([String; 2]),
    /// A seat has it: its index in `seats()` and W3's first line.
    Seat(usize, String),
}

/// W2r's buttons.
pub const W2R_BUTTONS: [&str; 2] = ["", ""];

/// W1g's instruction line.
pub const W1G_LINE: &str = "";

/// One row of W1g.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct W1gRow {
    /// The seat's spend label.
    pub spends: String,
    /// The seat's letter.
    pub letter: char,
    /// The command.
    pub command: String,
}

/// A restored owner-heir wallet's device setup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSetup {
    seats: Vec<DeviceSeat>,
}

impl DeviceSetup {
    /// The setup of the card, `None` unless it is an owner-heir (or owner-heir-tr) card.
    #[must_use]
    pub fn from_card(_card: &[String], _network: &str) -> Option<DeviceSetup> {
        None
    }

    /// The card's seats.
    #[must_use]
    pub fn seats(&self) -> &[DeviceSeat] {
        &self.seats
    }

    /// W1r's question and answers.
    #[must_use]
    pub fn w1r(&self) -> (String, Vec<String>) {
        (String::new(), Vec::new())
    }

    /// W1g's rows.
    #[must_use]
    pub fn w1g_rows(&self) -> Vec<W1gRow> {
        Vec::new()
    }

    /// W2r's matcher.
    #[must_use]
    pub fn check_fingerprint(&self, _typed: &str) -> Fp {
        Fp::Format(String::new())
    }
}

impl super::RestoreModel {
    /// Whether the seat of `letter` is counted (RED stub).
    #[must_use]
    pub fn device_counted(&self, _letter: char) -> bool {
        false
    }

    /// The dates of the seat of `letter` (RED stub).
    #[must_use]
    pub fn device_dates(&self, _letter: char) -> [Option<String>; 3] {
        [None, None, None]
    }
}
