//! R2, the node step, with MOH's discovery (spec 5.1 R2): one node that counts
//! is connected and R2 is passed by; several are listed; none shows today's
//! form with two lines above it.

use std::path::PathBuf;

use refugium_node::discover::{Discovery, Found};
use refugium_node::node::{Network, Node, NodeState};

use super::{RestoreModel, texts};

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
    /// The node's choices when the search began.
    since: Option<u64>,
}

impl RestoreModel {
    /// A search starts: a node the holder types or connects before it ends is kept.
    pub fn begin_search(&mut self, node: &Node) {
        self.r2.since = Some(node.choices());
    }

    /// A search ended: one synced node is connected and R2 is passed by; one
    /// unsynced node is connected and R2 stays (today's syncing line); several
    /// are listed; none shows the form with its two lines.
    pub fn apply_discovery(&mut self, node: &mut Node, network: Network, discovery: Discovery) {
        let since = std::mem::take(&mut self.r2).since;
        // The holder typed or connected a node while the search ran: it stays, and its fields
        // with it.
        if since.is_some_and(|n| n != node.choices())
            || (node.state() == &NodeState::Synced && !node.connected_by_start_up())
        {
            return;
        }
        match discovery {
            Discovery::None => {
                self.r2.none_for = Some(network.text_name().to_owned());
            }
            Discovery::One(found) => {
                if adopt(node, &found) && self.current == 1 {
                    self.open(node);
                }
            }
            Discovery::Unsynced(found) => {
                adopt(node, &found);
            }
            Discovery::Several(found) => {
                self.r2.found = found;
                // A start-up node passed R2 by; the list needs the page back.
                if self.current == 2 {
                    self.current = 1;
                }
            }
        }
    }

    /// What R2 shows.
    pub fn r2_page(&self, node: &Node) -> R2Page {
        if !self.r2.found.is_empty() {
            return R2Page::List {
                instruction: texts::R2_SEVERAL_INSTRUCTION,
                rows: self
                    .r2
                    .found
                    .iter()
                    .enumerate()
                    .map(|(i, f)| R2Row {
                        label: f.candidate.label(),
                        selected: i == self.r2.selected,
                    })
                    .collect(),
            };
        }
        if node.state() == &NodeState::Synced {
            return R2Page::Connected;
        }
        R2Page::Form {
            lines: self
                .r2
                .none_for
                .as_deref()
                .map(|chain| {
                    vec![
                        texts::r2_none_line(chain),
                        texts::R2_NONE_INSTRUCTION.to_owned(),
                    ]
                })
                .unwrap_or_default(),
        }
    }

    /// The holder chose row `i` (an index past the list changes nothing).
    pub fn r2_select(&mut self, i: usize) {
        if i < self.r2.found.len() {
            self.r2.selected = i;
        }
    }

    /// "Connect" on the list: the chosen node is connected, and R2 is passed by
    /// when it is synced. Gives the chosen cookie file.
    pub fn r2_connect(&mut self, node: &mut Node) -> Option<PathBuf> {
        let found = self.r2.found.get(self.r2.selected)?.clone();
        self.r2 = R2State::default();
        if adopt(node, &found) {
            self.open(node);
        }
        Some(found.candidate.cookie_file)
    }
}

/// The node takes the candidate and its Connect; whether it is now synced.
fn adopt(node: &mut Node, found: &Found) -> bool {
    node.adopt_discovered(&found.candidate, found.outcome.clone())
        .is_ok()
        && node.state() == &NodeState::Synced
}
