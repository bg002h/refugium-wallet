//! Plan lane D23, D23-2, `jobs.rs`: "One Core job at a time", "Which values a
//! job uses", "Node states", the session tip and "No background watching"
//! (UI §4.2.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::job::{JobEnd, JobKind, JobLock, JobRun};
use refugium_node::node::{Network, Node, NodeState, Refusal, Tip};
use refugium_node::reply::{Reason, Reply};
use serde_json::json;

use support::fake_http::Answer;
use support::{BALANCE, FakeClock, bci, bci_with, job, synced};

/// The jobs table's lines, verbatim.
const LINES: [(JobKind, &str); 7] = [
    (
        JobKind::Connect,
        "Refugium Wallet is connecting to Bitcoin Core.",
    ),
    (
        JobKind::Check,
        "mr is checking this Refugium. Restore's Refugium plate, key plates and seat checks can change when it ends.",
    ),
    (
        JobKind::Run,
        "Bitcoin Core is setting up this Refugium's wallet. Restore's Refugium plate, key plates and seat checks can change when it ends.",
    ),
    (JobKind::Mint, "Refugium Wallet is minting the Refugium."),
    (
        JobKind::BalanceRead,
        "Refugium Wallet is reading this Refugium's amounts from Bitcoin Core.",
    ),
    (
        JobKind::ReceiveRead,
        "Refugium Wallet is finding an unused address.",
    ),
    (JobKind::Build, "Refugium Wallet is building the PSBT."),
];

#[test]
fn one_core_job_at_a_time() {
    let mut cases = 0;
    for (running, line) in LINES {
        let mut lock = JobLock::default();
        let token = lock.take(running).unwrap();
        assert_eq!(lock.running(), Some(running));
        for (asked, _) in LINES {
            let busy = lock.take(asked).unwrap_err();
            assert_eq!(busy.line, line, "{asked:?} while {running:?} runs");
            assert_eq!(busy.running, running, "{asked:?} while {running:?} runs");
            cases += 1;
        }
        lock.release(token);
        assert_eq!(lock.running(), None);
        let again = lock.take(running).unwrap();
        lock.release(again);
    }
    assert_eq!(cases, 49);
    // On the Node: a Connect cannot take over a running job, nor a job a Connect.
    let sc = ScriptedCore::new().synced(support::NOW);
    let mut n = Node::new(Network::signet(), PathBuf::from("c"));
    n.connect_with(&sc.factory(), &FakeClock::new(), &|| PathBuf::from("c"))
        .unwrap();
    let t = n.begin_job(JobKind::Run).unwrap();
    assert!(matches!(
        n.begin_connect(&|| PathBuf::from("c")),
        Err(Refusal::Busy { line, .. }) if line == LINES[2].1
    ));
    assert_eq!(n.job_line(), Some(LINES[2].1));
    n.finish_job(t, JobEnd::default());
    let c = n.begin_connect(&|| PathBuf::from("c")).unwrap();
    assert!(matches!(
        n.begin_job(JobKind::BalanceRead),
        Err(Refusal::Busy { .. })
    ));
    assert_eq!(n.job_line(), Some(LINES[0].1));
    drop(c);
}

