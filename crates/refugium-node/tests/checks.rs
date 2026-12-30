//! Plan lane D23, D23-2, `checks.rs`: a Connect's checks 1 to 9, Node not
//! reachable with reasons U1 to U5, Node error, the signet challenge line
//! (UI §4.2.1). Each text is the spec's, verbatim.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use refugium_node::node::{Node, NodeState};
use refugium_node::reply::Reason;
use serde_json::json;

use support::fake_http::{Answer, FakeHttp};
use support::{FakeClock, bci, bci_with, networkinfo};

/// "Press Retry when Bitcoin Core is running." after the reason.
fn not_reachable(reason: &str) -> String {
    format!(
        "Refugium Wallet cannot reach Bitcoin Core: {reason}. Press Retry when Bitcoin Core is running."
    )
}

/// A Connect over `s` with these answers, its cookie at a fresh file.
fn connect_with_answers(name: &str, answers: Vec<Answer>) -> (FakeHttp, Node, FakeClock) {
    let s = FakeHttp::start();
    for a in answers {
        s.push(a);
    }
    let cookie = support::cookie(name, "__cookie__:aaaa");
    let clock = FakeClock::new();
    let mut n = support::node_at(s.port(), &cookie);
    support::connect(&mut n, &clock);
    (s, n, clock)
}

fn methods(s: &FakeHttp) -> Vec<String> {
    s.requests().into_iter().map(|r| r.method()).collect()
}

/// A port nothing listens on.
fn closed_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

/// U1's whole text (UI §4.2.1, D24-E15).
fn u1_text(path: &std::path::Path) -> String {
    format!(
        "Refugium Wallet cannot reach Bitcoin Core: there is no cookie file at {}. If Bitcoin Core is \
         not running on signet, start it with -signet and -server, then press Retry. If it \
         is running on signet but was started without -server (the Bitcoin Core app needs \
         -server, server=1 in its bitcoin.conf, or its option \"Enable RPC server\"), \
         restart it with that, then press Retry. If it is running on signet with -server, it \
         keeps its files in another folder: on the Node screen, put in Cookie file the file \
         signet/.cookie inside the folder it was started with (its -datadir), or the file \
         its -rpccookiefile names, then press Connect. A Bitcoin Core started with \
         -rpcpassword writes no cookie file, and Refugium Wallet signs in with the cookie file only \
         in this version.",
        path.display()
    )
}

#[test]
fn check_1_cookie_missing_u1() {
    let s = FakeHttp::start();
    support::push_synced(&s);
    let missing = support::dir("check-1").join(".cookie");
    let clock = FakeClock::new();
    let mut n = support::node_at(s.port(), &missing);
    support::connect(&mut n, &clock);
    assert!(matches!(
        n.state(),
        NodeState::NotReachable(Reason::U1 { path }) if path == &missing
    ));
    assert_eq!(n.state().text().unwrap(), u1_text(&missing));
    assert_eq!(n.state().name(), "Node not reachable");
    assert!(n.state().shows_retry());
    assert_eq!(s.count(), 0, "no request is sent");
}

