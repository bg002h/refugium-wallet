//! Plan lane D23, D23-5, `restore_watch.rs`: Restore step 6's items 1 to 8,
//! "One setup per session", the elapsed-time display and the inputs every
//! job disables (UI spec §12.1, §4.2.1), over a scripted Core (plan "Test
//! seams"), with step 5 on the real `api::verify` and `api::export`.
//!
//! The model is `refugium_view::restore`; each test drives it as the screens
//! do and reads back what step 6 shows. A run with no reply held runs on the
//! test's thread; a run whose reply a test holds open runs on its own thread
//! (`watch_support::Live`), its progress fed to the model by hand.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use std::sync::Mutex;
use std::time::Duration;

use mr_codec::api::{self, ExportRequest, Io, Network as MrNetwork, Outcome, VerifyRequest};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::JobKind;
use refugium_node::node::{Node, NodeState};
use refugium_node::reply::Reason;
use refugium_view::create::{Consent, Level};
use refugium_view::restore::{self, Amounts, RestoreApi, RestoreModel, Step5State, Step6State};
use serde_json::{Value, json};
use watch_support::*;

fn wallet_of(e: &Event) -> Option<Option<String>> {
    match e {
        Event::Call { wallet, .. } | Event::NamedCall { wallet, .. } => Some(wallet.clone()),
        _ => None,
    }
}

fn params_of(sc: &ScriptedCore, method: Method) -> Vec<Vec<Value>> {
    sc.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Call {
                method: m, params, ..
            } if m == method => Some(params),
            _ => None,
        })
        .collect()
}

fn labels(s: &restore::Step6) -> Vec<&'static str> {
    s.actions.iter().map(|a| a.label).collect()
}

// ---- item 1 ---------------------------------------------------------------------

#[test]
fn watch_item1_name() {
    assert_eq!(restore::wallet_name(SET_ID), N);
    assert_eq!(restore::wallet_name(OTHER_ID), OTHER_N);
    assert!(!N.contains("Refugium"));
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let before = sc.events().len();
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::WalletFile);
    create(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, descriptors().len());
    create_the_wallet(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    let wallet_calls = [
        Method::GetWalletInfo,
        Method::ListDescriptors,
        Method::ImportDescriptors,
        Method::RescanBlockchain,
        Method::ListSinceBlock,
    ];
    for e in events_from(&sc, before) {
        match &e {
            Event::Call {
                method,
                wallet,
                params,
            } => {
                if wallet_calls.contains(method) {
                    assert_eq!(wallet.as_deref(), Some(N), "{method:?} on N");
                } else {
                    assert_eq!(wallet, &None, "{method:?} on the node");
                }
                if *method == Method::LoadWallet {
                    assert_eq!(params, &vec![json!(N)]);
                }
            }
            Event::NamedCall { method, params, .. } => {
                assert_eq!(*method, Method::CreateWallet);
                assert_eq!(params["wallet_name"], json!(N));
            }
            Event::CookieCheck => {}
            Event::ReadCookie => panic!("a run reads no cookie for a Connect"),
        }
        assert!(wallet_of(&e).is_none_or(|w| w.is_none_or(|w| !w.contains("Refugium"))));
    }
}

// ---- items 2 and 3 --------------------------------------------------------------

#[test]
fn watch_item2_listed() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    sc.reply(Method::ListWallets, json!(["other", N]));
    items_4_5(&sc, &[]);
    import_all(&sc, descriptors().len());
    watch(&mut m, &mut node, &sc);
    let calls = calls_from(&sc, before);
    assert_eq!(calls[0], Method::ListWallets);
    assert_eq!(calls[1], Method::GetWalletInfo, "N listed: item 4 next");
    assert!(!calls.contains(&Method::ListWalletDir));
    assert!(!calls.contains(&Method::LoadWallet));
    assert!(!calls.contains(&Method::CreateWallet));
}

#[test]
fn watch_item3_load_or_create() {
    // N in the wallet dir: loadwallet N, then item 4.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    load(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, descriptors().len());
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        calls_from(&sc, before)[..4],
        [
            Method::ListWallets,
            Method::ListWalletDir,
            Method::LoadWallet,
            Method::GetWalletInfo
        ]
    );
    assert_eq!(params_of(&sc, Method::LoadWallet), [vec![json!(N)]]);
    assert!(!sc.calls().contains(&Method::CreateWallet));

    // N not in the wallet dir (another wallet is): createwallet with exactly
    // the five named arguments.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    sc.reply(Method::ListWallets, json!(["other"]));
    sc.reply(
        Method::ListWalletDir,
        json!({ "wallets": [{ "name": "other" }] }),
    );
    watch(&mut m, &mut node, &sc);
    create(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, descriptors().len());
    create_the_wallet(&mut m, &mut node, &sc);
    let named: Vec<_> = sc
        .events()
        .into_iter()
        .filter_map(|e| match e {
            Event::NamedCall {
                method: Method::CreateWallet,
                wallet,
                params,
            } => Some((wallet, params)),
            _ => None,
        })
        .collect();
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].0, None);
    assert_eq!(
        Value::Object(named[0].1.clone()),
        json!({
            "wallet_name": N, "disable_private_keys": true, "blank": true,
            "descriptors": true, "load_on_startup": false,
        })
    );
    assert!(!sc.calls().contains(&Method::LoadWallet));
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
}