#[test]
fn job_ends_at_its_last_call_or_its_row() {
    // Its last call returned.
    let mut h = synced("ends-last");
    let ran = job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![
            Answer::result(bci()),
            Answer::result(json!({"walletname": "w"})),
            Answer::result(json!([])),
            Answer::result(json!({})),
        ],
    );
    assert!(ran.results.iter().all(|r| r.is_ok()));
    assert_eq!(ran.ended(), None);
    assert_eq!(h.node.running(), None, "the lock is free");
    // A row ends it: no request of it reaches the server after that.
    let cases: Vec<(&str, JobKind, Vec<Method>, Vec<Answer>)> = vec![
        (
            "R1",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
            vec![Answer::result(bci()), Answer::raw(401, "")],
        ),
        (
            "R2",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
            vec![
                Answer::result(bci()),
                Answer::rpc_error(500, -28, "Loading wallet…"),
            ],
        ),
        (
            "R3",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
            vec![
                Answer::result(bci()),
                Answer::rpc_error(500, -18, "not loaded"),
            ],
        ),
        (
            "R4",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
            vec![Answer::result(bci()), Answer::Close],
        ),
        (
            "R8",
            JobKind::Run,
            vec![
                Method::ListWallets,
                Method::LoadWallet,
                Method::GetWalletInfo,
            ],
            vec![
                Answer::result(json!([])),
                Answer::rpc_error(500, -4, "Wallet already loading."),
            ],
        ),
        (
            "R9",
            JobKind::Build,
            vec![
                Method::GetBlockchainInfo,
                Method::WalletCreateFundedPsbt,
                Method::DecodePsbt,
            ],
            vec![
                Answer::result(bci()),
                Answer::rpc_error(500, -4, "Insufficient funds"),
            ],
        ),
        (
            "R10",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
            vec![Answer::result(bci()), Answer::rpc_error(500, -1, "failed")],
        ),
        (
            "R14",
            JobKind::BalanceRead,
            BALANCE.to_vec(),
            vec![Answer::result(bci_with(json!({"chain": "main"})))],
        ),
    ];
    for (case, kind, calls, answers) in cases {
        let mut h = synced(&format!("ends-{case}"));
        let ending = answers.len();
        let ran = job(&mut h, kind, &calls, answers);
        assert!(ran.ended().is_some(), "{case}");
        assert_eq!(ran.sent, ending, "{case}: a request after the job ended");
        assert_eq!(h.node.running(), None, "{case}: the lock is free");
        // The ending reply is repeated for every later call, none sent.
        for r in &ran.results[ending..] {
            assert_eq!(r.as_ref().err(), ran.ended(), "{case}");
        }
    }
    for (case, remove) in [("R12", true), ("R13", false)] {
        let mut h = synced(&format!("ends-{case}"));
        if remove {
            std::fs::remove_file(&h.cookie).unwrap();
        } else {
            std::fs::write(&h.cookie, "__cookie__:bbbb").unwrap();
        }
        h.server.push(Answer::result(bci()));
        let ran = job(&mut h, JobKind::BalanceRead, &BALANCE, vec![]);
        assert!(ran.ended().is_some(), "{case}");
        assert_eq!(ran.sent, 0, "{case}");
        assert_eq!(h.node.running(), None, "{case}: the lock is free");
    }
}

#[test]
fn job_values_latest_connect() {
    let p1 = PathBuf::from("/first/.cookie");
    let p2 = PathBuf::from("/second/.cookie");
    let sc = ScriptedCore::new().synced(support::NOW);
    let clock = FakeClock::new();
    let mut n = Node::new(Network::signet(), p1.clone());
    let keep = p1.clone();
    n.connect_with(&sc.factory(), &clock, &move || keep.clone())
        .unwrap();
    assert_eq!(*n.state(), NodeState::Synced);
    let connect = sc.made_jobs()[0].clone();
    assert_eq!(
        (connect.port, connect.cookie_file.clone()),
        (38332, p1.clone())
    );
    let first_cookie = n.latest_cookie().cloned().unwrap();
    assert_eq!(n.port_note(), None);
    // Edited while Synced: the state stays; the notes show under each field.
    n.edit_port("38333");
    assert_eq!(*n.state(), NodeState::Synced, "an edit leaves the state");
    assert_eq!(n.port_note(), Some("Not used until you press Connect."));
    assert_eq!(n.cookie_note(), None);
    n.edit_cookie_file(p2.to_str().unwrap());
    assert_eq!(n.cookie_note(), Some("Not used until you press Connect."));
    // A Balance read still calls 38332 with the first path's cookie.
    let v = support::values_of(&mut n, JobKind::BalanceRead);
    assert_eq!(v.port, 38332);
    assert_eq!(v.cookie_file, p1);
    assert_eq!(v.connect_cookie.as_ref(), Some(&first_cookie));
    // A field edited back to that value shows nothing.
    n.edit_port("38332");
    assert_eq!(n.port_note(), None);
    n.edit_port("38333");
    // Not in Node not reachable.
    let t = n.begin_job(JobKind::BalanceRead).unwrap();
    n.finish_job(
        t,
        JobEnd {
            reply: Some(Reply::NotReachable { reason: Reason::U7 }),
            tip: None,
        },
    );
    assert_eq!(*n.state(), NodeState::NotReachable(Reason::U7));
    assert_eq!(n.port_note(), None, "only while Synced");
    assert_eq!(n.cookie_note(), None, "only while Synced");
    // The next Connect uses 38333 and the new path.
    let sc2 = ScriptedCore::new().synced(support::NOW);
    n.connect_with(&sc2.factory(), &clock, &|| {
        PathBuf::from("/default/.cookie")
    })
    .unwrap();
    let v = &sc2.made_jobs()[0];
    assert_eq!((v.port, v.cookie_file.clone()), (38333, p2));
}

