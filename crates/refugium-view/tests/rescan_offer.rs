//! The rescan ruling 2026-10-21 (UI spec erratum D24-E6): a Connect, a Core
//! restart and a reply of row R1 to R4, R12 or R13 leave the session fact
//! "scanned"; a run on a wallet holding every descriptor never rescans by
//! itself: with "scanned" held it gives Watching (item 5b), without it
//! Watching with the rescan offer (item 5a), and only "Rescan the chain"
//! rescans (rows E35, E36, then E13). "Scanned" holds only under a Connect
//! with the same port and cookie file (STOP 2) and does not hold at session
//! start (STOP 1). Each row's test is named exactly as the row; each case is
//! named in its assertion messages.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod watch_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use balance_support::{read, script_read_a};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::{Network, Node, NodeState};
use refugium_view::balance::BalanceModel;
use refugium_view::restore::lock_diag::{FsKind, Holder, this_host, try_lock};
use refugium_view::restore::scan_record::{
    ConfigEnv, ConfigOs, FileRecords, LockFault, LockPacer, Mark, MemoryRecords, RecordKey,
    ScanRecords, StepHook, WriteStep, config_dir, record_path,
};
use refugium_view::restore::{self, Amounts, RestoreModel, Step6State};
use watch_support::*;

const Z: Duration = Duration::ZERO;

/// UI §12.1 item 5a: the rescan offer, verbatim (wording ratified, Brian
/// 2026-10-21 ratification batch).
const OFFER: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours. If a scan was cut short, amounts and addresses can miss payments. A rescan scans the whole chain again: hours without -blockfilterindex=1, and amounts and addresses wait until it ends. You can go on watching without one.";
/// UI §12.1 item 5a, row E35: the offer's button.
const RESCAN_LABEL: &str = "Rescan the chain";
/// UI §12.2 "The offer note", verbatim (wording ratified, Brian 2026-10-21
/// ratification batch).
const NOTE: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours, so these amounts and addresses can miss payments. Restore, step 6, offers a rescan.";
/// UI §12.1 item 5c: the rescan text, verbatim.
const RESCAN: &str = "Bitcoin Core is scanning the whole chain for this Refugium's wallet again, as you asked (hours without -blockfilterindex=1). Amounts and addresses show when it ends.";

fn labels(s: &restore::Step6) -> Vec<&'static str> {
    s.actions.iter().map(|a| a.label).collect()
}

fn rescans_from(sc: &ScriptedCore, skip: usize) -> Vec<Event> {
    sc.events()
        .into_iter()
        .skip(skip)
        .filter(|e| {
            matches!(
                e,
                Event::Call {
                    method: Method::RescanBlockchain,
                    ..
                }
            )
        })
        .collect()
}

/// Press "Rescan the chain" (row E35), run on this thread.
fn rescan(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut core = sc.clone();
    m.rescan(node, &mut core, &CLOCK, Z).unwrap();
}

/// Check, then "Watch this Refugium" on N holding every descriptor; returns the
/// event count before the run.
fn check_and_watch(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) -> usize {
    check_fast(m, node, sc);
    let before = sc.events().len();
    script_watching_run(sc);
    watch(m, node, sc);
    before
}

/// Watching with no offer, after a run that called no `rescanblockchain`.
fn assert_no_offer(case: &str, m: &RestoreModel, node: &Node, sc: &ScriptedCore, before: usize) {
    assert!(
        rescans_from(sc, before).is_empty(),
        "{case}: no rescan: {:?}",
        sc.calls()
    );
    let s = m.step6(node, Z);
    assert_eq!(s.state, Step6State::Watching, "{case}");
    assert!(s.lines.is_empty(), "{case}: no offer: {:?}", s.lines);
    assert!(s.actions.is_empty(), "{case}: no button: {:?}", labels(&s));
    assert!(s.continue_enabled, "{case}: Continue enabled");
    assert!(m.scanned(node), "{case}: \"scanned\" holds");
    assert_eq!(m.amounts(node), Amounts::Watching, "{case}");
    assert_eq!(m.offer_note(node), None, "{case}: no note");
}

/// Watching with the offer, after a run that called no `rescanblockchain`.
fn assert_offer(case: &str, m: &RestoreModel, node: &Node, sc: &ScriptedCore, before: usize) {
    assert!(
        rescans_from(sc, before).is_empty(),
        "{case}: no rescan until pressed: {:?}",
        sc.calls()
    );
    let s = m.step6(node, Z);
    assert_eq!(s.state, Step6State::Watching, "{case}");
    assert_eq!(s.lines, [OFFER], "{case}: the offer, verbatim");
    assert!(s.amber, "{case}: in amber");
    assert_eq!(labels(&s), [RESCAN_LABEL], "{case}: its button");
    assert!(s.actions[0].gate.enabled, "{case}: the button enabled");
    assert!(s.continue_enabled, "{case}: Continue enabled");
    assert!(!m.scanned(node), "{case}: \"scanned\" does not hold");
    assert_eq!(
        m.amounts(node),
        Amounts::Watching,
        "{case}: amounts may show"
    );
    assert_eq!(
        m.offer_note(node).as_deref(),
        Some(NOTE),
        "{case}: the note"
    );
}

/// Row E25 or E18 then a Connect, by case.
fn reconnect_by(case: &str, node: &mut Node, sc: &ScriptedCore) {
    match case {
        "a Connect on the same node (E25)" => reconnect(node),
        _ => {
            // A Core restart a job sees (row R13, E18), then Retry (E25).
            fake_job(
                node,
                sc,
                JobKind::BalanceRead,
                Method::GetBlockchainInfo,
                Err(Failure::CookieChanged),
            )
            .unwrap_err();
            assert_eq!(node.state().name(), "Node not reachable", "{case}");
            reconnect(node);
        }
    }
}

const RECONNECTS: [&str; 2] = [
    "a Connect on the same node (E25)",
    "a Core restart (R13, E18), then Retry",
];

/// The restore set at Watching with the offer (a wallet from an earlier
/// session: "scanned" does not hold at session start).
fn offered() -> (RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert_offer("offered", &m, &node, &sc, before);
    (m, node, sc)
}

// ---- the rows ------------------------------------------------------------------

#[test]
fn rescan_ruling_reconnect_after_scan_no_offer() {
    for case in RECONNECTS {
        // Watching by an import (row E13): "scanned" holds.
        let (mut m, mut node, sc) = watching_fast();
        reconnect_by(case, &mut node, &sc);
        assert!(
            m.kept(&node).is_none(),
            "{case}: results cleared (ruling (B))"
        );
        assert!(m.scanned(&node), "{case}: \"scanned\" stays");
        let before = check_and_watch(&mut m, &mut node, &sc);
        assert_no_offer(case, &m, &node, &sc, before);
    }
    // Twice in a row, then a Balance read: still no rescan and no offer.
    let (mut m, mut node, sc) = watching_fast();
    for case in RECONNECTS {
        reconnect_by(case, &mut node, &sc);
    }
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert_no_offer("both, one after the other", &m, &node, &sc, before);
}

#[test]
fn rescan_ruling_earlier_session_offers() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    assert!(!m.scanned(&node), "not held at session start (STOP 1)");
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert_offer("a wallet from an earlier session", &m, &node, &sc, before);
    // A Connect then Check and Watch again: still offered, still no rescan.
    for case in RECONNECTS {
        reconnect_by(case, &mut node, &sc);
        let before = check_and_watch(&mut m, &mut node, &sc);
        assert_offer(case, &m, &node, &sc, before);
    }
}

#[test]
fn rescan_ruling_other_node_offers() {
    // "scanned" set under port 38332 and the default cookie file.
    let (mut m, mut node, sc) = watching_fast();
    for (case, port, cookie, offer) in [
        ("another port", "38339", None, true),
        ("back to the first port", "38332", None, false),
        (
            "another cookie file",
            "38332",
            Some("/other/signet/.cookie"),
            true,
        ),
        (
            "back to the first cookie file",
            "38332",
            Some("/nonexistent/signet/.cookie"),
            false,
        ),
    ] {
        node.edit_port(port);
        if let Some(c) = cookie {
            node.edit_cookie_file(c);
        }
        reconnect(&mut node);
        let before = check_and_watch(&mut m, &mut node, &sc);
        if offer {
            assert_offer(case, &m, &node, &sc, before);
        } else {
            assert_no_offer(case, &m, &node, &sc, before);
        }
    }
}