#[test]
fn check_1_cookie_unreadable_u1a() {
    use refugium_node::cookie::{CookieReadError, ReadKind};
    use refugium_node::fake::ScriptedCore;
    use std::path::PathBuf;
    let head = |p: &std::path::Path, e: &str| {
        format!(
            "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file {} ({e}).",
            p.display()
        )
    };
    // A folder.
    let s = FakeHttp::start();
    support::push_synced(&s);
    let d = support::dir("check-1-folder");
    let e = std::fs::read_to_string(&d).unwrap_err().to_string();
    let clock = FakeClock::new();
    let mut n = support::node_at(s.port(), &d);
    support::connect(&mut n, &clock);
    assert!(
        matches!(n.state(), NodeState::NotReachable(Reason::U1a { path, error })
            if path == &d && error.kind == ReadKind::Folder),
        "{:?}",
        n.state()
    );
    assert_eq!(
        n.state().text().unwrap(),
        format!(
            "{} This is a folder: Cookie file needs the file .cookie in the signet folder \
             inside the folder Bitcoin Core was started with (its -datadir). Put that file in \
             Cookie file, then press Connect.",
            head(&d, &e)
        ),
        "a folder"
    );
    assert_eq!(s.count(), 0, "a folder: no request is sent");
    // A file that is not UTF-8.
    let s = FakeHttp::start();
    support::push_synced(&s);
    let bad = support::dir("check-1-bad").join(".cookie");
    std::fs::write(&bad, [0xff, 0xfe]).unwrap();
    let mut n = support::node_at(s.port(), &bad);
    support::connect(&mut n, &clock);
    assert_eq!(
        n.state().text().unwrap(),
        format!(
            "{} Put in Cookie file the cookie file Bitcoin Core wrote, then press Connect.",
            head(&bad, "stream did not contain valid UTF-8")
        ),
        "not UTF-8"
    );
    assert_eq!(s.count(), 0, "not UTF-8: no request is sent");
    // A permission refusal, through the scripted Core.
    let sc = ScriptedCore::new().synced(support::NOW);
    sc.cookie_error(CookieReadError {
        kind: ReadKind::PermissionDenied,
        text: "Permission denied (os error 13)".into(),
    });
    let p = PathBuf::from("/c/.cookie");
    let mut n = Node::new(refugium_node::node::Network::signet(), p.clone());
    let keep = p.clone();
    n.connect_with(&sc.factory(), &clock, &move || keep.clone())
        .unwrap();
    assert_eq!(
        n.state().text().unwrap(),
        format!(
            "{} Run Refugium Wallet as the user that runs Bitcoin Core, then press Retry.",
            head(&p, "Permission denied (os error 13)")
        ),
        "a permission refusal"
    );
    assert!(sc.calls().is_empty(), "a permission refusal: no request");
}

#[test]
fn check_2_not_reachable() {
    // The connection refused.
    let port = closed_port();
    let cookie = support::cookie("check-2-refused", "__cookie__:aaaa");
    let clock = FakeClock::new();
    let mut n = support::node_at(port, &cookie);
    support::connect(&mut n, &clock);
    assert_eq!(
        *n.state(),
        NodeState::NotReachable(Reason::U2 { port }),
        "refused"
    );
    assert_eq!(
        n.state().text().unwrap(),
        not_reachable(&format!(
            "no node answers at 127.0.0.1:{port}. Start Bitcoin Core with -signet and -server, or correct the port"
        ))
    );
    // A connection closed before a reply: the same, not Node error.
    let (s, n, _) = connect_with_answers("check-2-closed", vec![Answer::Close]);
    assert_eq!(
        *n.state(),
        NodeState::NotReachable(Reason::U2 { port: s.port() }),
        "closed before a reply"
    );
}

#[test]
fn check_2_http_503_shutting_down() {
    let (_, n, _) = connect_with_answers("check-2-503", vec![Answer::raw(503, "")]);
    assert_eq!(*n.state(), NodeState::NotReachable(Reason::U3));
    assert_eq!(
        n.state().text().unwrap(),
        not_reachable("Bitcoin Core is shutting down")
    );
}

#[test]
fn check_2a_starting() {
    let (s, n, _) = connect_with_answers(
        "check-2a",
        vec![Answer::rpc_error(500, -28, "Loading block index…")],
    );
    assert_eq!(
        *n.state(),
        NodeState::NotReachable(Reason::U4 {
            message: "Loading block index…".into()
        })
    );
    assert_eq!(
        n.state().text().unwrap(),
        not_reachable("Bitcoin Core is starting: Loading block index…")
    );
    // Nothing re-runs by itself.
    std::thread::sleep(Duration::from_secs(6));
    assert_eq!(s.count(), 1, "no request in the 6 seconds after the state");
}

