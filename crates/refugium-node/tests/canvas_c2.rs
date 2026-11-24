//! Canvas fix PR C2 (architect-canvas-q12-27.md Q20 and Q27): the node mark's "Block <height>"
//! line, and node texts without the Markdown backticks.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use refugium_node::node::{Network, Node, NodeState};
use refugium_node::reply::{self, Reason};
use support::synced;

/// Q27: the texts a holder reads carry no backticks (Slint shows them as stray characters).
#[test]
fn canvas_q27_node_texts_have_no_backticks() {
    let path = PathBuf::from("/x/.cookie");
    let reasons = [
        Reason::U1 { path: path.clone() },
        Reason::U2 { port: 38332 },
        Reason::U3,
        Reason::U4 {
            message: "m".into(),
        },
        Reason::U5 { path },
        Reason::U6,
        Reason::U7,
    ];
    for r in reasons {
        let t = r.text();
        assert!(!t.contains('`'), "backtick in {t}");
    }
    for t in [
        reply::U1_TEXT,
        reply::U1A_FOLDER,
        reply::U1A_PERMISSION,
        reply::U1A_OTHER,
    ] {
        assert!(!t.contains('`'), "backtick in {t}");
    }
    let states = [
        NodeState::TooOld { version: 250_000 },
        NodeState::WrongNetwork {
            chain: "main".into(),
        },
        NodeState::Syncing {
            blocks: 1,
            headers: 2,
        },
        NodeState::TipOld,
        NodeState::WalletsDisabled,
        NodeState::Pruned,
        NodeState::NodeError {
            port: 1,
            detail: "d".into(),
        },
    ];
    for s in states {
        let t = s.text().expect("a text");
        assert!(!t.contains('`'), "backtick in {t}");
    }
}

/// Q20: the rail's node mark shows "Block <height>" under the state's name once a Connect read a
/// tip; a node that has not connected has none.
#[test]
fn canvas_q20_block_line() {
    let cookie = support::cookie("c2_block_line", "__cookie__:aaaa");
    let fresh = Node::new(Network::signet(), cookie);
    assert_eq!(fresh.block_line(), None, "Not connected: no height");
    let s = synced("c2_block_line_synced");
    assert_eq!(s.node.block_line().as_deref(), Some("Block 324,700"));
}