#[test]
fn rescan_ruling_offer_press_rescans_once() {
    let (mut m, mut node, sc) = offered();
    // While a job runs, the button is disabled with its line.
    let t = node.begin_job(JobKind::BalanceRead).unwrap();
    let s = m.step6(&node, Z);
    assert!(!s.actions[0].gate.enabled, "a job runs");
    assert_eq!(
        s.actions[0].gate.reason.as_deref(),
        Some(JobKind::BalanceRead.line())
    );
    node.abandon(t);

    // Pressed: one run from item 2; its rescan held to read the screen.
    let before = sc.events().len();
    script_watching_run(&sc);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
    live.wait_call(&sc, Method::RescanBlockchain, &mut m, Z);
    let s = m.step6(&node, secs(60));
    assert_eq!(s.state, Step6State::InProgress);
    assert_eq!(s.lines.first().map(String::as_str), Some(RESCAN));
    assert!(s.amber, "the rescan text in amber");
    assert_eq!(s.elapsed, elapsed(0, 1), "the elapsed-time display");
    assert!(!s.continue_enabled);
    assert!(
        !m.scanned(&node),
        "cleared before the first rescanblockchain"
    );
    assert_eq!(m.amounts(&node), Amounts::Rescanning);
    assert_eq!(m.offer_note(&node), None, "no note while it runs");
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, secs(70));
    assert_eq!(
        rescans_from(&sc, before),
        [Event::Call {
            wallet: Some(N.to_owned()),
            method: Method::RescanBlockchain,
            params: vec![]
        }],
        "exactly one rescan, with no arguments"
    );
    assert_no_offer("after the rescan (E13)", &m, &node, &sc, sc.events().len());

    // Violated: "scanned" holds, so there is no offer to press.
    let (mut m, mut node, _sc) = watching_fast();
    assert!(m.begin_rescan(&mut node).is_err(), "violated: no offer");
}

#[test]
fn rescan_ruling_decline_keeps_watching() {
    let (m, mut node, sc) = offered();
    // Declined: Continue, then Balance reads and shows amounts, with the note.
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    let v = b.balance(&m, &node, Z);
    assert!(v.sums.is_some(), "Balance shows amounts: {:?}", v.lines);
    assert_eq!(m.offer_note(&node).as_deref(), Some(NOTE));
    assert!(
        rescans_from(&sc, 0).is_empty(),
        "nothing rescans: {:?}",
        sc.calls()
    );
    // The offer stays on step 6, with the kept results and the setup.
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::Watching);
    assert_eq!(s.lines, [OFFER], "the offer stays");
    assert_eq!(labels(&s), [RESCAN_LABEL]);
    assert!(m.kept(&node).is_some());
    assert_eq!(m.session_setup(), Some(SET_ID));
    assert_eq!(node.state(), &NodeState::Synced);
}

#[test]
fn rescan_ruling_cut_scan_not_completed() {
    for case in [
        "Core stops during the rescan (R4)",
        "Core restarts before item 7's cookie read (R13)",
        "abortrescan (R8)",
    ] {
        let (mut m, mut node, sc) = offered();
        script_watching_run(&sc);
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        match case {
            "Core stops during the rescan (R4)" => {
                sc.fail(Method::RescanBlockchain, Failure::NoReply);
            }
            "Core restarts before item 7's cookie read (R13)" => {
                sc.reply(Method::RescanBlockchain, rescan_ok());
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.cookie_check(Err(Failure::CookieChanged));
            }
            _ => {
                sc.fail(
                    Method::RescanBlockchain,
                    Failure::Rpc {
                        code: -1,
                        message: "Rescan aborted.".to_owned(),
                    },
                );
            }
        }
        rescan(&mut m, &mut node, &sc);
        assert_ne!(m.step6(&node, Z).state, Step6State::Watching, "{case}");
        assert!(!m.scanned(&node), "{case}: a cut scan is not completed");
        if node.state() != &NodeState::Synced {
            reconnect(&mut node);
        }
        let before = check_and_watch(&mut m, &mut node, &sc);
        assert_offer(case, &m, &node, &sc, before);
    }
}

// ---- STOP 1 ruled (rescan ruling 2026-10-21): the scan record; debug.log never counts ----

const GENESIS: &str = "00000008819873e925422c1ff0f99f7cc9bbb232af63a077a480a3633bee1ef6";
const HOUR: u64 = 3_600;
const DAY: u64 = 86_400;

/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("rescan-offer")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// A node a Connect gave Synced, its Cookie file field `cookie`.
fn node_at(cookie: &Path) -> (Node, ScriptedCore) {
    let sc =
        ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, tip_reply(100, TIP_TIME));
    let mut node = Node::new(Network::signet(), resolve());
    node.edit_cookie_file(cookie.to_str().unwrap());
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

fn key_at(cookie: &Path) -> RecordKey {
    RecordKey {
        port: 38332,
        cookie_file: cookie.to_path_buf(),
        wallet: N.to_owned(),
    }
}

/// `t` (seconds since 1970) as Core's log time, `YYYY-MM-DDTHH:MM:SSZ`.
fn iso(t: u64) -> String {
    let (days, secs) = ((t / DAY) as i64, t % DAY);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        secs / 3_600,
        secs % 3_600 / 60,
        secs % 60
    )
}

/// Core's lines for a whole-chain scan of `wallet` ending at `end`, in the
/// form Core 26.0 and 31.1 write them (the signet walk's log, verbatim but
/// for the times and the wallet).
fn full_scan(wallet: &str, end: u64) -> String {
    let start = end - 74;
    format!(
        "{s} [{wallet}] RescanFromTime: Rescanning last 327298 blocks\n\
         {s} [{wallet}] Rescan started from block {GENESIS}... (slow variant inspecting all blocks)\n\
         {m} [{wallet}] Still rescanning. At block 298745. Progress=0.961805\n\
         {e} [{wallet}] Scanning current mempool transactions.\n\
         {e} [{wallet}] Rescan completed in           74033ms\n",
        s = iso(start),
        m = iso(start + 60),
        e = iso(end),
    )
}

fn write_log(dir: &Path, text: &str) {
    fs::write(dir.join("debug.log"), text).unwrap();
}

/// Whole-diff r1 C1: the record's lines for `key` after the run's import
/// started (the file store's text).
fn pending_line(key: &RecordKey) -> String {
    format!(
        "pending\t{}\t{}\t{}\n",
        key.port,
        key.wallet,
        key.cookie_file.display()
    )
}

/// A new session's model with `records`, Checked and watched on the node
/// whose cookie file is `cookie`: whether step 6 offers a rescan (and no
/// rescanblockchain either way).
fn offers_with(case: &str, cookie: &Path, records: Arc<dyn ScanRecords>) -> bool {
    let (mut node, sc) = node_at(cookie);
    let mut m = restore_set();
    m.set_scan_records(records);
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert!(rescans_from(&sc, before).is_empty(), "{case}: no rescan");
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::Watching, "{case}");
    let offered = s.lines == [OFFER];
    assert_eq!(
        offered,
        !m.scanned(&node),
        "{case}: \"scanned\" set when not offered"
    );
    assert_eq!(offered, m.offer_note(&node).is_some(), "{case}: the note");
    offered
}

fn memory_with(key: &RecordKey, at: Option<u64>) -> Arc<dyn ScanRecords> {
    let r = MemoryRecords::default();
    if let Some(t) = at {
        r.record(key, t);
    }
    Arc::new(r)
}

