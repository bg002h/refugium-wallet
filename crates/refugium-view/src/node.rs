//! The node summary the shell shows in its footer (UI §6, UI §4.2 "Node states").
//!
//! TODO(plan A1): the real node states, their texts and the Core version come
//! from the `core-rpc` crate (plan A1). The shell milestone takes them from
//! [`crate::fixtures`]; only the states the shell's chrome needs are modelled.

use crate::network::CoreVersion;

/// What the footer says about the user's node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeState {
    /// No node configured for this profile.
    NoNode,
    /// The node did not answer.
    NotReachable,
    /// Synced, at this block height.
    Synced {
        /// The tip height.
        height: u64,
    },
}

/// A profile's node, as far as the shell needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSummary {
    /// The node's state.
    pub state: NodeState,
    /// The Core version the node reported, if any.
    pub core_version: Option<CoreVersion>,
}

impl NodeSummary {
    /// The footer's node label.
    ///
    /// TODO(plan A1, U0): placeholder copy until A1 defines each state's text.
    pub fn footer_label(&self) -> String {
        match &self.state {
            NodeState::NoNode => refugium_words::variants::NO_NODE_SET_UP.to_owned(),
            NodeState::NotReachable => refugium_words::variants::NODE_NOT_REACHABLE.to_owned(),
            NodeState::Synced { height } => {
                refugium_words::variants::synced_block(group_thousands(*height))
            }
        }
    }
}

/// `912345` becomes `912,345`.
fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_are_grouped() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1000), "1,000");
        assert_eq!(group_thousands(912_345), "912,345");
        assert_eq!(group_thousands(1_234_567), "1,234,567");
    }
}