#[test]
fn watch_item3_wallet_file_screen_once() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(s.state, Step6State::WalletFile);
    assert_eq!(s.lines, [WALLET_FILE, WALLET_FILE_NEXT]);
    assert_eq!(labels(&s), ["Create the wallet", "Back"]);
    assert!(s.actions.iter().all(|a| a.gate.enabled));
    assert!(
        !sc.calls().contains(&Method::CreateWallet),
        "no call before the answer"
    );
    create(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, descriptors().len());
    create_the_wallet(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);

    // A later run in the session that creates N again shows no screen.
    check(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    to_screen(&sc);
    create(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    assert_eq!(
        calls_from(&sc, before)[..3],
        [
            Method::ListWallets,
            Method::ListWalletDir,
            Method::CreateWallet
        ]
    );

    // Another session whose first run loads N: its first creation still
    // shows the screen.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    load(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    check(&mut m, &mut node, &sc);
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(
        s.state,
        Step6State::WalletFile,
        "before the session's first creation"
    );
    assert_eq!(s.lines, [WALLET_FILE, WALLET_FILE_NEXT]);
}

// ---- item 4 ---------------------------------------------------------------------

#[test]
fn watch_item4_wallet_unusable() {
    for (case, info) in [
        (
            "private_keys_enabled true",
            json!({ "walletname": N, "private_keys_enabled": true, "descriptors": true,
                    "scanning": false, "txcount": 0 }),
        ),
        (
            "descriptors false",
            json!({ "walletname": N, "private_keys_enabled": false, "descriptors": false,
                    "scanning": false, "txcount": 0 }),
        ),
    ] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check(&mut m, &mut node, &sc);
        let before = sc.calls().len();
        listed(&sc);
        sc.reply(Method::GetWalletInfo, info);
        // What a run that went on would get.
        items_4_5(&sc, &[]);
        watch(&mut m, &mut node, &sc);
        let s = m.step6(&node, Duration::ZERO);
        assert_eq!(s.state, Step6State::WalletUnusable, "{case}");
        assert_eq!(s.lines, [unusable(N)], "{case}");
        assert_eq!(
            calls_from(&sc, before),
            [Method::ListWallets, Method::GetWalletInfo],
            "{case}: no further call"
        );
        assert_eq!(node.running(), None, "{case}");
        assert!(!s.continue_enabled, "{case}");
    }
}

#[test]
fn watch_item4_sets_session_setup() {
    // (a) The session's first run that passes item 4 sets it, even when the
    // run then ends before Watching (Core refused at item 5).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    assert_eq!(m.session_setup(), None, "a Check sets none");
    listed(&sc);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.fail(
        Method::GetWalletInfo,
        Failure::Rpc {
            code: -4,
            message: "Wallet is currently rescanning. Abort existing rescan or wait.".into(),
        },
    );
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        m.step6(&node, Duration::ZERO).state,
        Step6State::CoreRefused
    );
    assert_eq!(m.session_setup(), Some(SET_ID));
    // Another setup's Check is now refused "Watch this Refugium" (row E29).
    let other = SetApi::other(2);
    check_other(&mut m, &mut node, &sc, &other);
    assert!(!m.watch_gate(&node).enabled);

    // (b) "Watch this Refugium" alone fixes nothing: Back at item 3's screen
    // (row E8) sets none, so another setup may still be watched.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    to_screen(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::WalletFile);
    assert!(m.back_at_wallet_file(&mut node));
    assert_eq!(m.session_setup(), None, "Back at item 3's screen sets none");
    check_other(&mut m, &mut node, &sc, &other);
    let g = m.watch_gate(&node);
    assert!(g.enabled, "another set id may be watched: {:?}", g.reason);

    // (c) Wallet unusable at item 4 (row E9) sets none.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    listed(&sc);
    sc.reply(
        Method::GetWalletInfo,
        json!({ "walletname": N, "private_keys_enabled": true, "descriptors": true,
                "scanning": false, "txcount": 0 }),
    );
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        m.step6(&node, Duration::ZERO).state,
        Step6State::WalletUnusable
    );
    assert_eq!(m.session_setup(), None, "Wallet unusable sets none");
    check_other(&mut m, &mut node, &sc, &other);
    assert!(m.watch_gate(&node).enabled);
    // That other setup's run passing item 4 makes it the session's setup.
    sc.reply(Method::ListWallets, json!([OTHER_N]));
    items_4_5(&sc, &[]);
    import_all(&sc, 2);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.session_setup(), Some(OTHER_ID));
}

// ---- item 5 ---------------------------------------------------------------------