#[test]
fn rescan_ruling_record_within_24h_no_offer() {
    let dir = scratch("record");
    let cookie = dir.join(".cookie");
    let key = key_at(&cookie);
    for (case, at, offer) in [
        ("recorded just now", Some(NOW), false),
        ("recorded 1 h ago", Some(NOW - HOUR), false),
        ("recorded exactly 24 h ago", Some(NOW - DAY), false),
        ("recorded 24 h and 1 s ago", Some(NOW - DAY - 1), true),
        ("recorded in the future", Some(NOW + 10), true),
        ("no record", None, true),
    ] {
        assert_eq!(
            offers_with(case, &cookie, memory_with(&key, at)),
            offer,
            "{case}"
        );
    }
    // Another port's or another wallet's record does not count (STOP 2).
    for (case, k) in [
        (
            "another port's record",
            RecordKey {
                port: 38339,
                ..key.clone()
            },
        ),
        (
            "another wallet's record",
            RecordKey {
                wallet: OTHER_N.to_owned(),
                ..key.clone()
            },
        ),
    ] {
        assert!(
            offers_with(case, &cookie, memory_with(&k, Some(NOW))),
            "{case}"
        );
    }
    // The file store: written by one session, read by the next.
    let file = dir.join("config").join("refugium").join("scan-records");
    FileRecords::at(file.clone()).record(&key, NOW - HOUR);
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .starts_with("refugium scan records 1\n"),
        "the record's first line"
    );
    assert!(
        !offers_with(
            "the file store, 1 h",
            &cookie,
            Arc::new(FileRecords::at(file))
        ),
        "the file store"
    );
}

#[test]
fn rescan_ruling_record_path() {
    let env = ConfigEnv {
        xdg_config_home: Some("/x".into()),
        home: Some("/h".into()),
        appdata: Some("C:\\A".into()),
    };
    assert_eq!(
        record_path(ConfigOs::Unix, &env),
        Some(PathBuf::from("/x/refugium/scan-records"))
    );
    let no_xdg = ConfigEnv {
        xdg_config_home: None,
        ..env.clone()
    };
    assert_eq!(
        record_path(ConfigOs::Unix, &no_xdg),
        Some(PathBuf::from("/h/.config/refugium/scan-records"))
    );
    assert_eq!(
        record_path(ConfigOs::MacOs, &env),
        Some(PathBuf::from(
            "/h/Library/Application Support/Refugium/scan-records"
        ))
    );
    assert_eq!(
        record_path(ConfigOs::Windows, &env),
        Some(PathBuf::from("C:\\A").join("Refugium").join("scan-records"))
    );
    assert_eq!(record_path(ConfigOs::Unix, &ConfigEnv::default()), None);
}

#[test]
fn rescan_ruling_record_written_on_success_only() {
    let key = key_at(&resolve());
    // Written: an import that ends without an error (row E13).
    let records = Arc::new(MemoryRecords::default());
    let (mut node, sc) = connected();
    let mut m = restore_set();
    m.set_scan_records(records.clone());
    check_fast(&mut m, &mut node, &sc);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(records.last(&key), Some(NOW), "an import's end is recorded");

    // Written: "Rescan the chain" that ends without an error.
    let records = Arc::new(MemoryRecords::default());
    let (mut node, sc) = connected();
    let mut m = restore_set();
    m.set_scan_records(records.clone());
    check_and_watch(&mut m, &mut node, &sc);
    assert_eq!(records.last(&key), None, "the offer writes nothing");
    script_rescan_run(&sc);
    rescan(&mut m, &mut node, &sc);
    assert_eq!(records.last(&key), Some(NOW), "a rescan's end is recorded");

    // Not written: a recent end found at item 5 (no scan ran) stays as it
    // was.
    let dir = scratch("written-found");
    let cookie = dir.join(".cookie");
    let records = memory_with(&key_at(&cookie), Some(NOW - HOUR));
    assert!(!offers_with(
        "found in the record",
        &cookie,
        records.clone()
    ));
    assert_eq!(
        records.last(&key_at(&cookie)),
        Some(NOW - HOUR),
        "a found end writes nothing"
    );

    // Not written: a cut-off scan, or one whose item 7 did not end without
    // an error; its pending line stays (whole-diff r1 C1 and I1).
    for case in [
        "Core stops during the rescan (R4)",
        "Core restarts before item 7's cookie read (R13)",
        "abortrescan (R8)",
        "an import that fails (E14)",
        "an import, then Core stops during item 7's rescanblockchain (R4)",
        "an import, then Core restarts before item 7's cookie read (R13)",
    ] {
        let records = Arc::new(MemoryRecords::default());
        let (mut node, sc) = connected();
        let mut m = restore_set();
        m.set_scan_records(records.clone());
        if case.starts_with("an import, then") {
            // An earlier end on record: the import's start makes it pending.
            records.record(&key, NOW - HOUR);
            check_fast(&mut m, &mut node, &sc);
            listed(&sc);
            items_4_5(&sc, &[]);
            sc.reply(Method::GetWalletInfo, walletinfo(0));
            sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
            // The import found transactions: item 7 makes a further pass.
            sc.reply(Method::GetWalletInfo, walletinfo(2));
            if case.contains("R4") {
                sc.fail(Method::RescanBlockchain, Failure::NoReply);
            } else {
                sc.reply(Method::RescanBlockchain, rescan_ok());
                sc.reply(Method::GetWalletInfo, walletinfo(2));
                sc.cookie_check(Err(Failure::CookieChanged));
            }
            watch(&mut m, &mut node, &sc);
            assert!(
                sc.calls().contains(&Method::RescanBlockchain),
                "{case}: item 7's pass reached: {:?}",
                sc.calls()
            );
        } else if case.contains("E14") {
            records.record(&key, NOW - HOUR);
            check_fast(&mut m, &mut node, &sc);
            listed(&sc);
            items_4_5(&sc, &[]);
            sc.reply(Method::GetWalletInfo, walletinfo(0));
            sc.reply(
                Method::ImportDescriptors,
                serde_json::json!([{ "success": false, "error": { "code": -1, "message": "Rescan aborted by user." } }]),
            );
            watch(&mut m, &mut node, &sc);
        } else {
            check_and_watch(&mut m, &mut node, &sc);
            // An earlier end on record: the cut scan's start drops it.
            records.record(&key, NOW - HOUR);
            script_watching_run(&sc);
            sc.reply(Method::GetWalletInfo, walletinfo(0));
            match case {
                c if c.contains("R4") => {
                    sc.fail(Method::RescanBlockchain, Failure::NoReply);
                }
                c if c.contains("R13") => {
                    sc.reply(Method::RescanBlockchain, rescan_ok());
                    sc.reply(Method::GetWalletInfo, walletinfo(0));
                    sc.cookie_check(Err(Failure::CookieChanged));
                }
                _ => {
                    sc.fail(
                        Method::RescanBlockchain,
                        Failure::Rpc {
                            code: -1,
                            message: "Rescan aborted.".to_owned(),
                        },
                    );
                }
            }
            rescan(&mut m, &mut node, &sc);
        }
        assert_ne!(m.step6(&node, Z).state, Step6State::Watching, "{case}");
        assert_eq!(records.last(&key), None, "{case}: nothing recorded");
        assert_eq!(
            records.mark(&key),
            Some(Mark::Pending),
            "{case}: the pending line stays"
        );
    }
}

/// Whole-diff r1 C1, scenario 1: Refugium is closed (or crashes) during the
/// import and Core finishes it (its debug.log shows the scan completed), but
/// item 7 never ran in Refugium. The import's start left a pending line, so
/// the next session offers.
#[test]
fn rescan_ruling_pending_app_closed_mid_import_offers() {
    let dir = scratch("pending-closed");
    let cookie = dir.join(".cookie");
    let key = key_at(&cookie);
    let file = dir.join("config").join("refugium").join("scan-records");
    // An earlier session's end on record, 2 h ago.
    FileRecords::at(file.clone()).record(&key, NOW - 2 * HOUR);
    // Session 1: the import's call is in flight (held) when Refugium closes:
    // the file is as it was when the call went out.
    let (mut node, sc) = node_at(&cookie);
    let mut m = restore_set();
    m.set_scan_records(Arc::new(FileRecords::at(file.clone())));
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.fail(Method::ImportDescriptors, Failure::NoReply);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    live.wait_call(&sc, Method::ImportDescriptors, &mut m, Z);
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        format!("refugium scan records 1\n{}", pending_line(&key)),
        "the import's start replaced the end by a pending line"
    );
    // Refugium is gone; the worker thread is let go and never finished.
    drop(go);
    drop(live);
    drop(m);
    drop(node);
    // Core finished the import: its log shows a whole-chain scan of N that
    // ended 1 h ago (never read: debug.log never counts).
    write_log(&dir, &full_scan(N, NOW - HOUR));
    // Session 2, within 24 h: the pending line stands, so the offer shows.
    assert!(
        offers_with(
            "the next session, the pending line left",
            &cookie,
            Arc::new(FileRecords::at(file.clone()))
        ),
        "the offer"
    );
    assert_eq!(
        FileRecords::at(file).mark(&key),
        Some(Mark::Pending),
        "the offer writes nothing"
    );
}

