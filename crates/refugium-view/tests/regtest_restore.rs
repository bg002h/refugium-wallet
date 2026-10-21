//! Plan lane D23, D23-5, `regtest_restore.rs` (PMD-1): Restore steps 5 and 6
//! on a real Bitcoin Core, on regtest, with the real `api::verify` and
//! `api::export` on `Network::Regtest`. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>`, which sets `RW_BITCOIN_BIN`,
//! `RW_REQUIRE_BITCOIND=1` and `RW_CORE_VERSION`. Each node has its own
//! datadir and free ports (FOLLOWUPS gui-plan-d23-r2 build M-1). The rows
//! whose outcome depends on a race hold the window open with a Core wrapper
//! that acts between the run's calls, with a bounded number of attempts
//! (FOLLOWUPS gui-plan-d23-r1 tests M-8). The harness is in
//! `regtest_support` (shared with D23-6's `regtest_balance.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod regtest_support;
mod watch_support;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use refugium_node::core::{Method, Value};
use refugium_node::node::NodeState;
use refugium_node::reply::Reason;
use refugium_view::restore::{Step5State, Step6State};
use regtest_support::*;
use watch_support::N;
// ---- the rows ----------------------------------------------------------------------

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_fresh_watching() {
    let Some(r) = Regtest::start("fresh") else {
        return;
    };
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    assert_eq!(
        s.state(),
        Step6State::WalletFile,
        "a fresh node: the wallet-file screen"
    );
    s.run(|m, n| m.begin_create_the_wallet(n));
    assert_eq!(
        s.state(),
        Step6State::Watching,
        "{:?}",
        s.m.step6(&s.node, Duration::ZERO).lines
    );
    let methods = s.methods();
    assert!(methods.contains(&Method::CreateWallet));
    assert!(methods.contains(&Method::ImportDescriptors));
    let kept = s.m.kept(&s.node).unwrap();
    let held = r.descs(N);
    for d in &kept.descriptors {
        assert!(
            held.contains(&d.descriptor),
            "listdescriptors lacks {}",
            d.descriptor
        );
    }
    assert!(s.m.scanned(&s.node));
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_second_session_offers() {
    let Some(r) = Regtest::start("second") else {
        return;
    };
    let _first = first_session(&r);
    // No earlier end to find: debug.log moved away (Core keeps writing to
    // the moved file) and the new session's scan record is empty (STOP 1
    // ruled; regtest_rescan_ruling_earlier_session_sources has the rest).
    move_debug_log(&r);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    assert_eq!(s.state(), Step6State::Watching);
    let log = s.log.lock().unwrap().clone();
    assert!(
        !log.iter().any(|(m, _)| *m == Method::ImportDescriptors),
        "nothing missing: {log:?}"
    );
    // Rescan ruling 2026-10-21: item 5a offers; nothing rescans by itself.
    assert!(
        !log.iter().any(|(m, _)| *m == Method::RescanBlockchain),
        "no rescan by itself: {log:?}"
    );
    assert_eq!(
        s.m.step6(&s.node, Duration::ZERO).lines,
        [refugium_view::restore::OFFER_TEXT],
        "the offer"
    );
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_loading_and_loaded() {
    let Some(r) = Regtest::start("loading") else {
        return;
    };
    drop(first_session(&r));
    // An unloaded N: loadwallet.
    r.cli(&["unloadwallet", N]);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    assert!(s.methods().contains(&Method::LoadWallet));
    assert_eq!(s.state(), Step6State::Watching);

    // A second loadwallet while the first runs: -4 "Wallet already loading."
    // (row R8: Core refused). The first is started by the test just before
    // the run's own loadwallet; at most 5 attempts, each a new session.
    for attempt in 0..5u64 {
        r.cli(&["unloadwallet", N]);
        let mut t = Session::new(&r);
        t.check();
        let bg: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
        let (bg2, r2) = (bg.clone(), r.clone());
        *t.before.lock().unwrap() = Some(Arc::new(move |m| {
            if m == Method::LoadWallet {
                let r3 = r2.clone();
                *bg2.lock().unwrap() = Some(std::thread::spawn(move || {
                    let _ = r3.try_cli(&["loadwallet", N]);
                }));
                std::thread::sleep(Duration::from_millis(50 + 50 * attempt));
            }
        }));
        t.watch();
        *t.before.lock().unwrap() = None;
        if let Some(h) = bg.lock().unwrap().take() {
            h.join().unwrap();
        }
        let s6 = t.m.step6(&t.node, Duration::ZERO);
        if s6.state != Step6State::CoreRefused {
            eprintln!("attempt {attempt}: {:?} {:?}", s6.state, s6.lines);
            continue;
        }
        assert_eq!(
            s6.lines,
            ["Bitcoin Core refused loadwallet: Wallet already loading."]
        );
        // After the first ends: -35 (row R6). The test loads N again just
        // before Retry's own loadwallet (N was not listed at its item 2):
        // the run goes on at item 4.
        r.cli(&["unloadwallet", N]);
        t.log.lock().unwrap().clear();
        let r4 = r.clone();
        *t.before.lock().unwrap() = Some(Arc::new(move |m| {
            if m == Method::LoadWallet {
                r4.cli(&["loadwallet", N]);
            }
        }));
        t.run(|m, n| m.begin_again(n));
        *t.before.lock().unwrap() = None;
        let methods = t.methods();
        let at = methods
            .iter()
            .position(|m| *m == Method::LoadWallet)
            .unwrap();
        assert_eq!(
            methods[at + 1],
            Method::GetWalletInfo,
            "-35: item 4 next: {methods:?}"
        );
        assert_eq!(t.state(), Step6State::Watching);
        return;
    }
    panic!("no attempt met the first loadwallet in progress");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_scanning_ends_run() {
    let Some(r) = Regtest::start("scanning") else {
        return;
    };
    drop(first_session(&r));
    // A chain long enough that a rescan of N lasts past the run's item 5;
    // at most 4 attempts, each with twice the blocks.
    let mut blocks = 2_000;
    for attempt in 0..4 {
        r.mine(blocks);
        let mut s = Session::new(&r);
        s.check();
        let r2 = r.clone();
        let scan = std::thread::spawn(move || {
            let _ = r2.try_cli(&[&format!("-rpcwallet={N}"), "rescanblockchain"]);
        });
        let until = Instant::now() + Duration::from_secs(10);
        while !r.scanning(N) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        s.watch();
        let s6 = s.m.step6(&s.node, Duration::ZERO);
        scan.join().unwrap();
        if s6.state != Step6State::Scanning {
            eprintln!("attempt {attempt}: the scan ended first ({:?})", s6.state);
            blocks *= 2;
            continue;
        }
        assert_eq!(s6.lines.len(), 1);
        assert!(s6.lines[0].starts_with(
            "Bitcoin Core is already scanning the chain for this setup's wallet (not started by this run): "
        ));
        // After the scan ends, "Check again": Watching with no rescan by
        // itself; that whole-chain scan ended moments ago and debug.log
        // shows it, so no offer either (item 5b; STOP 1 ruled).
        s.log.lock().unwrap().clear();
        s.run(|m, n| m.begin_again(n));
        assert!(
            !s.methods().contains(&Method::RescanBlockchain),
            "no rescan"
        );
        assert_eq!(s.state(), Step6State::Watching);
        assert!(
            s.m.step6(&s.node, Duration::ZERO).lines.is_empty(),
            "no offer: debug.log shows the scan's end"
        );
        return;
    }
    panic!("no attempt held the scan past item 5");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restart_during_import() {
    let Some(r) = Regtest::start("restart") else {
        return;
    };
    r.mine(2_000);
    let mut s = Session::new(&r);
    s.check();
    // Core is stopped during the import: a thread stops it once N reports a
    // scan or the import call has returned; the run gets the import's reply
    // (or none) only after Core has stopped and its cookie is gone.
    let ctl = r.clone();
    let returned = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stopper: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
    let (c1, ret1, st1) = (ctl.clone(), returned.clone(), stopper.clone());
    *s.before.lock().unwrap() = Some(Arc::new(move |m| {
        if m == Method::ImportDescriptors && st1.lock().unwrap().is_none() {
            let (c, ret) = (c1.clone(), ret1.clone());
            *st1.lock().unwrap() = Some(std::thread::spawn(move || {
                let until = Instant::now() + Duration::from_secs(60);
                while !c.scanning(N)
                    && !ret.load(std::sync::atomic::Ordering::SeqCst)
                    && Instant::now() < until
                {
                    std::thread::sleep(Duration::from_millis(5));
                }
                c.stop();
            }));
        }
    }));
    let (ret2, st2) = (returned.clone(), stopper.clone());
    *s.after.lock().unwrap() = Some(Arc::new(move |m| {
        if m == Method::ImportDescriptors {
            ret2.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(h) = st2.lock().unwrap().take() {
                h.join().unwrap();
            }
        }
    }));
    s.watch();
    if s.state() == Step6State::WalletFile {
        s.run(|m, n| m.begin_create_the_wallet(n));
    }
    *s.before.lock().unwrap() = None;
    *s.after.lock().unwrap() = None;
    let state = s.node.state().clone();
    let seen = match &state {
        NodeState::NotReachable(Reason::U2 { .. }) => "R4 (U2)",
        NodeState::NotReachable(Reason::U3) => "R4 (U3)",
        NodeState::NotReachable(Reason::U1 { .. }) => "R12 (U1)",
        NodeState::NotReachable(Reason::U7) => "R13 (U7)",
        other => panic!(
            "the run did not end by row R4, R12 or R13: {other:?}, step 6 {:?}",
            s.state()
        ),
    };
    assert_ne!(s.state(), Step6State::Watching, "{seen}: never Watching");
    assert!(!s.m.scanned(&s.node), "{seen}: \"scanned\" not set");
    assert_eq!(
        s.m.step5(&s.node).state,
        Step5State::WaitsForCheck,
        "{seen}: cleared"
    );
    assert!(s.m.kept(&s.node).is_none(), "{seen}: cleared");
    // Restarted, Retry, Check and "Watch this setup": the cut import never
    // set "scanned", so Watching with the offer and no rescan by itself
    // (item 5a; rescan ruling 2026-10-21).
    r.launch();
    s.connect();
    s.check();
    s.log.lock().unwrap().clear();
    s.watch();
    let methods = s.methods();
    assert!(
        !methods.contains(&Method::RescanBlockchain),
        "{seen}: item 5a: {methods:?}"
    );
    assert_eq!(
        s.m.step6(&s.node, Duration::ZERO).lines,
        [refugium_view::restore::OFFER_TEXT],
        "{seen}: the offer"
    );
    assert!(
        !methods.contains(&Method::ImportDescriptors),
        "{seen}: nothing missing: {methods:?}"
    );
    assert_eq!(s.state(), Step6State::Watching, "{seen}");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_wallet_unusable() {
    let Some(r) = Regtest::start("unusable") else {
        return;
    };
    // A wallet N with private keys.
    r.cli(&["createwallet", N]);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    let s6 = s.m.step6(&s.node, Duration::ZERO);
    assert_eq!(s6.state, Step6State::WalletUnusable);
    assert_eq!(s6.lines, [watch_support::unusable(N)]);
}

// ---- rescan ruling 2026-10-21 (UI erratum D24-E6) ------------------------------------

/// Move Core's debug.log away; Core keeps writing to the moved file, so
/// Refugium finds no debug.log beside the cookie file.
fn move_debug_log(r: &Regtest) {
    let log = r.datadir.join("regtest").join("debug.log");
    std::fs::rename(&log, log.with_extension("moved")).unwrap();
}

/// Step 6 at Watching with no offer: no text, no button.
fn assert_watching_no_offer(case: &str, s: &Session) {
    let s6 = s.m.step6(&s.node, Duration::ZERO);
    assert_eq!(s6.state, Step6State::Watching, "{case}: {:?}", s6.lines);
    assert!(s6.lines.is_empty(), "{case}: no offer: {:?}", s6.lines);
    assert!(s6.actions.is_empty(), "{case}: no button");
    assert!(s.m.scanned(&s.node), "{case}");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_rescan_ruling_reconnect_no_rescan() {
    let Some(r) = Regtest::start("rescan-reconnect") else {
        return;
    };
    // This session's import ended (row E13).
    let mut s = first_session(&r);
    assert!(s.m.scanned(&s.node));
    // A Connect on the same node, then Check and "Watch this setup".
    s.connect();
    s.check();
    s.log.lock().unwrap().clear();
    s.watch();
    let methods = s.methods();
    assert!(
        !methods.contains(&Method::RescanBlockchain),
        "a Connect: no rescan: {methods:?}"
    );
    assert!(!methods.contains(&Method::ImportDescriptors), "{methods:?}");
    assert_watching_no_offer("a Connect", &s);
    // Bitcoin Core restarted (its cookie changes; N is unloaded), then
    // Connect, Check and "Watch this setup": loadwallet, no rescan.
    r.stop();
    r.launch();
    s.connect();
    s.check();
    s.log.lock().unwrap().clear();
    s.watch();
    let methods = s.methods();
    assert!(methods.contains(&Method::LoadWallet), "{methods:?}");
    assert!(
        !methods.contains(&Method::RescanBlockchain),
        "a Core restart: no rescan: {methods:?}"
    );
    assert_watching_no_offer("a Core restart", &s);
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_rescan_ruling_offer_then_one_rescan() {
    let Some(r) = Regtest::start("rescan-offer") else {
        return;
    };
    drop(first_session(&r));
    // A new session with no earlier end to find (debug.log moved away, an
    // empty scan record): Watching with the offer.
    move_debug_log(&r);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    let methods = s.methods();
    assert!(
        !methods.contains(&Method::RescanBlockchain),
        "no rescan until pressed: {methods:?}"
    );
    let s6 = s.m.step6(&s.node, Duration::ZERO);
    assert_eq!(s6.state, Step6State::Watching, "{:?}", s6.lines);
    assert_eq!(s6.lines, [refugium_view::restore::OFFER_TEXT], "the offer");
    assert_eq!(
        s6.actions.iter().map(|a| a.label).collect::<Vec<_>>(),
        ["Rescan the chain"]
    );
    // "Rescan the chain": exactly one rescanblockchain (nothing new to
    // find, so item 7 makes no further pass), then Watching, no offer.
    s.log.lock().unwrap().clear();
    s.run(|m, n| m.begin_rescan(n));
    let log = s.log.lock().unwrap().clone();
    let rescans: Vec<_> = log
        .iter()
        .filter(|(m, _)| *m == Method::RescanBlockchain)
        .collect();
    assert_eq!(rescans.len(), 1, "exactly one rescan: {log:?}");
    assert_eq!(rescans[0].1, Vec::<Value>::new(), "no arguments");
    assert_watching_no_offer("after the rescan", &s);
}

/// STOP 1 ruled (rescan ruling 2026-10-21): an earlier session's scan end,
/// from Refugium's scan record and from Core's own debug.log; each alone
/// gives no offer, and neither gives the offer.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_rescan_ruling_earlier_session_sources() {
    use refugium_view::restore::scan_record::{self, FileRecords, RecordKey, ScanRecords};
    let Some(r) = Regtest::start("rescan-sources") else {
        return;
    };
    let file = dir("rescan-sources-records").join("scan-records");
    let key = RecordKey {
        port: r.rpc_port,
        cookie_file: r.cookie(),
        wallet: N.to_owned(),
    };
    let log = r.datadir.join("regtest").join("debug.log");
    let genesis = r.cli(&["getblockhash", "0"]);
    // Session 1, with the file store: the import ends (row E13).
    let mut s = Session::new(&r);
    s.m.set_scan_records(std::sync::Arc::new(FileRecords::at(file.clone())));
    s.check();
    s.watch_through();
    assert_watching_no_offer("session 1", &s);
    assert!(
        FileRecords::at(file.clone()).last(&key).is_some(),
        "the scan record holds the import's end"
    );
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(
        scan_record::log_scan_end(&text, N, &genesis).is_some(),
        "Core logged a whole-chain scan of {N}"
    );
    drop(s);
    let session = |records: Option<&std::path::Path>| {
        let mut t = Session::new(&r);
        if let Some(f) = records {
            t.m.set_scan_records(std::sync::Arc::new(FileRecords::at(f.to_path_buf())));
        }
        t.check();
        t.watch();
        assert!(
            !t.methods().contains(&Method::RescanBlockchain),
            "no rescan by itself"
        );
        t
    };
    // Session 2, no record: debug.log alone.
    let t = session(None);
    assert_watching_no_offer("session 2, debug.log", &t);
    drop(t);
    // debug.log moved away (Core keeps writing to the moved file).
    std::fs::rename(&log, log.with_extension("moved")).unwrap();
    // Session 3: the scan record alone.
    let t = session(Some(&file));
    assert_watching_no_offer("session 3, the scan record", &t);
    drop(t);
    // Session 4: neither: the offer.
    let t = session(None);
    assert_eq!(
        t.m.step6(&t.node, Duration::ZERO).lines,
        [refugium_view::restore::OFFER_TEXT],
        "session 4: the offer"
    );
}

/// Whole-diff r1 C1 (PROVISIONAL rule): with no scan record line for N, a
/// debug.log end counts only when that whole-chain pass added no
/// transaction to N. On a real Core: an import whose own pass finds a
/// payment (Core's `[N] AddToWallet <txid>  new` line) does not count, and
/// item 7's further pass, which adds nothing, does.
#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_rescan_ruling_log_pass_rule() {
    use refugium_view::restore::scan_record;
    let Some(r) = Regtest::start("rescan-pass-rule") else {
        return;
    };
    let log = r.datadir.join("regtest").join("debug.log");
    let genesis = r.cli(&["getblockhash", "0"]);
    // Session 1 creates N; take its first descriptor's address at index 0,
    // then remove N so that the next import meets a payment it never saw.
    drop(first_session(&r));
    let listed: Value =
        serde_json::from_str(&r.cli(&[&format!("-rpcwallet={N}"), "listdescriptors"])).unwrap();
    let desc = listed["descriptors"][0]["desc"]
        .as_str()
        .unwrap()
        .to_owned();
    let addrs: Value = serde_json::from_str(&r.cli(&["deriveaddresses", &desc, "[0,0]"])).unwrap();
    let addr = addrs[0].as_str().unwrap().to_owned();
    r.cli(&["unloadwallet", N]);
    std::fs::remove_dir_all(r.datadir.join("regtest").join("wallets").join(N)).unwrap();
    r.cli(&["createwallet", "funder"]);
    let f = r.cli(&["-rpcwallet=funder", "getnewaddress"]);
    r.cli(&["generatetoaddress", "101", &f]);
    r.cli(&["-rpcwallet=funder", "sendtoaddress", &addr, "1.0"]);
    r.mine(1);
    // Session 2: N created again; the import's pass finds the payment, so
    // item 7 makes exactly one further pass, which finds nothing new.
    let mut s = Session::new(&r);
    s.check();
    s.watch_through();
    assert_watching_no_offer("session 2", &s);
    let passes = s
        .methods()
        .iter()
        .filter(|m| **m == Method::RescanBlockchain)
        .count();
    assert_eq!(passes, 1, "item 7's one further pass: {:?}", s.methods());
    drop(s);
    let text = std::fs::read_to_string(&log).unwrap();
    let ends: Vec<usize> = text
        .match_indices(&format!("[{N}] Rescan completed in"))
        .map(|(i, _)| i)
        .collect();
    assert!(
        ends.len() >= 3,
        "session 1's import, session 2's import and item 7's pass"
    );
    let import_end = ends[ends.len() - 2];
    let upto = import_end + text[import_end..].find('\n').unwrap() + 1;
    let import_part = &text[..upto];
    let pass_start = import_part
        .rfind(&format!("[{N}] Rescan started from block {genesis}"))
        .unwrap();
    assert!(
        import_part[pass_start..].contains(&format!("[{N}] AddToWallet "))
            && import_part[pass_start..].contains("  new "),
        "Core logged the payment as new inside the import's pass"
    );
    assert!(
        import_part[pass_start..].contains(&format!(
            "[{N}] MarkUnusedAddresses: Detected a used keypool item"
        )),
        "Core logged the range widening inside the import's pass"
    );
    assert_eq!(
        scan_record::log_scan_end(import_part, N, &genesis),
        None,
        "the import's pass added a transaction: it does not count"
    );
    assert!(
        scan_record::log_scan_end(&text, N, &genesis).is_some(),
        "item 7's pass added nothing: it counts"
    );
    // Session 3, no record: debug.log's item 7 pass gives no offer.
    let mut t = Session::new(&r);
    t.check();
    t.watch();
    assert!(
        !t.methods().contains(&Method::RescanBlockchain),
        "no rescan by itself"
    );
    assert_watching_no_offer("session 3, debug.log", &t);
}
