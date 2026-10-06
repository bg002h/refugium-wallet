//! A profile as the shell shows it (UI §4.2).

use crate::network::{Network, TestnetChain};
use crate::node::NodeSummary;

/// Why a profile view could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// Only a testnet profile is bound to a testnet chain.
    ChainOnNonTestnet,
}

/// One profile: one network, its own encrypted file, node and setups (UI §4.2).
///
/// TODO(plan A5): the profile's encrypted file and passphrase; the shell only
/// shows the profile list, from fixtures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileView {
    name: String,
    network: Network,
    testnet_chain: Option<TestnetChain>,
    node: NodeSummary,
}

impl ProfileView {
    /// A profile view. `testnet_chain` is only for a testnet profile, and is
    /// `None` while a testnet profile created with no node reachable is not bound
    /// yet (UI §4.2).
    pub fn new(
        name: impl Into<String>,
        network: Network,
        testnet_chain: Option<TestnetChain>,
        node: NodeSummary,
    ) -> Result<Self, ProfileError> {
        if testnet_chain.is_some() && network != Network::Testnet {
            return Err(ProfileError::ChainOnNonTestnet);
        }
        Ok(ProfileView {
            name: name.into(),
            network,
            testnet_chain,
            node,
        })
    }

    /// A fixture's profile, which is valid by construction.
    pub(crate) fn fixture(
        name: &str,
        network: Network,
        testnet_chain: Option<TestnetChain>,
        node: NodeSummary,
    ) -> Self {
        debug_assert!(testnet_chain.is_none() || network == Network::Testnet);
        ProfileView {
            name: name.to_owned(),
            network,
            testnet_chain,
            node,
        }
    }

    /// The profile's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The profile's network.
    pub fn network(&self) -> Network {
        self.network
    }

    /// The profile's node.
    pub fn node(&self) -> &NodeSummary {
        &self.node
    }

    /// The bound testnet chain's label ("testnet4" or "testnet3"), if any.
    pub fn chain_label(&self) -> Option<&'static str> {
        self.testnet_chain.map(TestnetChain::label)
    }

    /// The network band's text, or `None` on mainnet (UI §4.2 "Network band").
    pub fn band_label(&self) -> Option<String> {
        if !self.network.shows_band() {
            return None;
        }
        Some(match (self.network, self.testnet_chain) {
            (Network::Testnet, Some(chain)) => format!("Testnet · {}", chain.label()),
            (Network::Testnet, None) => "Testnet · chain not bound yet".to_owned(),
            (n, _) => n.name().to_owned(),
        })
    }

    /// UI §4.2's testnet3 text, verbatim, for a testnet3 profile whose node is
    /// Core 26 or 27.
    pub fn testnet3_notice(&self) -> Option<String> {
        let version = self.node.core_version?;
        if self.testnet_chain != Some(TestnetChain::Testnet3) || !(26..=27).contains(&version.major)
        {
            return None;
        }
        Some(format!(
            "Your node is Core {version}: this profile uses testnet3, which Bitcoin Core 28.0 \
             deprecated; testnet4 needs Core 28.0 or newer."
        ))
    }
}
