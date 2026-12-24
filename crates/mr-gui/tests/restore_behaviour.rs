//! Plan lane D23, D23-4, `restore_behaviour.rs`: the round's Restore screens
//! (UI §12.1 steps 1 to 5) on Slint's testing backend, over a scripted Core
//! (plan "Test seams") and the real `api::verify` and `api::export`: each
//! step renders the model's texts. The scripted tips are at this computer's
//! clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::field_guard::public_record_refusal_text;
use refugium_view::fixtures;
use refugium_view::restore::RestoreModel;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{
    Clock as SavedWorkClock, OpenFile, OsRandom, SaveServices, StdOps,
};
use refugium_view::saveload::format::{
    KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_PLATE, KIND_STEP, KdfParams, Password, Record,
};
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

/// The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.3).
const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const RECORD0: &str = "[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const SET_ID: &str = "52f7710efc8c50c5";
const DIGEST: &str = "0af3092ecc3e776c";
const TIP_TIME: u64 = 1_790_985_704;
/// RS-04 and RS-05, word for word.
pub(crate) const RS_04: &str = "This is a private key. Refugium Wallet never takes one, and nothing was kept. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
const RS_05: &str = "This saved item held a private key in one of its fields. Refugium Wallet never takes one: that field is now empty. The file still holds the key until you save it again, and so does every copy made before. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

fn now() -> u64 {
    SystemClock.now()
}

/// A Connect that gives Synced, then one Check tip read that passes.
pub(crate) fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