/// Whole-diff r1 C1, scenario 2: Core stops after the import returns and
/// before item 7's first call (row E18 on its `getwalletinfo`); debug.log
/// shows the import's whole-chain scan completed. Reconnect, Check and
/// "Watch this Refugium" in the same session offer, and so does the next
/// session.
#[test]
fn rescan_ruling_pending_core_stopped_before_item7_offers() {
    let dir = scratch("pending-core-stopped");
    let cookie = dir.join(".cookie");
    let key = key_at(&cookie);
    let file = dir.join("config").join("refugium").join("scan-records");
    write_log(&dir, &full_scan(N, NOW - HOUR));
    let (mut node, sc) = node_at(&cookie);
    let mut m = restore_set();
    m.set_scan_records(Arc::new(FileRecords::at(file.clone())));
    check_fast(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
    sc.fail(Method::GetWalletInfo, Failure::NoReply);
    watch(&mut m, &mut node, &sc);
    assert_eq!(node.state().name(), "Node not reachable", "row E18");
    assert_eq!(
        FileRecords::at(file.clone()).mark(&key),
        Some(Mark::Pending),
        "the pending line stays"
    );
    // Same session: Core back, Reconnect, Check, "Watch this Refugium".
    reconnect(&mut node);
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert_offer("same session, after Reconnect", &m, &node, &sc, before);
    // Next session, within 24 h.
    assert!(
        offers_with("the next session", &cookie, Arc::new(FileRecords::at(file))),
        "the offer"
    );
}

/// Whole-diff r1 C1, rule 1: Refugium's own import or rescan is complete
/// only on Core's RPC evidence: the calls returned without an error, each
/// `rescanblockchain` pass's `stop_height` reached the `lastprocessedblock`
/// of the `getwalletinfo` after it, item 7's rule finished with its cookie
/// read, and the last `getwalletinfo` shows `scanning` false. Without it:
/// Watching with the offer, nothing recorded, the pending line kept. A second scan of the same wallet that Core refuses
/// ("Wallet is currently rescanning", RPC_WALLET_ERROR -4) is not finished.
#[test]
fn rescan_ruling_rpc_evidence_rule() {
    let key = key_at(&resolve());
    let busy = || Failure::Rpc {
        code: -4,
        message: "Wallet is currently rescanning. Abort existing rescan or wait.".to_owned(),
    };
    let mut scanning = walletinfo(0);
    scanning["scanning"] = serde_json::json!({ "duration": 3, "progress": 0.01 });
    let mut behind = walletinfo(0);
    behind["lastprocessedblock"]["height"] = serde_json::json!(TIP_HEIGHT + 1);
    let mut no_last = walletinfo(0);
    no_last
        .as_object_mut()
        .unwrap()
        .remove("lastprocessedblock");
    for case in [
        "rescan: all evidence holds",
        "rescan: stop_height null (a reorg)",
        "rescan: stop_height short of lastprocessedblock",
        "rescan: lastprocessedblock absent",
        "rescan: scanning true at the last getwalletinfo",
        "rescan: Core refuses, another scan of N runs (-4)",
        "import: all evidence holds",
        "import: scanning true at item 7's last getwalletinfo",
        "import: Core refuses, another scan of N runs (-4)",
        "import, item 7's pass: stop_height short of lastprocessedblock",
    ] {
        let records = Arc::new(MemoryRecords::default());
        let (mut node, sc) = connected();
        let mut m = restore_set();
        m.set_scan_records(records.clone());
        if case.starts_with("rescan") {
            check_and_watch(&mut m, &mut node, &sc);
            script_watching_run(&sc);
            sc.reply(Method::GetWalletInfo, walletinfo(0));
            match case {
                c if c.contains("-4") => {
                    sc.fail(Method::RescanBlockchain, busy());
                }
                c => {
                    let stop = if c.contains("null") {
                        serde_json::Value::Null
                    } else {
                        serde_json::json!(TIP_HEIGHT)
                    };
                    sc.reply(
                        Method::RescanBlockchain,
                        serde_json::json!({ "start_height": 0, "stop_height": stop }),
                    );
                    let after = if c.contains("short") {
                        behind.clone()
                    } else if c.contains("absent") {
                        no_last.clone()
                    } else if c.contains("scanning true") {
                        scanning.clone()
                    } else {
                        walletinfo(0)
                    };
                    sc.reply(Method::GetWalletInfo, after);
                    if c == "rescan: all evidence holds" {
                        observe_empty(&sc);
                    }
                }
            }
            rescan(&mut m, &mut node, &sc);
        } else {
            check_fast(&mut m, &mut node, &sc);
            listed(&sc);
            items_4_5(&sc, &[]);
            sc.reply(Method::GetWalletInfo, walletinfo(0));
            match case {
                c if c.contains("-4") => {
                    sc.fail(Method::ImportDescriptors, busy());
                }
                c => {
                    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
                    if c.contains("item 7's pass") {
                        sc.reply(Method::GetWalletInfo, walletinfo(2));
                        sc.reply(Method::RescanBlockchain, rescan_ok());
                        sc.reply(Method::GetWalletInfo, {
                            let mut b = walletinfo(2);
                            b["lastprocessedblock"]["height"] = serde_json::json!(TIP_HEIGHT + 1);
                            b
                        });
                    } else if c.contains("scanning true") {
                        sc.reply(Method::GetWalletInfo, scanning.clone());
                    } else {
                        sc.reply(Method::GetWalletInfo, walletinfo(0));
                    }
                }
            }
            if case.contains("all evidence holds") {
                observe_empty(&sc);
            }
            watch(&mut m, &mut node, &sc);
        }
        if case.contains("all evidence holds") {
            assert_eq!(records.last(&key), Some(NOW), "{case}: the end recorded");
            assert!(m.scanned(&node), "{case}: row E13");
            assert!(m.step6(&node, Z).lines.is_empty(), "{case}: no offer");
            continue;
        }
        assert_eq!(records.last(&key), None, "{case}: nothing recorded");
        assert_eq!(
            records.mark(&key),
            Some(Mark::Pending),
            "{case}: pending kept"
        );
        assert!(!m.scanned(&node), "{case}: \"scanned\" not set");
        if case.contains("-4") {
            assert_ne!(
                m.step6(&node, Z).state,
                Step6State::Watching,
                "{case}: Core refused"
            );
        } else {
            let s = m.step6(&node, Z);
            assert_eq!(s.state, Step6State::Watching, "{case}");
            assert_eq!(s.lines, [OFFER], "{case}: the offer");
        }
    }
}

/// Brian 2026-10-21, ruling on the r1 fold's provisional rule: "Never
/// counts". Core's debug.log is never read: beside the cookie file it shows
/// a whole-chain scan of N that completed 1 h ago, cleanly, and only the
/// scan record decides.
#[test]
fn rescan_ruling_debug_log_never_counts() {
    for (i, (case, mark, offer)) in [
        ("no record", None, true),
        (
            "an end older than 24 h",
            Some(Mark::Ended(NOW - DAY - 1)),
            true,
        ),
        ("a pending line", Some(Mark::Pending), true),
        (
            "an end 2 h ago (the record decides)",
            Some(Mark::Ended(NOW - 2 * HOUR)),
            false,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = scratch(&format!("never-counts-{i}"));
        let cookie = dir.join(".cookie");
        let key = key_at(&cookie);
        write_log(&dir, &full_scan(N, NOW - HOUR));
        let records = MemoryRecords::default();
        match mark {
            Some(Mark::Ended(t)) => records.record(&key, t),
            Some(Mark::Pending) => records.pending(&key).unwrap(),
            None => {}
        }
        assert_eq!(
            offers_with(case, &cookie, Arc::new(records)),
            offer,
            "{case}"
        );
    }
}

// ---- whole-diff r2 I1: the pending line fails closed ----------------------------

/// UI §12.1 rows E38 and E39: the refusal, verbatim (wording ratified, Brian
/// 2026-10-21 ratification batch).
fn refusal(file: &Path, reason: &str) -> String {
    format!(
        "Refugium Wallet could not write its scan record, {}: {reason}. It did not start the scan: \
         without that record, a scan cut short could later count as finished. Free space on that \
         disk, or make that folder writable for your user account, then try again.",
        file.display()
    )
}

/// The read-back's reason (whole-diff r2 I1).
const READ_BACK: &str = "reading it back did not show the new pending line";

/// No `rescanblockchain` and no `importdescriptors` since event `before`.
fn assert_no_scan(case: &str, sc: &ScriptedCore, before: usize) {
    let calls = calls_from(sc, before);
    assert!(
        !calls.contains(&Method::RescanBlockchain) && !calls.contains(&Method::ImportDescriptors),
        "{case}: no scan started: {calls:?}"
    );
}

/// A new session on the node whose cookie file is `cookie`, its records
/// `records`, at Watching with the offer.
fn offered_with(
    cookie: &Path,
    records: Arc<dyn ScanRecords>,
) -> (RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = node_at(cookie);
    let mut m = restore_set();
    m.set_scan_records(records);
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert_offer("offered", &m, &node, &sc, before);
    (m, node, sc)
}

/// Press "Rescan the chain", scripted up to item 5c's `txcount` read (the
/// refusal comes before the scan); returns the event count before it.
fn press_refused(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) -> usize {
    let before = sc.events().len();
    script_watching_run(sc);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    rescan(m, node, sc);
    before
}

/// "Watch this Refugium" with every descriptor missing, scripted up to item
/// 6's `txcount` read; returns the event count before it.
fn import_refused(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) -> usize {
    let before = sc.events().len();
    listed(sc);
    items_4_5(sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    watch(m, node, sc);
    before
}

/// Row E38: the rescan was refused; Watching with the offer stays, the
/// refusal under it.
fn assert_e38(
    case: &str,
    m: &RestoreModel,
    node: &Node,
    sc: &ScriptedCore,
    before: usize,
    text: &str,
) {
    assert_no_scan(case, sc, before);
    let s = m.step6(node, Z);
    assert_eq!(s.state, Step6State::Watching, "{case}");
    assert_eq!(
        s.lines,
        [OFFER, text],
        "{case}: the offer, then the refusal"
    );
    assert!(s.amber, "{case}: the offer in amber");
    assert_eq!(labels(&s), [RESCAN_LABEL], "{case}: the offer's button");
    assert!(s.actions[0].gate.enabled, "{case}: the button enabled");
    assert!(s.continue_enabled, "{case}: Continue enabled");
    assert!(!m.scanned(node), "{case}: \"scanned\" not set");
    assert_eq!(
        m.amounts(node),
        Amounts::Watching,
        "{case}: amounts may show"
    );
    assert_eq!(
        m.offer_note(node).as_deref(),
        Some(NOTE),
        "{case}: the note"
    );
}

/// Row E39: the import was refused: Scan record unwritable, with Retry.
fn assert_e39(
    case: &str,
    m: &RestoreModel,
    node: &Node,
    sc: &ScriptedCore,
    before: usize,
    text: &str,
) {
    assert_no_scan(case, sc, before);
    let s = m.step6(node, Z);
    assert_eq!(s.state, Step6State::RecordUnwritable, "{case}");
    assert_eq!(s.lines, [text], "{case}: the refusal");
    assert_eq!(labels(&s), ["Retry"], "{case}: Retry (row E6)");
    assert!(s.actions[0].gate.enabled, "{case}: Retry enabled");
    assert!(!s.continue_enabled, "{case}: Continue disabled");
    assert!(!m.scanned(node), "{case}: \"scanned\" not set");
    assert_eq!(
        m.amounts(node),
        Amounts::RunEnded(Step6State::RecordUnwritable),
        "{case}: no amounts"
    );
    assert_eq!(m.latest_run_lines(node), [text], "{case}: §12.2 item 5");
}

/// How a case makes the record unwritable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Block {
    /// The record's folder is read-only; its lock file is there and
    /// writable: the temporary file cannot be made.
    ReadOnly,
    /// The record's folder is read-only, with no lock file yet.
    ReadOnlyNoLock,
    /// A file stands where the config folder should be.
    FolderIsFile,
}

/// Makes `file` unwritable by `b`; its reason, or `None` when this user
/// writes there anyway (root), so the case cannot run.
fn block(b: Block, file: &Path) -> Option<String> {
    let folder = file.parent().unwrap();
    match b {
        Block::FolderIsFile => {
            let cfg = folder.parent().unwrap();
            fs::create_dir_all(cfg.parent().unwrap()).unwrap();
            fs::write(cfg, "not a folder").unwrap();
            // The reason comes from the OS, by the same operation the record
            // makes first (`create_dir_all` of its folder): the text differs
            // on Linux, macOS and Windows.
            Some(fs::create_dir_all(folder).unwrap_err().to_string())
        }
        Block::ReadOnly | Block::ReadOnlyNoLock => read_only(b, folder),
    }
}

#[cfg(unix)]
fn read_only(b: Block, folder: &Path) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(folder).unwrap();
    let lock = folder.join("scan-records.lock");
    if b == Block::ReadOnlyNoLock {
        let _ = fs::remove_file(&lock);
    } else {
        fs::write(&lock, "").unwrap();
    }
    fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(folder.join("probe"), "").is_ok() {
        let _ = fs::remove_file(folder.join("probe"));
        fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
        eprintln!("{b:?}: this user writes to a read-only folder (root): case not run");
        return None;
    }
    Some(if b == Block::ReadOnlyNoLock {
        "its lock file scan-records.lock could not be opened: Permission denied (os error 13)"
            .to_owned()
    } else {
        "Permission denied (os error 13)".to_owned()
    })
}

#[cfg(not(unix))]
fn read_only(_: Block, _: &Path) -> Option<String> {
    None
}

/// [`scratch`], after making a folder a failed run left read-only writable
/// again (so it can be removed).
fn scratch_rw(name: &str) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("rescan-offer")
            .join(name)
            .join("config")
            .join("refugium");
        let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o755));
    }
    scratch(name)
}

