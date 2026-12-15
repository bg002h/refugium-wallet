//! MOH R5 on a testnet4 session (rw#327 I1): its own test binary, because the session network
//! is bound once per process. Test names are TRACE rows of the rw#327 fold.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use refugium_node::core::Method;
use refugium_node::fake::{ScriptedCore, synced_chain_info};
use refugium_node::node::{Clock, Network, Node, NodeState};
use refugium_view::restore::RestoreModel;
use support::CARD;

#[allow(dead_code)]
mod support;

const NOW: u64 = 1_790_986_000;

struct FixedClock;
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        NOW
    }
}

/// A testnet4 node a Connect gave Synced with a session tip.
fn testnet4_node() -> Node {
    let mut info = synced_chain_info(NOW);
    info["chain"] = serde_json::json!("testnet4");
    let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, info);
    let resolve = || PathBuf::from("/nonexistent/testnet4/.cookie");
    let mut node = Node::new(Network::testnet4(), resolve());
    node.connect_with(&sc.factory(), &FixedClock, &resolve)
        .unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    node
}

/// rw#327 I1 (W1g): on a testnet4 session W1g's command names mr-sitting's own spelling,
/// `--network testnet` (mr-sitting refuses `testnet4`, exit 64).
#[test]
fn moh_r5_w1g_testnet4_command_says_testnet() {
    assert!(Network::testnet4().bind_session());
    let node = testnet4_node();
    let mut m = RestoreModel::new();
    assert!(!m.edit_card(CARD));
    m.device_epoch_refresh(&node);
    let d = m.device_setup().expect("an owner-heir card on testnet4");
    let rows = d.w1g_rows();
    assert_eq!(rows.len(), 2);
    for r in &rows {
        assert!(
            r.command.starts_with(&format!(
                "mr-sitting child --network testnet --letters {}",
                r.letter
            )),
            "{}",
            r.command
        );
    }
}