#[test]
fn check_3_wrong_credentials() {
    let s = FakeHttp::start();
    s.push(Answer::raw(401, ""));
    let cookie = support::cookie("check-3", "__cookie__:aaaa");
    let mut n = support::node_at(s.port(), &cookie);
    support::connect(&mut n, &FakeClock::new());
    assert!(
        matches!(n.state(), NodeState::NotReachable(Reason::U5 { path, .. }) if path == &cookie)
    );
    assert_eq!(
        n.state().text().unwrap(),
        format!(
            "Bitcoin Core at 127.0.0.1:{} refused the sign-in from the cookie file {}: check that the port belongs to the node that wrote this cookie file, then press Connect.",
            s.port(),
            cookie.display()
        )
    );
}

#[test]
fn check_4_node_too_old() {
    let (_, n, _) = connect_with_answers("check-4-old", vec![Answer::result(networkinfo(250_200))]);
    assert_eq!(n.state().name(), "Node too old");
    assert_eq!(
        n.state().text().unwrap(),
        "Your node is Core 25.2. Refugium Wallet needs Core 26.0 or newer."
    );
    assert!(n.state().shows_retry());
    let (_, n, _) = connect_with_answers(
        "check-4-ok",
        vec![
            Answer::result(networkinfo(260_000)),
            Answer::result(bci()),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(*n.state(), NodeState::Synced, "260000 passes");
}

#[test]
fn check_5_wrong_network() {
    let (_, n, _) = connect_with_answers(
        "check-5",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"chain": "main"}))),
        ],
    );
    assert_eq!(n.state().name(), "Wrong network");
    assert_eq!(
        n.state().text().unwrap(),
        "This node is on main, not signet. Start it with -signet, then press Retry."
    );
}

#[test]
fn testnet4_accepts_its_exact_core_chain_only() {
    use refugium_node::node::Network;
    let connect = |version, chain| {
        let server = FakeHttp::start();
        server.push(Answer::result(networkinfo(version)));
        let challenge = (version >= 290_000).then_some("512103ad");
        server.push(Answer::result(bci_with(
            json!({"chain": chain, "signet_challenge": challenge}),
        )));
        server.push(Answer::result(json!([])));
        let mut node = Node::new(
            Network::testnet4(),
            support::cookie("testnet4", "__cookie__:aaaa"),
        );
        node.edit_port(&server.port().to_string());
        support::connect(&mut node, &FakeClock::new());
        (node, methods(&server))
    };
    let (node, calls) = connect(280_000, "testnet4");
    assert_eq!(node.state(), &NodeState::Synced);
    assert!(node.challenge_line().is_none());
    assert_eq!(
        calls,
        ["getnetworkinfo", "getblockchaininfo", "listwallets"]
    );
    // Even a Core 29+ reply carrying a challenge must not label testnet4 as signet.
    let (node, _) = connect(290_000, "testnet4");
    assert_eq!(node.state(), &NodeState::Synced);
    assert!(node.challenge_line().is_none());
    for other in ["main", "test", "signet", "regtest"] {
        let (node, calls) = connect(310_100, other);
        assert!(
            matches!(node.state(), NodeState::WrongNetwork { chain, expected }
            if chain == other && *expected == Network::testnet4())
        );
        assert_eq!(calls, ["getnetworkinfo", "getblockchaininfo"]);
    }
    let (node, calls) = connect(270_000, "testnet4");
    assert!(matches!(
        node.state(),
        NodeState::TooOld {
            minimum: 280_000,
            ..
        }
    ));
    assert_eq!(calls, ["getnetworkinfo"]);
}