#[test]
fn watch_item5_scanning() {
    for (progress, p) in [("0.4567", 45), ("0.29", 29), ("0.999", 99)] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check(&mut m, &mut node, &sc);
        listed(&sc);
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let info: Value = serde_json::from_str(&format!(
            "{{\"walletname\": \"{N}\", \"private_keys_enabled\": false, \"descriptors\": true, \
             \"txcount\": 0, \"scanning\": {{\"duration\": 12, \"progress\": {progress}}}}}"
        ))
        .unwrap();
        sc.reply(Method::GetWalletInfo, info);
        watch(&mut m, &mut node, &sc);
        let before = sc.calls().len();
        let s = m.step6(&node, Duration::ZERO);
        assert_eq!(s.state, Step6State::Scanning, "{progress}");
        assert_eq!(s.lines, [scanning(p)], "{progress}: rounded down");
        assert_eq!(labels(&s), ["Check again"]);
        assert!(s.actions[0].gate.enabled);
        assert_eq!(node.running(), None, "the run has ended");
        if p == 45 {
            // Nothing re-reads it by itself: no call in the next 6 seconds.
            let n = sc.events().len();
            std::thread::sleep(Duration::from_secs(6));
            assert_eq!(sc.events().len(), n, "a call after the run ended");
        }
        assert_eq!(sc.calls().len(), before);
    }
}

#[test]
fn watch_item5_missing_by_descriptor() {
    let d = descriptors();
    let third = d[2].descriptor.clone();
    let without_checksum = third.split('#').next().unwrap().to_owned();
    let mut present: Vec<String> = desc_texts(&d).into_iter().filter(|x| *x != third).collect();
    // The third without its checksum is not it; an extra wallet descriptor
    // is left alone.
    present.push(without_checksum);
    present.push("addr(tb1qextra0000000000000000000000000000000)#5y6fhw4u".to_owned());
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &present);
    import_all(&sc, 1);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    let imports = params_of(&sc, Method::ImportDescriptors);
    assert_eq!(imports.len(), 1);
    assert_eq!(
        imports[0],
        vec![
            json!([{ "desc": third, "range": [0, 999], "active": false, "timestamp": watch_support::TIP_TIME }])
        ],
        "only the missing descriptor, with its checksum"
    );
}

/// Rescan ruling 2026-10-21: nothing missing and "scanned" not held gives
/// the offer (item 5a); "Rescan the chain" runs item 5c's rescan.
#[test]
fn watch_item5c_rescan_on_press() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    assert!(!m.scanned(&node), "not held at session start");
    let first = sc.calls().len();
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert!(
        !calls_from(&sc, first).contains(&Method::RescanBlockchain),
        "item 5a: no rescan by itself"
    );
    assert_eq!(m.step6(&node, Duration::ZERO).lines, [OFFER], "the offer");
    let before = sc.calls().len();
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
    live.wait_call(&sc, Method::RescanBlockchain, &mut m, Duration::ZERO);
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(s.state, Step6State::InProgress);
    assert_eq!(
        s.lines.first().map(String::as_str),
        Some(RESCAN),
        "the rescan text, verbatim"
    );
    assert!(s.amber, "in amber");
    assert!(!s.continue_enabled, "Continue disabled until the run ends");
    assert_eq!(m.amounts(&node), Amounts::Rescanning);
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Duration::ZERO);
    assert_eq!(
        calls_from(&sc, before),
        [
            Method::ListWallets,
            Method::GetWalletInfo,
            Method::GetWalletInfo,
            Method::ListDescriptors,
            Method::GetWalletInfo,
            Method::RescanBlockchain,
            Method::GetWalletInfo,
            Method::GetBlockchainInfo,
            Method::ListSinceBlock,
            Method::GetBlockHash,
            Method::GetBlockHeader,
        ]
    );
    assert_eq!(
        params_of(&sc, Method::RescanBlockchain),
        [Vec::<Value>::new()],
        "no arguments: from height 0"
    );
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(s.state, Step6State::Watching);
    assert!(s.continue_enabled);
    assert!(m.scanned(&node));
}

// ---- item 6 ---------------------------------------------------------------------

fn import_object(desc: &str) -> Value {
    json!({ "desc": desc, "range": [0, 999], "active": false, "timestamp": watch_support::TIP_TIME })
}