/// Undoes [`block`]: the holder follows the refusal's advice.
fn unblock(b: Block, file: &Path) {
    let folder = file.parent().unwrap();
    match b {
        Block::FolderIsFile => fs::remove_file(folder.parent().unwrap()).unwrap(),
        Block::ReadOnly | Block::ReadOnlyNoLock => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
    }
}

/// Whole-diff r2 I1: when N's pending line cannot be written, no scan
/// starts (row E38 for "Rescan the chain", row E39 for an import), the
/// record and the session facts are unchanged, the offer stays, and the
/// refusal names the record file and what to fix. After the fix, the same
/// button scans. A key the file cannot hold needs no pending line.
#[test]
fn rescan_ruling_record_unwritable_refuses_scan() {
    let blocks = [Block::ReadOnly, Block::ReadOnlyNoLock, Block::FolderIsFile];
    for (i, b) in blocks.into_iter().enumerate() {
        // Row E38: "Rescan the chain" on an offer (an end older than 24 h on
        // file; none for FolderIsFile).
        let case = format!("rescan, {b:?}");
        let dir = scratch_rw(&format!("unwritable-rescan-{i}"));
        let cookie = dir.join(".cookie");
        let key = key_at(&cookie);
        let file = dir.join("config").join("refugium").join("scan-records");
        if b != Block::FolderIsFile {
            FileRecords::at(file.clone()).record(&key, NOW - DAY - HOUR);
        }
        let Some(reason) = block(b, &file) else {
            continue;
        };
        let was = fs::read(&file).ok();
        let (mut m, mut node, sc) = offered_with(&cookie, Arc::new(FileRecords::at(file.clone())));
        let before = press_refused(&mut m, &mut node, &sc);
        assert_e38(&case, &m, &node, &sc, before, &refusal(&file, &reason));
        assert_eq!(fs::read(&file).ok(), was, "{case}: the record unchanged");
        assert!(
            !file.with_extension("tmp").exists(),
            "{case}: no temporary file left"
        );
        // The advice: fix the folder, then the same button scans (E13).
        unblock(b, &file);
        let before = sc.events().len();
        script_rescan_run(&sc);
        rescan(&mut m, &mut node, &sc);
        assert_eq!(
            rescans_from(&sc, before).len(),
            1,
            "{case}: after the fix, one rescan"
        );
        assert_no_offer(&case, &m, &node, &sc, sc.events().len());
        assert_eq!(
            FileRecords::at(file.clone()).last(&key),
            Some(NOW),
            "{case}: the end"
        );

        // Row E39: an import (every descriptor missing), an end 1 h ago on
        // file (the reviewer's case: it must not survive a cut import).
        let case = format!("import, {b:?}");
        let dir = scratch_rw(&format!("unwritable-import-{i}"));
        let cookie = dir.join(".cookie");
        let key = key_at(&cookie);
        let file = dir.join("config").join("refugium").join("scan-records");
        if b != Block::FolderIsFile {
            FileRecords::at(file.clone()).record(&key, NOW - HOUR);
        }
        let Some(reason) = block(b, &file) else {
            continue;
        };
        let was = fs::read(&file).ok();
        let (mut node, sc) = node_at(&cookie);
        let mut m = restore_set();
        m.set_scan_records(Arc::new(FileRecords::at(file.clone())));
        check_fast(&mut m, &mut node, &sc);
        let before = import_refused(&mut m, &mut node, &sc);
        assert_e39(&case, &m, &node, &sc, before, &refusal(&file, &reason));
        assert_eq!(fs::read(&file).ok(), was, "{case}: the record unchanged");
        // The advice: fix the folder, then Retry imports (E13).
        unblock(b, &file);
        script_import_run(&sc);
        again(&mut m, &mut node, &sc);
        assert!(
            sc.calls().contains(&Method::ImportDescriptors),
            "{case}: after the fix, the import"
        );
        assert!(m.scanned(&node), "{case}: row E13");
        assert_eq!(
            FileRecords::at(file.clone()).last(&key),
            Some(NOW),
            "{case}: the end"
        );
    }

    // "Scanned" held (row E13 in this session), then the wallet lost its
    // descriptors: the refused import leaves "scanned" as it was (the
    // pending line is written before "scanned" is cleared).
    let case = "import after row E13, ReadOnly";
    let dir = scratch_rw("unwritable-scanned");
    let cookie = dir.join(".cookie");
    let file = dir.join("config").join("refugium").join("scan-records");
    let (mut node, sc) = node_at(&cookie);
    let mut m = restore_set();
    m.set_scan_records(Arc::new(FileRecords::at(file.clone())));
    check_fast(&mut m, &mut node, &sc);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(m.scanned(&node), "{case}: row E13");
    if let Some(reason) = block(Block::ReadOnly, &file) {
        reconnect(&mut node);
        check_fast(&mut m, &mut node, &sc);
        let before = import_refused(&mut m, &mut node, &sc);
        assert_no_scan(case, &sc, before);
        assert_eq!(
            m.step6(&node, Z).lines,
            [refusal(&file, &reason)],
            "{case}: row E39"
        );
        assert!(m.scanned(&node), "{case}: \"scanned\" unchanged");
        unblock(Block::ReadOnly, &file);
    }

    // A key the file cannot hold (a cookie path that is not UTF-8): no line
    // can match it, so no end of it can count; its pending line is not
    // needed, and nothing is written.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let dir = scratch("unwritable-unholdable");
        let file = dir.join("config").join("refugium").join("scan-records");
        let key = RecordKey {
            port: 38332,
            cookie_file: PathBuf::from(std::ffi::OsStr::from_bytes(b"/x/\xff/.cookie")),
            wallet: N.to_owned(),
        };
        let r = FileRecords::at(file.clone());
        assert_eq!(r.pending(&key), Ok(()), "an unholdable key: Ok");
        r.record(&key, NOW);
        assert_eq!(r.mark(&key), None, "an unholdable key: never a line");
        assert!(!file.exists(), "an unholdable key: nothing written");
    }
}