fn end_with(reply: Reply) -> JobEnd {
    JobEnd {
        reply: Some(reply),
        tip: None,
    }
}

fn synced_node() -> Node {
    let sc = ScriptedCore::new().synced(support::NOW);
    let mut n = Node::new(Network::signet(), PathBuf::from("c"));
    n.connect_with(&sc.factory(), &FakeClock::new(), &|| PathBuf::from("c"))
        .unwrap();
    assert_eq!(*n.state(), NodeState::Synced);
    n
}

#[test]
fn node_states_table() {
    // Before the first Connect has ended: Not connected, also while it runs.
    let mut n = Node::new(Network::signet(), PathBuf::from("c"));
    assert_eq!(*n.state(), NodeState::NotConnected);
    assert_eq!(n.state().name(), "Not connected");
    // N1: the start-up try is one Connect with the defaults.
    let t = n
        .begin_start_up(&|| PathBuf::from("/default/.cookie"))
        .unwrap();
    assert_eq!(t.values().port, 38332);
    assert_eq!(t.values().cookie_file, PathBuf::from("/default/.cookie"));
    assert_eq!(t.kind(), JobKind::Connect);
    assert_eq!(*n.state(), NodeState::NotConnected, "while it runs");
    // N3: it fails check 2: Node not reachable, and the Node screen opens.
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa");
    sc.fail(Method::GetNetworkInfo, Failure::NoReply);
    let mut core = (sc.factory())(t.values());
    let out = refugium_node::checks::connect(
        core.as_mut(),
        t.values(),
        Network::signet(),
        &FakeClock::new(),
    );
    let after = n.finish_connect(t, out);
    assert_eq!(
        *n.state(),
        NodeState::NotReachable(Reason::U2 { port: 38332 })
    );
    assert!(
        after.open_node_screen,
        "N3: after the start-up try the Node screen opens"
    );
    // N4 and N5 after the start-up try: the Node screen opens; after the
    // holder's Connect it is not opened again (they are on it).
    for (case, sc) in [
        (
            "N4",
            ScriptedCore::new().synced_but(
                support::NOW,
                Method::GetBlockchainInfo,
                bci_with(json!({"chain": "main"})),
            ),
        ),
        ("N5", {
            let s = ScriptedCore::new();
            s.cookie("__cookie__:aaaa");
            s.fail(Method::GetNetworkInfo, Failure::Http { status: 500 });
            s
        }),
    ] {
        let mut n = Node::new(Network::signet(), PathBuf::from("c"));
        let t = n.begin_start_up(&|| PathBuf::from("c")).unwrap();
        let mut core = (sc.factory())(t.values());
        let out = refugium_node::checks::connect(
            core.as_mut(),
            t.values(),
            Network::signet(),
            &FakeClock::new(),
        );
        assert!(n.finish_connect(t, out).open_node_screen, "{case}");
        assert!(matches!(
            n.state(),
            NodeState::WrongNetwork { .. } | NodeState::NodeError { .. }
        ));
        let t = n.begin_connect(&|| PathBuf::from("c")).unwrap();
        let mut core = (sc.factory())(t.values());
        let out = refugium_node::checks::connect(
            core.as_mut(),
            t.values(),
            Network::signet(),
            &FakeClock::new(),
        );
        assert!(
            !n.finish_connect(t, out).open_node_screen,
            "{case}: a holder's Connect"
        );
    }
    // N2: Synced, the session tip that Connect's.
    let n = synced_node();
    assert_eq!(
        n.session_tip(),
        Some(Tip {
            blocks: 324_700,
            mediantime: support::TIP_TIME - 600
        })
    );
    // N6: Synced, a Balance read, a reply of R1, R2, R3, R4, R12 or R13.
    for (row, reason) in [
        (
            "R1",
            Reason::U5 {
                port: 38332,
                path: PathBuf::from("c"),
            },
        ),
        (
            "R2",
            Reason::U4 {
                message: "Loading wallet…".into(),
            },
        ),
        ("R3", Reason::U6),
        ("R4 no reply", Reason::U2 { port: 38332 }),
        ("R4 503", Reason::U3),
        (
            "R12",
            Reason::U1 {
                path: PathBuf::from("c"),
            },
        ),
        ("R13", Reason::U7),
    ] {
        let mut n = synced_node();
        let t = n.begin_job(JobKind::BalanceRead).unwrap();
        n.finish_job(
            t,
            end_with(Reply::NotReachable {
                reason: reason.clone(),
            }),
        );
        assert_eq!(*n.state(), NodeState::NotReachable(reason), "N6 {row}");
        // N7: Connect or Retry with no job running runs a Connect.
        assert!(n.begin_connect(&|| PathBuf::from("c")).is_ok(), "N7 {row}");
    }
    // No other event changes the state.
    let others = [
        ("R6", Reply::GoOnAtItem4),
        (
            "R8",
            Reply::CoreRefused {
                method: Method::LoadWallet,
                message: "Wallet already loading.".into(),
            },
        ),
        (
            "R9",
            Reply::NotBuilt {
                message: "x".into(),
            },
        ),
        (
            "R10",
            Reply::JobError {
                method: Method::GetWalletInfo,
                text: "x".into(),
            },
        ),
        ("R11", Reply::Used),
        (
            "R14",
            Reply::TipCheckFailed {
                check: refugium_node::reply::TipCheck::Syncing,
                text: "x".into(),
            },
        ),
    ];
    for (row, reply) in others {
        let mut n = synced_node();
        let t = n.begin_job(JobKind::BalanceRead).unwrap();
        n.finish_job(t, end_with(reply));
        assert_eq!(*n.state(), NodeState::Synced, "{row} leaves Synced");
    }
    let mut n = synced_node();
    n.edit_port("1234");
    n.edit_cookie_file("/elsewhere/.cookie");
    assert_eq!(*n.state(), NodeState::Synced, "a field edit leaves Synced");
}