#[test]
fn watch_item6_import_objects() {
    // Every descriptor missing: one call, one object each in export order.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    let d = descriptors();
    let objects: Vec<Value> = d.iter().map(|w| import_object(&w.descriptor)).collect();
    assert_eq!(
        params_of(&sc, Method::ImportDescriptors),
        [vec![Value::Array(objects)]]
    );
    // mr's own object text, parsed, is the same object.
    // (The timestamp is the run's: block S's median time, MOH R4; mr's is 0.)
    let mut mr: Value =
        serde_json::from_str(&mr_codec::export::import_object(&d[0].descriptor)).unwrap();
    mr["timestamp"] = json!(watch_support::TIP_TIME);
    assert_eq!(mr, import_object(&d[0].descriptor));

    // 1,001 missing: two calls, of 1,000 and 1.
    let (mut node, sc) = connected();
    let other = SetApi::other(1001);
    let mut m = restore_set();
    check_other(&mut m, &mut node, &sc, &other);
    sc.reply(Method::ListWallets, json!([OTHER_N]));
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ImportDescriptors, import_ok(1000));
    sc.reply(Method::ImportDescriptors, import_ok(1));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    watch(&mut m, &mut node, &sc);
    let calls = params_of(&sc, Method::ImportDescriptors);
    assert_eq!(calls.len(), 2);
    let sizes: Vec<usize> = calls
        .iter()
        .map(|p| p[0].as_array().unwrap().len())
        .collect();
    assert_eq!(sizes, [1000, 1]);
    assert_eq!(
        calls[1][0][0],
        import_object(&other.descriptors[1000].descriptor),
        "in the export's order"
    );
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);

    // "scanned" cleared before the first call: from "scanned" held (an
    // earlier run's E13), this run's listdescriptors lacks a descriptor.
    let (mut m, mut node, sc) = watching();
    check(&mut m, &mut node, &sc);
    let all = desc_texts(&descriptors());
    listed(&sc);
    items_4_5(&sc, &all[1..]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(
        Method::ImportDescriptors,
        json!([{ "success": false, "error": { "code": -4, "message": "Wallet is currently rescanning. Abort existing rescan or wait." } }]),
    );
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    live.wait_call(&sc, Method::ImportDescriptors, &mut m, Duration::ZERO);
    assert!(!m.scanned(&node), "cleared before the first import call");
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(
        s.lines.first().map(String::as_str),
        Some(BLOCKFILTER),
        "mr's line first"
    );
    assert_eq!(s.lines.get(1).map(String::as_str), Some(IMPORTING));
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Duration::ZERO);
    assert_eq!(
        m.step6(&node, Duration::ZERO).state,
        Step6State::ImportFailed
    );
    assert!(!m.scanned(&node), "the failed import leaves it cleared");
}

/// Hold the run at `method` (its next scripted call) for 6 seconds: the
/// screen shows `want` and the elapsed-time display, and no other call
/// arrives meanwhile.
fn held_six_seconds(
    case: &str,
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    live: &mut Live,
    method: Method,
    want: &str,
) {
    live.wait_call(sc, method, m, Duration::ZERO);
    let n = sc.events().len();
    let s = m.step6(node, Duration::ZERO);
    assert!(s.lines.iter().any(|l| l == want), "{case}: {:?}", s.lines);
    assert_eq!(s.elapsed, elapsed(0, 0), "{case}: the elapsed-time display");
    assert!(
        !s.lines.iter().any(|l| l.contains('%')),
        "{case}: no percentage"
    );
    std::thread::sleep(Duration::from_secs(6));
    live.pump(m, Duration::ZERO);
    assert_eq!(sc.events().len(), n, "{case}: a call while {method:?} runs");
}

#[test]
fn watch_item6_no_percentage() {
    // (1) While an importdescriptors call runs.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    held_six_seconds(
        "(1) import",
        &mut m,
        &mut node,
        &sc,
        &mut live,
        Method::ImportDescriptors,
        IMPORTING,
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Duration::ZERO);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);

    // (2) While item 5c's first rescanblockchain runs (after the offer).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
    held_six_seconds(
        "(2) item 5c",
        &mut m,
        &mut node,
        &sc,
        &mut live,
        Method::RescanBlockchain,
        RESCAN,
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Duration::ZERO);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);

    // (3) While an item 7 pass's rescanblockchain runs after an import.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
    sc.reply(Method::GetWalletInfo, walletinfo(2));
    let go = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(2));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    held_six_seconds(
        "(3) item 7 pass",
        &mut m,
        &mut node,
        &sc,
        &mut live,
        Method::RescanBlockchain,
        AGAIN,
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Duration::ZERO);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
}

#[test]
fn watch_item6_import_failed() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let n = descriptors().len();
    let mut entries: Vec<Value> = (0..n).map(|_| json!({ "success": true })).collect();
    entries[3] = json!({ "success": false, "error": { "code": -5, "message": "Provided checksum 'aaaaaaaa' does not match computed checksum 'pgrskta0'" } });
    entries[7] = json!({ "success": false, "error": { "code": -1, "message": "Rescan failed for descriptor with timestamp 0. There was an error reading a block from time 1, which is after or within 7200 seconds of key creation, and could contain transactions pertaining to the desc. As a result, transactions and coins using this desc may not appear in the wallet. This error could be caused by pruning or data corruption (see bitcoind log for details) and could be dealt with by downloading and rescanning the relevant blocks (see -reindex option and rescanblockchain RPC)." } });
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ImportDescriptors, Value::Array(entries.clone()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    watch(&mut m, &mut node, &sc);
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(s.state, Step6State::ImportFailed);
    assert_eq!(
        s.lines,
        [
            IMPORT_FAILED.to_owned(),
            entries[3]["error"]["message"].as_str().unwrap().to_owned(),
            entries[7]["error"]["message"].as_str().unwrap().to_owned(),
        ]
    );
    assert_eq!(labels(&s), ["Try again"]);
    assert_eq!(
        sc.calls().last(),
        Some(&Method::ImportDescriptors),
        "the run ends there"
    );
    assert!(s.elapsed.is_empty());
}

// ---- item 7 ---------------------------------------------------------------------

