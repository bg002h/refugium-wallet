//! Networks and the testnet chain binding (UI §4.2).

use std::fmt;

/// A profile's Bitcoin network. One network per profile (UI §4.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Network {
    /// Bitcoin mainnet.
    Mainnet,
    /// Signet (the default signet or a custom one).
    Signet,
    /// Testnet: bound to one chain, `testnet4` or `test` (testnet3); see [`TestnetChain`].
    Testnet,
    /// Regtest.
    Regtest,
}

impl Network {
    /// The network's name as the app shows it.
    pub fn name(self) -> &'static str {
        match self {
            Network::Mainnet => "Mainnet",
            Network::Signet => "Signet",
            Network::Testnet => "Testnet",
            Network::Regtest => "Regtest",
        }
    }

    /// The unit shown beside amounts (UI §4.2 "Network band").
    pub fn unit(self) -> &'static str {
        match self {
            Network::Mainnet => "BTC",
            Network::Signet => "sBTC",
            Network::Testnet => "tBTC",
            Network::Regtest => "rBTC",
        }
    }

    /// Whether the persistent network band is shown (every non-mainnet profile).
    pub fn shows_band(self) -> bool {
        self != Network::Mainnet
    }
}

/// The chain a testnet profile is bound to when it is created; it never switches
/// (UI §4.2 "Which chain 'Testnet' is").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TestnetChain {
    /// Bitcoin Core's `test` chain (testnet3), deprecated in Core 28.0.
    Testnet3,
    /// Bitcoin Core's `testnet4` chain, present from Core 28.0.
    Testnet4,
}

impl TestnetChain {
    /// The chain name Bitcoin Core's `getblockchaininfo` reports.
    pub fn core_chain_name(self) -> &'static str {
        match self {
            TestnetChain::Testnet3 => "test",
            TestnetChain::Testnet4 => "testnet4",
        }
    }

    /// The chain label shown with the profile.
    pub fn label(self) -> &'static str {
        match self {
            TestnetChain::Testnet3 => "testnet3",
            TestnetChain::Testnet4 => "testnet4",
        }
    }
}

/// A Bitcoin Core version, as the node reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoreVersion {
    /// Major version, for example 28.
    pub major: u32,
    /// Minor version, for example 1.
    pub minor: u32,
}

impl CoreVersion {
    /// A version `major.minor`.
    pub const fn new(major: u32, minor: u32) -> Self {
        CoreVersion { major, minor }
    }
}

impl fmt::Display for CoreVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}
