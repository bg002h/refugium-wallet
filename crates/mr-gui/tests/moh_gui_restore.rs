//! MOH (minimal owner-heir journey) restore screens on Slint's testing backend, over a
//! scripted Core (rw-restore lane; its own file so the create lane's moh_gui.rs merges cleanly).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, shows_line};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RoundBridge, Route, ShellBridge};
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