#[test]
fn testnet4_node_in_signet_window_offers_its_own_window() {
    let (_, node, _) = connect_with_answers(
        "check-5-testnet4",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"chain": "testnet4"}))),
        ],
    );
    assert!(matches!(node.state(), NodeState::WrongNetwork { chain, .. } if chain == "testnet4"));
    let guidance = node.state().text().unwrap();
    assert!(guidance.contains("This window uses signet"));
    assert!(guidance.contains("open the other network from Start"));
}

#[test]
fn check_6_syncing() {
    let text = "Your node is still syncing (block 10 of 20). Press Retry when it has caught up.";
    for (case, fields) in [
        (
            "initialblockdownload true",
            json!({"initialblockdownload": true, "blocks": 10, "headers": 20}),
        ),
        (
            "headers 20 > blocks 10",
            json!({"initialblockdownload": false, "blocks": 10, "headers": 20}),
        ),
    ] {
        let (_, n, _) = connect_with_answers(
            "check-6",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci_with(fields)),
            ],
        );
        assert_eq!(n.state().name(), "Syncing", "{case}");
        assert_eq!(n.state().text().unwrap(), text, "{case}");
    }
    // initialblockdownload true alone (headers equal blocks) is Syncing too.
    let (_, n, _) = connect_with_answers(
        "check-6-ibd-only",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"initialblockdownload": true}))),
        ],
    );
    assert_eq!(n.state().name(), "Syncing");
    let explanation = n.state().text().unwrap();
    assert!(explanation.contains("initial block download"));
    assert!(explanation.contains("newest block time"));
}

#[test]
fn check_7_tip_old() {
    let clock_now = support::NOW;
    let (_, n, _) = connect_with_answers(
        "check-7-old",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"time": clock_now - 7201}))),
        ],
    );
    assert_eq!(n.state().name(), "Tip old");
    assert_eq!(
        n.state().text().unwrap(),
        "Your node's newest block is more than 2 hours old. Check its connection to peers, then press Retry."
    );
    let (_, n, _) = connect_with_answers(
        "check-7-exact",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"time": clock_now - 7200}))),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(*n.state(), NodeState::Synced, "exactly 2 hours passes");
}

#[test]
fn check_8_wallets_disabled() {
    let (_, n, _) = connect_with_answers(
        "check-8",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci()),
            Answer::rpc_error(404, -32601, "Method not found"),
        ],
    );
    assert_eq!(n.state().name(), "Wallets disabled");
    assert_eq!(
        n.state().text().unwrap(),
        "Your node runs with wallets disabled. Restart it without -disablewallet, then press Retry."
    );
}

/// UI §4.2.1 check 9's quote of mr's line, verbatim.
const MR_UNPRUNED: &str = "an unpruned node (a timestamp-0 rescan over pruned blocks fails, \
\"Rescan failed for descriptor with timestamp 0 … could be caused by pruning\", and a pruned node \
cannot see funds confirmed before its prune height)";

#[test]
fn check_9_pruned() {
    // mr_codec::export's text, compared with the spec's quote.
    let mr = mr_codec::export::rescan_prerequisites(mr_codec::network::Network::Signet);
    assert_eq!(
        mr[2].trim_start(),
        MR_UNPRUNED,
        "mr's line is the spec's quote"
    );
    let (_, n, _) = connect_with_answers(
        "check-9",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"pruned": true}))),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(n.state().name(), "Pruned");
    assert_eq!(
        n.state().text().unwrap(),
        format!("{MR_UNPRUNED}\nRefugium Wallet needs an unpruned node.")
    );
}

#[test]
fn checks_stop_at_first_failure() {
    let (s, n, _) = connect_with_answers(
        "checks-stop",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(
                json!({"chain": "main", "time": support::NOW - 9000}),
            )),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(n.state().name(), "Wrong network", "check 5's state only");
    assert_eq!(methods(&s), ["getnetworkinfo", "getblockchaininfo"]);
}

