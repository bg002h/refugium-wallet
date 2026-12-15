//! R2, the node step, with MOH's discovery (spec 5.1 R2): one node that counts
//! is connected and R2 is passed by; several are listed; none shows today's
//! form with two lines above it.

use std::path::PathBuf;

use refugium_node::discover::{Discovery, Found};
use refugium_node::node::{Network, Node};

use super::RestoreModel;

/// One row of R2's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R2Row {
    /// `<data folder> (port <port>)`.
    pub label: String,
    /// Whether the radio is on.
    pub selected: bool,
}

/// What R2 shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R2Page {
    /// Today's form (with the node's own state line), the discovery's lines above it.
    Form {
        /// The lines above the form: empty until a search found none.
        lines: Vec<String>,
    },
    /// A node is connected (Back from a passed-by R2).
    Connected,
    /// Several nodes count.
    List {
        /// The instruction.
        instruction: &'static str,
        /// One radio each.
        rows: Vec<R2Row>,
    },
}

/// R2's discovery state.
#[derive(Debug, Default)]
pub(super) struct R2State {
    found: Vec<Found>,
    selected: usize,
    none_for: Option<String>,
}

impl RestoreModel {
    /// A search ended: one synced node is connected and R2 is passed by; one
    /// unsynced node is connected and R2 stays; several are listed; none
    /// shows the form with its two lines.
    pub fn apply_discovery(
        &mut self,
        _node: &mut Node,
        _network: Network,
        _discovery: Discovery,
    ) {
        todo!("W11 GREEN")
    }

    /// What R2 shows.
    pub fn r2_page(&self, _node: &Node) -> R2Page {
        todo!("W11 GREEN")
    }

    /// The holder chose row `i`.
    pub fn r2_select(&mut self, _i: usize) {
        todo!("W11 GREEN")
    }

    /// "Connect" on the list: the chosen node is connected and R2 is passed by
    /// when it is synced.
    pub fn r2_connect(&mut self, _node: &mut Node) -> Option<PathBuf> {
        todo!("W11 GREEN")
    }
}
