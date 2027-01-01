//! Bitcoin's main network in the node client: its defaults, its cookie, and each text that names a
//! network. A test that needs the session's network binds it first; nextest runs each test in its
//! own process.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use refugium_node::checks::wrong_network;
use refugium_node::cookie::{self, CookieEnv, CookieReadError, Os, ReadKind};
use refugium_node::core::Method;
use refugium_node::fake::{ScriptedCore, synced_chain_info};
use refugium_node::node::{Clock, Kind, Network, Node, NodeState, chain_text};
use refugium_node::reply::Reason;

const NOW: u64 = 1_798_400_000;

struct Fixed;
impl Clock for Fixed {
    fn now(&self) -> u64 {
        NOW
    }
}

fn cookie_path() -> PathBuf {
    PathBuf::from("/nonexistent/.cookie")
}

/// A Connect on `network` to a Core that says `chain`, with `fields` set in its answer.
fn connected(network: Network, chain: &str, fields: serde_json::Value) -> Node {
    let mut info = synced_chain_info(NOW);
    info["chain"] = chain.into();
    info.as_object_mut().unwrap().remove("signet_challenge");
    for (k, v) in fields.as_object().unwrap() {
        info[k] = v.clone();
    }
    let sc = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, info);
    let mut node = Node::new(network, cookie_path());
    node.connect_with(&sc.factory(), &Fixed, &cookie_path)
        .unwrap();
    node
}

#[test]
fn mainnet_facts() {
    let n = Network::mainnet();
    assert_eq!(n.kind(), Kind::Main);
    assert_eq!(
        (n.chain(), n.text_name(), n.label()),
        ("main", "mainnet", "Mainnet")
    );
    assert_eq!(n.default_port(), 8332);
    assert_eq!(
        n.genesis(),
        "000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f"
    );
    for (n, chain, label) in [
        (Network::signet(), "signet", "Signet"),
        (Network::testnet4(), "testnet4", "Testnet4"),
    ] {
        assert_eq!((n.chain(), n.text_name(), n.label()), (chain, chain, label));
    }
    assert_eq!(chain_text("main"), "mainnet");
    assert_eq!(chain_text("testnet"), "testnet");
}

#[test]
fn mainnet_is_offered_only_when_asked() {
    let (main, signet, testnet4) = (Network::mainnet(), Network::signet(), Network::testnet4());
    assert_eq!(Network::offered(false), [signet, testnet4]);
    assert_eq!(Network::offered(true), [main, signet, testnet4]);
    assert_eq!(Network::startup(false), signet);
    assert_eq!(Network::startup(true), main);
    assert_eq!(Network::named("main", false), None);
    assert_eq!(Network::named("main", true), Some(main));
    for name in ["mainnet", "test", "testnet", "testnet3", "Main", ""] {
        assert_eq!(Network::named(name, true), None, "{name}");
    }
    assert_eq!(Network::named("signet", true), Some(signet));
    assert_eq!(Network::named("testnet4", false), Some(testnet4));
}

#[test]
fn mainnet_cookie_is_in_the_data_folder_itself() {
    let env = CookieEnv {
        home: Some(PathBuf::from("/h")),
        appdata: Some(PathBuf::from("/a")),
        local_appdata: Some(PathBuf::from("/l")),
    };
    let none = |_: &Path| false;
    let roaming = |p: &Path| p == Path::new("/a/Bitcoin");
    for (os, exists, want) in [
        (
            Os::Linux,
            &none as &dyn Fn(&Path) -> bool,
            "/h/.bitcoin/.cookie",
        ),
        (
            Os::MacOs,
            &none,
            "/h/Library/Application Support/Bitcoin/.cookie",
        ),
        (Os::Windows, &none, "/l/Bitcoin/.cookie"),
        (Os::Windows, &roaming, "/a/Bitcoin/.cookie"),
    ] {
        assert_eq!(
            cookie::remembered_for_chain(&[], os, &env, exists, "main"),
            PathBuf::from(want),
            "{os:?}"
        );
    }
    // A signet cookie that exists is not a mainnet cookie.
    let sig = |p: &Path| p == Path::new("/h/.bitcoin/signet/.cookie");
    assert_eq!(
        cookie::remembered_for_chain(&[], Os::Linux, &env, &sig, "main"),
        PathBuf::from("/h/.bitcoin/.cookie")
    );
}

#[test]
fn mainnet_connect_gives_no_signet_challenge() {
    assert!(Network::mainnet().bind_session());
    let n = connected(
        Network::mainnet(),
        "main",
        serde_json::json!({"blocks": 981_900, "headers": 981_900}),
    );
    assert_eq!(n.state(), &NodeState::Synced);
    assert_eq!(n.challenge_line(), None);
    let line = n.connected_line().unwrap();
    assert!(
        line.ends_with(" on mainnet, synced to block 981,900."),
        "{line}"
    );
}

