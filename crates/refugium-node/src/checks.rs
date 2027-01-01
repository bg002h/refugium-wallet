//! The Connect (UI §4.2.1 "Connect" and its checks table): checks 1 to 9 in
//! order, stopping at the first that fails. "Synced" means checks 1 to 9
//! passed.

use serde_json::Value;
use serde_json::value::RawValue;

use crate::cookie::Cookie;
use crate::core::{Core, Failure};
use crate::node::{Clock, Kind, Network, NodeState, NodeValues, Tip, chain_text};
use crate::reply::{Reason, TipCheck, error_detail};

/// Check 7's limit: the tip's `time` at most 2 hours before this clock.
pub const TIP_AGE_LIMIT_SECS: u64 = 2 * 60 * 60;

/// Check 9's text.
pub const PRUNED_TEXT: &str = "This Bitcoin Core deletes old blocks (it is pruned), so Refugium Wallet cannot read payments made before its oldest block.\nRefugium Wallet needs an unpruned node.";

/// Check 4's floor, on every network: the first Core with `getdescriptoractivity` (SPEC_no_trace).
pub const MIN_VERSION: u64 = 290_000;

/// What a Connect gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectOutcome {
    /// The state of the first check that failed, or Synced.
    pub state: NodeState,
    /// The cookie check 1 read.
    pub cookie: Option<Cookie>,
    /// `getnetworkinfo`'s `version`, once read.
    pub version: Option<u64>,
    /// The signet challenge line, once check 5 passed.
    pub challenge: Option<String>,
    /// The tip, when Synced.
    pub tip: Option<Tip>,
}

/// The fields of `getblockchaininfo` the checks read.
#[derive(Clone, Debug)]
pub(crate) struct ChainInfo {
    chain: String,
    blocks: u64,
    headers: u64,
    time: u64,
    mediantime: u64,
    initialblockdownload: bool,
    pruned: bool,
    signet_challenge: Option<String>,
}