#[test]
fn watch_item7_rescan_rule() {
    // One import call: txcount 2 before it, 5 after; a pass finds 7, the next 7.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(2));
    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
    sc.reply(Method::GetWalletInfo, walletinfo(5));
    let go = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(7));
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(7));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    live.wait_call(&sc, Method::RescanBlockchain, &mut m, Duration::ZERO);
    assert!(
        m.step6(&node, Duration::ZERO)
            .lines
            .iter()
            .any(|l| l == AGAIN)
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, Duration::ZERO);
    assert_eq!(
        calls_from(&sc, before)[6..],
        [
            Method::GetWalletInfo,
            Method::ImportDescriptors,
            Method::GetWalletInfo,
            Method::RescanBlockchain,
            Method::GetWalletInfo,
            Method::RescanBlockchain,
            Method::GetWalletInfo,
            Method::GetBlockchainInfo,
            Method::ListSinceBlock,
            Method::GetBlockHash,
            Method::GetBlockHeader,
        ]
    );
    assert_eq!(
        params_of(&sc, Method::RescanBlockchain),
        [vec![json!(300_000)], vec![json!(300_000)]]
    );
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);

    // Several import calls: one read before the first and one after the last.
    let (mut node, sc) = connected();
    let other = SetApi::other(1001);
    let mut m = restore_set();
    check_other(&mut m, &mut node, &sc, &other);
    let before = sc.calls().len();
    sc.reply(Method::ListWallets, json!([OTHER_N]));
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ImportDescriptors, import_ok(1000));
    sc.reply(Method::ImportDescriptors, import_ok(1));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        calls_from(&sc, before)[6..],
        [
            Method::GetWalletInfo,
            Method::ImportDescriptors,
            Method::ImportDescriptors,
            Method::GetWalletInfo,
            Method::GetBlockchainInfo,
            Method::ListSinceBlock,
            Method::GetBlockHash,
            Method::GetBlockHeader,
        ],
        "txcount 0 then 0: no pass"
    );
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
}

/// Item 7's rule after item 5c's rescan ("Rescan the chain", rescan ruling
/// 2026-10-21).
#[test]
fn watch_5c_txcount() {
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    let before = sc.calls().len();
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    sc.reply(Method::GetWalletInfo, walletinfo(5));
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(9));
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(9));
    observe_empty(&sc);
    rescan_now(&mut m, &mut node, &sc);
    assert_eq!(
        calls_from(&sc, before)[4..],
        [
            Method::GetWalletInfo,
            Method::RescanBlockchain,
            Method::GetWalletInfo,
            Method::RescanBlockchain,
            Method::GetWalletInfo,
            Method::GetBlockchainInfo,
            Method::ListSinceBlock,
            Method::GetBlockHash,
            Method::GetBlockHeader,
        ],
        "5 before the first rescan, 9 after: a second pass; 9 then 9: no third"
    );
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
}

#[test]
fn watch_item7_cookie_after_last_reply() {
    for (case, cookie) in [
        ("unchanged", Ok(())),
        ("removed", Err(Failure::CookieMissing)),
        ("another cookie", Err(Failure::CookieChanged)),
    ] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check(&mut m, &mut node, &sc);
        listed(&sc);
        items_4_5(&sc, &[]);
        import_all_to_cookie(&sc, descriptors().len());
        sc.cookie_check(cookie.clone());
        observe_empty(&sc);
        let before = sc.events().len();
        watch(&mut m, &mut node, &sc);
        let ev = events_from(&sc, before);
        // Item 7's last reply is its last `getwalletinfo`; the cookie read follows it at once
        // (the birth observation's calls come after, W14).
        let last_info = ev
            .iter()
            .rposition(|e| {
                matches!(
                    e,
                    Event::Call {
                        method: Method::GetWalletInfo,
                        ..
                    }
                )
            })
            .unwrap();
        assert_eq!(
            ev[last_info + 1],
            Event::CookieCheck,
            "{case}: the cookie read once more after item 7's last reply, nothing sent"
        );
        match cookie {
            Ok(()) => {
                assert_eq!(
                    m.step6(&node, Duration::ZERO).state,
                    Step6State::Watching,
                    "{case}"
                );
                assert!(m.scanned(&node), "{case}: E13 sets scanned");
                assert_eq!(node.state(), &NodeState::Synced);
            }
            Err(f) => {
                let want = if f == Failure::CookieMissing {
                    Reason::U1 { path: resolve() }
                } else {
                    Reason::U7
                };
                assert_eq!(node.state(), &NodeState::NotReachable(want), "{case}");
                assert!(!m.scanned(&node), "{case}: scanned not set");
                assert_ne!(
                    m.step6(&node, Duration::ZERO).state,
                    Step6State::Watching,
                    "{case}"
                );
                assert_eq!(
                    m.step5(&node).state,
                    Step5State::WaitsForCheck,
                    "{case}: cleared"
                );
                assert!(m.step5(&node).panels.is_empty(), "{case}");
                assert!(m.kept(&node).is_none(), "{case}: no kept results");
            }
        }
    }
}

// ---- item 8 ---------------------------------------------------------------------

