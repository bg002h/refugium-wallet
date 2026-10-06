//! Sample profiles for the shell until the real sources exist.
//!
//! TODO(plan A5, A1): profiles come from the encrypted profile files (A5) and the
//! node facts (chain, Core version, state) from `core-rpc` (A1). Never real data.

use crate::network::{CoreVersion, Network, TestnetChain};
use crate::node::{NodeState, NodeSummary};
use crate::profile::ProfileView;

/// A node with no connection configured.
pub fn no_node() -> NodeSummary {
    NodeSummary {
        state: NodeState::NoNode,
        core_version: None,
    }
}

/// A synced node at `height`.
pub fn synced_node(core_version: Option<CoreVersion>, height: u64) -> NodeSummary {
    NodeSummary {
        state: NodeState::Synced { height },
        core_version,
    }
}

fn profile(
    name: &str,
    network: Network,
    chain: Option<TestnetChain>,
    node: NodeSummary,
) -> ProfileView {
    // Only testnet fixtures carry a chain; the debug assertion inside checks it.
    ProfileView::fixture(name, network, chain, node)
}

/// A mainnet profile on a synced Core 29.0 node.
pub fn mainnet_profile() -> ProfileView {
    profile(
        "Family vault",
        Network::Mainnet,
        None,
        synced_node(Some(CoreVersion::new(29, 0)), 912_345),
    )
}

/// A signet profile on a synced Core 28.1 node.
pub fn signet_profile() -> ProfileView {
    profile(
        "Signet rehearsal",
        Network::Signet,
        None,
        synced_node(Some(CoreVersion::new(28, 1)), 251_002),
    )
}

/// A testnet profile bound to `testnet4`, on Core 28.1.
pub fn testnet4_profile() -> ProfileView {
    profile(
        "Testnet practice",
        Network::Testnet,
        Some(TestnetChain::Testnet4),
        synced_node(Some(CoreVersion::new(28, 1)), 98_123),
    )
}

/// A testnet profile bound to `test` (testnet3), on Core 27.2: UI §4.2's text.
pub fn testnet3_core27_profile() -> ProfileView {
    profile(
        "Old testnet",
        Network::Testnet,
        Some(TestnetChain::Testnet3),
        synced_node(Some(CoreVersion::new(27, 2)), 4_512_000),
    )
}

/// A regtest profile with no node set up.
pub fn regtest_profile() -> ProfileView {
    profile("Regtest lab", Network::Regtest, None, no_node())
}

/// Every fixture profile, mainnet first.
pub fn profiles() -> Vec<ProfileView> {
    vec![
        mainnet_profile(),
        signet_profile(),
        testnet4_profile(),
        testnet3_core27_profile(),
        regtest_profile(),
    ]
}

pub mod wizard;
