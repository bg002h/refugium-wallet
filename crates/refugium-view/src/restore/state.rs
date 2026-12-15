//! MOH wallet state of a restored (or created) owner-heir wallet: the `0x0012` record, the
//! network floors, the month field and the restored wallet restore page (spec 5.1 R4, 5.3).
//! W13 RED: stubs only.
use super::RestoreModel;
use refugium_node::node::Node;

/// The wallet state record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WalletState {}

impl WalletState {
    /// Read a `0x0012` record.
    pub fn from_record(_bytes: &[u8]) -> Option<Self> {
        todo!("W13 GREEN")
    }

    /// Code 1 as the page prints it, when the birth is known.
    pub fn code1(&self) -> Option<String> {
        todo!("W13 GREEN")
    }
}

/// The scan floor of `chain`, 0 when it is above `tip`.
pub fn floor_for(_chain: &str, _tip: u64) -> u64 {
    todo!("W13 GREEN")
}

/// One code of the restored wallet restore page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageCode {
    /// Its number.
    pub number: usize,
    /// How many codes the page holds.
    pub total: usize,
    /// Its label.
    pub label: String,
    /// Its string.
    pub string: String,
}

/// A restored wallet's "Wallet restore page".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoredPage {
    /// The codes, in order.
    pub codes: Vec<PageCode>,
    /// The one general passphrase warning.
    pub warning: &'static str,
}

impl RestoreModel {
    /// R4's month and year.
    pub fn set_month(&mut self, _month: u8, _year: &str) {
        todo!("W13 GREEN")
    }

    /// The month and year typed, when both are valid.
    pub fn month_input(&self) -> Option<(u16, u8)> {
        todo!("W13 GREEN")
    }

    /// The line above the month field.
    pub fn month_prompt(&self) -> Option<&'static str> {
        todo!("W13 GREEN")
    }

    /// The `0x0012` record's bytes.
    pub fn wallet_state_record(&self) -> Option<Vec<u8>> {
        todo!("W13 GREEN")
    }

    /// The restored wallet's wallet restore page.
    pub fn restored_page(&self, _node: &Node) -> Option<RestoredPage> {
        todo!("W13 GREEN")
    }
}