#[test]
fn check_node_error_at_connect() {
    // A body that is not a JSON-RPC reply (HTTP 500, text).
    let (s, n, _) = connect_with_answers("node-error-http", vec![Answer::raw(500, "oops")]);
    let prefix = format!(
        "The node at 127.0.0.1:{} answered with an error: ",
        s.port()
    );
    assert_eq!(n.state().name(), "Node error");
    let t = n.state().text().unwrap();
    assert!(t.starts_with(&prefix), "{t}");
    assert!(t.contains("500"), "{t}");
    assert!(n.state().shows_retry());
    // An RPC error the table does not name.
    let (s, n, _) = connect_with_answers(
        "node-error-rpc",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::rpc_error(500, -1, "unexpected failure"),
        ],
    );
    let prefix = format!(
        "The node at 127.0.0.1:{} answered with an error: ",
        s.port()
    );
    assert_eq!(n.state().name(), "Node error");
    let t = n.state().text().unwrap();
    assert!(t.starts_with(&prefix), "{t}");
    assert!(t.contains("-1") && t.contains("unexpected failure"), "{t}");
}

#[test]
fn synced_means_checks_1_to_9() {
    let (s, n, _) = connect_with_answers(
        "synced",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci()),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(*n.state(), NodeState::Synced);
    assert_eq!(n.state().name(), "Synced");
    assert_eq!(n.state().text(), None);
    assert!(!n.state().shows_retry());
    assert_eq!(
        methods(&s),
        ["getnetworkinfo", "getblockchaininfo", "listwallets"]
    );
    // One check failing is never Synced (checks 8 and 9 here; the others above).
    let (_, n, _) = connect_with_answers(
        "synced-not-8",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci()),
            Answer::rpc_error(404, -32601, "Method not found"),
        ],
    );
    assert_ne!(*n.state(), NodeState::Synced);
    let (_, n, _) = connect_with_answers(
        "synced-not-9",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"pruned": true}))),
            Answer::result(json!([])),
        ],
    );
    assert_ne!(*n.state(), NodeState::Synced);
}

#[test]
fn signet_challenge_shown_not_compared() {
    let (s, n, _) = connect_with_answers(
        "challenge-29",
        vec![
            Answer::result(networkinfo(290_000)),
            Answer::result(bci()),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(n.challenge_line(), Some("Signet challenge: 512103ad"));
    assert_eq!(
        methods(&s),
        ["getnetworkinfo", "getblockchaininfo", "listwallets"]
    );
    let mut old = bci();
    old.as_object_mut().unwrap().remove("signet_challenge");
    let (s, n, _) = connect_with_answers(
        "challenge-28",
        vec![
            Answer::result(networkinfo(280_400)),
            Answer::result(old),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(
        n.challenge_line(),
        Some("Signet challenge: not shown for Core before 29.0")
    );
    assert_eq!(
        methods(&s),
        ["getnetworkinfo", "getblockchaininfo", "listwallets"],
        "no getblocktemplate"
    );
    // Never compared: another challenge still gives Synced.
    let (_, n, _) = connect_with_answers(
        "challenge-other",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"signet_challenge": "5121ffff"}))),
            Answer::result(json!([])),
        ],
    );
    assert_eq!(*n.state(), NodeState::Synced);
    assert_eq!(n.challenge_line(), Some("Signet challenge: 5121ffff"));
    // A Connect that did not pass check 5 shows no line (FOLLOWUPS
    // ui-spec-d24-r2-node-restore N-1: blank).
    let (_, n, _) = connect_with_answers(
        "challenge-not-5",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::result(bci_with(json!({"chain": "main"}))),
        ],
    );
    assert_eq!(n.challenge_line(), None);
}

