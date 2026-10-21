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
use std::sync::Arc;
use std::time::Duration;

use balance_support::{read, script_read_a};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::{Network, Node, NodeState};
use refugium_view::balance::BalanceModel;
use refugium_view::restore::scan_record::{
    ConfigEnv, ConfigOs, FileRecords, Mark, MemoryRecords, RecordKey, ScanRecords, record_path,
};
use refugium_view::restore::{self, Amounts, RestoreModel, Step6State};
use watch_support::*;

const Z: Duration = Duration::ZERO;

/// UI §12.1 item 5a: the rescan offer, verbatim (PROVISIONAL wording).
const OFFER: &str = "Refugium has no record that Bitcoin Core finished a scan of the chain for \
this setup's wallet in this session or the last 24 hours. If a scan was cut short, amounts and \
addresses can miss payments. A rescan scans the whole chain again: hours without \
`-blockfilterindex=1`, and amounts and addresses wait until it ends. You can go on watching \
without one.";
/// UI §12.1 item 5a, row E35: the offer's button.
const RESCAN_LABEL: &str = "Rescan the chain";
/// UI §12.2 "The offer note", verbatim (PROVISIONAL wording).
const NOTE: &str = "Refugium has no record that Bitcoin Core finished a scan of the chain for \
this setup's wallet in this session or the last 24 hours, so these amounts and addresses can \
miss payments. Restore, step 6, offers a rescan.";
/// UI §12.1 item 5c: the rescan text, verbatim.
const RESCAN: &str = "Bitcoin Core is scanning the whole chain for this setup's wallet again, as \
you asked (hours without `-blockfilterindex=1`). Amounts and addresses show when it ends.";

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

/// Check, then "Watch this setup" on N holding every descriptor; returns the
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
    assert_eq!(m.offer_note(node), Some(NOTE), "{case}: the note");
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
    assert_eq!(m.offer_note(&node), Some(NOTE));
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

// ---- STOP 1 ruled (rescan ruling 2026-10-21): the scan record and debug.log ----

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

/// Core's `AddToWallet` line for `wallet` at `t`, `new` when the transaction
/// was not in the wallet before (the signet walk's log, verbatim but for the
/// time and the wallet: `"AddToWallet %s  %s%s %s"`, Core 31.1 `wallet.cpp`
/// L1109).
fn add_to_wallet(wallet: &str, t: u64, new: bool) -> String {
    format!(
        "{} [{wallet}] AddToWallet cd10db7177f018053ebd79d18c003efbf6b8234c502a43f36b92062f4e3ef499  {} \
         Confirmed (block=000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514, \
         height=325135, index=8)\n",
        iso(t),
        if new { "new" } else { "" }
    )
}