fn app_with(sc: &ScriptedCore) -> AppWindow {
    let (app, installed) = app_installed(sc);
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

/// The window and the round [`shell::install_round`] gave it (not shown).
fn app_installed(sc: &ScriptedCore) -> (AppWindow, shell::Installed) {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    crate::common::redirect_config_env();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    (app, installed)
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no job and no mr call runs. The timer asks to
/// quit at most once (FOLLOWUPS `gui-settle-early-quit-flake`).
fn settle(app: &AppWindow) {
    settle_until(app, |a| {
        !a.global::<NodeBridge>().get_job_running()
            && a.global::<RoundBridge>().get_mr_running() == 0
    });
}

/// MOH R4 checks by itself when the set is complete: press Check only if that did not check.
fn check_unless_auto(app: &AppWindow) {
    pump_until(app, "a job did not end", idle);
    if !app.global::<RestoreBridge>().get_watch_enabled() {
        press(app, "Check");
    }
}

/// Run the event loop until `done` holds (a run waiting at item 3's screen
/// still holds the job lock, so `settle` would wait for ever).
fn settle_until(app: &AppWindow, done: fn(&AppWindow) -> bool) {
    let busy = move |a: &AppWindow| !done(a);
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let still = weak.upgrade().is_some_and(|a| busy(&a));
        if !still || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
    assert!(!busy(app), "the wait did not end");
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

/// Start up (a Connect that gives Synced), then open Restore from the start
/// screen.
fn open_restore(sc: &ScriptedCore) -> AppWindow {
    let app = app_with(sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(app.global::<NodeBridge>().get_state_name(), "Synced");
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::Restore);
    app
}

#[test]
fn restore_screens_render_model() {
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    // Synced: step 1 is skipped (§12.1's table).
    assert_eq!(b.get_step(), 2);
    // The rail's six steps, each spoken "Step <n>, <title>, <state>".
    let labels: Vec<String> = common::dump(&app).into_iter().map(|n| n.label).collect();
    for (n, t) in [
        "Node",
        "Refugium plate",
        "Key plates",
        "Seat checks",
        "Check",
        "Watch wallet",
    ]
    .iter()
    .enumerate()
    {
        let want = format!("Step {}, {t}, ", n + 1);
        assert!(
            labels.iter().any(|l| l.starts_with(&want)),
            "{want}: {labels:?}"
        );
    }

    // Step 2: the two fields, a card line refusal and the digest's.
    assert!(has_label(&app, "Refugium plate strings"));
    assert!(has_label(
        &app,
        "Refugium digest (in your kit notes: 'card digest')"
    ));
    b.invoke_edit_card(SC0.into());
    assert!(has_label(
        &app,
        "Line 1 is not a Refugium plate string: a Refugium plate string begins with mr1."
    ));
    b.invoke_edit_card(CARD.into());
    assert!(!has_label(
        &app,
        "Line 1 is not a Refugium plate string: a Refugium plate string begins with mr1."
    ));
    b.invoke_edit_digest("0af3".into());
    let digest_text = "A Refugium digest is 16 characters, 0 to 9 and a to f, as your kit notes print it after 'card digest'.";
    assert!(has_label(&app, digest_text));
    b.invoke_edit_digest(DIGEST.into());
    assert!(!has_label(&app, digest_text));

    // Step 3: a plate entry, its record refusal, "Add another".
    assert!(b.invoke_open_step(3));
    assert!(has_label(&app, "Add key plate"));
    let i = b.invoke_add_plate();
    assert!(has_label(&app, "Add another"));
    assert_eq!(slint::Model::row_count(&b.get_plates()), 1);
    assert!(has_label(&app, "Key plate"));
    b.invoke_edit_plate(i, RECORD0[..RECORD0.len() - 4].into());
    assert!(has_label(
        &app,
        "Entry 1 is a key from a signing device, but it does not read: the xpub does not read \
         as an xpub (a character is mistyped, so its checksum fails): copy it again from the \
         signer. Enter it as [fingerprint/path] and then the key, with nothing after it."
    ));
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    assert_eq!(b.get_plates().row_data(1).unwrap().refusal, "");

    // Step 4: a seat check's parse error, verbatim; Continue disabled.
    assert!(b.invoke_open_step(4));
    assert!(has_label(&app, "Add seat check"));
    let k = b.invoke_add_seat_check();
    assert!(has_label(&app, "Seat check"));
    b.invoke_edit_seat_check(k, "sc:c400".into());
    let err = mr_codec::seatcheck::parse("sc:c400").unwrap_err();
    assert!(has_label(&app, err), "{err}");
    assert!(!b.get_step4_continue());
    b.invoke_edit_seat_check(k, format!("`--seat-check {SC0}`").into());
    assert!(!has_label(&app, err));
    let l = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(l, SC1.into());
    assert!(b.get_step4_continue());

    // Step 5: Check, then Checked with its text, the two lines and panels,
    // and "Watch this Refugium" enabled.
    assert!(b.invoke_open_step(5));
    // MOH R4: the Check starts by itself once the set is in.
    check_unless_auto(&app);
    settle(&app);
    for t in [
        "mr checked the Refugium plate, the key plates and every seat.",
        "Set id",
        SET_ID,
        "Refugium digest",
        DIGEST,
    ] {
        assert!(common::shows_line(&app, t), "{t}");
    }
    // MOH R4 has no More (RW-6): mr's panels are not on the page, though the model holds them.
    for t in ["What mr printed", "card digest: matches"] {
        assert!(!common::shows_line(&app, t), "{t} is not on R4");
    }
    assert!(by_role(&app, AccessibleRole::Button, "Show details").is_none());
    assert_eq!(
        slint::Model::row_count(&b.get_panels()),
        2,
        "verify's, export's"
    );
    let watch = by_role(&app, AccessibleRole::Button, "Watch this Refugium").unwrap();
    assert!(watch.accessible_enabled().unwrap_or(false));
    assert!(b.get_watch_enabled());

    // Step 1: the Node screen's fields.
    assert!(b.invoke_open_step(1));
    assert!(has_label(&app, "Port"));
    assert!(has_label(&app, "Cookie file"));
}

// ---- D23-5: step 6 --------------------------------------------------------------

const N: &str = "watch-52f7710e";
const WALLET_FILE: &str = "Bitcoin Core's wallet file will hold every public key, address, balance and transaction of this Refugium, unencrypted.";

/// The restore set typed into steps 2 to 4.
fn fill_restore_set(b: &RestoreBridge) {
    b.invoke_edit_card(CARD.into());
    let i = b.invoke_add_plate();
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    let k = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(k, SC0.into());
    let l = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(l, SC1.into());
}

fn usable(txcount: u64) -> serde_json::Value {
    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": txcount,
            "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } })
}

/// The restore set's export at the scripted tip: mr 922027fe gives 34.
const DESCRIPTORS: usize = 34;

#[test]
fn restore_rail_six_steps() {
    let sc = script();
    // Step 6's run: N nowhere, the wallet-file screen, then an import.
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    sc.reply(Method::CreateWallet, json!({ "name": N, "warning": "" }));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(
            (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect(),
        ),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    // Synced: step 1 is skipped; the rail shows six steps, each revisitable.
    assert_eq!(b.get_step(), 2, "step 1 skipped while Synced");
    let titles = [
        "Node",
        "Refugium plate",
        "Key plates",
        "Seat checks",
        "Check",
        "Watch wallet",
    ];
    for (i, t) in titles.iter().enumerate() {
        let n = i + 1;
        let want = if n == 2 {
            format!("Step {n}, {t}, current step")
        } else if n == 1 {
            // S-2: Synced is step 1's result standing: the rail marks it done.
            format!("Step {n}, {t}, reached, done")
        } else {
            format!("Step {n}, {t}, reached")
        };
        let tab = by_role(&app, AccessibleRole::Tab, &want)
            .unwrap_or_else(|| panic!("no rail tab {want:?}"));
        if n != 2 {
            tab.invoke_accessible_default_action();
            assert_eq!(b.get_step(), n as i32, "the rail opens step {n}");
            assert!(b.invoke_open_step(2));
        }
    }
    // Step 6 before any Check: "Watch this Refugium", disabled.
    assert!(b.invoke_open_step(6));
    let w = by_role(&app, AccessibleRole::Button, "Watch this Refugium").unwrap();
    assert!(!w.accessible_enabled().unwrap_or(true));

    // Check, then "Watch this Refugium": step 6 renders the model's texts.
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
    common::watch_screen(&app);
    settle_until(&app, |a| a.global::<RestoreBridge>().get_s6_kind() == 2);
    assert_eq!(b.get_step(), 6, "Watch this Refugium opens step 6");
    assert!(
        common::shows_line(&app, WALLET_FILE),
        "the wallet-file screen"
    );
    assert!(by_role(&app, AccessibleRole::Button, "Create the wallet").is_some());
    assert!(by_role(&app, AccessibleRole::Button, "Back").is_some());
    press(&app, "Create the wallet");
    settle(&app);
    assert!(!has_label(&app, WALLET_FILE));
    assert!(has_label(&app, "Watching"), "the state Watching");
    let c = by_role(&app, AccessibleRole::Button, "Open your Refugium").unwrap();
    assert!(
        c.accessible_enabled().unwrap_or(false),
        "Continue enabled at Watching"
    );
    // The run's last call is the birth observation's (W14), after item 7's last `getwalletinfo`.
    assert_eq!(sc.calls().last(), Some(&Method::GetBlockHeader));
}

/// A monotonic clock the test moves by hand ("Test seams", *Clocks*).
#[derive(Clone, Default)]
struct TestClock(Rc<std::cell::Cell<Duration>>);

impl mr_gui::clock::MonotonicClock for TestClock {
    fn since_start(&self) -> Duration {
        self.0.get()
    }
}

/// Process the window's queued events until `cond` holds (the testing
/// backend's mock time runs no timer by itself).
fn pump_until(app: &AppWindow, what: &str, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        if cond(app) {
            return;
        }
        assert!(Instant::now() < until, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
}

#[test]
fn elapsed_display_redraw_no_call() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    for case in [
        "during a run's import",
        "during item 5c's rescan",
        "during an item 7 pass after an import",
    ] {
        let sc = script();
        sc.reply(Method::ListWallets, json!([N]));
        sc.reply(Method::GetWalletInfo, usable(0));
        sc.reply(Method::GetWalletInfo, usable(0));
        let go;
        let held;
        match case {
            "during a run's import" => {
                sc.reply(
                    Method::ListDescriptors,
                    json!({ "wallet_name": N, "descriptors": [] }),
                );
                common::start_block(&sc);
                sc.reply(Method::GetWalletInfo, usable(0));
                go = sc.hold();
                held = Method::ImportDescriptors;
            }
            "during item 5c's rescan" => {
                // Every exported descriptor present: the export's own text.
                // The first run gives the offer (item 5a); "Rescan the
                // chain" runs from item 2 (rescan ruling 2026-10-21).
                let descs = restore_set_descriptors();
                sc.reply(
                    Method::ListDescriptors,
                    json!({ "wallet_name": N, "descriptors": descs.clone() }),
                );
                sc.reply(Method::ListWallets, json!([N]));
                sc.reply(Method::GetWalletInfo, usable(0));
                sc.reply(Method::GetWalletInfo, usable(0));
                sc.reply(
                    Method::ListDescriptors,
                    json!({ "wallet_name": N, "descriptors": descs }),
                );
                sc.reply(Method::GetWalletInfo, usable(0));
                go = sc.hold();
                held = Method::RescanBlockchain;
            }
            _ => {
                sc.reply(
                    Method::ListDescriptors,
                    json!({ "wallet_name": N, "descriptors": [] }),
                );
                common::start_block(&sc);
                sc.reply(Method::GetWalletInfo, usable(0));
                sc.reply(
                    Method::ImportDescriptors,
                    serde_json::Value::Array(
                        (0..DESCRIPTORS)
                            .map(|_| json!({ "success": true }))
                            .collect(),
                    ),
                );
                sc.reply(Method::GetWalletInfo, usable(2));
                go = sc.hold();
                held = Method::RescanBlockchain;
            }
        }
        match held {
            Method::ImportDescriptors => sc.reply(
                Method::ImportDescriptors,
                serde_json::Value::Array(
                    (0..DESCRIPTORS)
                        .map(|_| json!({ "success": true }))
                        .collect(),
                ),
            ),
            _ => sc.reply(
                Method::RescanBlockchain,
                json!({ "start_height": 0, "stop_height": 324_700 }),
            ),
        };
        sc.reply(
            Method::GetWalletInfo,
            usable(if case.contains("item 7") { 2 } else { 0 }),
        );
        common::observe_empty(&sc);

        let clock = TestClock::default();
        crate::common::redirect_config_env();
        let app = AppWindow::new().unwrap();
        common::quiet_settings();
        app.window()
            .set_size(slint::LogicalSize::new(1440.0, 40000.0));
        std::mem::forget(shell::install(
            &app,
            fixtures::profiles(),
            Box::new(sc.factory()),
            Rc::new(clock.clone()),
        ));
        app.show().unwrap();
        shell::start_up_connect(&app);
        pump_until(&app, "the start-up Connect", idle);
        by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
        let b = app.global::<RestoreBridge>();
        fill_restore_set(&b);
        assert!(b.invoke_open_step(5));
        check_unless_auto(&app);
        pump_until(&app, "the Check", |a| {
            idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
        });
        press(&app, "Watch this Refugium");
        common::watch_save(&app);
        assert!(b.invoke_open_step(6));
        if case.contains("5c") {
            pump_until(&app, &format!("{case}: the offer"), |a| {
                idle(a) && has_label(a, "Rescan the chain")
            });
            press(&app, "Rescan the chain");
        }
        let sc2 = sc.clone();
        pump_until(&app, &format!("{case}: the held call"), move |a| {
            sc2.calls().last() == Some(&held) && has_label(a, "Elapsed: 0 h 00 min")
        });
        assert!(
            has_label(
                &app,
                "Core is scanning; this can take hours; keep Refugium Wallet open."
            ),
            "{case}"
        );
        let n = sc.events().len();
        // The test clock first: nothing redraws by itself.
        clock.0.set(Duration::from_secs(61));
        assert!(
            has_label(&app, "Elapsed: 0 h 00 min"),
            "{case}: no redraw before the timer"
        );
        // Then the mock time fires the once-a-minute redraw.
        i_slint_backend_testing::mock_elapsed_time(Duration::from_secs(61));
        assert!(
            has_label(&app, "Elapsed: 0 h 01 min"),
            "{case}: step 6's line after the redraw"
        );
        assert!(!has_label(&app, "Elapsed: 0 h 00 min"), "{case}");
        assert_eq!(
            sc.events().len(),
            n,
            "{case}: the ScriptedCore received a call meanwhile"
        );
        go.send(()).unwrap();
        pump_until(&app, &format!("{case}: the run's end"), idle);
        assert!(has_label(&app, "Watching"), "{case}");
        assert!(
            !has_label(&app, "Elapsed: 0 h 01 min"),
            "{case}: the lines go"
        );
    }
}

/// The restore set's 34 exported descriptors, as `listdescriptors` entries.
fn restore_set_descriptors() -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(TIP_TIME as u32),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let o = mr_codec::api::export(req, Network::Signet, &mut io);
            let d = o.result.unwrap().1;
            assert_eq!(d.len(), DESCRIPTORS);
            d.into_iter()
                .map(|w| json!({ "desc": w.descriptor }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

// ---- rescan ruling 2026-10-21 (UI erratum D24-E6) ------------------------------------

/// UI §12.1 item 5a: the rescan offer (wording ratified, Brian 2026-10-21
/// ratification batch).
const OFFER: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours. If a scan was cut short, amounts and addresses can miss payments. A rescan scans the whole chain again: hours without -blockfilterindex=1, and amounts and addresses wait until it ends. You can go on watching without one.";
/// UI §12.2 "The offer note" (wording ratified, Brian 2026-10-21
/// ratification batch).
const NOTE: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours, so these amounts and addresses can miss payments. Restore, step 6, offers a rescan.";

/// Items 2 to 5 on a loaded N holding every exported descriptor.
fn script_all_present(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": restore_set_descriptors() }),
    );
}

fn rescan_calls(sc: &ScriptedCore) -> usize {
    sc.calls()
        .iter()
        .filter(|m| **m == Method::RescanBlockchain)
        .count()
}

/// A new session on a wallet N from an earlier one: Check, then "Watch this
/// setup", which gives Watching with the offer.
fn offered_window(sc: &ScriptedCore) -> AppWindow {
    let app = open_restore(sc);
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    settle(&app);
    assert_eq!(b.get_step(), 6);
    assert!(has_label(&app, "Watching"), "the state Watching");
    assert!(has_label(&app, OFFER), "the offer on step 6");
    assert_eq!(rescan_calls(sc), 0, "no rescan until pressed");
    app
}

#[test]
fn rescan_ruling_offer_on_step6() {
    // The offer, its button, Continue; pressing runs exactly one rescan.
    let sc = script();
    script_all_present(&sc);
    let app = offered_window(&sc);
    let r = by_role(&app, AccessibleRole::Button, "Rescan the chain").expect("the offer's button");
    assert!(r.accessible_enabled().unwrap_or(false), "enabled");
    let c = by_role(&app, AccessibleRole::Button, "Open your Refugium").unwrap();
    assert!(c.accessible_enabled().unwrap_or(false), "Continue enabled");
    script_all_present(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::RescanBlockchain,
        json!({ "start_height": 0, "stop_height": 324_700 }),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    press(&app, "Rescan the chain");
    settle(&app);
    assert_eq!(rescan_calls(&sc), 1, "exactly one rescan: {:?}", sc.calls());
    assert!(has_label(&app, "Watching"));
    assert!(!has_label(&app, OFFER), "no offer once the rescan ended");
    assert!(by_role(&app, AccessibleRole::Button, "Rescan the chain").is_none());

    // Declined: Open your Refugium opens the dashboard, which reads and shows the note.
    let sc = script();
    script_all_present(&sc);
    let tip = json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    });
    sc.reply(Method::GetBlockchainInfo, tip);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply_text(Method::ListUnspent, "[]");
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00000000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
    let app = offered_window(&sc);
    press(&app, "Open your Refugium");
    settle(&app);
    assert_eq!(route(&app), Route::Dashboard);
    assert!(has_label(&app, NOTE), "the offer note on Balance");
    assert!(has_label(&app, "Confirmed"), "Balance shows amounts");
    assert_eq!(rescan_calls(&sc), 0, "declined: nothing rescans");
}

// ---- PR D, lock diagnostics (UI erratum D24-E10, ratified, Brian 2026-10-21
// ratification batch) ------------------------------------------------------------

/// Erratum D24-E10 on the window: "Watch this Refugium" while another Refugium
/// holds the scan record's lock shows, after the wait, who holds it and a
/// Cancel button; Cancel refuses the import (row E39) with the cancelled
/// text and Retry, and nothing is imported.
#[test]
fn lock_diag_wait_and_cancel_on_step6() {
    use std::io::Write;

    use refugium_view::restore::lock_diag::{Holder, this_host, try_lock};
    use refugium_view::restore::scan_record::FileRecords;

    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lock-diag-gui");
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join("config").join("refugium");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("scan-records");
    let lock = folder.join("scan-records.lock");
    // Another Refugium (this process, by its holder line) holds the lock.
    let mut held = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock)
        .unwrap();
    try_lock(&held).unwrap();
    held.write_all(Holder::this_process().text().as_bytes())
        .unwrap();

    let sc = script();
    // Items 2 to 5 on a loaded N holding nothing, then item 6's txcount read.
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));

    let (app, installed) = app_installed(&sc);
    installed.restore.set_scan_records(std::sync::Arc::new(
        FileRecords::at(file.clone())
            .with_pacer(std::sync::Arc::new(mr_gui::round_timers::LockPause))
            .with_show_after(Duration::from_millis(50)),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    settle_until(&app, |a| {
        by_role(a, AccessibleRole::Button, "Cancel").is_some()
    });
    let me = Holder::this_process();
    let lead = format!(
        "Another Refugium Wallet is writing its scan record, so this one is waiting for its lock file, {}.",
        lock.display()
    );
    assert!(common::shows_line(&app, &lead), "the wait's lead");
    let holder = format!(
        "The lock is held by Refugium Wallet process {} on this computer ({}), which is still running.",
        me.pid,
        this_host()
    );
    assert!(
        common::shows_line(&app, &holder),
        "who holds it, still running"
    );
    assert!(
        common::shows_line(
            &app,
            "Cancel stops waiting and leaves the scan record as it is."
        ),
        "what Cancel does"
    );
    let c = by_role(&app, AccessibleRole::Button, "Cancel").unwrap();
    assert!(c.accessible_enabled().unwrap_or(false), "Cancel enabled");
    press(&app, "Cancel");
    settle(&app);
    let text = format!(
        "Refugium Wallet did not write its scan record, {}: you cancelled the wait for its lock file. \
         It did not start the scan: without that record, a scan cut short could later count as \
         finished. Try again when the other Refugium Wallet has let go of the lock.",
        file.display()
    );
    assert!(common::shows_line(&app, &text), "row E39's cancelled text");
    assert!(
        by_role(&app, AccessibleRole::Button, "Retry").is_some(),
        "Retry (row E6)"
    );
    assert!(by_role(&app, AccessibleRole::Button, "Cancel").is_none());
    assert!(
        !sc.calls().contains(&Method::ImportDescriptors),
        "nothing imported: {:?}",
        sc.calls()
    );
    drop(held);
}

// ---- Ratification batch (Brian 2026-10-21): items 15, 29 and 36 ---------------------

/// Ratification batch item 15 (erratum D24-E10, amended): while step 6
/// waits for the scan record's lock and the lock file names a process on
/// this computer that is no longer running, step 6 says another process
/// holds the lock now, not that the holder stopped.
#[test]
fn ratify_item_15_lock_holder_gone_text() {
    use std::io::Write;

    use refugium_view::restore::lock_diag::{Holder, this_host, try_lock};
    use refugium_view::restore::scan_record::FileRecords;

    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ratify-item-15-gui");
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join("config").join("refugium");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("scan-records");
    let lock = folder.join("scan-records.lock");
    // The lock is held, and its file names this process's id with another
    // start time: a process on this computer that is no longer running.
    let me = Holder::this_process();
    let gone = Holder {
        pid: me.pid,
        start: Some(me.start.expect("this process's start time") + 1),
        host: this_host(),
    };
    let mut held = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock)
        .unwrap();
    try_lock(&held).unwrap();
    held.write_all(gone.text().as_bytes()).unwrap();

    let sc = script();
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));

    let (app, installed) = app_installed(&sc);
    installed.restore.set_scan_records(std::sync::Arc::new(
        FileRecords::at(file)
            .with_pacer(std::sync::Arc::new(mr_gui::round_timers::LockPause))
            .with_show_after(Duration::from_millis(50)),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    settle_until(&app, |a| {
        by_role(a, AccessibleRole::Button, "Cancel").is_some()
    });
    let holder = format!(
        "The lock file names Refugium Wallet process {} on this computer ({}), which is no longer running, so another process holds the lock now.",
        me.pid,
        this_host()
    );
    assert!(
        common::shows_line(&app, &holder),
        "who holds it, named process gone"
    );
    let old = format!(
        "The lock is held by Refugium Wallet process {} on this computer ({}), which is no longer \
         running.",
        me.pid,
        this_host()
    );
    assert!(!common::shows_line(&app, &old), "the old text");
    press(&app, "Cancel");
    settle(&app);
    drop(held);
}

/// Ratification batch item 29 (erratum D24-E11): with no card string typed,
/// step 5's Check is disabled and says why, beside and under it.
#[test]
fn ratify_item_29_check_waits_for_card() {
    const WAITS: &str = "Check waits for the Refugium plate: type or paste its strings at step 2.";
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(!b.get_check_enabled(), "Check enabled with no card");
    let check = by_role(&app, AccessibleRole::Button, "Check").expect("Check");
    assert!(!check.accessible_enabled().unwrap_or(true));
    assert_eq!(check.accessible_description().unwrap(), WAITS);
    assert!(has_label(&app, WAITS), "no gate text under Check");
    // A card line: the text goes.
    b.invoke_edit_card(CARD.into());
    assert!(!has_label(&app, WAITS));
}

/// Ratification batch item 36 (erratum D24-E8, amended): step 5's "Checked,
/// not every seat tied" says, before Watch, that Receive can refuse to give
/// an address until the seat checks are added.
#[test]
fn ratify_item_36_not_tied_warns_receive() {
    const NOT_TIED: &str = "mr checked the Refugium plate and the key plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again.";
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    // The card and both plates, no seat check.
    b.invoke_edit_card(CARD.into());
    let i = b.invoke_add_plate();
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(common::shows_line(&app, NOT_TIED), "{}", b.get_s5_text());
    let tie = b.get_s5_tie();
    assert!(tie.contains("seats @0, @1 are only filled"), "{tie}");
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
}

/// Every step of Restore, empty, filled, checked and watching, at 1440 x 900
/// and 1440 x 700: the wheel brings the step's last control inside the page.
#[test]
fn restore_every_step_last_control_reachable() {
    let hs = [900.0f32, 700.0];
    let mut errs = Vec::new();
    let sc = script();
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    sc.reply(Method::CreateWallet, json!({ "name": N, "warning": "" }));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(
            (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect(),
        ),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    for n in 1..=6 {
        assert!(b.invoke_open_step(n), "step {n} does not open");
        settle(&app);
        errs.extend(common::last_control_errors(&app, &format!("step {n}"), &hs));
    }
    fill_restore_set(&b);
    for n in 2..=4 {
        assert!(b.invoke_open_step(n));
        settle(&app);
        errs.extend(common::last_control_errors(
            &app,
            &format!("step {n} filled"),
            &hs,
        ));
    }
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 5 checked", &hs));
    common::watch_screen(&app);
    settle_until(&app, |a| a.global::<RestoreBridge>().get_s6_kind() == 2);
    errs.extend(common::last_control_errors(&app, "step 6 wallet file", &hs));
    press(&app, "Create the wallet");
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 6 Watching", &hs));
    assert!(errs.is_empty(), "{errs:#?}");
}

// ---- W3b and W3d (walk 2026-11-17): step 6 says what comes next and what
// the watch wallet holds ----------------------------------------------------------

const WALLET_FILE_NEXT: &str = "Press 'Create the wallet' to create it in Bitcoin Core and start watching this Refugium. 'Back' creates nothing.";
const CONTINUE_WAITS: &str =
    "Open your Refugium works once Bitcoin Core is watching this Refugium.";
const HOLDS_NONE: &str =
    "When this run ended, this Refugium's watch wallet in Bitcoin Core held no transactions.";

#[test]
fn w3b_w3d_step6_says_what_next() {
    let sc = script();
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    sc.reply(Method::CreateWallet, json!({ "name": N, "warning": "" }));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(
            (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect(),
        ),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    common::watch_screen(&app);
    settle_until(&app, |a| a.global::<RestoreBridge>().get_s6_kind() == 2);
    // W3b: the wallet-file screen says what to press, and why Continue is off.
    assert!(
        common::shows_line(&app, WALLET_FILE),
        "the wallet-file screen"
    );
    assert!(
        common::shows_line(&app, WALLET_FILE_NEXT),
        "W3b: the screen says what comes next"
    );
    assert!(
        common::shows_line(&app, CONTINUE_WAITS),
        "W3b: why Continue is disabled"
    );
    press(&app, "Create the wallet");
    settle(&app);
    assert!(has_label(&app, "Watching"), "the state Watching");
    // W3d: Watching says what the watch wallet holds; Continue's reason goes.
    assert!(
        common::shows_line(&app, HOLDS_NONE),
        "W3d: what the wallet holds"
    );
    assert!(
        !common::shows_line(&app, CONTINUE_WAITS),
        "no reason once enabled"
    );
}

// ---- W3a (walk 2026-11-17; Brian Q1 (a), Q2 (a)): step 5 above its fold -----

/// The read-only text elements whose label is exactly `line` (a block of its
/// own, not one line of a panel's text).
fn blocks_of(app: &AppWindow, line: &str) -> Vec<ElementHandle> {
    let mut found = Vec::new();
    use i_slint_backend_testing::ElementRoot;
    app.root_element().visit_descendants(|e| {
        if e.accessible_read_only() == Some(true) && e.accessible_label().is_some_and(|l| l == line)
        {
            found.push(e);
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    found
}

/// Every line of every multi-line read-only text on the screen that begins
/// with `prefix` (the lines of mr's panels, wherever they are shown).
fn panel_lines_with(app: &AppWindow, prefix: &str) -> Vec<String> {
    let mut found = Vec::new();
    use i_slint_backend_testing::ElementRoot;
    app.root_element().visit_descendants(|e| {
        if e.accessible_read_only() == Some(true) {
            for l in e.accessible_label().unwrap_or_default().split('\n') {
                if l.starts_with(prefix) && !found.iter().any(|f| f == l) {
                    found.push(l.to_owned());
                }
            }
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    found
}

/// R11: in Checked, not every seat tied, with "Show details" closed, verify's
/// `verify: passed, but ` line stands above it as its own block
/// (`restore-s5-tie`).
#[test]
fn restore_not_tied_line_above_the_fold() {
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    b.invoke_edit_card(CARD.into());
    let i = b.invoke_add_plate();
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    let tie = panel_lines_with(&app, "verify: passed, but ");
    assert_eq!(tie.len(), 1, "precondition: verify's tie line: {tie:?}");
    let blocks = blocks_of(&app, &tie[0]);
    assert_eq!(
        blocks.len(),
        1,
        "W3a Q2: the tie line is a block above the fold"
    );
    let watch = by_role(&app, AccessibleRole::Button, "Watch this Refugium").expect("Watch");
    assert!(
        blocks[0].absolute_position().y < watch.absolute_position().y,
        "the tie line stands above \"Watch this Refugium\""
    );
}

/// Test-network practice values of mr e4a122f1's own test fixtures: an
/// addendum's card, its two keys and seat checks, and a wrong plate for seat
/// @1, which only its parent uses.
const ADDENDUM: &str =
    "mr1prft47vdtdk4rngupqsyggyqpqrrzft027ejqpqggqpsgvzzshsjxce4v2j50ksey54lqj70usz4jz";
const ADDENDUM_PLATES: [&str; 3] = [
    "mk1qp8fwcpqqsq6yd0wwk63yqehlcpue0vssqygrqyqsqygrqyqsqyqgdv8e7ahmdvsnjp4u9jwq9zk2c4509y7xjzn77me6rtaud9q08dm532c mk1qp8fwcppwtwjud3m927cz5d0xw264zgrjf0st59e0sagu3zgp6dsyd2zlzw2yk4f6zd770e5nrx66tnfvjfr5hvzwgrdlu6hslmqnmy6v",
    "[8d8cd58a/270028'/1'/0']tpubDCSyV8fcd1oNEcJw79V5UU7W7FfDM23aWhfGsthryftxeZ2A8eqwpNAAzqSHhNr83JRh68uHnK9tDyz478dHvFyznU8LLcqV7DfAWZAVws1",
    "[2a3ed0c9/270028'/1'/3']tpubDDph5qffE6cweGfhTzhVbQiUtvgniirkXjEQcF1Yb2iEGnxhR1k4tguXpDxJj5mcC6AUHco8C1G6TGZ99hHoUVvycDGpDG8QJ11Mp8Kgpwu",
];
const ADDENDUM_CHECKS: [&str; 2] = [
    "40ca06694f00706b:@0=sc:2c41-6409-109f-8dda-10e7-45b2-b4db-3088",
    "40ca06694f00706b:@3=sc:6852-91fb-3b64-cec8-71d8-1bbc-e6de-7d02",
];

const NOT_COMPARED: &str =
    "Checked, but not everything was compared. mr's message below names what is missing.";
const NOT_EVERYTHING: &str =
    "verify: passed, but not everything you gave was compared: the lines above name what was not";
const FOREIGN_CHECK: &str = "0000000000000000:@1=sc:1535-1c29-55a4-1356-e4c9-f3ab-e9cb-9313";

/// Restore with the addendum, `plates`, and `checks` before its own two seat
/// checks: the check that runs by itself opens step 5. With another
/// Refugium's seat check none does, and the holder presses Check.
fn addendum_checked(sc: &ScriptedCore, plates: &[&str], checks: &[&str]) -> AppWindow {
    let app = open_restore(sc);
    let b = app.global::<RestoreBridge>();
    b.invoke_edit_card(ADDENDUM.into());
    for plate in plates {
        let i = b.invoke_add_plate();
        b.invoke_edit_plate(i, (*plate).into());
    }
    for value in checks.iter().chain(&ADDENDUM_CHECKS) {
        let i = b.invoke_add_seat_check();
        b.invoke_edit_seat_check(i, (*value).into());
    }
    settle(&app);
    if !checks.is_empty() {
        assert!(b.invoke_open_step(5));
        press(&app, "Check");
        settle(&app);
    }
    assert_eq!(b.get_step(), 5, "that check shows its result at step 5");
    app
}

/// Step 5 shows `lines`, each as one block of its own, whole and in this
/// order, then "Watch this Refugium", which is on.
#[track_caller]
fn blocks_then_watch(app: &AppWindow, lines: &[&str]) {
    let mut end = 0.0;
    for line in lines {
        let blocks = blocks_of(app, line);
        assert_eq!(blocks.len(), 1, "{line:?} is one block above the fold");
        let (y, h) = (blocks[0].absolute_position().y, blocks[0].size().height);
        assert!(
            y >= end && h > 0.0,
            "{line:?} at {y}, {h} high, after {end}"
        );
        end = y + h;
    }
    let watch = by_role(app, AccessibleRole::Button, "Watch this Refugium").expect("Watch");
    assert!(watch.absolute_position().y >= end);
    let b = app.global::<RestoreBridge>();
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
}

/// mr passed without comparing everything (here a wrong plate at a seat this
/// Refugium does not use): the check that runs by itself opens step 5, which
/// says so in amber, never "mr checked ... every seat.", with mr's lines that
/// name that plate and then its last line, verbatim, as blocks above "Watch
/// this Refugium", which stays on.
#[test]
fn restore_not_everything_compared_line_above_the_fold() {
    let sc = script();
    let app = addendum_checked(&sc, &ADDENDUM_PLATES, &[]);
    let b = app.global::<RestoreBridge>();
    assert!(b.get_s5_amber());
    assert!(!common::shows_line(
        &app,
        "mr checked the Refugium plate, the key plates and every seat."
    ));
    assert_eq!(b.get_s5_tie(), NOT_EVERYTHING);
    // The wrong plate is this set's first entry.
    blocks_then_watch(
        &app,
        &[
            NOT_COMPARED,
            "plate 1 → seat @1",
            "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it",
            "seat @1 (letter C): sits in no shape of this card",
            NOT_EVERYTHING,
        ],
    );
}

/// A practice card that carries its keys (refugium-view's `restore_check` has
/// it too) given with its digest and no key plate: mr passes plainly, and step
/// 5 says in amber which seats' plates it never compared, on both pages that
/// show the result, with no mark at steps 3 and 5.
#[test]
fn restore_card_with_keys_names_the_seats_without_a_plate() {
    const CARD_WITH_KEYS: &str = "mr1p7maa3gqy9qqsyzqppyh6hkvsqyzpqqxppsgsc97vgmrx43fk5fqxdaspzh993tc0qnp7g8qr5kcvgyeltt mr1p7maa3gxstu2g6s5k0utaksw7zlq8kkfgld0ltjkgga7j3h6g25xffsza9sstn7zcy4nase45nt98vuh0zy mr1p7maa3gfwk2u6mtzqhhmesjqe3fvs4lr2v2tf7gy38rz56xq6mdusjc5k3gy3wqshs7j495phsxjjujtgud mr1p7maa3gd7nqaq6lnn27tw3nrn59ss7z32jqdaylxnjyq644ks5yrsl7v8ajdjw6e3nmftxs9wzna8tnyxll mr1p7maa3gs7uplhnd74pkhkah8453e92lmvltrgry035euyg0py6jps5jl8hdx6zxqywwrvgy4648atvwdnep mr1p7maa3gk8h9f8gptkppt00qe58x82f2psz9ln2sm2vhdd99t82kfpg68e63zl9qttlqnw988fgt2v5np";
    const SEATS: &str = "Not checked: the key plates of seat @0 (SEED B), seat @1 (SEED C) and seat @2 (SEED F). No plate or key record of these seats was compared, so their plates can be wrong, unreadable or missing. Add them at step 3 and check again.";
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    b.invoke_edit_digest("5224367b3a733b98".into());
    b.invoke_edit_card(CARD_WITH_KEYS.replace(' ', "\n").into());
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_s5_amber());
    assert!(!common::shows_line(
        &app,
        "mr checked the Refugium plate, the key plates and every seat."
    ));
    assert_eq!(b.get_s5_tie(), "");
    blocks_then_watch(
        &app,
        &[
            "mr checked the Refugium plate, but not every key plate.",
            SEATS,
        ],
    );
    let marks: Vec<i32> = b.get_rail().iter().map(|r| r.status).collect();
    assert_eq!((marks[2], marks[4]), (0, 0), "{marks:?}");
    app.global::<mr_gui::ui::ShellBridge>()
        .invoke_navigate(Route::RailPlates);
    assert!(common::shows_line(&app, SEATS));
}

/// The same wrong plate with no seat check given: step 5 does not say the key
/// plates were checked, keeps the Receive warning and the seat-check advice,
/// and names the plate above mr's last line and "Watch this Refugium".
#[test]
fn restore_not_tied_names_the_wrong_plate_above_the_fold() {
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    b.invoke_edit_card(ADDENDUM.into());
    for plate in ADDENDUM_PLATES {
        let i = b.invoke_add_plate();
        b.invoke_edit_plate(i, plate.into());
    }
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_s5_amber());
    assert!(
        !b.get_s5_text()
            .contains("mr checked the Refugium plate and the key plates"),
        "{}",
        b.get_s5_text()
    );
    let tie = b.get_s5_tie();
    assert!(tie.contains("seats @0, @3 are only filled"), "{tie}");
    blocks_then_watch(
        &app,
        &[
            "mr checked the Refugium plate, but not every key plate and not every seat. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. mr's message below names what was not compared.",
            "plate 1 → seat @1",
            "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it",
            "seat @1 (letter C): sits in no shape of this card",
            &tie,
        ],
    );
}

/// The Plates page repeats step 5's result: its sentence, mr's lines that name
/// what was not compared, and mr's last line.
#[test]
fn plates_page_repeats_the_lines_naming_what_was_not_compared() {
    let sc = script();
    let app = addendum_checked(&sc, &ADDENDUM_PLATES, &[]);
    let tie = app.global::<RestoreBridge>().get_s5_tie();
    app.global::<mr_gui::ui::ShellBridge>()
        .invoke_navigate(Route::RailPlates);
    assert_eq!(route(&app), Route::RailPlates);
    for line in [
        "plate 1 → seat @1",
        "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it",
        "seat @1 (letter C): sits in no shape of this card",
        &tie,
    ] {
        assert!(common::shows_line(&app, line), "{line}");
    }
}

/// Verify and the export both warn of another Refugium's seat check: step 5
/// shows the warning once, above mr's last line.
#[test]
fn restore_warning_of_both_calls_shown_once() {
    let sc = script();
    let app = addendum_checked(&sc, &ADDENDUM_PLATES[1..], &[FOREIGN_CHECK]);
    let warning = "warning: `--seat-check` value 1 names no card given here, so it checks nothing";
    let panels = app.global::<RestoreBridge>().get_panels();
    assert_eq!(panels.row_count(), 2, "precondition: verify and the export");
    blocks_then_watch(&app, &[NOT_COMPARED, warning, NOT_EVERYTHING]);
}

/// The real check, where verify and the export both print one more warning.
struct WarnsTwiceApi;

impl refugium_view::restore::RestoreApi for WarnsTwiceApi {
    fn verify(
        &self,
        req: mr_codec::api::VerifyRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<()> {
        let mut o = refugium_view::restore::RealApi.verify(req, network, io);
        o.report.warn("a warning of both calls");
        o
    }

    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        let mut o = refugium_view::restore::RealApi.export(req, network, io);
        o.report.warn("a warning of both calls");
        o
    }
}

/// A warning verify and the export both print, which no line of step 5 above it
/// repeats, shows once.
#[test]
fn restore_warning_of_both_calls_shown_once_when_checked() {
    let sc = script();
    mr_gui::restore_round::set_test_api(Some(std::sync::Arc::new(WarnsTwiceApi)));
    let app = addendum_checked(&sc, &ADDENDUM_PLATES[1..], &[]);
    mr_gui::restore_round::set_test_api(None);
    assert_eq!(
        app.global::<RestoreBridge>().get_panels().row_count(),
        2,
        "precondition: verify and the export"
    );
    assert_eq!(blocks_of(&app, "warning: a warning of both calls").len(), 1);
}

/// Three stray plates and two seat checks of another Refugium: every line of
/// mr's stands whole on step 5, and the wheel reaches the page's end.
#[test]
fn restore_many_strays_all_reachable() {
    let sc = script();
    let strays = [
        "mk1qpvw7spqqsq6yd0wwhqz9w2tlcpue0vssqygrqyqsqyg9qyqsqyqgdv8e7vrn6776guj40ak0435pj8c6v7zy8sjdfqc2xd8x2w4j2fva8tl mk1qpvw7sppyheamfks3sprnsmzy0w2jwszhvzzk77pngwvw5j5rqytlx4pk5ew6622kw4vjz350n4z972qkh7x80gx8g5fl8xncqdmxfw6f",
        "mk1qp3e4cpqqsq6yd0ww4tp7z68lcpue0vssqygrqyqsqyg0qyqsqyqgdv8e7wxpa5au3eaeugs0waqcrd50lyxp58eduatgne0z9847vsxpht8 mk1qp3e4cppe83pgyraz5y8ekmzs23zpqqzy7j28l7j60vcemq9sz6yygq3pt3tdhnqanxnu8wm7hcs744aj9hcu6u2gc43u6pdvkfu80uku",
    ];
    let second = FOREIGN_CHECK.replace("0000000000000000", "1111111111111111");
    let app = addendum_checked(
        &sc,
        &[&ADDENDUM_PLATES[..], &strays].concat(),
        &[FOREIGN_CHECK, &second],
    );
    let lines = [
        NOT_COMPARED,
        "plate at m/270028'/1'/7': no seat of this card",
        "plate 1 → seat @1",
        "plate 4 → seat @2",
        "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it",
        "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it",
        "seat @1 (letter C): sits in no shape of this card",
        "seat @2 (letter F): sits in no shape of this card",
        "warning: `--seat-check` value 1 names no card given here, so it checks nothing",
        "warning: `--seat-check` value 2 names no card given here, so it checks nothing",
        NOT_EVERYTHING,
    ];
    blocks_then_watch(&app, &lines);
    let errs = common::last_control_errors(&app, "step 5, strays", &[900.0, 700.0, 500.0]);
    assert!(errs.is_empty(), "{errs:#?}");
}

/// R12: the warning lines of mr's panels each stand above "Show details" as
/// a block of their own, after the state and lead lines and before Set id;
/// Restore adds no tip note (the tip is the node's).
#[test]
fn restore_warning_lines_above_the_fold() {
    // A tip whose height and time disagree: mr's tip warnings print.
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 100, "headers": 100, "time": now(),
            "mediantime": 1_622_505_600u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    let warnings = panel_lines_with(&app, "warning: ");
    assert!(
        !warnings.is_empty(),
        "precondition: mr prints a warning line here"
    );
    for w in &warnings {
        let blocks = blocks_of(&app, w);
        assert_eq!(blocks.len(), 1, "W3a: {w:?} is a block above the fold");
        let watch = by_role(&app, AccessibleRole::Button, "Watch this Refugium").expect("Watch");
        assert!(
            blocks[0].absolute_position().y < watch.absolute_position().y,
            "{w:?} stands above \"Watch this Refugium\""
        );
    }
}

#[test]
fn restore_step4_says_what_a_seat_check_is() {
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert!(
        has_label(
            &app,
            "A seat check is a value mr printed in the kit notes when this Refugium was minted. \
             Given here, it lets mr confirm that the key plates you typed carry the keys this \
             Refugium was minted with. Seat checks are optional: without them Check still runs, \
             and if nothing ties every seat's key to this wallet it says so in amber, and \
             Receive can refuse to give an address until you add them. Your kit notes print one \
             line for each seat check, with a value such as `--seat-check 52f7710e:@0=sc:c0f3-…`. \
             Paste that line, or only its value, into its own entry; use Add another for the next \
             one."
        ),
        "step 4 shows no seat-check intro"
    );
    // The example is the beginning of what mr prints for the restore set today.
    let printed = restore_set_verify_stdout();
    let example = refugium_view::restore::SEAT_CHECK_INTRO
        .split('`')
        .nth(1)
        .and_then(|s| s.strip_prefix("--seat-check "))
        .and_then(|s| s.strip_suffix('…'))
        .expect("the intro quotes one example");
    let (set_id, check) = example.split_once(":@0=").expect("seat @0's example");
    assert!(
        printed.contains(&format!("set id: {set_id}")),
        "mr prints no set id beginning {set_id}:\n{printed}"
    );
    assert!(
        printed.contains(&format!("seat @0: filled by plate 1, {check}")),
        "mr prints no seat check beginning {check} for seat @0:\n{printed}"
    );
}

/// What `mr verify` prints for the restore set with its two plates.
fn restore_set_verify_stdout() -> String {
    use mr_codec::api::{KeyRequest, Network, ScriptedIo, VerifyRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            // `VerifyRequest` is `Drop`, so no `..Default::default()`.
            let mut req = VerifyRequest::default();
            req.card = vec![CARD.to_owned()];
            req.keys = KeyRequest {
                keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            mr_codec::api::verify(req, Network::Signet, &mut io).stdout()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Canvas C3d item 1 (G5-N9): the Restore step rail is a compact list too.
#[test]
fn c3d_item1_g5_n9_restore_rail_compact() {
    let sc = script();
    let app = open_restore(&sc);
    let mut tabs: Vec<(f32, f32)> = common::dump(&app)
        .into_iter()
        .filter(|n| {
            (n.role == AccessibleRole::Tab || n.role == AccessibleRole::Text)
                && n.label.starts_with("Step ")
        })
        .map(|n| (n.y, n.h))
        .collect();
    tabs.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(tabs.len() >= 5, "rail tabs seen: {}", tabs.len());
    for w in tabs.windows(2) {
        let pitch = w[1].0 - w[0].0;
        assert!(pitch < 60.0, "rail pitch {pitch} px is stretched");
    }
    for (_, h) in &tabs {
        assert!(*h < 60.0, "rail item {h} px tall is stretched");
    }
}

/// A mixed, out-of-order kit enters through the scanner bridge and reaches
/// the same real mr Verify and Export as the manual fields.
#[test]
fn bulk_public_kit_reaches_verified_wallet() {
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    press(&app, "Scan or import public kit");
    assert!(has_label(&app, "Scan a public record, then Enter"));
    let parts: Vec<_> = PLATE0.split_whitespace().collect();
    b.invoke_scan_public_records(parts[1].into());
    assert!(!b.get_scan_error(), "{}", b.get_scan_feedback());
    b.invoke_scan_public_records(parts[1].into());
    assert!(b.get_scan_feedback().contains("already entered"));
    b.invoke_scan_public_records(format!(
        "# Refugium public kit v1\n--seat-check {SC1}\n{CARD}\n{PLATE1}\n{}\ncard digest: {DIGEST}\n--seat-check {SC0}",
        parts[0]
    ).into());
    assert!(!b.get_scan_error(), "{}", b.get_scan_feedback());
    let before = b.get_card_text();
    b.invoke_scan_public_records("card digest: 0000000000000000".into());
    assert!(b.get_scan_error());
    assert_eq!(b.get_card_text(), before);
    assert!(b.invoke_open_step(5));
    check_unless_auto(&app);
    settle(&app);
    assert!(b.get_watch_enabled(), "{}", b.get_s5_text());
    assert_eq!(b.get_set_id(), SET_ID);
}

/// cx1205 rwa-4: a test clipboard; `after_read` replaces the text right after a read
/// (another program copying between the paste and the clear).
#[derive(Clone, Default)]
pub(crate) struct HeldClip {
    pub(crate) text: Rc<std::cell::RefCell<Option<String>>>,
    after_read: Rc<std::cell::RefCell<Option<String>>>,
    clears: Rc<std::cell::Cell<u32>>,
}

impl mr_gui::clipboard::Clipboard for HeldClip {
    fn text(&self) -> Option<String> {
        let now = self.text.borrow().clone();
        if let Some(next) = self.after_read.borrow_mut().take() {
            *self.text.borrow_mut() = Some(next);
        }
        now
    }
    fn set_text(&self, text: &str) {
        *self.text.borrow_mut() = Some(text.to_owned());
    }
    fn set_text_excluded(&self, text: &str) {
        self.set_text(text);
    }
    fn clear(&self) {
        *self.text.borrow_mut() = None;
        self.clears.set(self.clears.get() + 1);
    }
}

const CX1205_SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

pub(crate) fn cx1205_paste_app(
    sc: &ScriptedCore,
    clip: &HeldClip,
) -> (AppWindow, shell::Installed) {
    let (app, installed) = app_installed(sc);
    mr_gui::restore_round::install(
        &app,
        installed.node.clone(),
        Rc::new(InstantClock::new()),
        Rc::new(clip.clone()),
    );
    (app, installed)
}

#[test]
fn cx1205_rwa4_public_paste_seed_clears_clipboard() {
    let sc = script();
    let clip = HeldClip::default();
    let (app, _installed) = cx1205_paste_app(&sc, &clip);
    let b = app.global::<RestoreBridge>();
    *clip.text.borrow_mut() = Some(CX1205_SEED.to_owned());
    b.invoke_paste_public_kit();
    assert!(b.get_scan_error());
    assert_eq!(
        b.get_scan_feedback().as_str(),
        "Private seed input refused. Use the offline sitting for seeds."
    );
    assert_eq!(
        *clip.text.borrow(),
        None,
        "the refused seed stays on the clipboard"
    );
    *clip.text.borrow_mut() = Some("1.bacon,2.flag,3.gas,4.slice,5.summer,6.they".to_owned());
    b.invoke_paste_public_kit();
    assert!(b.get_scan_error());
    assert_eq!(
        b.get_scan_feedback().as_str(),
        "Private seed input refused. Use the offline sitting for seeds."
    );
    assert!(clip.text.borrow().is_none());
    // The seed is decided before ingest, so a paste refused earlier (too large) still clears.
    *clip.text.borrow_mut() = Some(format!("{CX1205_SEED}\n{}", "# x\n".repeat(70_000)));
    b.invoke_paste_public_kit();
    assert_eq!(b.get_scan_feedback().as_str(), "Public kit is too large.");
    assert!(
        clip.text.borrow().is_none(),
        "a seed refused for size stays on the clipboard"
    );
}

#[test]
fn cx1205_rwa4_public_paste_keeps_other_clipboard() {
    let sc = script();
    let clip = HeldClip::default();
    let (app, _installed) = cx1205_paste_app(&sc, &clip);
    let b = app.global::<RestoreBridge>();
    *clip.text.borrow_mut() = Some("card digest: 0000000000000000".to_owned());
    b.invoke_paste_public_kit();
    assert_eq!(
        clip.text.borrow().as_deref(),
        Some("card digest: 0000000000000000")
    );
    assert_eq!(clip.clears.get(), 0);
    *clip.text.borrow_mut() = Some(CX1205_SEED.to_owned());
    *clip.after_read.borrow_mut() = Some("copied later".to_owned());
    b.invoke_paste_public_kit();
    assert!(b.get_scan_error());
    assert_eq!(clip.text.borrow().as_deref(), Some("copied later"));
    assert_eq!(clip.clears.get(), 0);
}

/// rw#305 r1 I-5 (architect-rw305-r1-1213): steps 2 to 4's entry fields
/// refuse a seed backup in a SeedQR form, with the seed-backup line.
#[test]
fn restore_entry_fields_refuse_a_seedqr() {
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    let card = refugium_view::field_guard::public_record_refusal_text();
    let digits48 = "0".repeat(46) + "03";
    let mut failures = Vec::new();
    let mut try_field = |app: &AppWindow, label: &str| {
        let e = by_role(app, AccessibleRole::TextInput, label)
            .unwrap_or_else(|| panic!("no field {label:?}"));
        e.set_accessible_value(digits48.as_str());
        let now = e.accessible_value().unwrap_or_default();
        if !now.is_empty() || !has_label(app, &card) {
            failures.push(format!("{label}: kept {now:?}"));
        }
        e.set_accessible_value("");
    };
    assert_eq!(b.get_step(), 2);
    try_field(&app, "Refugium plate strings");
    try_field(&app, "Refugium digest (in your kit notes: 'card digest')");
    assert!(b.invoke_open_step(3));
    b.invoke_add_plate();
    try_field(&app, "Key plate");
    assert!(b.invoke_open_step(4));
    b.invoke_add_seat_check();
    try_field(&app, "Seat check");
    assert!(failures.is_empty(), "{failures:#?}");
}

// ---- RS-04 and RS-05: private keys (kits slice 1 spec section 11) -------------

/// An `md1` string (public).
const MD1: &str = "md1pesneqsqyq802gggqpsq95zdx5fvqz4qs54vgsgsf4nc6u4s946ka89vmlgdhsmq";

/// Whether any record holds `text`.
fn records_hold(records: &[Record], text: &str) -> bool {
    records
        .iter()
        .any(|r| r.data.windows(text.len()).any(|w| w == text.as_bytes()))
}

struct SaveClock;

impl SavedWorkClock for SaveClock {
    fn now_secs(&self) -> u64 {
        1_000
    }
}

#[test]
fn restore_seed_guard() {
    let sc = script();
    let (app, installed) = app_installed(&sc);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    assert!(b.invoke_open_step(3));
    let plate = b.invoke_add_plate();
    let field = || by_role(&app, AccessibleRole::TextInput, "Key plate").expect("the plate field");
    let value = || field().accessible_value().unwrap_or_default().to_string();

    let tprv = common::keys::tprv();
    let words = |n: usize| vec!["bacon"; n].join(" ");
    // A seed keeps a public record field's text of today: the backup line, then
    // `SEED_RULE_TEXT`. A private key shows RS-04 alone.
    let seed = public_record_refusal_text();
    let ms1 = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw".to_owned();
    let refused = [
        ("ms1", ms1, seed.as_str()),
        ("6 words", words(6), seed.as_str()),
        ("12 words", words(12), seed.as_str()),
        ("24 words", words(24), seed.as_str()),
        (
            "tprv with origin",
            format!("[9a6a2580/270028h/1h/0h]{tprv}"),
            RS_04,
        ),
        ("WIF", common::keys::wif(), RS_04),
    ];
    for (label, text, message) in &refused {
        field().set_accessible_value(text.clone());
        assert!(value().is_empty(), "{label}: the field holds it");
        assert!(has_label(&app, message), "{label}: the text shown");
        // The model too, on an edit that did not pass the field's own guard.
        b.invoke_edit_plate(plate, text.as_str().into());
        installed.restore.with_model(|m| {
            let part = &text[..text.len().min(20)];
            assert!(
                m.plate_values().iter().all(|v| !v.contains(part)),
                "{label}: the model holds it"
            );
            assert!(
                !records_hold(&m.to_draft(), part),
                "{label}: the draft holds it"
            );
        });
    }
    for (label, text) in [("mk1", PLATE0), ("md1", MD1), ("name", "xprv notes")] {
        field().set_accessible_value(text);
        assert_eq!(value(), text, "{label}");
        assert!(!has_label(&app, RS_04), "{label}");
        installed
            .restore
            .with_model(|m| assert!(records_hold(&m.to_draft(), text), "{label}"));
    }

    // A draft an older version saved with a key in a plate field.
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("restore_seed_guard");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let mut model = RestoreModel::new();
    model.edit_card(CARD);
    model.add_plate();
    model.edit_plate(0, PLATE0);
    let mut records = model.to_draft();
    for r in &mut records {
        if r.kind == KIND_PLATE {
            r.data = tprv.clone().into_bytes();
        } else if r.kind == KIND_STEP {
            r.data = vec![2];
        }
    }
    let home = dir.join("home").display().to_string();
    let svc = SaveServices {
        clock: std::sync::Arc::new(SaveClock),
        ops: std::sync::Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: std::sync::Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(home.clone()),
            home: Some(home.clone()),
            appdata: Some(home),
        },
    };
    let path = dir.join("work.dat");
    drop(OpenFile::create(&svc, &path, Password::new("test"), 2, records).unwrap());

    let (app, installed) = app_installed(&sc);
    installed.create.set_services(svc);
    app.show().unwrap();
    press(&app, "Open saved work");
    by_role(&app, AccessibleRole::TextInput, "Open from")
        .expect("the path field")
        .set_accessible_value(path.display().to_string());
    by_role(&app, AccessibleRole::TextInput, "Password, hidden")
        .expect("the password field")
        .set_accessible_value("test");
    common::press_id(&app, "SlOpenDialog::open-button");
    settle_until(&app, |a| !a.global::<SaveLoadBridge>().get_running());
    assert_eq!(route(&app), Route::Restore);
    let b = app.global::<RestoreBridge>();
    assert_eq!(b.get_step(), 2);
    assert!(has_label(&app, RS_05), "RS-05 on step 2");
    assert!(b.invoke_open_step(3));
    assert!(has_label(&app, RS_05), "RS-05 on step 3");
}

// ---- kits slice 1, chain C: a key from a signing device (spec section 11) ----

/// RS-01 for seat @2 of the family, whose card declares its fingerprints.
const RS_01_SEAT_2: &str = "The key for seat @2 is still missing. If its key plate is here, scan it or type it in step 3. If it is the key of the person whose kit this is, it is not on the kit's plates: it is in the “seat key:” line of that person's page or kit notes. Without that line, get the key from that person's signing device: choose export, public key, at the path m/270028'/1'/2', and enter it as [fingerprint/path] and then the key; in the brackets leave out the m/. Never type a seed plate here: its title begins with SEED.";

/// How many texts on the page read `text`.
fn times_shown(app: &AppWindow, text: &str) -> usize {
    common::dump(app)
        .into_iter()
        .filter(|n| n.label == text && n.role == AccessibleRole::Text)
        .count()
}

/// P-C07: RS-01 stands under the scan button on steps 2 to 5, and RS-02 under
/// its entry.
#[test]
fn gui_restore_device_key_texts() {
    use crate::family::LINES;
    let sc = script();
    let app = open_restore(&sc);
    let b = app.global::<RestoreBridge>();
    b.invoke_edit_card(LINES[8..12].join("\n").into());
    for i in (0..8).filter(|&i| i != 2) {
        let n = b.invoke_add_plate();
        b.invoke_edit_plate(n, format!("@{i}={}", LINES[i]).into());
    }
    for step in 2..=5 {
        assert!(b.invoke_open_step(step));
        settle(&app);
        assert_eq!(times_shown(&app, RS_01_SEAT_2), 1, "step {step}");
    }
    assert!(b.invoke_open_step(3));
    let n = b.invoke_add_plate();
    let bob = LINES[23].split_once('=').unwrap().1;
    b.invoke_edit_plate(n, bob[..bob.len() - 4].into());
    let rs_02 = "Entry 8 is a key from a signing device, but it does not read: the xpub does not read as an xpub (a character is mistyped, so its checksum fails): copy it again from the signer. Enter it as [fingerprint/path] and then the key, with nothing after it.";
    assert!(has_label(&app, rs_02));
    assert_eq!(times_shown(&app, RS_01_SEAT_2), 0, "a refused entry");
    b.invoke_edit_plate(n, bob.into());
    assert!(!has_label(&app, rs_02));
    for step in 2..=4 {
        assert!(b.invoke_open_step(step));
        assert_eq!(
            times_shown(&app, RS_01_SEAT_2),
            0,
            "the eighth key, step {step}"
        );
    }
}

/// T-27 (chain C): each RS text equals the text of spec section 11.
#[test]
fn restore_kit_texts() {
    use refugium_view::field_guard::Refused;
    use refugium_view::restore as w;
    let rs_01 = |sentence: &str| {
        format!(
            "The key for seat @7 is still missing. If its key plate is here, scan it or type it in step 3. If it is the key of the person whose kit this is, it is not on the kit's plates: it is in the “seat key:” line of that person's page or kit notes. Without that line, get the key from that person's signing device: choose export, public key, at the path m/270028'/1'/7', and enter it as [fingerprint/path] and then the key; in the brackets leave out the m/. {sentence}Never type a seed plate here: its title begins with SEED."
        )
    };
    assert_eq!(w::own_key_help(7, "m/270028'/1'/7'", ""), rs_01(""));
    assert_eq!(
        w::own_key_help(7, "m/270028'/1'/7'", w::OWN_KEY_CHECK_FIRST),
        rs_01(
            "This Refugium plate holds no fingerprint for that seat, so first enter a seat check in step 4, from the kit notes or from another member of this Refugium: without one, a wrong seed or passphrase would go unnoticed. "
        )
    );
    for (got, who) in [
        (w::device_key_refusal_entry(3, "why"), "Entry 3"),
        (w::device_key_refusal_line("why"), "One line"),
    ] {
        assert_eq!(
            got,
            format!(
                "{who} is a key from a signing device, but it does not read: why. Enter it as [fingerprint/path] and then the key, with nothing after it."
            )
        );
    }
    let table = [
        (
            w::DEVICE_KEY_BARE.to_owned(),
            "the fingerprint and path in front of the key are missing",
        ),
        (
            w::DEVICE_KEY_MISSING.to_owned(),
            "the key after `]` is missing: scan or paste the brackets and the key together",
        ),
        (
            w::device_key_wallet_form("Vpub"),
            "it is in a wallet-specific form (Vpub...); set your signer to its test network and export it as a plain `tpub` key record",
        ),
        (
            w::DEVICE_KEY_OTHER_PATH.to_owned(),
            "the path in front of the key is missing or is not this key's path: compare it with the signing device",
        ),
        (
            w::DEVICE_KEY_NO_HARDENED_STEP.to_owned(),
            "the `'` signs in the path in front of the key are missing: write them as the signing device shows them",
        ),
        (
            w::DEVICE_KEY_NO_FINGERPRINT.to_owned(),
            "the fingerprint in front of the path is missing: write the 8 characters the signing device shows, then `/`, then the path",
        ),
        (
            w::DEVICE_KEY_PATH_BEGINS_WITH_M.to_owned(),
            "the path begins with `m`: leave out the `m` and the `/` after it",
        ),
        (
            w::plate_refusal(3),
            "Entry 3 is not a key: a key plate begins with mk1, the line from the kit notes with seat key:, and a key from a signing device with [.",
        ),
        (
            w::UNRECOGNIZED_PUBLIC_RECORD_SCAN_AN_MR1.to_owned(),
            "Unrecognized public record. Scan an mr1, mk1, card digest, public seat-key line, mint-issued seat check or a key from a signing device.",
        ),
        (Refused::PrivateKey.text().to_owned(), RS_04),
        (
            w::DEVICE_KEY_FITS_NO_SEAT.to_owned(),
            "A key from a signing device fits no seat of this Refugium plate: it comes from another seed, passphrase, path or Refugium. Nothing was added. If step 3 already holds it, empty that field before you scan again.",
        ),
        (
            w::device_key_does_not_fit_seat(3),
            "A key from a signing device does not fit seat @3, the seat marked in front of it: enter it without @3=. Nothing was added. If step 3 already holds it, empty that field before you scan again.",
        ),
    ];
    for (got, want) in table {
        assert_eq!(got, want);
    }
    assert!(w::NOT_TIED_TEXT.ends_with(" Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again."));
    // RS-05, as a saved item with a private key in a plate field opens.
    let record = |kind: u16, data: Vec<u8>| Record {
        kind,
        tier: 0,
        data,
    };
    let saved = [
        record(KIND_CARD_TEXT, Vec::new()),
        record(KIND_CARD_DIGEST, Vec::new()),
        record(KIND_PLATE, common::keys::tprv().into_bytes()),
    ];
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&saved), "the item opens");
    assert_eq!(m.saved_key_notice(), Some(RS_05));
}