/// One Connect giving each state but Synced, named.
fn every_failed_state() -> Vec<(&'static str, FakeHttp, Node, std::path::PathBuf)> {
    let cases: Vec<(&str, Vec<Answer>)> = vec![
        ("U2 closed", vec![Answer::Close]),
        ("U3", vec![Answer::raw(503, "")]),
        (
            "U4",
            vec![Answer::rpc_error(500, -28, "Loading block index…")],
        ),
        ("U5", vec![Answer::raw(401, "")]),
        ("check 4", vec![Answer::result(networkinfo(250_200))]),
        (
            "check 5",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci_with(json!({"chain": "main"}))),
            ],
        ),
        (
            "check 6",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci_with(json!({"initialblockdownload": true}))),
            ],
        ),
        (
            "check 7",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci_with(json!({"time": support::NOW - 7201}))),
            ],
        ),
        (
            "check 8",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci()),
                Answer::rpc_error(404, -32601, "Method not found"),
            ],
        ),
        (
            "check 9",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci_with(json!({"pruned": true}))),
                Answer::result(json!([])),
            ],
        ),
        ("Node error", vec![Answer::raw(500, "oops")]),
    ];
    let mut out = Vec::new();
    for (name, answers) in cases {
        let s = FakeHttp::start();
        for a in answers {
            s.push(a);
        }
        let cookie = support::cookie(
            &format!("rerun-{}", name.replace(' ', "-")),
            "__cookie__:aaaa",
        );
        out.push((name, s, support::node_at(0, &cookie), cookie));
    }
    out
}

#[test]
fn checks_no_rerun_by_themselves() {
    let clock = FakeClock::new();
    let mut cases = every_failed_state();
    for (_, s, n, _) in &mut cases {
        n.edit_port(&s.port().to_string());
        support::connect(n, &clock);
    }
    // U1: no cookie file; U2: the connection refused.
    let u1_server = FakeHttp::start();
    let missing = support::dir("rerun-u1").join(".cookie");
    let mut u1 = support::node_at(u1_server.port(), &missing);
    support::connect(&mut u1, &clock);
    let refused = closed_port();
    let refused_cookie = support::cookie("rerun-u2", "__cookie__:aaaa");
    let mut u2 = support::node_at(refused, &refused_cookie);
    support::connect(&mut u2, &clock);
    assert!(matches!(
        u1.state(),
        NodeState::NotReachable(Reason::U1 { .. })
    ));
    assert!(matches!(
        u2.state(),
        NodeState::NotReachable(Reason::U2 { .. })
    ));

    let states: Vec<NodeState> = cases.iter().map(|(_, _, n, _)| n.state().clone()).collect();
    for ((name, _, n, _), st) in cases.iter().zip(&states) {
        assert_ne!(*st, NodeState::Synced, "{name}");
        assert!(n.state().shows_retry(), "{name}: Retry");
    }
    let counts: Vec<usize> = cases.iter().map(|(_, s, _, _)| s.count()).collect();
    // The fake clock advanced by 11 minutes changes nothing; no request reaches
    // any server in the 6 seconds after the state.
    clock.advance(11 * 60);
    std::thread::sleep(Duration::from_secs(6));
    for (((name, s, n, _), before), st) in cases.iter().zip(&counts).zip(&states) {
        assert_eq!(
            s.count(),
            *before,
            "{name}: a request in the 6 seconds after the state"
        );
        assert_eq!(n.state(), st, "{name}: the state changed by itself");
    }
    assert_eq!(u1_server.count(), 0, "U1");
    assert!(matches!(
        u1.state(),
        NodeState::NotReachable(Reason::U1 { .. })
    ));
    assert!(matches!(
        u2.state(),
        NodeState::NotReachable(Reason::U2 { .. })
    ));

    // "Retry" runs one Connect with the Node screen's values.
    let clock = FakeClock::new();
    for (name, s, n, _) in &mut cases {
        let before = s.count();
        support::push_synced(s);
        support::connect(n, &clock);
        assert_eq!(*n.state(), NodeState::Synced, "{name}: Retry");
        assert_eq!(s.count(), before + 3, "{name}: one Connect");
    }
    std::fs::write(&missing, "__cookie__:aaaa").unwrap();
    support::push_synced(&u1_server);
    support::connect(&mut u1, &clock);
    assert_eq!(*u1.state(), NodeState::Synced, "U1: Retry");
    let s = FakeHttp::start();
    support::push_synced(&s);
    u2.edit_port(&s.port().to_string());
    support::connect(&mut u2, &clock);
    assert_eq!(
        *u2.state(),
        NodeState::Synced,
        "U2: Retry with the edited port"
    );
    assert_eq!(s.count(), 3);
}