#[test]
fn first_tip_at_age_limit_is_the_one_the_job_keeps() {
    use std::sync::atomic::{AtomicBool, Ordering};

    struct BoundaryClock(AtomicBool);
    impl refugium_node::node::Clock for BoundaryClock {
        fn now(&self) -> u64 {
            support::TIP_TIME
                + refugium_node::checks::TIP_AGE_LIMIT_SECS
                + u64::from(self.0.swap(true, Ordering::Relaxed))
        }
    }
    let mut n = synced_node();
    let sc = ScriptedCore::new();
    sc.reply(Method::GetBlockchainInfo, bci());
    let t = n.begin_job(JobKind::ReceiveRead).unwrap();
    let mut core = (sc.factory())(t.values());
    let clock = BoundaryClock(AtomicBool::new(false));
    let mut run = JobRun::new(&t, core.as_mut(), &clock);
    run.call(None, Method::GetBlockchainInfo, vec![]).unwrap();
    assert_eq!(
        run.tip(),
        Some(Tip {
            blocks: 324_700,
            mediantime: support::TIP_TIME - 600
        })
    );
    let end = run.end();
    n.finish_job(t, end);
}

#[test]
fn session_tip_latest_job() {
    let tip = |blocks: u64| Tip {
        blocks,
        mediantime: support::TIP_TIME - 600,
    };
    let sc = ScriptedCore::new().synced_but(
        support::NOW,
        Method::GetBlockchainInfo,
        bci_with(json!({"blocks": 100, "headers": 100})),
    );
    let clock = FakeClock::new();
    let mut n = Node::new(Network::signet(), PathBuf::from("c"));
    n.connect_with(&sc.factory(), &clock, &|| PathBuf::from("c"))
        .unwrap();
    assert_eq!(n.session_tip(), Some(tip(100)), "the Connect's");
    let read_tip = |n: &mut Node, kind, blocks: u64| {
        let reply = bci_with(json!({"blocks": blocks, "headers": blocks}));
        let sc = ScriptedCore::new();
        sc.reply(Method::GetBlockchainInfo, reply);
        let t = n.begin_job(kind).unwrap();
        let mut core = (sc.factory())(t.values());
        let mut run = JobRun::new(&t, core.as_mut(), &clock);
        let r = run.call(None, Method::GetBlockchainInfo, vec![]);
        let end = run.end();
        n.finish_job(t, end);
        r.is_ok()
    };
    assert!(read_tip(&mut n, JobKind::Mint, 101));
    assert_eq!(n.session_tip(), Some(tip(101)), "the Mint's");
    assert!(read_tip(&mut n, JobKind::Check, 102));
    assert_eq!(n.session_tip(), Some(tip(102)), "the Check's");
    // Readings (FOLLOWUPS ui-spec-d24-r2-node-restore M-4): a Balance read's
    // getblockchaininfo is not "the tip" (§4.2.1: "The tip a Check, a Mint, a
    // Receive read or a Build uses"), and a read that failed check 6 did not
    // pass checks 5 to 7: neither changes the session tip.
    assert!(read_tip(&mut n, JobKind::BalanceRead, 103));
    assert_eq!(n.session_tip(), Some(tip(102)), "a Balance read's");
    assert_eq!(n.block_line().as_deref(), Some("Block 103"));
    let sc = ScriptedCore::new();
    sc.reply(
        Method::GetBlockchainInfo,
        bci_with(json!({"blocks": 104, "headers": 105})),
    );
    let t = n.begin_job(JobKind::Check).unwrap();
    let mut core = (sc.factory())(t.values());
    let mut run = JobRun::new(&t, core.as_mut(), &clock);
    assert!(run.call(None, Method::GetBlockchainInfo, vec![]).is_err());
    let end = run.end();
    n.finish_job(t, end);
    assert_eq!(n.session_tip(), Some(tip(102)), "a failed tip read's");
    // A failed read never supplies a new balance height.
    assert!(read_tip(&mut n, JobKind::ReceiveRead, 106));
    assert_eq!(n.session_tip(), Some(tip(106)), "a Receive read's");
}

