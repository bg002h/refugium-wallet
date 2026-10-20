//! Plan lane D23, D23-4, `restore_behaviour.rs`: the round's Restore screens
//! (UI §12.1 steps 1 to 5) on Slint's testing backend, over a scripted Core
//! (plan "Test seams") and the real `api::verify` and `api::export`: each
//! step renders the model's texts. The scripted tips are at this computer's
//! clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RestoreBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

/// The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.3).
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const RECORD0: &str = "[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const SET_ID: &str = "2137a84b584e5429";
const DIGEST: &str = "688c769b7ed82cee";
const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

/// A Connect that gives Synced, then one Check tip read that passes.
fn script() -> ScriptedCore {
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
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no job and no mr call runs. The timer asks to
/// quit at most once (FOLLOWUPS `gui-settle-early-quit-flake`).
fn settle(app: &AppWindow) {
    let busy = |a: &AppWindow| {
        a.global::<NodeBridge>().get_job_running() || a.global::<RoundBridge>().get_mr_running() > 0
    };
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
    assert!(!busy(app), "a job or an mr call did not end");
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
    by_label(&app, "Open a setup from its plates").invoke_accessible_default_action();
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
        "Card",
        "Plates",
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
    assert!(has_label(&app, "Card strings"));
    assert!(has_label(&app, "Card digest (from your kit notes)"));
    b.invoke_edit_card(SC0.into());
    assert!(has_label(
        &app,
        "Line 1 is not a card string: a card string begins with mr1."
    ));
    b.invoke_edit_card(CARD.into());
    assert!(!has_label(
        &app,
        "Line 1 is not a card string: a card string begins with mr1."
    ));
    b.invoke_edit_digest("688c".into());
    let digest_text = "A card digest is 16 characters, 0 to 9 and a to f, as your kit notes \
                       print it after 'card digest'.";
    assert!(has_label(&app, digest_text));
    b.invoke_edit_digest(DIGEST.into());
    assert!(!has_label(&app, digest_text));

    // Step 3: a plate entry, its record refusal, "Add another".
    assert!(b.invoke_open_step(3));
    assert!(has_label(&app, "Add another"));
    let i = b.invoke_add_plate();
    assert_eq!(slint::Model::row_count(&b.get_plates()), 1);
    assert!(has_label(&app, "Plate"));
    b.invoke_edit_plate(i, RECORD0.into());
    assert!(has_label(
        &app,
        "Entry 1 is a key record. Restore needs each seat's mk1 plate: mr's export and address \
         take plates only. Your kit notes print, for each seat, a `kit mk1 plate for seat @<i>` \
         line with the `mk encode` command that makes it offline."
    ));
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    assert_eq!(b.get_plates().row_data(1).unwrap().refusal, "");

    // Step 4: a seat check's parse error, verbatim; Continue disabled.
    assert!(b.invoke_open_step(4));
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
    // and "Watch this setup" enabled.
    assert!(b.invoke_open_step(5));
    assert!(b.get_check_enabled(), "{}", b.get_check_reason());
    press(&app, "Check");
    settle(&app);
    for t in [
        "mr checked the card, the plates and every seat.",
        "Set id",
        SET_ID,
        "Card digest",
        DIGEST,
        "What mr printed",
        "card digest: matches",
        "verify: passed",
    ] {
        assert!(has_label(&app, t), "{t}");
    }
    assert_eq!(
        slint::Model::row_count(&b.get_panels()),
        2,
        "verify's, export's"
    );
    let watch = by_role(&app, AccessibleRole::Button, "Watch this setup").unwrap();
    assert!(watch.accessible_enabled().unwrap_or(false));
    assert!(b.get_watch_enabled());

    // Step 1: the Node screen's fields.
    assert!(b.invoke_open_step(1));
    assert!(has_label(&app, "Port"));
    assert!(has_label(&app, "Cookie file"));
}