/// Added row (STOP 1, `design/agent-reports/gui-d23-2-stops-decided.md`,
/// PROVISIONAL): Port is accepted when its text, spaces removed at both ends,
/// is digits only and from 1 to 65535 (§12.3 Fee rate's form); otherwise
/// "Port: from 1 to 65535.", Connect refused, no call, the state unchanged.
#[test]
fn stop_1_port_accepts_1_to_65535() {
    use refugium_node::node::{PORT_REFUSAL, Refusal};
    assert_eq!(PORT_REFUSAL, "Port: from 1 to 65535.");
    let cookie = support::cookie("stop-1", "__cookie__:aaaa");
    let mut n = support::node_at(38332, &cookie);
    for (text, port) in [
        ("38332", 38332),
        ("1", 1),
        ("65535", 65535),
        ("  18443 ", 18443),
        ("038332", 38332),
    ] {
        n.edit_port(text);
        assert_eq!(n.port(), Some(port), "{text:?} is accepted");
        assert_eq!(n.port_refusal(), None, "{text:?}: no text");
        assert!(n.can_connect(), "{text:?}: Connect enabled");
    }
    for text in [
        "",
        "   ",
        "abc",
        "0",
        "00",
        "65536",
        "70000",
        " 38332x",
        "+38332",
        "-1",
        "383 32",
        "38332.0",
        "٣٨٣٣٢",
    ] {
        n.edit_port(text);
        assert_eq!(n.port(), None, "{text:?} is not accepted");
        assert_eq!(n.port_refusal(), Some(PORT_REFUSAL), "{text:?}: the text");
        assert!(!n.can_connect(), "{text:?}: Connect disabled");
        let before = n.state().clone();
        let r = n.begin_connect(&|| cookie.clone());
        assert_eq!(r.err(), Some(Refusal::PortInvalid), "{text:?}: refused");
        assert_eq!(*n.state(), before, "{text:?}: the state does not change");
        assert_eq!(n.running(), None, "{text:?}: no job runs");
    }
}

/// Added row (STOP 2, BOUND): at a Connect, no reply, or an HTTP 503 whose
/// body is not a JSON-RPC reply, on a call after `getnetworkinfo` fails check
/// 2 (U2 or U3), not Node error.
#[test]
fn stop_2_later_call_no_reply_is_check_2() {
    let ok_bci = || Answer::result(bci());
    let cases: Vec<(&str, Vec<Answer>, bool)> = vec![
        ("getblockchaininfo closed", vec![Answer::Close], false),
        ("getblockchaininfo 503", vec![Answer::raw(503, "")], true),
        ("listwallets closed", vec![ok_bci(), Answer::Close], false),
        (
            "listwallets 503",
            vec![ok_bci(), Answer::raw(503, "")],
            true,
        ),
    ];
    for (case, rest, is_503) in cases {
        let mut answers = vec![Answer::result(networkinfo(310_100))];
        answers.extend(rest);
        let (s, n, _) =
            connect_with_answers(&format!("stop-2-{}", case.replace(' ', "-")), answers);
        let want = if is_503 {
            NodeState::NotReachable(Reason::U3)
        } else {
            NodeState::NotReachable(Reason::U2 { port: s.port() })
        };
        assert_eq!(*n.state(), want, "{case}");
        assert_eq!(n.state().name(), "Node not reachable", "{case}");
        assert!(n.state().shows_retry(), "{case}");
    }
}