#[test]
fn watch_item8_watching() {
    let (m, node, _sc) = watching();
    let s = m.step6(&node, Duration::ZERO);
    assert_eq!(s.state, Step6State::Watching);
    assert!(s.continue_enabled, "Continue opens §12.2");
    assert!(s.actions.is_empty());
    assert!(s.elapsed.is_empty());
    assert_eq!(m.amounts(&node), Amounts::Watching);
}

/// `api::export`'s `height` and `time` per call; the real mr answers.
#[derive(Default)]
struct Heights(Mutex<Vec<(Option<u32>, Option<u32>)>>);

impl RestoreApi for Heights {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        api::verify(req, network, io)
    }
    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        self.0.lock().unwrap().push((req.height, req.time));
        api::export(req, network, io)
    }
}

#[test]
fn watch_each_session_current_tip() {
    // Session 1 at 324,700.
    let api = Heights::default();
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check_at(&mut m, &mut node, &sc, &api, TIP_HEIGHT);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    // Session 2 (a new model and a new Connect) at 324,701: steps 5 and 6 run
    // again at that tip, and the wallet already set up gets the rescan offer
    // (5a), with no rescan by itself (rescan ruling 2026-10-21).
    let (mut node2, sc2) = connected();
    let mut m2 = restore_set();
    check_at(&mut m2, &mut node2, &sc2, &api, TIP_HEIGHT + 1);
    assert_eq!(
        *api.0.lock().unwrap(),
        [
            (Some(324_700), Some(TIP_TIME as u32)),
            (Some(324_701), Some(TIP_TIME as u32))
        ]
    );
    let before = sc2.calls().len();
    script_watching_run(&sc2);
    watch(&mut m2, &mut node2, &sc2);
    assert_eq!(
        calls_from(&sc2, before)[0],
        Method::ListWallets,
        "step 6 runs again"
    );
    assert!(!sc2.calls().contains(&Method::RescanBlockchain));
    assert_eq!(m2.step6(&node2, Duration::ZERO).lines, [OFFER]);
    assert_eq!(m2.step6(&node2, Duration::ZERO).state, Step6State::Watching);
}

// ---- the inputs each job disables ---------------------------------------------------

/// Step 5 Checked and the latest run at "Import failed" (kept results).
fn at_import_failed(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    check(m, node, sc);
    listed(sc);
    items_4_5(sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(
        Method::ImportDescriptors,
        json!([{ "success": false, "error": { "code": -5, "message": "no" } }]),
    );
    watch(m, node, sc);
    assert_eq!(
        m.step6(node, Duration::ZERO).state,
        Step6State::ImportFailed
    );
}

fn assert_gates(
    case: &str,
    m: &RestoreModel,
    c: &refugium_view::create::CreateModel,
    node: &Node,
    line: Option<&str>,
) {
    let gates = [
        ("Restore's Check", m.check_gate(node)),
        ("Watch this Refugium", m.watch_gate(node)),
        ("Try again, Retry and Check again", m.again_gate(node)),
        ("Restore steps 2 to 4's fields", m.inputs_gate(node)),
        ("Create's Mint", c.mint_gate(node)),
        (
            "step 4's consent tick",
            c.consent_offers(node)[0].gate.clone(),
        ),
    ];
    match line {
        Some(line) => {
            assert!(
                !node.can_connect(),
                "{case}: the Node screen's Connect and every Retry"
            );
            assert_eq!(
                node.job_line(),
                Some(line),
                "{case}: the Node screen's fields"
            );
            for (what, g) in gates {
                assert!(!g.enabled, "{case}: {what} enabled");
                assert_eq!(g.reason.as_deref(), Some(line), "{case}: {what}'s line");
            }
        }
        None => {
            assert!(node.can_connect(), "{case}: Connect");
            assert_eq!(node.job_line(), None, "{case}: the fields");
            for (what, g) in gates {
                assert!(g.enabled, "{case}: {what} {:?}", g.reason);
            }
        }
    }
}

#[test]
fn run_inputs_disabled_per_job() {
    // Step 5 Checked, the latest run at "Import failed" (kept results), and
    // Create's example ready to mint with a consent tick offered.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    at_import_failed(&mut m, &mut node, &sc);
    let mut c = create_example();
    c.set_level(Level::Advanced);
    // A tick recorded, its Mint job given back (it never ran).
    let call = c
        .begin_consent(Consent::SameSeed, &mut node)
        .unwrap()
        .unwrap();
    call.abandon(&mut node);
    assert_eq!(c.consent_offers(&node).len(), 1);
    assert_gates("no job", &m, &c, &node, None);

    for kind in JobKind::ALL {
        let case = format!("{kind:?} runs");
        let line = kind.line();
        match kind {
            JobKind::Connect => {
                let t = node.begin_connect(&resolve).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                node.abandon(t);
                // Row E25 cleared steps 5 and 6's results: Check and run again.
                at_import_failed(&mut m, &mut node, &sc);
            }
            JobKind::Check => {
                let call = m.begin_check(&mut node).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                let mut core = sc.clone();
                sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
                let done = big(|| restore::run_check(call, &mut core, &CLOCK, &restore::RealApi));
                m.finish_check(&mut node, done);
                sc.clear();
            }
            JobKind::Run => {
                listed(&sc);
                let go = sc.hold();
                sc.reply(Method::GetWalletInfo, walletinfo(0));
                sc.fail(
                    Method::GetWalletInfo,
                    Failure::Rpc {
                        code: -4,
                        message: "x".into(),
                    },
                );
                let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_again(n));
                live.wait_call(&sc, Method::GetWalletInfo, &mut m, Duration::ZERO);
                assert_gates(&case, &m, &c, &node, Some(line));
                go.send(()).unwrap();
                live.finish(&mut m, &mut node, Duration::ZERO);
                assert_eq!(
                    m.step6(&node, Duration::ZERO).state,
                    Step6State::CoreRefused
                );
            }
            JobKind::Mint => {
                let call = c.begin_mint(&mut node).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                call.abandon(&mut node);
            }
            _ => {
                let t = node.begin_job(kind).unwrap();
                assert_gates(&case, &m, &c, &node, Some(line));
                node.abandon(t);
            }
        }
        assert_gates(&format!("after {kind:?}"), &m, &c, &node, None);
    }
}