#[test]
fn mainnet_wrong_network_texts() {
    let (main, signet, testnet4) = (Network::mainnet(), Network::signet(), Network::testnet4());
    for (chain, network, mainnet, want) in [
        (
            "signet",
            main,
            true,
            "This node is on signet. This window uses mainnet. Choose a mainnet node, or open a Signet window from Start.",
        ),
        (
            "testnet4",
            main,
            true,
            "This node is on testnet4. This window uses mainnet. Choose a mainnet node, or open a Testnet4 window from Start.",
        ),
        (
            "main",
            signet,
            true,
            "This node is on mainnet. This window uses signet. Choose a signet node, or open a Mainnet window from Start.",
        ),
        (
            "main",
            testnet4,
            false,
            "This node is on mainnet, not testnet4. Start it with -testnet4, then press Retry.",
        ),
        (
            "signet",
            testnet4,
            false,
            "This node is on signet. This window uses testnet4. Choose a testnet4 node, or open a Signet window from Start.",
        ),
        (
            "regtest",
            main,
            true,
            "This node is on regtest, not mainnet. Start it without a test network option such as -signet or -regtest (or a line such as signet=1 in its bitcoin.conf), then press Retry.",
        ),
        (
            "test",
            main,
            true,
            "This node is on test, not mainnet. Start it without a test network option such as -signet or -regtest (or a line such as signet=1 in its bitcoin.conf), then press Retry.",
        ),
    ] {
        assert_eq!(wrong_network(chain, network, "Retry", mainnet), want);
    }
}

#[test]
fn mainnet_syncing_text_names_no_practice_chain() {
    assert!(Network::mainnet().bind_session());
    let n = connected(
        Network::mainnet(),
        "main",
        serde_json::json!({"initialblockdownload": true, "blocks": 9, "headers": 9}),
    );
    assert_eq!(
        n.state().text().unwrap(),
        "Core has all 9 known blocks and is still in initial block download. Check the newest block time and peer connections. Then press Retry."
    );
}

#[test]
fn mainnet_not_reachable_texts() {
    assert!(Network::mainnet().bind_session());
    let path = PathBuf::from("/h/.bitcoin/.cookie");
    let u1 = Reason::U1 { path: path.clone() }.text();
    assert_eq!(
        u1,
        "Refugium Wallet cannot reach Bitcoin Core: there is no cookie file at /h/.bitcoin/.cookie. If Bitcoin Core is not running, start it with -server and without a test network option such as -signet (or a line such as signet=1 in its bitcoin.conf), then press Retry. If it is running but was started without -server (the Bitcoin Core app needs -server, server=1 in its bitcoin.conf, or its option \"Enable RPC server\"), restart it with that, then press Retry. If it is running with -server on a test network, restart it without the test network option, then press Retry. If it is running with -server and keeps its files in another folder: on the Node screen, put in Cookie file the file .cookie inside Bitcoin Core's data folder (its -datadir, or the folder chosen when the Bitcoin Core app was first started: the app shows it as Datadir, under Window > Information), or the file its -rpccookiefile names, then press Connect. A Bitcoin Core started with -rpcpassword writes no cookie file, and Refugium Wallet signs in with the cookie file only in this version."
    );
    let u1a = Reason::U1a {
        path,
        error: CookieReadError {
            kind: ReadKind::Folder,
            text: "is a directory".into(),
        },
    }
    .text();
    assert!(u1a.ends_with("This is a folder: Cookie file needs the file .cookie inside Bitcoin Core's data folder (its -datadir, or the folder chosen when the Bitcoin Core app was first started: the app shows it as Datadir, under Window > Information), not in a folder below it. Put that file in Cookie file, then press Connect."), "{u1a}");
    assert_eq!(
        Reason::U2 { port: 8332 }.text(),
        "Refugium Wallet cannot reach Bitcoin Core: no node answers at 127.0.0.1:8332. Start Bitcoin Core with -server and without a test network option such as -signet (or a line such as signet=1 in its bitcoin.conf), or correct the port. Press Retry when Bitcoin Core is running."
    );
}

/// The first start of a mainnet window that finds no cookie file.
#[test]
fn mainnet_first_run_line() {
    let mut node = Node::new(Network::mainnet(), cookie_path());
    node.load_remembered(Vec::new(), &cookie_path);
    let call = node.begin_start_up(&cookie_path).unwrap();
    let out = refugium_node::checks::connect(
        &mut ScriptedCore::new(),
        call.values(),
        Network::mainnet(),
        &Fixed,
    );
    node.finish_connect(call, out);
    assert_eq!(
        node.first_run_line(),
        Some(refugium_node::node::FIRST_RUN_MAIN_LINE)
    );
}

/// The constant is the Cargo feature and nothing else.
#[test]
fn mainnet_follows_the_cargo_feature() {
    assert_eq!(refugium_node::node::MAINNET, cfg!(feature = "mainnet"));
}

#[test]
fn mainnet_start_up_checks_genesis() {
    use refugium_node::checks::connect_start_up;
    use refugium_node::fake::Event;
    use refugium_node::node::NodeValues;

    let network = Network::mainnet();
    let values = NodeValues {
        port: network.default_port(),
        cookie_file: cookie_path(),
        connect_cookie: None,
    };
    for (hash, expected) in [
        (network.genesis(), NodeState::Synced),
        (Network::signet().genesis(), NodeState::NotConnected),
    ] {
        let mut info = synced_chain_info(NOW);
        info["chain"] = "main".into();
        info.as_object_mut().unwrap().remove("signet_challenge");
        let mut core = ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, info);
        core.reply(Method::GetBlockHash, hash.into());
        assert_eq!(
            connect_start_up(&mut core, &values, network, &Fixed).state,
            expected
        );
        assert!(core.events().iter().any(|e| matches!(e,
            Event::Call { method: Method::GetBlockHash, params, .. }
            if params.as_slice() == [serde_json::json!(0)]
        )));
    }
}

#[test]
fn mainnet_ignores_a_challenge_even_when_the_node_supplies_one() {
    let n = connected(
        Network::mainnet(),
        "main",
        serde_json::json!({"signet_challenge": "512103ad"}),
    );
    assert_eq!(n.state(), &NodeState::Synced);
    assert_eq!(n.challenge_line(), None);
}