#[test]
fn no_call_without_a_job() {
    let mut watched = Vec::new();
    // After a Connect gives Synced.
    watched.push(("after Synced", synced("idle-synced")));
    // After a Balance read ends.
    let mut h = synced("idle-balance");
    job(
        &mut h,
        JobKind::BalanceRead,
        &BALANCE,
        vec![
            Answer::result(bci()),
            Answer::result(json!({})),
            Answer::result(json!([])),
            Answer::result(json!({})),
        ],
    );
    watched.push(("after a Balance read", h));
    // After one ended by R1, R2, R3, R4 (N6) or by R10, R14 (Synced).
    let ends: Vec<(&str, Vec<Answer>)> = vec![
        ("R1", vec![Answer::result(bci()), Answer::raw(401, "")]),
        (
            "R2",
            vec![
                Answer::result(bci()),
                Answer::rpc_error(500, -28, "Loading wallet…"),
            ],
        ),
        (
            "R3",
            vec![
                Answer::result(bci()),
                Answer::rpc_error(500, -18, "not loaded"),
            ],
        ),
        ("R4", vec![Answer::result(bci()), Answer::Close]),
        (
            "R10",
            vec![Answer::result(bci()), Answer::rpc_error(500, -1, "failed")],
        ),
        (
            "R14",
            vec![Answer::result(bci_with(json!({"chain": "main"})))],
        ),
    ];
    for (row, answers) in ends {
        let mut h = synced(&format!("idle-{row}"));
        job(&mut h, JobKind::BalanceRead, &BALANCE, answers);
        watched.push((row, h));
    }
    for (row, remove) in [("R12", true), ("R13", false)] {
        let mut h = synced(&format!("idle-{row}"));
        if remove {
            std::fs::remove_file(&h.cookie).unwrap();
        } else {
            std::fs::write(&h.cookie, "__cookie__:bbbb").unwrap();
        }
        job(&mut h, JobKind::BalanceRead, &BALANCE, vec![]);
        // A Connect restarted by itself would read the cookie and send.
        std::fs::write(&h.cookie, "__cookie__:cccc").unwrap();
        support::push_synced(&h.server);
        watched.push((row, h));
    }
    let counts: Vec<usize> = watched.iter().map(|(_, h)| h.server.count()).collect();
    let states: Vec<NodeState> = watched
        .iter()
        .map(|(_, h)| h.node.state().clone())
        .collect();
    for (_, h) in &watched {
        h.clock.advance(11 * 60);
    }
    std::thread::sleep(Duration::from_secs(6));
    for (((row, h), before), st) in watched.iter().zip(&counts).zip(&states) {
        assert_eq!(
            h.server.count(),
            *before,
            "{row}: a request with no job running"
        );
        assert_eq!(h.node.state(), st, "{row}: the state changed by itself");
        assert_eq!(h.node.running(), None, "{row}");
    }
}