// ---- the elapsed-time display ---------------------------------------------------------

#[test]
fn elapsed_display_text() {
    // From the run's first importdescriptors call (item 6); none before it.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    listed(&sc);
    let before_desc = sc.hold();
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
    sc.reply(Method::GetWalletInfo, walletinfo(3));
    let pass = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(3));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
    // Held at item 4's getwalletinfo (the first after listwallets).
    live.wait_call(&sc, Method::GetWalletInfo, &mut m, secs(5));
    assert!(
        m.step6(&node, secs(100)).elapsed.is_empty(),
        "none before the first long call"
    );
    before_desc.send(()).unwrap();
    live.wait_call(&sc, Method::ImportDescriptors, &mut m, secs(1000));
    for (s, h, mm) in [
        (0, 0, 0),
        (59, 0, 0),
        (61, 0, 1),
        (3_599, 0, 59),
        (3_600, 1, 0),
        (37_380, 10, 23),
    ] {
        assert_eq!(
            m.step6(&node, secs(1000 + s)).elapsed,
            elapsed(h, mm),
            "{s} s after the first import call"
        );
    }
    // Item 7's pass is inside it: the start stays the first call's.
    go.send(()).unwrap();
    live.wait_call(&sc, Method::RescanBlockchain, &mut m, secs(2000));
    assert_eq!(
        m.step6(&node, secs(1000 + 3_600)).elapsed,
        elapsed(1, 0),
        "item 7's pass"
    );
    pass.send(()).unwrap();
    live.finish(&mut m, &mut node, secs(5000));
    assert_eq!(m.step6(&node, secs(5000)).state, Step6State::Watching);
    assert!(
        m.step6(&node, secs(5000)).elapsed.is_empty(),
        "gone at row E13"
    );

    // From item 5c's first rescanblockchain (after the offer).
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    script_watching_run(&sc);
    watch(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &desc_texts(&descriptors()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(&sc);
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_rescan(n));
    live.wait_call(&sc, Method::RescanBlockchain, &mut m, secs(200));
    assert_eq!(m.step6(&node, secs(200 + 61)).elapsed, elapsed(0, 1), "5c");
    assert_eq!(
        m.step6(&node, secs(200 + 59)).elapsed,
        elapsed(0, 0),
        "5c, rounded down"
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, secs(300));
    assert!(m.step6(&node, secs(300)).elapsed.is_empty());

    // Both lines go when the run ends by row E14, E18 or E22.
    for (case, reply) in [
        (
            "E14",
            Ok(json!([{ "success": false, "error": { "code": -5, "message": "no" } }])),
        ),
        ("E18", Err(Failure::NoReply)),
        (
            "E22",
            Err(Failure::Rpc {
                code: -1,
                message: "Rescan aborted by user.".into(),
            }),
        ),
    ] {
        let (mut node, sc) = connected();
        let mut m = restore_set();
        check(&mut m, &mut node, &sc);
        listed(&sc);
        items_4_5(&sc, &[]);
        sc.reply(Method::GetWalletInfo, walletinfo(0));
        let go = sc.hold();
        match reply {
            Ok(v) => sc.reply(Method::ImportDescriptors, v),
            Err(f) => sc.fail(Method::ImportDescriptors, f),
        };
        observe_empty(&sc);
        let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_watch(n));
        live.wait_call(&sc, Method::ImportDescriptors, &mut m, Duration::ZERO);
        assert_eq!(
            m.step6(&node, secs(120)).elapsed,
            elapsed(0, 2),
            "{case}: while it runs"
        );
        go.send(()).unwrap();
        live.finish(&mut m, &mut node, secs(130));
        let s = m.step6(&node, secs(130));
        assert!(s.elapsed.is_empty(), "{case}: both lines go");
        assert!(!s.lines.iter().any(|l| l == KEEP_OPEN), "{case}");
    }

    // A new run after row E6 starts its own display (FOLLOWUPS
    // gui-plan-d24-r1-deferred-minors tests M-6): "Try again" at 1,000 s.
    let (mut node, sc) = connected();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc);
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(
        Method::ImportDescriptors,
        json!([{ "success": false, "error": { "code": -5, "message": "no" } }]),
    );
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        m.step6(&node, Duration::ZERO).state,
        Step6State::ImportFailed
    );
    listed(&sc);
    items_4_5(&sc, &[]);
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let go = sc.hold();
    sc.reply(Method::ImportDescriptors, import_ok(descriptors().len()));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    let mut live = Live::start(&mut m, &mut node, &sc, |m, n| m.begin_again(n));
    live.wait_call(&sc, Method::ImportDescriptors, &mut m, secs(1000));
    assert_eq!(
        m.step6(&node, secs(1000 + 61)).elapsed,
        elapsed(0, 1),
        "the new run's own start"
    );
    go.send(()).unwrap();
    live.finish(&mut m, &mut node, secs(1100));
}