/// Whole-diff r2 I1: the pending line is read back before the scan starts;
/// when the file read back does not hold N's pending line alone (another
/// writer, or a file system that lost the write, between the rename and
/// the read-back), no scan starts (rows E38, E39).
#[test]
fn rescan_ruling_record_read_back_mismatch_refuses() {
    for (i, case) in [
        "rescan: an earlier end of N is back",
        "rescan: N's line is gone",
        "rescan: an end of N beside the pending line",
        "import: an earlier end of N is back",
        "control: nothing between the rename and the read-back",
    ]
    .into_iter()
    .enumerate()
    {
        let dir = scratch(&format!("read-back-{i}"));
        let cookie = dir.join(".cookie");
        let key = key_at(&cookie);
        let file = dir.join("config").join("refugium").join("scan-records");
        let old = if case.starts_with("import") {
            NOW - HOUR
        } else {
            NOW - DAY - HOUR
        };
        FileRecords::at(file.clone()).record(&key, old);
        let end_line = format!("{old}\t38332\t{N}\t{}\n", cookie.display());
        let armed = Arc::new(AtomicBool::new(false));
        let hook: StepHook = {
            let (armed, file) = (armed.clone(), file.clone());
            Arc::new(move |step| {
                if step != WriteStep::Renamed || !armed.swap(false, Ordering::SeqCst) {
                    return;
                }
                let header = "refugium scan records 1\n";
                let text = match case {
                    c if c.contains("is back") => format!("{header}{end_line}"),
                    c if c.contains("gone") => header.to_owned(),
                    c if c.contains("beside") => {
                        format!("{}{end_line}", fs::read_to_string(&file).unwrap())
                    }
                    _ => return,
                };
                fs::write(&file, text).unwrap();
            })
        };
        let records = Arc::new(FileRecords::at(file.clone()).with_step_hook(hook));
        let text = refusal(&file, READ_BACK);
        if case.starts_with("import") {
            let (mut node, sc) = node_at(&cookie);
            let mut m = restore_set();
            m.set_scan_records(records);
            check_fast(&mut m, &mut node, &sc);
            armed.store(true, Ordering::SeqCst);
            let before = import_refused(&mut m, &mut node, &sc);
            assert_e39(case, &m, &node, &sc, before, &text);
            continue;
        }
        let (mut m, mut node, sc) = offered_with(&cookie, records);
        armed.store(true, Ordering::SeqCst);
        if case.starts_with("control") {
            let before = sc.events().len();
            script_rescan_run(&sc);
            rescan(&mut m, &mut node, &sc);
            assert_eq!(rescans_from(&sc, before).len(), 1, "{case}: the rescan");
            assert_no_offer(case, &m, &node, &sc, sc.events().len());
            assert_eq!(FileRecords::at(file).last(&key), Some(NOW), "{case}");
            continue;
        }
        let before = press_refused(&mut m, &mut node, &sc);
        assert_e38(case, &m, &node, &sc, before, &text);
    }
}