/// Files under `dir`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Whether `word` occurs in `text` as a whole word.
fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back().is_none_or(|c| !ident(c));
        let after = text[i + word.len()..]
            .chars()
            .next()
            .is_none_or(|c| !ident(c));
        before && after
    })
}

#[test]
fn no_timer_in_node_or_models() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    rust_files(&root.join("crates/refugium-node/src"), &mut files);
    rust_files(&root.join("crates/refugium-view/src"), &mut files);
    // SP-2.2 (I-4): the words crate is scanned too.
    rust_files(&root.join("crates/refugium-words/src"), &mut files);
    // SP-2.3 (I-4): the bridge crate is scanned too.
    rust_files(&root.join("crates/refugium-bridge/src"), &mut files);
    assert!(files.len() > 10, "the scan found the sources: {files:?}");
    // The row's four patterns, and the wider list of FOLLOWUPS
    // gui-plan-d24-r1 tests N-1 and gui-plan-d24-r2 tests M-4.
    let patterns = [
        "thread::sleep",
        "recv_timeout",
        "slint::Timer",
        "Timer::",
        "TimerMode",
        "sleep(",
        "park_timeout",
        "wait_timeout",
        "recv_deadline",
    ];
    let mut hits = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        for p in patterns {
            if text.contains(p) {
                hits.push(format!("{}: {p}", f.display()));
            }
        }
        if has_word(&text, "Timer") {
            hits.push(format!("{}: Timer", f.display()));
        }
    }
    assert!(
        hits.is_empty(),
        "a timer in refugium-node, refugium-view, refugium-words or refugium-bridge: {hits:?}"
    );
}

