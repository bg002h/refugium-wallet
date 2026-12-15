//! MOH code 1 of the wallet restore page: `wallet birth: <chain> <height>
//! <YYYY-MM-DD> <wallet name>`, or `wallet birth: <chain> unknown yet <wallet name>`.

/// What code 1 says about the birth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Birth {
    /// A height and the UTC date of its median time.
    Known {
        /// The block height.
        height: u64,
        /// The year.
        year: u16,
        /// The month, 1 to 12.
        month: u8,
        /// The day of the month.
        day: u8,
    },
    /// `unknown yet`.
    Unknown,
}

/// Code 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BirthCode {
    /// Core's chain name (`main`, `signet`, `testnet4`, `regtest`).
    pub chain: String,
    /// The birth.
    pub birth: Birth,
    /// The wallet name, the rest of the line.
    pub name: String,
}

/// Why a line is not a code 1 for this chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BirthError {
    /// Not a code 1.
    Unreadable,
    /// A code 1 for another chain (the code's chain).
    OtherChain(String),
}

impl BirthCode {
    /// The line.
    pub fn write(&self) -> String {
        todo!("W8 GREEN")
    }

    /// Read a line as the code 1 of `chain`'s session.
    pub fn parse(line: &str, chain: &str) -> Result<BirthCode, BirthError> {
        let _ = (line, chain);
        todo!("W8 GREEN")
    }
}