/// [`full_scan`] with `extra` (whole lines) just before its end's mempool
/// line, inside the pass.
fn scan_with(wallet: &str, end: u64, extra: &str) -> String {
    let mempool = format!("{} [{wallet}] Scanning current mempool", iso(end));
    full_scan(wallet, end).replacen(&mempool, &format!("{extra}{mempool}"), 1)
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
fn rescan_ruling_log_within_24h_no_offer() {
    let none = || memory_with(&key_at(Path::new("/unused")), None);
    let version = |t: u64| format!("{} Bitcoin Core version v31.1.0 (release build)\n", iso(t));
    let cases: Vec<(&str, String, bool)> = vec![
        (
            "a whole-chain scan ended 1 h ago",
            full_scan(N, NOW - HOUR),
            false,
        ),
        ("ended exactly 24 h ago", full_scan(N, NOW - DAY), false),
        ("ended 24 h and 1 s ago", full_scan(N, NOW - DAY - 1), true),
        (
            "another wallet's scan",
            full_scan(OTHER_N, NOW - HOUR),
            true,
        ),
        (
            "a load-time catch-up scan (not from genesis)",
            full_scan(N, NOW - HOUR).replace(
                GENESIS,
                "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514",
            ),
            true,
        ),
        (
            "aborted",
            full_scan(N, NOW - HOUR).replace(
                "Rescan completed in           74033ms",
                "Rescan aborted at block 298800. Progress=0.962000",
            ),
            true,
        ),
        (
            "interrupted by shutdown",
            full_scan(N, NOW - HOUR).replace(
                "Rescan completed in           74033ms",
                "Rescan interrupted by shutdown request at block 298800. Progress=0.962000",
            ),
            true,
        ),
        (
            "cut off by a restart: a start, Core starts again, then a completion with no start of its own",
            {
                let full = full_scan(N, NOW - HOUR);
                let start: String = full.lines().take(3).map(|l| format!("{l}\n")).collect();
                format!(
                    "{start}{}{} [{N}] Rescan completed in           12ms\n",
                    version(NOW - HOUR + 10),
                    iso(NOW - HOUR + 20)
                )
            },
            true,
        ),
        (
            "an old whole-chain scan, then a cut one: the cut scan cancels the old end",
            format!(
                "{}{}{} [{N}] Rescan started from block {GENESIS}... (slow variant inspecting all blocks)\n",
                full_scan(N, NOW - 2 * HOUR),
                version(NOW - HOUR),
                iso(NOW - HOUR + 5)
            ),
            true,
        ),
        (
            "a whole-chain scan, then a load-time catch-up: the whole-chain end counts",
            format!(
                "{}{} [{N}] Rescan started from block 000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514... (slow variant inspecting all blocks)\n",
                full_scan(N, NOW - 2 * HOUR),
                iso(NOW - HOUR)
            ),
            false,
        ),
        (
            "fractional seconds (-logtimemicros)",
            full_scan(N, NOW - HOUR).replace("Z [", ".123456Z ["),
            false,
        ),
        (
            "no timestamps (-nologtimestamps)",
            full_scan(N, NOW - HOUR)
                .lines()
                .map(|l| format!("{}\n", &l[21..]))
                .collect(),
            true,
        ),
    ];
    for (i, (case, log, offer)) in cases.iter().enumerate() {
        let dir = scratch(&format!("log-{i}"));
        write_log(&dir, log);
        assert_eq!(
            offers_with(case, &dir.join(".cookie"), none()),
            *offer,
            "{case}"
        );
    }
}

#[test]
fn rescan_ruling_both_older_offers() {
    for (i, (case, record, log, offer)) in [
        (
            "both older than 24 h",
            NOW - DAY - HOUR,
            NOW - DAY - 2 * HOUR,
            true,
        ),
        (
            "record older, log 1 h: the record decides alone (whole-diff r1 C1)",
            NOW - DAY - HOUR,
            NOW - HOUR,
            true,
        ),
        (
            "log older, record 1 h: the record decides",
            NOW - HOUR,
            NOW - DAY - HOUR,
            false,
        ),
        (
            "record older, log 1 h and that pass added a transaction: the record decides",
            NOW - DAY - HOUR,
            NOW - HOUR,
            true,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = scratch(&format!("both-{i}"));
        let cookie = dir.join(".cookie");
        let text = if case.contains("added a transaction") {
            scan_with(N, log, &add_to_wallet(N, log - 1, true))
        } else {
            full_scan(N, log)
        };
        write_log(&dir, &text);
        assert_eq!(
            offers_with(case, &cookie, memory_with(&key_at(&cookie), Some(record))),
            offer,
            "{case}"
        );
    }
}

#[test]
fn rescan_ruling_log_unreadable_record_decides() {
    for (i, (case, unreadable)) in [
        ("no debug.log", false),
        ("debug.log cannot be read (a folder)", true),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = scratch(&format!("unreadable-{i}"));
        if unreadable {
            fs::create_dir_all(dir.join("debug.log")).unwrap();
        }
        let cookie = dir.join(".cookie");
        let key = key_at(&cookie);
        assert!(
            !offers_with(case, &cookie, memory_with(&key, Some(NOW - HOUR))),
            "{case}: a record 1 h old decides"
        );
        assert!(
            offers_with(case, &cookie, memory_with(&key, Some(NOW - DAY - 1))),
            "{case}: an old record decides"
        );
        assert!(
            offers_with(case, &cookie, memory_with(&key, None)),
            "{case}: none"
        );
    }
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

    // Not written: a recent end found at item 5 (no scan ran).
    let records = Arc::new(MemoryRecords::default());
    let dir = scratch("written-found");
    let cookie = dir.join(".cookie");
    write_log(&dir, &full_scan(N, NOW - HOUR));
    assert!(!offers_with("found in debug.log", &cookie, records.clone()));
    assert_eq!(
        records.last(&key_at(&cookie)),
        None,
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
/// import, Core finishes it and debug.log shows a whole-chain scan of N that
/// ended within 24 hours, but item 7 never ran in Refugium. The import's
/// start left a pending line, so the next session offers.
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
    // Core's log: the import's pass and, to be sure the pending line alone
    // decides, a later whole-chain pass that added nothing (it would count
    // without the pending line: the control case).
    let log = format!(
        "{}{}",
        scan_with(
            N,
            NOW - 2 * HOUR + 100,
            &add_to_wallet(N, NOW - 2 * HOUR + 90, true)
        ),
        full_scan(N, NOW - HOUR)
    );
    write_log(&dir, &log);
    assert!(
        !offers_with(
            "control: the same log, no record",
            &cookie,
            Arc::new(MemoryRecords::default())
        ),
        "control"
    );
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
/// "Watch this setup" in the same session offer, and so does the next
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
    // Same session: Core back, Reconnect, Check, "Watch this setup".
    reconnect(&mut node);
    let before = check_and_watch(&mut m, &mut node, &sc);
    assert_offer("same session, after Reconnect", &m, &node, &sc, before);
    // Next session, within 24 h.
    assert!(
        offers_with("the next session", &cookie, Arc::new(FileRecords::at(file))),
        "the offer"
    );
}

/// Whole-diff r1 C1, the open point decided (PROVISIONAL): a debug.log end
/// with no scan record line for N (for example the holder's own
/// `rescanblockchain`) counts only when that whole-chain pass added no
/// transaction to N and Core dropped no log line while it ran: item 7's own
/// stopping pass. The latest whole-chain pass decides.
#[test]
fn rescan_ruling_log_pass_rule() {
    let none = || Arc::new(MemoryRecords::default()) as Arc<dyn ScanRecords>;
    let e = NOW - HOUR;
    let new = add_to_wallet(N, e - 1, true);
    let cases: Vec<(&str, String, bool)> = vec![
        (
            "a hand rescan (one pass) that added nothing",
            full_scan(N, e),
            false,
        ),
        (
            "a hand rescan that added a transaction",
            scan_with(N, e, &new),
            true,
        ),
        (
            "the import's pass added transactions, item 7 never ran",
            scan_with(N, e, &format!("{new}{}", add_to_wallet(N, e - 1, true))),
            true,
        ),
        (
            "the import's pass added, then item 7's pass added nothing",
            format!(
                "{}{}",
                scan_with(N, e - 200, &add_to_wallet(N, e - 201, true)),
                full_scan(N, e)
            ),
            false,
        ),
        (
            "a pass that added nothing, then one that added a transaction",
            format!("{}{}", full_scan(N, e - 200), scan_with(N, e, &new)),
            true,
        ),
        (
            "a pass that only saw transactions already in the wallet",
            scan_with(N, e, &add_to_wallet(N, e - 1, false)),
            false,
        ),
        (
            "a transaction updated, not new (`update`)",
            scan_with(
                N,
                e,
                &add_to_wallet(N, e - 1, false).replace("  ", "  update"),
            ),
            false,
        ),
        (
            "new and updated at once (`newupdate`)",
            scan_with(N, e, &new.replace("  new", "  newupdate")),
            true,
        ),
        (
            "another wallet's new transaction during N's pass",
            scan_with(N, e, &add_to_wallet(OTHER_N, e - 1, true)),
            false,
        ),
        (
            "a new transaction after the pass ended (a payment seen live)",
            format!("{}{}", full_scan(N, e), add_to_wallet(N, e + 5, true)),
            false,
        ),
        (
            "with -logthreadnames, a new transaction inside the pass",
            scan_with(N, e, &new.replace("Z [", "Z [scheduler] [")),
            true,
        ),
        (
            "Core's rate limit dropped lines during the pass ([*] prefix)",
            scan_with(
                N,
                e,
                &format!(
                    "[*] {} [Warning] Excessive logging detected from wallet/wallet.cpp:1109 (AddToWallet): >1048576 bytes logged during the last time window of 3600s. Suppressing logging to disk from this source location until time window resets. Console logging unaffected. Last log entry.\n",
                    iso(e - 2)
                ),
            ),
            true,
        ),
        (
            "Core's rate limit restarted logging during the pass",
            scan_with(
                N,
                e,
                &format!(
                    "{} [Warning] Restarting logging from wallet/wallet.cpp:1109 (AddToWallet): 2000 bytes were dropped during the last 3600s.\n",
                    iso(e - 2)
                ),
            ),
            true,
        ),
        (
            "interleaved: another wallet's pass completes while N's is cut off by a restart",
            {
                let other = full_scan(OTHER_N, e);
                let ours = full_scan(N, e - 30);
                let start: String = ours.lines().take(3).map(|l| format!("{l}\n")).collect();
                format!(
                    "{start}{}{} Bitcoin Core version v31.1.0 (release build)\n{} [{N}] Rescan completed in           12ms\n",
                    other
                        .lines()
                        .take(3)
                        .map(|l| format!("{l}\n"))
                        .collect::<String>(),
                    iso(e - 10),
                    iso(e)
                ) + &other
                    .lines()
                    .skip(3)
                    .map(|l| format!("{l}\n"))
                    .collect::<String>()
            },
            true,
        ),
        (
            "interleaved: both wallets' passes complete, lines mixed",
            {
                let ours: Vec<String> = full_scan(N, e).lines().map(str::to_owned).collect();
                let other: Vec<String> = full_scan(OTHER_N, e).lines().map(str::to_owned).collect();
                ours.iter()
                    .zip(other.iter())
                    .map(|(a, b)| format!("{b}\n{a}\n"))
                    .collect()
            },
            false,
        ),
        (
            "a pass that widened a range (MarkUnusedAddresses), no new transaction",
            scan_with(
                N,
                e,
                &format!(
                    "{} [{N}] MarkUnusedAddresses: Detected a used keypool item at index 0, mark all keypool items up to this item as used\n",
                    iso(e - 1)
                ),
            ),
            true,
        ),
        (
            "the rate limit's lines before the pass started",
            format!(
                "[*] {} [Warning] Excessive logging detected from net.cpp:1 (X): >1048576 bytes logged during the last time window of 3600s.\n{} [Warning] Restarting logging from net.cpp:1 (X): 2000 bytes were dropped during the last 3600s.\n{}",
                iso(e - 300),
                iso(e - 200),
                full_scan(N, e)
            ),
            false,
        ),
    ];
    for (i, (case, log, offer)) in cases.iter().enumerate() {
        let dir = scratch(&format!("pass-rule-{i}"));
        write_log(&dir, log);
        assert_eq!(
            offers_with(case, &dir.join(".cookie"), none()),
            *offer,
            "{case}"
        );
    }
}

/// Item 5's `getwalletinfo` on N holding every descriptor, from `info`
/// (items 2 to 5 scripted: loaded, usable, then `info`, then
/// `listdescriptors`).
fn script_item5_info(sc: &ScriptedCore, info: serde_json::Value) {
    listed(sc);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::GetWalletInfo, info);
    sc.reply(
        Method::ListDescriptors,
        listdescriptors(&desc_texts(&descriptors())),
    );
}

/// Whole-diff r1 C1, rule 2 (PROVISIONAL): with no record line, a valid
/// debug.log pair counts only with RPC now: item 5's `getwalletinfo` shows
/// `scanning` false (else the run ends in Scanning, row E30) and its
/// `lastprocessedblock` at or past the tip the Check read.
#[test]
fn rescan_ruling_log_needs_rpc_now() {
    let mut info = walletinfo(0);
    let behind = {
        info["lastprocessedblock"]["height"] = serde_json::json!(TIP_HEIGHT - 1);
        info.clone()
    };
    let missing = {
        info.as_object_mut().unwrap().remove("lastprocessedblock");
        info.clone()
    };
    let scanning = {
        let mut i = walletinfo(0);
        i["scanning"] = serde_json::json!({ "duration": 60, "progress": 0.4271 });
        i
    };
    for (i, (case, info, offer)) in [
        (
            "lastprocessedblock at the tip, scanning false",
            walletinfo(0),
            Some(false),
        ),
        (
            "lastprocessedblock one block behind the tip",
            behind,
            Some(true),
        ),
        ("no lastprocessedblock", missing, Some(true)),
        ("scanning true", scanning, None),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = scratch(&format!("rpc-now-{i}"));
        let cookie = dir.join(".cookie");
        write_log(&dir, &full_scan(N, NOW - HOUR));
        let (mut node, sc) = node_at(&cookie);
        let mut m = restore_set();
        check_fast(&mut m, &mut node, &sc);
        let before = sc.events().len();
        script_item5_info(&sc, info);
        watch(&mut m, &mut node, &sc);
        match offer {
            Some(true) => assert_offer(case, &m, &node, &sc, before),
            Some(false) => assert_no_offer(case, &m, &node, &sc, before),
            None => {
                assert_eq!(
                    m.step6(&node, Z).state,
                    Step6State::Scanning,
                    "{case}: row E30"
                );
                assert!(!m.scanned(&node), "{case}: \"scanned\" not set");
            }
        }
    }
}

/// Whole-diff r1 C1, rule 1: Refugium's own import or rescan is complete
/// only on Core's RPC evidence: the calls returned without an error, each
/// `rescanblockchain` pass's `stop_height` reached the `lastprocessedblock`
/// of the `getwalletinfo` after it, item 7's rule finished with its cookie
/// read, and the last `getwalletinfo` shows `scanning` false. Without it:
/// Watching with the offer, nothing recorded, the pending line kept; never
/// cleared by debug.log. A second scan of the same wallet that Core refuses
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
    for case in [
        "rescan: all evidence holds",
        "rescan: stop_height null (a reorg)",
        "rescan: stop_height short of lastprocessedblock",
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
                    } else if c.contains("scanning true") {
                        scanning.clone()
                    } else {
                        walletinfo(0)
                    };
                    sc.reply(Method::GetWalletInfo, after);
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
