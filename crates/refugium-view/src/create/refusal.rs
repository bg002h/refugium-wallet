//! A refused Mint's plain lead (UI §8.3 "What step 4 shows from the
//! `Outcome`", code 1 [D24-E26]; PROVISIONAL P-14). The lead is read from
//! the setup as it is when shown (R-4).

use super::CreateModel;
use crate::mr_panel::Shown;

/// A refused Mint's lead and the step it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lead {
    /// "mr refused to mint this card." and, with a matching row, a space
    /// and that row's lead.
    pub text: String,
    /// The step to correct, with a matching row.
    pub step: Option<u8>,
}

impl Lead {
    /// The reason line under the failure lines.
    pub fn reason(&self) -> String {
        String::new()
    }
}

/// The lead of `shown`, a Mint's result on `model`: `None` unless it is a
/// refusal (code 1).
pub fn lead_of(_model: &CreateModel, _shown: &Shown) -> Option<Lead> {
    None
}
