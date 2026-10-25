//! The D24-E35 + E31 plan's measurement (part "measure" of
//! scripts/plan-gate-d24-e35-e31.sh): not a test of the tree. The gate copies
//! it into crates/mr-gui/tests/ for one run, then removes it. For every route
//! of the app (the stand-in list below: the plan adds `Route::ALL` in the
//! build), on a fresh window (1440 x 40000, as round_screens' `app_with`)
//! over a Synced scripted Core: the focus stops, whether a stop is focused
//! when the screen opens, and the first four stops a plain Tab walk reaches;
//! then the same on Create step 4 Minted at 1440 x 700 (the walk of
//! 3f9f9a6's `w38_real_x11_shift_tab_on_minted`, on the testing backend).
//! It prints one `MEASURE` line per screen.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::INTERACTIVE;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use refugium_view::route::Route;
use serde_json::json;
use slint::ComponentHandle;
use slint::platform::Key;

const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";

const ALL: [Route; 17] = [
    Route::Start,
    Route::Overview,
    Route::Receive,
    Route::Epochs,
    Route::Setups,
    Route::PlatesKits,
    Route::Signers,
    Route::RecoveryManual,
    Route::CreateWizard,
    Route::OpenFromPlates,
    Route::ReportCompromise,
    Route::Node,
    Route::CreateSetup,
    Route::Restore,
    Route::Balance,
    Route::RoundReceive,
    Route::Send,
];

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
}

fn pump() {
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

fn pump_until(app: &AppWindow, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        pump();
        if cond(app) {
            return;
        }
        assert!(Instant::now() < until, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn stops(app: &AppWindow) -> Vec<common::Node> {
    common::dump(app)
        .into_iter()
        .filter(|n| {
            INTERACTIVE.contains(&n.role)
                || (n.role == AccessibleRole::Text && n.type_name == "TextInput")
        })
        .collect()
}

/// The label of the stop the one ring sits 4 px around, or `<n rings>`.
fn focused(app: &AppWindow) -> String {
    let rings = common::focus_rings(app);
    if rings.len() != 1 {
        return format!("<{} rings>", rings.len());
    }
    let (x, y, w, h) = rings[0];
    stops(app)
        .into_iter()
        .filter(|n| {
            (n.x - (x + 4.0)).abs() < 1.0
                && (n.y - (y + 4.0)).abs() < 1.0
                && (n.w - (w - 8.0)).abs() < 1.0
                && (n.h - (h - 8.0)).abs() < 1.0
        })
        .map(|n| n.label.chars().take(40).collect::<String>())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn window(sc: &ScriptedCore, h: f32) -> AppWindow {
    let app = AppWindow::new().unwrap();
    app.window().set_size(slint::LogicalSize::new(1440.0, h));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, idle);
    if app.global::<ShellBridge>().get_route() != mr_gui::ui::Route::Start {
        common::by_label(&app, "Back to start").invoke_accessible_default_action();
    }
    pump();
    app
}

fn report(name: &str, app: &AppWindow) {
    let n = stops(app).len();
    let at_open = focused(app);
    let mut first = Vec::new();
    for _ in 0..4 {
        common::press(app.window(), Key::Tab);
        pump();
        pump();
        first.push(focused(app));
    }
    println!(
        "MEASURE screen={name} stops={n} focused_at_open={} first={}",
        if at_open.starts_with("<0 rings>") { "none" } else { "some" },
        first.join(" || ")
    );
}

#[test]
fn plan_measure_d24_e35_e31() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    for r in ALL {
        let sc = ScriptedCore::new().synced(SystemClock.now());
        let app = window(&sc, 40000.0);
        if r.needs_profile() {
            app.invoke_open_profile(0);
            pump();
        }
        app.global::<ShellBridge>().invoke_navigate(shell::to_ui(r));
        pump_until(&app, idle);
        pump();
        report(&format!("{r:?}"), &app);
        app.hide().unwrap();
    }
    // Create step 4 Minted at 1440 x 700.
    let sc = ScriptedCore::new().synced(SystemClock.now());
    let app = window(&sc, 700.0);
    let b = app.global::<CreateBridge>();
    common::by_label(&app, "Create a setup").invoke_accessible_default_action();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_set_role(a, "creator".into());
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_letter(a, "B".into());
    let h = b.invoke_add_participant();
    b.invoke_set_role(h, "heir".into());
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_letter(h, "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    pump_until(&app, idle);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": SystemClock.now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    ElementHandle::find_by_accessible_label(&app, "Mint")
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap()
        .invoke_accessible_default_action();
    pump_until(&app, idle);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    report("Minted", &app);
}