// ---- the title line's refuge names (architect-title-line-texts.md §1, W2, W7) --------

/// A finished setup's records for the restore set: card, digest, plates, seat
/// checks, and the optional kit notes and Create draft.
fn setup_records(
    kit_notes: Option<&str>,
    draft: Option<Vec<u8>>,
) -> Vec<refugium_view::saveload::format::Record> {
    use refugium_view::saveload::format::{
        KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_KIT_NOTES, KIND_PLATE,
        KIND_SEAT_CHECK, Record,
    };
    let rec = |kind: u16, tier: u8, text: &str| Record {
        kind,
        tier,
        data: text.as_bytes().to_vec(),
    };
    let mut v = vec![rec(KIND_CARD_TEXT, 2, CARD), rec(KIND_CARD_DIGEST, 2, "")];
    v.push(rec(KIND_PLATE, 1, &format!("@0={PLATE0}")));
    v.push(rec(KIND_PLATE, 1, &format!("@1={PLATE1}")));
    v.push(rec(KIND_SEAT_CHECK, 1, SC0));
    v.push(rec(KIND_SEAT_CHECK, 1, SC1));
    if let Some(n) = kit_notes {
        v.push(rec(KIND_KIT_NOTES, 2, n));
    }
    if let Some(d) = draft {
        v.push(Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: d,
        });
    }
    v
}

/// The kept results' refuge titles after Watch, on a fresh node.
fn kept_refuges(m: RestoreModel) -> (RestoreModel, Vec<String>) {
    let (m, node, _sc) = watching_model(m, check_fast);
    let refuges = m.kept(&node).unwrap().refuges;
    (m, refuges)
}

#[test]
fn setup_roles_known_only_for_a_preset_draft() {
    use refugium_view::create::CreateModel;
    // A Build my own draft: its one-key paths may be an emergency key, so the
    // words keep "or emergency key" (SPEC_preset_multi_role PM-1).
    let own = CreateModel::new();
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup_records(None, Some(own.to_draft()))));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
    // A draft that does not load decides nothing: roles stay unknown.
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup_records(None, Some(b"not a draft".to_vec()))));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
}

#[test]
fn a_loaded_draft_drops_the_setups_names_and_roles() {
    use refugium_view::create::CreateModel;
    let notes = "  refuge 0 \"Savings\" (shape 0, id 3f2a9c01): 1 spending path";
    let mut m = RestoreModel::new();
    let draft = CreateModel::new().to_draft();
    assert!(m.from_setup(&setup_records(Some(notes), Some(draft))));
    // A Restore draft carries neither the kit notes nor the Create draft: the
    // refuge parts are the words, roles unknown (D24-E38).
    let saved = m.to_draft();
    assert!(m.from_draft(&saved));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
}

// ---- restored from 12e93ea5 (RW-1 port) ----

#[test]
fn setup_names_reach_kept() {
    use refugium_view::create::CreateModel;
    // A finished setup whose kit notes name refuge 0: its name.
    let notes = "  refuge 0 \"Savings\" (shape 0, id 3f2a9c01): 1 spending path";
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup_records(Some(notes), None)));
    let (mut m, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Savings"]);
    // A card edit drops the name; roles are not known: the words, W-a.
    assert!(!m.edit_card(""));
    assert!(!m.edit_card(CARD));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
    // W7: a preset-made finished setup with no names: its shape in words,
    // the heirs' own (S-W2 (a)).
    let mut m = RestoreModel::new();
    let mut preset_made = CreateModel::new();
    assert!(preset_made.start_toggle_preset("owner-heir").is_ok());
    let draft = preset_made.to_draft();
    assert!(m.from_setup(&setup_records(None, Some(draft))));
    let (mut m, refuges) = kept_refuges(m);
    // RW-1 (SH-1a): a Shape has no preset entry, so no draft knows its roles (restore/draft.rs
    // sets roles_known false): the words of the unknown-roles case, not "Owner and heir".
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
    assert!(!m.edit_card(""));
    assert!(!m.edit_card(CARD));
    let (_, refuges) = kept_refuges(m);
    assert_eq!(refuges, ["Owner and heir or emergency key"]);
}