pub(crate) fn chain_info(raw: &RawValue) -> Option<ChainInfo> {
    let v: Value = serde_json::from_str(raw.get()).ok()?;
    Some(ChainInfo {
        chain: v.get("chain")?.as_str()?.to_owned(),
        blocks: v.get("blocks")?.as_u64()?,
        headers: v.get("headers")?.as_u64()?,
        time: v.get("time")?.as_u64()?,
        mediantime: v.get("mediantime")?.as_u64()?,
        initialblockdownload: v.get("initialblockdownload")?.as_bool()?,
        pruned: v.get("pruned")?.as_bool()?,
        signet_challenge: v
            .get("signet_challenge")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

/// A tip read that failed check 5, 6 or 7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TipFail {
    Network { chain: String, expected: Network },
    Syncing { blocks: u64, headers: u64 },
    Old,
}

pub(crate) fn wrong_network_text(chain: &str, network: Network, button: &str) -> String {
    wrong_network(chain, network, button, crate::node::MAINNET)
}

/// Check 5's text, for a program that offers Bitcoin's main network or not.
pub fn wrong_network(chain: &str, network: Network, button: &str, mainnet: bool) -> String {
    let (on, expected) = (chain_text(chain), network.text_name());
    if let Some(other) = Network::offered(mainnet)
        .into_iter()
        .find(|n| n.chain() == chain)
    {
        return format!(
            "This node is on {on}. This window uses {expected}. Choose a {expected} node, or open a {} window from Start.",
            other.label()
        );
    }
    if network.kind() == Kind::Main {
        return format!(
            "This node is on {on}, not mainnet. Start it without a test network option such as -signet or -regtest (or a line such as signet=1 in its bitcoin.conf), then press {button}."
        );
    }
    format!("This node is on {on}, not {expected}. Start it with -{expected}, then press {button}.")
}

pub(crate) fn syncing_text(blocks: u64, headers: u64, button: &str) -> String {
    if blocks == headers {
        let practice = match Network::session().kind() {
            Kind::Main => "",
            Kind::Signet | Kind::Testnet4 | Kind::Regtest => {
                " On a private practice chain, mine a fresh block."
            }
        };
        format!(
            "Core has all {blocks} known blocks and is still in initial block download. Check the newest block time and peer connections.{practice} Then press {button}."
        )
    } else {
        format!(
            "Your node is still syncing (block {blocks} of {headers}). Press {button} when it has caught up."
        )
    }
}

impl TipFail {
    pub(crate) fn check(&self) -> TipCheck {
        match self {
            TipFail::Network { .. } => TipCheck::Network,
            TipFail::Syncing { .. } => TipCheck::Syncing,
            TipFail::Old => TipCheck::TipOld,
        }
    }

    /// The check's text with `button` for "Retry" (row R14).
    pub(crate) fn text(&self, button: &str) -> String {
        match self {
            TipFail::Network { chain, expected } => wrong_network_text(chain, *expected, button),
            TipFail::Syncing { blocks, headers } => syncing_text(*blocks, *headers, button),
            TipFail::Old => format!(
                "Your node's newest block is more than 2 hours old. Check its connection to \
                 peers, then press {button}."
            ),
        }
    }

    fn state(self) -> NodeState {
        match self {
            TipFail::Network { chain, expected } => NodeState::WrongNetwork { chain, expected },
            TipFail::Syncing { blocks, headers } => NodeState::Syncing { blocks, headers },
            TipFail::Old => NodeState::TipOld,
        }
    }
}

/// Checks 5, 6 and 7 on one `getblockchaininfo` result; the tip when they pass.
pub(crate) fn tip_checks(
    info: &ChainInfo,
    network: Network,
    clock: &dyn Clock,
) -> Result<Tip, TipFail> {
    if info.chain != network.chain() {
        return Err(TipFail::Network {
            chain: info.chain.clone(),
            expected: network,
        });
    }
    if info.initialblockdownload || info.headers != info.blocks {
        return Err(TipFail::Syncing {
            blocks: info.blocks,
            headers: info.headers,
        });
    }
    if clock.now().saturating_sub(info.time) > TIP_AGE_LIMIT_SECS {
        return Err(TipFail::Old);
    }
    Ok(Tip {
        blocks: info.blocks,
        mediantime: info.mediantime,
    })
}

/// A failure of a call in checks 2a to 9 that no check names: Node error.
/// No reply, and an HTTP 503 whose body is not a JSON-RPC reply, fail check 2
/// on every call of the Connect (U2, U3; D23-2 STOP 2, BOUND,
/// `design/agent-reports/gui-d23-2-stops-decided.md`).
fn other_failure(f: Failure, port: u16) -> NodeState {
    match f {
        Failure::NoReply => NodeState::NotReachable(Reason::U2 { port }),
        Failure::Http { status: 503 } => NodeState::NotReachable(Reason::U3),
        f => NodeState::NodeError {
            port,
            detail: error_detail(&f),
        },
    }
}

/// Whether the node has the block that only the session's network has
/// ([`Network::known_block`]): a custom signet has not.
pub(crate) fn has_known_block(core: &mut dyn Core, network: Network) -> bool {
    let (height, hash) = network.known_block();
    core.getblockhash(vec![serde_json::json!(height)])
        .ok()
        .and_then(|raw| serde_json::from_str::<String>(raw.get()).ok())
        .as_deref()
        == Some(hash)
}

/// The start-up try (R2, spec 5.1): one Connect with the defaults, and a node that is
/// Synced counts only when it has the session network's known block (a custom signet has
/// not). A node that fails that check gives `NotConnected`, as if it had not answered.
pub fn connect_start_up(
    core: &mut dyn Core,
    values: &NodeValues,
    network: Network,
    clock: &dyn Clock,
) -> ConnectOutcome {
    let mut out = connect(core, values, network, clock);
    if out.state == NodeState::Synced && !has_known_block(core, network) {
        out.state = NodeState::NotConnected;
    }
    out
}

/// One Connect with these values: checks 1 to 9.
pub fn connect(
    core: &mut dyn Core,
    values: &NodeValues,
    network: Network,
    clock: &dyn Clock,
) -> ConnectOutcome {
    let port = values.port;
    let mut out = ConnectOutcome {
        state: NodeState::NotConnected,
        cookie: None,
        version: None,
        challenge: None,
        tip: None,
    };
    let done = |mut out: ConnectOutcome, state| {
        out.state = state;
        out
    };
    // Check 1.
    match core.read_cookie() {
        Ok(c) => out.cookie = Some(c),
        Err(Failure::CookieUnreadable(error)) => {
            let path = values.cookie_file.clone();
            return done(out, NodeState::NotReachable(Reason::U1a { path, error }));
        }
        Err(_) => {
            let path = values.cookie_file.clone();
            return done(out, NodeState::NotReachable(Reason::U1 { path }));
        }
    }
    // Checks 2, 2a, 3 and 4: getnetworkinfo.
    let version = match core.getnetworkinfo() {
        Ok(raw) => serde_json::from_str::<Value>(raw.get())
            .ok()
            .and_then(|v| v.get("version").and_then(Value::as_u64)),
        Err(Failure::NoReply) => return done(out, NodeState::NotReachable(Reason::U2 { port })),
        Err(Failure::Http { status: 503 }) => {
            return done(out, NodeState::NotReachable(Reason::U3));
        }
        Err(Failure::Rpc { code: -28, message }) => {
            return done(out, NodeState::NotReachable(Reason::U4 { message }));
        }
        Err(Failure::Http { status: 401 }) => {
            let path = values.cookie_file.clone();
            return done(out, NodeState::NotReachable(Reason::U5 { path, port }));
        }
        Err(f) => return done(out, other_failure(f, port)),
    };
    let Some(version) = version else {
        return done(out, other_failure(Failure::Http { status: 200 }, port));
    };
    out.version = Some(version);
    if version < MIN_VERSION {
        let minimum = MIN_VERSION;
        return done(out, NodeState::TooOld { version, minimum });
    }
    // Checks 5, 6, 7 and 9: getblockchaininfo.
    let info = match core.getblockchaininfo() {
        Ok(raw) => chain_info(&raw),
        Err(f) => return done(out, other_failure(f, port)),
    };
    let Some(info) = info else {
        return done(out, other_failure(Failure::Http { status: 200 }, port));
    };
    if info.chain == network.chain() && matches!(network.kind(), Kind::Signet | Kind::Regtest) {
        // The challenge line, from this reply, once check 5 passed.
        out.challenge = info
            .signet_challenge
            .as_ref()
            .map(|c| format!("Signet challenge: {c}"));
    }
    let tip = match tip_checks(&info, network, clock) {
        Ok(t) => t,
        Err(fail) => return done(out, fail.state()),
    };
    // Check 9 (check 8 asked for Core's wallets, which the app does not use).
    if info.pruned {
        return done(out, NodeState::Pruned);
    }
    out.tip = Some(tip);
    done(out, NodeState::Synced)
}
