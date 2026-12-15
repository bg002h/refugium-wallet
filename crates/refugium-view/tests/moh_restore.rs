//! MOH (minimal owner-heir journey), owner restore rows of the view model:
//! R2 (W11), R3 (W12), R4's birth core (W8) and the Watch (W13, W14).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::PathBuf;

use refugium_node::core::{Core, CoreFactory, Method};
use refugium_node::discover::{self, Candidate, Discovery};
use refugium_node::fake::{ScriptedCore, synced_chain_info};
use refugium_node::node::{Clock, Network, Node, NodeState, NodeValues};
use refugium_view::create::RailStatus;
use refugium_view::restore::RestoreModel;
use refugium_view::restore::r2::{R2Page, R2Row};

const NOW: u64 = 1_790_986_000;
const SIGNET_GENESIS: &str = "00000008819873e925422c1ff0f99f7cc9bbb232af63a077a480a3633bee1ef6";

struct FixedClock;
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        NOW
    }
}

fn resolve() -> PathBuf {
    PathBuf::from("/nonexistent/signet/.cookie")
}

fn cand(folder: &str, port: u16) -> Candidate {
    Candidate {
        cookie_file: PathBuf::from(format!("{folder}/signet/.cookie")),
        port,
        data_folder: PathBuf::from(folder),
    }
}

/// A fake node: its chain, its genesis block, and whether it is synced.
struct Fake {
    chain: &'static str,
    genesis: &'static str,
    synced: bool,
}

fn script(f: &Fake) -> ScriptedCore {
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.reply(
        Method::GetNetworkInfo,
        serde_json::json!({ "version": 310_100, "subversion": "/Satoshi:31.1.0/" }),
    );
    let mut info = synced_chain_info(NOW);
    info["chain"] = serde_json::json!(f.chain);
    if !f.synced {
        info["blocks"] = serde_json::json!(100);
        info["initialblockdownload"] = serde_json::json!(true);
    }
    sc.reply(Method::GetBlockchainInfo, info);
    if f.synced && f.chain == "signet" {
        sc.reply(Method::ListWallets, serde_json::json!([]));
    }
    if f.chain == "signet" {
        sc.reply(Method::GetBlockHash, serde_json::json!(f.genesis));
    }
    sc
}

/// A factory that answers each candidate (by its cookie file) from its own script.
fn fleet(nodes: &[(&Candidate, Fake)]) -> Box<CoreFactory> {
    let mut by: HashMap<PathBuf, ScriptedCore> = HashMap::new();
    for (c, f) in nodes {
        by.insert(c.cookie_file.clone(), script(f));
    }
    Box::new(move |v: &NodeValues| -> Box<dyn Core + Send> {
        match by.get(&v.cookie_file) {
            Some(sc) => Box::new(sc.clone()),
            None => Box::new(ScriptedCore::new()),
        }
    })
}

fn good() -> Fake {
    Fake {
        chain: "signet",
        genesis: SIGNET_GENESIS,
        synced: true,
    }
}

#[test]
fn moh_r2_connects_alone_lists_several_drops_other_chain() {
    let net = Network::signet();
    let (a, b, c, d) = (
        cand("/a", 38332),
        cand("/b", 38333),
        cand("/c", 38334),
        cand("/d", 38335),
    );

    // One synced node: connected alone, R2 passed by, the rail shows Node done.
    let make = fleet(&[(&a, good())]);
    let found = discover::discover(net, &[a.clone()], &*make, &FixedClock);
    assert!(matches!(found, Discovery::One(_)), "{found:?}");
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    m.apply_discovery(&mut node, net, found);
    assert_eq!(node.state(), &NodeState::Synced);
    assert_eq!(m.current_step(), 2);
    assert_eq!(m.rail_status(&node, 1), RailStatus::Done);
    // Back reaches R2, showing it connected.
    assert!(m.back());
    assert_eq!(m.current_step(), 1);
    assert_eq!(m.r2_page(&node), R2Page::Connected);

    // A testnet4 node, a custom signet (chain signet, another genesis) and a
    // node that does not answer are dropped: the one good node is connected alone.
    let make = fleet(&[
        (
            &a,
            Fake {
                chain: "testnet4",
                genesis: SIGNET_GENESIS,
                synced: true,
            },
        ),
        (
            &b,
            Fake {
                chain: "signet",
                genesis: "00000000000000000000000000000000000000000000000000000000000000aa",
                synced: true,
            },
        ),
        (&d, good()),
    ]);
    let found = discover::discover(
        net,
        &[a.clone(), b.clone(), c.clone(), d.clone()],
        &*make,
        &FixedClock,
    );
    let Discovery::One(one) = &found else {
        panic!("{found:?}");
    };
    assert_eq!(one.candidate, d);

    // Two that count: R2 lists both, the first preselected, one radio each.
    let make = fleet(&[(&a, good()), (&b, good())]);
    let found = discover::discover(net, &[a.clone(), b.clone()], &*make, &FixedClock);
    let Discovery::Several(list) = &found else {
        panic!("{found:?}");
    };
    assert_eq!(list.len(), 2);
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    m.apply_discovery(&mut node, net, found);
    assert_eq!(m.current_step(), 1, "a list is not passed by");
    assert_eq!(
        m.r2_page(&node),
        R2Page::List {
            instruction: "Several Bitcoin Core nodes run on this computer. Choose the one this Refugium uses.",
            rows: vec![
                R2Row {
                    label: "/a (port 38332)".into(),
                    selected: true
                },
                R2Row {
                    label: "/b (port 38333)".into(),
                    selected: false
                },
            ],
        }
    );
    // Choosing the second and pressing Connect connects it and passes R2 by.
    m.r2_select(1);
    let cookie = m.r2_connect(&mut node).unwrap();
    assert_eq!(cookie, PathBuf::from("/b/signet/.cookie"));
    assert_eq!(node.state(), &NodeState::Synced);
    assert_eq!(node.connected_to().unwrap().0, 38333);
    assert_eq!(m.current_step(), 2);

    // Nothing counts: today's form, with the two lines above it.
    let make = fleet(&[]);
    let found = discover::discover(net, &[a.clone()], &*make, &FixedClock);
    assert_eq!(found, Discovery::None);
    let mut node = Node::new(net, resolve());
    let mut m = RestoreModel::new();
    assert_eq!(m.r2_page(&node), R2Page::Form { lines: vec![] });
    m.apply_discovery(&mut node, net, found);
    assert_eq!(
        m.r2_page(&node),
        R2Page::Form {
            lines: vec![
                "No Bitcoin Core node was found on this computer for signet.".into(),
                "Start Bitcoin Core, then press Try again, or fill in its details below.".into(),
            ]
        }
    );
    assert_eq!(m.current_step(), 1);
}