/// §12.1 item 7's cookie check: U1a, U1 and U7 by name.
#[test]
fn job_check_cookie_u1a() {
    use refugium_node::cookie::{CookieReadError, ReadKind};
    let unreadable = Failure::CookieUnreadable(CookieReadError {
        kind: ReadKind::Folder,
        text: "Is a directory (os error 21)".into(),
    });
    for (case, f, want) in [
        (
            "U1a",
            unreadable.clone(),
            Reason::U1a {
                path: PathBuf::from("c"),
                error: CookieReadError {
                    kind: ReadKind::Folder,
                    text: "Is a directory (os error 21)".into(),
                },
            },
        ),
        (
            "U1",
            Failure::CookieMissing,
            Reason::U1 {
                path: PathBuf::from("c"),
            },
        ),
        ("U7", Failure::CookieChanged, Reason::U7),
    ] {
        let mut n = synced_node();
        let sc = ScriptedCore::new();
        sc.cookie_check(Err(f));
        let clock = FakeClock::new();
        let t = n.begin_job(JobKind::Check).unwrap();
        let mut core = sc.clone();
        let mut run = JobRun::new(&t, &mut core, &clock);
        let r = run.check_cookie().unwrap_err();
        assert_eq!(
            r,
            Reply::NotReachable {
                reason: want.clone()
            },
            "{case}"
        );
        let end = run.end();
        assert_eq!(end.reply, Some(r), "{case}: the job has ended");
        n.finish_job(t, end);
        assert_eq!(*n.state(), NodeState::NotReachable(want), "{case}");
    }
}

/// The Connected line (UI §4.2.1 "Connected", D24-E16).
#[test]
fn connected_line_text() {
    let synced_at = |version: u64, blocks: u64| {
        let sc = ScriptedCore::new();
        sc.cookie("__cookie__:aaaa");
        sc.reply(Method::GetNetworkInfo, json!({ "version": version }));
        let mut info = refugium_node::fake::synced_chain_info(support::NOW);
        info["blocks"] = json!(blocks);
        info["headers"] = json!(blocks);
        sc.reply(Method::GetBlockchainInfo, info);
        sc.reply(Method::ListWallets, json!([]));
        let mut n = Node::new(Network::signet(), PathBuf::from("c"));
        n.connect_with(&sc.factory(), &FakeClock::new(), &|| PathBuf::from("c"))
            .unwrap();
        assert_eq!(*n.state(), NodeState::Synced);
        n
    };
    let mut n = synced_at(310_100, 327_410);
    let line = "Connected to Bitcoin Core 31.1 on signet, synced to block 327,410.";
    assert_eq!(n.connected_line().as_deref(), Some(line));
    // A Mint job reads tip 327,411: the session tip moves, the line does not.
    let t = n.begin_job(JobKind::Mint).unwrap();
    n.finish_job(
        t,
        JobEnd {
            reply: None,
            tip: Some(Tip {
                blocks: 327_411,
                mediantime: 0,
            }),
        },
    );
    assert_eq!(n.session_tip().unwrap().blocks, 327_411);
    assert_eq!(
        n.connected_line().as_deref(),
        Some(line),
        "the latest Connect's tip"
    );
    assert_eq!(
        synced_at(260_000, 999).connected_line().as_deref(),
        Some("Connected to Bitcoin Core 26.0 on signet, synced to block 999.")
    );
    assert_eq!(
        synced_at(290_100, 1_234_567).connected_line().as_deref(),
        Some("Connected to Bitcoin Core 29.1 on signet, synced to block 1,234,567.")
    );
    // Not connected, and Node not reachable.
    let mut n = Node::new(Network::signet(), PathBuf::from("c"));
    assert_eq!(n.connected_line(), None, "Not connected");
    n.connect_with(&ScriptedCore::new().factory(), &FakeClock::new(), &|| {
        PathBuf::from("c")
    })
    .unwrap();
    assert!(matches!(n.state(), NodeState::NotReachable(_)));
    assert_eq!(n.connected_line(), None, "Node not reachable");
}
