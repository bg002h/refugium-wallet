//! MOH (design/SPEC_minimal_owner_heir.md): the GUI rows of the CREATE lane. Each test function
//! carries its TRACE name from design/PLAN_minimal_owner_heir.md.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::by_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::create_round::CreateHandle;
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{
    AppWindow, CreateBridge, HelpBridge, NodeBridge, RoundBridge, Route, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

fn now() -> u64 {
    SystemClock.now()
}

fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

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
}

/// The window over a Synced node, on the shell's Start screen.
fn rig() -> (AppWindow, CreateHandle) {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    common::quiet_settings();
    let sc = script();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let Installed { create, .. } = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    (app, create)
}

/// Create opened from Start, nothing pressed since.
fn open_create() -> (AppWindow, CreateHandle) {
    let (app, create) = rig();
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    settle(&app);
    (app, create)
}

fn card(app: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::RadioButton))
        .unwrap_or_else(|| panic!("no card {label:?}"))
}

/// R-2 (A1): the first launch shows Start with no dialog; "How Refugium works" opens it;
/// `intro_seen` is still written.
#[test]
fn moh_a1_first_launch_shows_no_intro() {
    let (app, _create) = rig();
    assert!(!mr_gui::app_settings::intro_seen());
    mr_gui::help::start_opened(&app);
    settle(&app);
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
    assert!(
        !app.global::<HelpBridge>().get_explainer_open(),
        "no dialog by itself"
    );
    assert!(mr_gui::app_settings::intro_seen(), "still recorded");
    by_label(&app, "How Refugium works").invoke_accessible_default_action();
    settle(&app);
    assert!(
        app.global::<HelpBridge>().get_explainer_open(),
        "the button opens it"
    );
}

/// R-40 (A2): "Owner and heir" is picked when step 1 opens and Continue is enabled; another pick
/// shows today's line.
#[test]
fn moh_a2_owner_heir_preselected() {
    let (app, create) = open_create();
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 1);
    assert!(
        b.get_bar_primary_enabled(),
        "Continue is enabled at first view"
    );
    assert_eq!(b.get_bar_reason().as_str(), "", "no pick-first line");
    create.with_model(&app, |m| {
        let names: Vec<_> = m
            .refuges()
            .into_iter()
            .map(|r| m.refuge_is_preset(r))
            .collect();
        assert_eq!(names, [true], "one refuge, the preset");
    });
    assert!(
        card(&app, "Owner and heir")
            .accessible_checked()
            .unwrap_or(false),
        "the card shows as picked"
    );
    // Another card picked while Owner and heir is left: today's line.
    card(&app, "Owner and heir").invoke_accessible_default_action();
    settle(&app);
    assert!(!b.get_bar_primary_enabled());
    assert_eq!(
        b.get_bar_reason().as_str(),
        "Pick a refuge for this Refugium first."
    );
    card(&app, "2-of-3 and heir").invoke_accessible_default_action();
    settle(&app);
    assert_eq!(
        b.get_bar_reason().as_str(),
        "Pick a ready-made refuge, then press Continue."
    );
}

/// R-3 (A3): the names start Owner and Heir; Continue from step 2 shows step 4 (step 3 is passed
/// by); Back from step 4 returns to step 2 with the names kept; step 3 is reached by its tab.
#[test]
fn moh_a3_preset_defaults_names_and_passes_step_3() {
    let (app, create) = open_create();
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert_eq!(b.get_step(), 2);
    let names = |create: &CreateHandle| {
        create.with_model(&app, |m| {
            m.people()
                .into_iter()
                .map(|p| m.person_name(p))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(names(&create), ["Owner", "Heir"]);
    assert!(b.get_bar_primary_enabled());
    assert_eq!(b.get_bar_primary_to(), 4, "Continue passes step 3 by");
    assert!(b.invoke_open_step(b.get_bar_primary_to()));
    settle(&app);
    assert_eq!(b.get_step(), 4);
    assert_eq!(b.get_bar_back_to(), 2, "Back names step 2");
    assert!(b.invoke_open_step(b.get_bar_back_to()));
    settle(&app);
    assert_eq!(b.get_step(), 2);
    assert_eq!(names(&create), ["Owner", "Heir"], "the names are kept");
    // Step 3 is reached by its tab only.
    assert!(b.invoke_open_step(3));
    settle(&app);
    assert_eq!(b.get_step(), 3);
}