/// Whole-diff r2 I1, second trigger: two Refugium processes share the
/// record. B reads the file (N1's old end), A then writes N1's pending
/// line, and B writes its own line for N2: B's write must not bring N1's
/// old end back over A's pending line. Every write holds the lock file
/// from its read to its read-back, so A waits for B and then reads B's
/// file.
#[test]
fn rescan_ruling_record_two_writers_no_lost_update() {
    for (i, case) in ["B records an end of N2", "B writes a pending line for N2"]
        .into_iter()
        .enumerate()
    {
        let dir = scratch(&format!("two-writers-{i}"));
        let file = dir.join("config").join("refugium").join("scan-records");
        let n1 = key_at(&dir.join(".cookie"));
        let n2 = RecordKey {
            wallet: OTHER_N.to_owned(),
            ..n1.clone()
        };
        FileRecords::at(file.clone()).record(&n1, NOW - HOUR);
        let (tx, rx) = mpsc::channel();
        let rx = std::sync::Mutex::new(rx);
        let a_done_early = Arc::new(AtomicBool::new(false));
        let a_thread = Arc::new(std::sync::Mutex::new(None));
        let hook: StepHook = {
            let (file, n1) = (file.clone(), n1.clone());
            let (a_done_early, a_thread) = (a_done_early.clone(), a_thread.clone());
            let once = AtomicBool::new(true);
            Arc::new(move |step| {
                if step != WriteStep::Read || !once.swap(false, Ordering::SeqCst) {
                    return;
                }
                // B has read the file. Process A writes N1's pending line.
                let (file, n1, tx) = (file.clone(), n1.clone(), tx.clone());
                let a = std::thread::spawn(move || {
                    let r = FileRecords::at(file).pending(&n1);
                    tx.send(()).unwrap();
                    r
                });
                *a_thread.lock().unwrap() = Some(a);
                // Without the lock A finishes now, before B writes.
                let waited = rx
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_millis(1_500));
                if waited.is_ok() {
                    a_done_early.store(true, Ordering::SeqCst);
                }
            })
        };
        let b = FileRecords::at(file.clone()).with_step_hook(hook);
        if case.contains("an end") {
            b.record(&n2, NOW);
        } else {
            b.pending(&n2).unwrap();
        }
        let a = a_thread.lock().unwrap().take().expect("A started");
        assert_eq!(
            a.join().unwrap(),
            Ok(()),
            "{case}: A's pending line written"
        );
        assert!(
            !a_done_early.load(Ordering::SeqCst),
            "{case}: A waited for B's lock"
        );
        let r = FileRecords::at(file.clone());
        assert_eq!(
            r.mark(&n1),
            Some(Mark::Pending),
            "{case}: N1's pending line stands"
        );
        let n2_mark = if case.contains("an end") {
            Mark::Ended(NOW)
        } else {
            Mark::Pending
        };
        assert_eq!(r.mark(&n2), Some(n2_mark), "{case}: B's line kept");
        // And through the run: N1's next session offers.
        assert!(
            offers_with(case, &dir.join(".cookie"), Arc::new(FileRecords::at(file))),
            "{case}: N1 offered"
        );
    }
}

// ---- PR D, lock diagnostics (UI erratum D24-E10, ratified, Brian 2026-10-21
// ratification batch) ------------------------------------------------------------

/// The app's pause (mr-gui's `round_timers::LockPause` sleeps the same way).
struct Sleep;

impl LockPacer for Sleep {
    fn pause(&self, d: Duration) {
        std::thread::sleep(d);
    }
}

/// The record file at `file`, waiting for a held lock by tries, shown
/// after 50 ms.
fn paced(file: &Path) -> FileRecords {
    FileRecords::at(file.to_path_buf())
        .with_pacer(Arc::new(Sleep))
        .with_show_after(Duration::from_millis(50))
}

/// Take the scan record's lock as another Refugium would: this process's
/// holder line in it (so "on this computer, still running").
fn hold_lock(file: &Path) -> fs::File {
    use std::io::Write;
    let lock = file.with_file_name("scan-records.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let mut f = fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock)
        .unwrap();
    try_lock(&f).unwrap();
    f.set_len(0).unwrap();
    f.write_all(Holder::this_process().text().as_bytes())
        .unwrap();
    f
}

/// Erratum D24-E10: what step 6 adds while a write waits for the lock on
/// `file`'s lock file, held by this process (wording ratified, Brian
/// 2026-10-21 ratification batch).
fn wait_lines(file: &Path) -> Vec<String> {
    let lock = file.with_file_name("scan-records.lock");
    let me = Holder::this_process();
    let held = if cfg!(any(target_os = "linux", windows)) {
        format!(
            "The lock is held by Refugium Wallet process {} on this computer ({}), which is still running.",
            me.pid,
            this_host()
        )
    } else {
        format!(
            "The lock is held by Refugium Wallet process {} on this computer ({}); Refugium Wallet cannot tell whether it is still running.",
            me.pid,
            this_host()
        )
    };
    vec![
        format!(
            "Another Refugium Wallet is writing its scan record, so this one is waiting for its lock file, {}.",
            lock.display()
        ),
        held,
        "Cancel stops waiting and leaves the scan record as it is.".to_owned(),
    ]
}

/// Erratum D24-E10: rows E38 and E39 after Cancel (wording ratified, Brian
/// 2026-10-21 ratification batch).
fn cancelled(file: &Path) -> String {
    format!(
        "Refugium Wallet did not write its scan record, {}: you cancelled the wait for its lock file. \
         It did not start the scan: without that record, a scan cut short could later count as \
         finished. Try again when the other Refugium Wallet has let go of the lock.",
        file.display()
    )
}

/// Run `call` on a worker thread as the app does, giving each progress to
/// the model on this thread. At the first lock wait, step 6 must show
/// `lines_then` followed by [`wait_lines`] and one button, Cancel, which is
/// pressed. `at_progress` runs on the run's own thread before each progress
/// is reported. Returns whether a wait was shown.
#[allow(clippy::too_many_arguments)]
fn run_with_cancel(
    case: &str,
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    call: restore::RunCall,
    file: &Path,
    lines_then: &[&str],
    at_progress: impl FnMut(&restore::Progress) + Send + 'static,
) -> bool {
    let (tx, rx) = mpsc::channel();
    let mut core = sc.clone();
    let mut at_progress = at_progress;
    let run = std::thread::spawn(move || {
        restore::run_watch(call, &mut core, &CLOCK, &mut |p| {
            at_progress(&p);
            let _ = tx.send(p);
        })
    });
    let mut shown = false;
    loop {
        let p = match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(p) => p,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            // A run blocked on the lock, never shown: fail rather than
            // join it for ever.
            Err(mpsc::RecvTimeoutError::Timeout) => panic!("{case}: the run told nothing for 20 s"),
        };
        let wait = matches!(p, restore::Progress::LockWait(Some(_)));
        m.run_progress(p, Z);
        if wait && !shown {
            shown = true;
            let s = m.step6(node, Z);
            assert_eq!(s.state, Step6State::InProgress, "{case}: still in progress");
            let want: Vec<String> = lines_then
                .iter()
                .map(|l| (*l).to_owned())
                .chain(wait_lines(file))
                .collect();
            assert_eq!(s.lines, want, "{case}: who holds the lock");
            assert_eq!(labels(&s), ["Cancel"], "{case}: Cancel");
            assert!(s.actions[0].gate.enabled, "{case}: Cancel enabled");
            assert!(m.cancel_lock_wait(), "{case}: Cancel pressed");
            let s = m.step6(node, Z);
            assert!(labels(&s).is_empty(), "{case}: Cancel gone once pressed");
            assert_eq!(
                s.lines,
                lines_then.to_vec(),
                "{case}: the wait's lines gone once pressed"
            );
        }
    }
    let done = run.join().unwrap();
    m.finish_run(node, done);
    shown
}