/// Added row (STOP 3a, PROVISIONAL): Node error writes the HTTP status as
/// `HTTP <status>` and an RPC error as its code, a space, its message.
#[test]
fn stop_3_node_error_detail_form() {
    let (s, n, _) = connect_with_answers("stop-3-http", vec![Answer::raw(500, "oops")]);
    assert_eq!(
        n.state().text().unwrap(),
        format!(
            "The node at 127.0.0.1:{} answered with an error: HTTP 500.",
            s.port()
        )
    );
    let (s, n, _) = connect_with_answers(
        "stop-3-rpc",
        vec![
            Answer::result(networkinfo(310_100)),
            Answer::rpc_error(500, -1, "unexpected failure"),
        ],
    );
    assert_eq!(
        n.state().text().unwrap(),
        format!(
            "The node at 127.0.0.1:{} answered with an error: -1 unexpected failure.",
            s.port()
        )
    );
}

/// Added row (STOP 3c, PROVISIONAL): a JSON-RPC reply with a null `error`
/// whose result lacks a field a check reads (or has another JSON type) is a
/// body that is not a JSON-RPC reply at HTTP 200: Node error.
#[test]
fn stop_3_result_missing_field_is_http_200() {
    let cases: Vec<(&str, Vec<Answer>)> = vec![
        (
            "no version",
            vec![Answer::result(json!({"subversion": "/Satoshi/"}))],
        ),
        (
            "version a string",
            vec![Answer::result(json!({"version": "310100"}))],
        ),
        (
            "no pruned",
            vec![Answer::result(networkinfo(310_100)), {
                let mut v = bci();
                v.as_object_mut().unwrap().remove("pruned");
                Answer::result(v)
            }],
        ),
        (
            "blocks a string",
            vec![
                Answer::result(networkinfo(310_100)),
                Answer::result(bci_with(json!({"blocks": "324700"}))),
            ],
        ),
    ];
    for (case, answers) in cases {
        let (s, n, _) =
            connect_with_answers(&format!("stop-3c-{}", case.replace(' ', "-")), answers);
        assert_eq!(n.state().name(), "Node error", "{case}");
        assert_eq!(
            n.state().text().unwrap(),
            format!(
                "The node at 127.0.0.1:{} answered with an error: HTTP 200.",
                s.port()
            ),
            "{case}"
        );
    }
}

/// A Connect on `network` over a fake Core of `version` on `chain`, no challenge field.
fn connect_pre_29(network: refugium_node::node::Network, version: u64, chain: &str) -> Node {
    let server = FakeHttp::start();
    server.push(Answer::result(networkinfo(version)));
    let mut bci = bci_with(json!({"chain": chain}));
    bci.as_object_mut().unwrap().remove("signet_challenge");
    server.push(Answer::result(bci));
    server.push(Answer::result(json!([])));
    let mut node = Node::new(network, support::cookie(chain, "__cookie__:aaaa"));
    node.edit_port(&server.port().to_string());
    support::connect(&mut node, &FakeClock::new());
    node
}

#[test]
fn pre_29_testnet4_shows_no_challenge_line() {
    let node = connect_pre_29(
        refugium_node::node::Network::testnet4(),
        280_000,
        "testnet4",
    );
    assert_eq!(node.state(), &NodeState::Synced);
    assert_eq!(node.challenge_line(), None);
}

// The regtest CI lane enables test-regtest. A default run omits this row.
#[cfg(feature = "test-regtest")]
#[test]
fn pre_29_regtest_shows_challenge_not_shown_line() {
    let node = connect_pre_29(refugium_node::node::Network::regtest(), 260_000, "regtest");
    assert_eq!(
        node.state(),
        &NodeState::Synced,
        "{:?}",
        node.state().text()
    );
    assert_eq!(
        node.challenge_line(),
        Some(refugium_node::checks::CHALLENGE_NOT_SHOWN)
    );
}
