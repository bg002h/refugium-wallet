//! MOH (minimal owner-heir journey) screens on Slint's testing backend, over a
//! scripted Core: R3's never-scan line (W12).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, shows_line};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RestoreBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::discover::{Host, Proc};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use slint::{ComponentHandle, Timer, TimerMode};

fn app_with(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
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
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

fn settle(app: &AppWindow) {
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let busy = weak.upgrade().is_some_and(|a| {
            a.global::<NodeBridge>().get_job_running()
                || a.global::<RoundBridge>().get_mr_running() != 0
        });
        if !busy || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
}

/// Start up (a Connect that gives Synced), then open Restore from the start screen.
fn open_restore() -> AppWindow {
    let sc = ScriptedCore::new().synced(SystemClock.now());
    let app = app_with(&sc);
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Restore);
    app
}

#[test]
fn moh_r3_never_scan_root_or_seed_line() {
    let app = open_restore();
    // Shown from the first frame with an empty field, before any scan.
    assert!(shows_line(
        &app,
        "Never scan a page titled ROOT or SEED here: this computer is online."
    ));
    assert!(shows_line(
        &app,
        "Scan each QR code on your kit's wallet restore page, or type the string under it."
    ));
}

const OTHER_GENESIS: &str = "00000000000000000000000000000000000000000000000000000000000000aa";

fn connects(app: &AppWindow) -> usize {
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(app, "Connect").count()
}

/// Run the event loop until `done` holds (60 s at most).
fn settle_until(app: &AppWindow, done: fn(&AppWindow) -> bool) {
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let waiting = weak.upgrade().is_some_and(|a| !done(&a));
        if !waiting || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
    assert!(done(app), "the wait did not end");
}

// rw#323 fold, s1 I-1: the start-up try goes through R2's genesis check.
#[test]
fn moh_r2_startup_connect_drops_custom_genesis() {
    // A custom signet: chain "signet", another genesis block.
    let sc = ScriptedCore::new().synced_but(
        SystemClock.now(),
        Method::GetBlockHash,
        serde_json::json!(OTHER_GENESIS),
    );
    let app = app_with(&sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert!(
        !app.global::<NodeBridge>().get_synced(),
        "a custom-genesis signet was connected by the start-up try"
    );
    // The same node with the signet genesis is connected.
    let sc = ScriptedCore::new().synced(SystemClock.now());
    let app = app_with(&sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert!(app.global::<NodeBridge>().get_synced());
}

struct TwoNodes(Vec<PathBuf>);

impl Host for TwoNodes {
    fn processes(&self) -> Vec<Proc> {
        self.0
            .iter()
            .map(|d| Proc {
                own_user: true,
                cmdline: Some(vec![
                    "bitcoind".into(),
                    "-signet".into(),
                    format!("-datadir={}", d.display()),
                ]),
            })
            .collect()
    }
    fn read_to_string(&self, _: &std::path::Path) -> Option<String> {
        None
    }
}

// rw#323 fold, s1 I-1 and I-3: a synced start-up node does not hide a second node. R2 lists
// both, and the page has one "Connect".
#[test]
fn moh_r2_startup_synced_node_still_lists_several() {
    let root = std::env::temp_dir().join(format!("moh-r2-several-{}", std::process::id()));
    let dirs: Vec<PathBuf> = ["a", "b"].iter().map(|n| root.join(n)).collect();
    for d in &dirs {
        std::fs::create_dir_all(d.join("signet")).unwrap();
        std::fs::write(d.join("signet/.cookie"), "__cookie__:aaaa").unwrap();
    }
    let sc = ScriptedCore::new().synced(SystemClock.now());
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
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
    installed
        .node
        .set_discovery_host(Box::new(TwoNodes(dirs.clone())));
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    assert!(app.global::<NodeBridge>().get_synced());
    // The search tries each of the two nodes: one Connect's script each (they share one core).
    for _ in 0..2 {
        let _ = sc.clone().synced(SystemClock.now());
    }
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    settle_until(&app, |a| {
        slint::Model::row_count(&a.global::<RestoreBridge>().get_r2_rows()) >= 2
    });
    let b = app.global::<RestoreBridge>();
    assert_eq!(b.get_step(), 1, "the list is on step 1");
    let rows: Vec<String> = slint::Model::iter(&b.get_r2_rows())
        .map(|r| r.to_string())
        .collect();
    for d in &dirs {
        let label = format!("{} (port 38332)", d.display());
        assert!(rows.contains(&label), "{rows:?}");
    }
    assert_eq!(connects(&app), 1, "one Connect under the list");
    let _ = std::fs::remove_dir_all(&root);
}

// rw#323 fold, s1 I-3: with the list shown, R2's own form (and its Connect) is gone.
#[test]
fn moh_r2_list_has_one_connect() {
    let app = open_restore();
    let b = app.global::<RestoreBridge>();
    b.set_step(1);
    b.set_r2_rows(slint::ModelRc::new(slint::VecModel::from(vec![
        slint::SharedString::from("/a (port 38332)"),
        slint::SharedString::from("/b (port 38332)"),
    ])));
    settle(&app);
    assert_eq!(connects(&app), 1, "the form's Connect is under the list");
    // With no list the form's Connect shows.
    b.set_r2_rows(slint::ModelRc::default());
    settle(&app);
    assert_eq!(connects(&app), 1);
}
