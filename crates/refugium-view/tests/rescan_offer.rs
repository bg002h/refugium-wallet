//! The rescan ruling 2026-10-21 (UI spec erratum D24-E5): a Connect, a Core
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

use std::time::Duration;

use balance_support::{read, script_read_a};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::{Node, NodeState};
use refugium_view::balance::BalanceModel;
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
    let (mut m, mut node, sc) = offered();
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