/// Erratum D24-E10: a write that waits for the lock shows who holds it with
/// Cancel; Cancel before a scan refuses it (row E38 after "Rescan the
/// chain", row E39 before an import) with the cancelled text, the record
/// unchanged; once the lock is free, the same button scans.
#[test]
fn lock_diag_run_cancel_refuses_scan() {
    // Row E39: an import.
    let case = "import";
    let dir = scratch("lock-cancel-import");
    let cookie = dir.join(".cookie");
    let key = key_at(&cookie);
    let file = dir.join("config").join("refugium").join("scan-records");
    FileRecords::at(file.clone()).record(&key, NOW - HOUR);
    let was = fs::read(&file).unwrap();
    let records = Arc::new(paced(&file));
    let (mut node, sc) = node_at(&cookie);
    let mut m = restore_set();
    m.set_scan_records(records);
    check_fast(&mut m, &mut node, &sc);
    let before = sc.events().len();
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let held = hold_lock(&file);
    let call = m.begin_watch(&mut node).unwrap();
    let shown = run_with_cancel(
        case,
        &mut m,
        &mut node,
        &sc,
        call,
        &file,
        &[RUN_LINE],
        |_| {},
    );
    assert!(shown, "{case}: the wait was shown");
    assert_e39(case, &m, &node, &sc, before, &cancelled(&file));
    assert_eq!(
        fs::read(&file).unwrap(),
        was,
        "{case}: the record unchanged"
    );
    drop(held);
    script_import_run(&sc);
    again(&mut m, &mut node, &sc);
    assert!(
        m.scanned(&node),
        "{case}: once free, Retry imports (row E13)"
    );
    assert_eq!(
        FileRecords::at(file).last(&key),
        Some(NOW),
        "{case}: the end"
    );

    // Row E38: "Rescan the chain" on an offer.
    let case = "rescan";
    let dir = scratch("lock-cancel-rescan");
    let cookie = dir.join(".cookie");
    let key = key_at(&cookie);
    let file = dir.join("config").join("refugium").join("scan-records");
    FileRecords::at(file.clone()).record(&key, NOW - DAY - HOUR);
    let was = fs::read(&file).unwrap();
    let records = Arc::new(paced(&file));
    let (mut m, mut node, sc) = offered_with(&cookie, records);
    let before = sc.events().len();
    script_watching_run(&sc);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let held = hold_lock(&file);
    let call = m.begin_rescan(&mut node).unwrap();
    let shown = run_with_cancel(
        case,
        &mut m,
        &mut node,
        &sc,
        call,
        &file,
        &[RUN_LINE],
        |_| {},
    );
    assert!(shown, "{case}: the wait was shown");
    assert_e38(case, &m, &node, &sc, before, &cancelled(&file));
    assert_eq!(
        fs::read(&file).unwrap(),
        was,
        "{case}: the record unchanged"
    );
    drop(held);
    let before = sc.events().len();
    script_rescan_run(&sc);
    rescan(&mut m, &mut node, &sc);
    assert_eq!(
        rescans_from(&sc, before).len(),
        1,
        "{case}: once free, one rescan"
    );
    assert_eq!(
        FileRecords::at(file).last(&key),
        Some(NOW),
        "{case}: the end"
    );
}

/// Erratum D24-E10: Cancel at row E13's end write is silent, as any end
/// that cannot be written: the run reaches Watching and sets "scanned" for
/// this session, and the file keeps the pending line (the next session
/// offers).
#[test]
fn lock_diag_run_end_write_cancel_silent() {
    let case = "end write";
    let dir = scratch("lock-cancel-end");
    let cookie = dir.join(".cookie");
    let key = key_at(&cookie);
    let file = dir.join("config").join("refugium").join("scan-records");
    let records = Arc::new(paced(&file));
    let (mut node, sc) = node_at(&cookie);
    let mut m = restore_set();
    m.set_scan_records(records);
    check_fast(&mut m, &mut node, &sc);
    script_import_run(&sc);
    let call = m.begin_watch(&mut node).unwrap();
    // Another Refugium takes the lock once the pending line is written
    // (Importing is reported after it), before row E13's write.
    let held = Arc::new(std::sync::Mutex::new(None));
    let take = {
        let (held, file) = (held.clone(), file.clone());
        move |p: &restore::Progress| {
            if *p == restore::Progress::Importing {
                *held.lock().unwrap() = Some(hold_lock(&file));
            }
        }
    };
    let blockfilter = mr_codec::export::rescan_rule(restore::NETWORK)[1].replace('`', "");
    let shown = run_with_cancel(
        case,
        &mut m,
        &mut node,
        &sc,
        call,
        &file,
        &[blockfilter.as_str(), IMPORTING],
        take,
    );
    assert!(shown, "{case}: the wait was shown");
    let s = m.step6(&node, Z);
    assert_eq!(s.state, Step6State::Watching, "{case}: Watching");
    assert!(
        m.scanned(&node),
        "{case}: \"scanned\" for this session (row E13)"
    );
    held.lock().unwrap().take();
    assert_eq!(
        FileRecords::at(file.clone()).mark(&key),
        Some(Mark::Pending),
        "{case}: no end written; the pending line stays"
    );
    assert!(
        offers_with(case, &cookie, Arc::new(FileRecords::at(file))),
        "{case}: the next session offers"
    );
}

/// Erratum D24-E10 (M1): a lock error adds the network-folder note only when
/// the error says the file system gives no lock, or the folder is on a
/// network file system; otherwise the refusal is row E39's as before.
#[test]
fn lock_diag_run_lock_error_note() {
    fn unsupported() -> std::io::Error {
        std::io::Error::from(std::io::ErrorKind::Unsupported)
    }
    fn denied() -> std::io::Error {
        std::io::Error::from(std::io::ErrorKind::PermissionDenied)
    }
    let nfs = FsKind::Network("nfs".to_owned());
    let no_locks = " Note: the file system that folder is on could not provide a file lock, \
                    which is common for network-mounted folders.";
    let network = " Note: that folder is on a network file system (nfs), and network-mounted \
                   folders often do not support file locks.";
    type Case<'a> = (&'a str, fn() -> std::io::Error, FsKind, &'a str);
    let cases: [Case; 5] = [
        ("unsupported, local", unsupported, FsKind::Local, no_locks),
        ("unsupported, nfs", unsupported, nfs.clone(), network),
        ("denied, nfs", denied, nfs, network),
        ("denied, local", denied, FsKind::Local, ""),
        ("denied, fs unknown", denied, FsKind::Unknown, ""),
    ];
    for (i, (case, error, fs, note)) in cases.into_iter().enumerate() {
        let dir = scratch(&format!("lock-note-{i}"));
        let cookie = dir.join(".cookie");
        let file = dir.join("config").join("refugium").join("scan-records");
        let records = FileRecords::at(file.clone()).with_lock_fault(LockFault { error, fs });
        let (mut node, sc) = node_at(&cookie);
        let mut m = restore_set();
        m.set_scan_records(Arc::new(records));
        check_fast(&mut m, &mut node, &sc);
        let before = import_refused(&mut m, &mut node, &sc);
        let reason = format!(
            "its lock file scan-records.lock could not be locked: {}",
            error()
        );
        let text = format!("{}{note}", refusal(&file, &reason));
        assert_e39(case, &m, &node, &sc, before, &text);
    }
}

/// "The scan record's folder" (UI §4.2.1 "Remembered cookie files", R-5).
#[test]
fn config_dir_is_the_scan_records_folder() {
    let env = ConfigEnv {
        xdg_config_home: Some("/x".into()),
        home: Some("/h".into()),
        appdata: Some("C:\\A".into()),
    };
    let no_xdg = ConfigEnv {
        xdg_config_home: None,
        ..env.clone()
    };
    for (case, os, e, want) in [
        (
            "XDG_CONFIG_HOME",
            ConfigOs::Unix,
            &env,
            PathBuf::from("/x/refugium"),
        ),
        (
            "HOME only",
            ConfigOs::Unix,
            &no_xdg,
            PathBuf::from("/h/.config/refugium"),
        ),
        (
            "macOS",
            ConfigOs::MacOs,
            &env,
            PathBuf::from("/h/Library/Application Support/Refugium"),
        ),
        (
            "Windows",
            ConfigOs::Windows,
            &env,
            PathBuf::from("C:\\A").join("Refugium"),
        ),
    ] {
        assert_eq!(config_dir(os, e), Some(want.clone()), "{case}");
        assert_eq!(
            record_path(os, e),
            Some(want.join("scan-records")),
            "{case}"
        );
    }
    assert_eq!(config_dir(ConfigOs::Unix, &ConfigEnv::default()), None);
}
