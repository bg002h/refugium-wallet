//! W-38 diagnosis (walk-2 PR 4): Create step 4 Minted in a real winit window,
//! driven by real X11 key events (XTEST, through `xdotool`), to see whether
//! Tab goes forward again after a real Shift+Tab.
//!
//! The `w38_real_x11_filter_wired_*` rows (UI D24-E31 item 6; Brian's
//! REQUIRED LINES (a) to (c)) run the same harness with the product's one
//! winit filter armed (`child::arm_first_frame_signal`) and no filter of
//! their own, on Start and on the Mint page, per renderer.
//!
//! Ignored: run by `scripts/w38-xvfb-diag.sh` (CI's `xvfb` job) under an Xvfb
//! it starts on a free display (never the desktop's), with WAYLAND_DISPLAY
//! unset: `DISPLAY=:N W38_XDOTOOL=/path/to/xdotool cargo nextest run -p mr-gui
//! --test gui_tests w38_xvfb:: --run-ignored only --no-capture`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::INTERACTIVE;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, CreateBridge, MessageWindow, NodeBridge, RoundBridge, Route, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::{Value, json};
use slint::ComponentHandle;
use slint::winit_030::winit::event::WindowEvent as WEv;
use slint::winit_030::{EventResult, WinitWindowAccessor};

const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

fn tip() -> Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
}

fn pump_until(app: &AppWindow, what: &str, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !cond(app) {
        assert!(Instant::now() < until, "timed out: {what}");
        slint::Timer::single_shot(Duration::from_millis(20), || {
            let _ = slint::quit_event_loop();
        });
        slint::run_event_loop_until_quit().unwrap();
    }
}

/// Whether `e` is a focus stop (the rule `focused` reads stops by).
fn is_stop(e: &ElementHandle) -> bool {
    let role = e.accessible_role();
    role.is_some_and(|r| INTERACTIVE.contains(&r))
        || (role == Some(AccessibleRole::Text) && e.type_name().as_deref() == Some("TextInput"))
}

/// The focus stops on screen (R-4).
fn stop_count(app: &AppWindow) -> usize {
    let mut n = 0;
    app.root_element().visit_descendants(|e| {
        if is_stop(&e) {
            n += 1;
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    n
}

/// The stop the one visible focus ring sits 4 px around.
fn focused(app: &AppWindow) -> String {
    let mut rings = Vec::new();
    app.root_element().visit_descendants(|e| {
        if e.type_name().as_deref() == Some("FocusRing") {
            rings.push((e.absolute_position(), e.size()));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    if rings.len() != 1 {
        return format!("<{} rings>", rings.len());
    }
    let (p, s) = rings[0];
    let mut hit = Vec::new();
    app.root_element().visit_descendants(|e| {
        if is_stop(&e) {
            let q = e.absolute_position();
            let z = e.size();
            if (q.x - (p.x + 4.0)).abs() < 1.0
                && (q.y - (p.y + 4.0)).abs() < 1.0
                && (z.width - (s.width - 8.0)).abs() < 1.0
            {
                let label = e.accessible_label().unwrap_or_default().to_string();
                hit.push(label.chars().take(40).collect::<String>());
            }
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    hit.join(" | ")
}

#[test]
#[ignore = "W-38 diagnosis: needs an Xvfb on DISPLAY and W38_XDOTOOL"]
fn w38_real_x11_shift_tab_on_minted() {
    let xdotool = std::env::var("W38_XDOTOOL").expect("W38_XDOTOOL");
    let display = std::env::var("DISPLAY").expect("DISPLAY");
    assert!(display != ":0" && std::env::var_os("WAYLAND_DISPLAY").is_none());
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .select()
        .unwrap();

    let sc = ScriptedCore::new().synced(now());
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 700.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    let log: Arc<Mutex<Vec<String>>> = Arc::default();
    let l = log.clone();
    app.window().on_winit_window_event(move |_, ev| {
        match ev {
            WEv::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => l.lock().unwrap().push(format!(
                "  winit key {:?} {:?} {:?} synthetic={is_synthetic}",
                event.logical_key, event.location, event.state
            )),
            WEv::ModifiersChanged(m) => {
                l.lock()
                    .unwrap()
                    .push(format!("  winit ModifiersChanged {:?}", m.state()));
            }
            WEv::Focused(f) => l.lock().unwrap().push(format!("  winit Focused({f})")),
            WEv::Ime(i) => l.lock().unwrap().push(format!("  winit Ime {i:?}")),
            _ => {}
        }
        EventResult::Propagate
    });
    app.show().unwrap();

    // The walk to Create step 4 Minted, as round_screens' minted_example.
    shell::start_up_connect(&app);
    pump_until(&app, "start-up", idle);
    let b = app.global::<CreateBridge>();
    if app.global::<ShellBridge>().get_route() != Route::Start {
        common::by_label(&app, "Back to start").invoke_accessible_default_action();
    }
    common::by_label(&app, "Create a New Refugium").invoke_accessible_default_action();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    pump_until(&app, "step 3", idle);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    sc.reply(Method::GetBlockchainInfo, tip());
    ElementHandle::find_by_accessible_label(&app, "Mint")
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap()
        .invoke_accessible_default_action();
    pump_until(&app, "the Mint", idle);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());

    // The keys, from another thread, through the X server; after each, the
    // focused stop is read on the UI thread.
    let weak = app.as_weak();
    let rec = log.clone();
    let steps: Vec<(&str, Vec<&str>)> = {
        let mut s = vec![(
            "focus",
            vec![
                "search",
                "--sync",
                "--onlyvisible",
                "--name",
                ".",
                "windowfocus",
                "--sync",
                "%1",
            ],
        )];
        for _ in 0..8 {
            s.push(("Tab", vec!["key", "--delay", "80", "Tab"]));
        }
        s.push(("Shift+Tab", vec!["key", "--delay", "80", "shift+Tab"]));
        for _ in 0..3 {
            s.push(("Tab", vec!["key", "--delay", "80", "Tab"]));
        }
        s.push(("Shift+Tab", vec!["key", "--delay", "80", "shift+Tab"]));
        for _ in 0..3 {
            s.push(("Tab", vec!["key", "--delay", "80", "Tab"]));
        }
        s
    };
    let done = Arc::new(Mutex::new(false));
    let d = done.clone();
    let driver = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(800));
        for (name, args) in steps {
            let st = std::process::Command::new(&xdotool)
                .args(&args)
                .status()
                .unwrap();
            assert!(st.success(), "xdotool {args:?}");
            std::thread::sleep(Duration::from_millis(250));
            let w = weak.clone();
            let r = rec.clone();
            let name = name.to_owned();
            slint::invoke_from_event_loop(move || {
                let f = w.upgrade().map(|a| focused(&a)).unwrap_or_default();
                r.lock().unwrap().push(format!("{name} -> {f}"));
            })
            .unwrap();
            std::thread::sleep(Duration::from_millis(100));
        }
        *d.lock().unwrap() = true;
        slint::invoke_from_event_loop(|| {
            let _ = slint::quit_event_loop();
        })
        .unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
    driver.join().unwrap();
    assert!(*done.lock().unwrap());
    let log = log.lock().unwrap().clone();
    eprintln!("W-38 real-window log:\n{}", log.join("\n"));
    let stops: Vec<&String> = log.iter().filter(|l| !l.starts_with("  ")).collect();
    // Stops: [focus, Tab x8, Shift+Tab, Tab x3, Shift+Tab, Tab x3].
    let at = |i: usize| stops[i].split(" -> ").nth(1).unwrap_or("").to_owned();
    for (i, stop) in stops.iter().enumerate().skip(1) {
        assert!(
            !at(i).is_empty() && !at(i).starts_with('<'),
            "no focused stop after step {i}: {stop}"
        );
    }
    assert_eq!(at(9), at(7), "Shift+Tab from stop 8 goes to stop 7");
    assert_eq!(
        at(10),
        at(8),
        "the first Tab after Shift+Tab goes forward to stop 8"
    );
}

/// The walk to Create step 4 Minted, as `w38_real_x11_shift_tab_on_minted`.
fn walk_to_minted(app: &AppWindow, sc: &ScriptedCore) {
    let b = app.global::<CreateBridge>();
    common::by_label(app, "Create a New Refugium").invoke_accessible_default_action();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    pump_until(app, "step 3", idle);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    sc.reply(Method::GetBlockchainInfo, tip());
    ElementHandle::find_by_accessible_label(app, "Mint")
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap()
        .invoke_accessible_default_action();
    pump_until(app, "the Mint", idle);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    // T24 holds the keyboard (SL-E36): the page's stops are reached after "Not now".
    ElementHandle::find_by_accessible_label(app, "Not now")
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .expect("T24's Not now")
        .invoke_accessible_default_action();
}

/// One wired row (D24-E31 item 6, REQUIRED (a) to (c)): `renderer`, the
/// product's filter armed and none of the row's own, Brian's Tab form on
/// `screen` ("Start" or "Mint page") with `want` the stops 1 to 4 (or 1 to
/// 3), each key read after 250 ms, and the resync record after Shift+Tab.
fn wired(renderer: &str, screen: &str, want: &[&str]) {
    use slint::winit_030::winit::keyboard::ModifiersState;
    let xdotool = std::env::var("W38_XDOTOOL").expect("W38_XDOTOOL");
    let display = std::env::var("DISPLAY").expect("DISPLAY");
    assert!(display != ":0" && std::env::var_os("WAYLAND_DISPLAY").is_none());
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(renderer.into())
        .select()
        .unwrap();

    let sc = ScriptedCore::new().synced(now());
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 700.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    mr_gui::child::arm_first_frame_signal(&app, false);
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, "start-up", idle);
    if app.global::<ShellBridge>().get_route() != Route::Start {
        common::by_label(&app, "Back to start").invoke_accessible_default_action();
    }
    let mint_page = screen == "Mint page";
    if mint_page {
        walk_to_minted(&app, &sc);
        assert_eq!(
            app.global::<ShellBridge>().get_route(),
            Route::CreateSetup,
            "{screen}: the route"
        );
        assert!(
            app.global::<CreateBridge>().get_minted(),
            "{screen}: Minted"
        );
    } else {
        assert_eq!(
            app.global::<ShellBridge>().get_route(),
            Route::Start,
            "{screen}: the route"
        );
    }
    let n = stop_count(&app);
    assert!(n >= 3, "{screen}: {n} focus stops, not >= 3");

    // Brian's form after the first Tab to stop 1: the keys and the stop
    // each must reach (indexes into `want`).
    let mut keys: Vec<(&str, &str, usize)> = vec![
        ("0. Tab -> stop 1", "Tab", 0),
        ("1. Tab -> stop 2", "Tab", 1),
        ("2. Tab -> stop 3", "Tab", 2),
        ("3. Shift+Tab -> stop 2", "shift+Tab", 1),
        ("4. Tab -> stop 3", "Tab", 2),
    ];
    if want.len() >= 4 {
        keys.push(("5. Tab -> stop 4", "Tab", 3));
    }
    let reads: Arc<Mutex<Vec<String>>> = Arc::default();
    let record: Arc<Mutex<Vec<ModifiersState>>> = Arc::default();
    let weak = app.as_weak();
    let (r, rec) = (reads.clone(), record.clone());
    let names: Vec<&'static str> = keys.iter().map(|k| k.1).collect();
    let driver = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(800));
        let focus = [
            "search",
            "--sync",
            "--onlyvisible",
            "--name",
            ".",
            "windowfocus",
            "--sync",
            "%1",
        ];
        let st = std::process::Command::new(&xdotool)
            .args(focus)
            .status()
            .unwrap();
        assert!(st.success(), "xdotool {focus:?}");
        for key in names {
            let st = std::process::Command::new(&xdotool)
                .args(["key", "--delay", "80", key])
                .status()
                .unwrap();
            assert!(st.success(), "xdotool key {key}");
            std::thread::sleep(Duration::from_millis(250));
            let (w, r, rec) = (weak.clone(), r.clone(), rec.clone());
            let shift = key == "shift+Tab";
            slint::invoke_from_event_loop(move || {
                let f = w.upgrade().map(|a| focused(&a)).unwrap_or_default();
                r.lock().unwrap().push(f);
                if shift {
                    *rec.lock().unwrap() = mr_gui::modifiers::resync_record();
                }
            })
            .unwrap();
            std::thread::sleep(Duration::from_millis(100));
        }
        slint::invoke_from_event_loop(|| {
            let _ = slint::quit_event_loop();
        })
        .unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
    driver.join().unwrap();
    let reads = reads.lock().unwrap().clone();
    let record = record.lock().unwrap().clone();
    eprintln!("{screen} ({renderer}): stops {reads:?}, resync record {record:?}");
    assert_eq!(reads.len(), keys.len(), "{screen}: a read per key");
    let mut failures = Vec::new();
    for ((line, key, at), got) in keys.iter().zip(&reads) {
        let want: String = want[*at].chars().take(40).collect();
        if got.is_empty() || got.starts_with('<') || *got != want {
            failures.push(format!("{screen}: {line}: {got:?}, not {want:?}"));
        }
        if *key == "shift+Tab" {
            let shift = record.iter().position(|m| *m == ModifiersState::SHIFT);
            let after = shift.is_some_and(|i| record[i + 1..].contains(&ModifiersState::empty()));
            if !after {
                failures.push(format!(
                    "{screen}: {line}: the resync record {record:?} holds no SHIFT then empty"
                ));
            }
        }
    }
    if want.len() == 3 {
        eprintln!("keys 1 to 4: {screen} has 3 stops");
    } else {
        eprintln!("keys 1 to 5: {screen}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

const START: [&str; 4] = [
    "Create a New Refugium",
    "Open a Refugium from its plates",
    "Open saved work",
    "Connect to your node",
];
const MINT_PAGE: [&str; 5] = [
    "Save",
    "Back to start",
    "Step 1, Start, reached, done",
    "Step 2, People and roles, reached, done",
    "Step 3, Seeds and keys, reached, done",
];

#[test]
#[ignore = "W-38: needs an Xvfb on DISPLAY and W38_XDOTOOL (scripts/w38-xvfb-diag.sh)"]
fn w38_real_x11_filter_wired_femtovg() {
    wired("femtovg", "Start", &START);
}

#[test]
#[ignore = "W-38: needs an Xvfb on DISPLAY and W38_XDOTOOL (scripts/w38-xvfb-diag.sh)"]
fn w38_real_x11_filter_wired_software() {
    wired("software", "Start", &START);
}

#[test]
#[ignore = "W-38: needs an Xvfb on DISPLAY and W38_XDOTOOL (scripts/w38-xvfb-diag.sh)"]
fn w38_real_x11_filter_wired_minted_femtovg() {
    wired("femtovg", "Mint page", &MINT_PAGE);
}

#[test]
#[ignore = "W-38: needs an Xvfb on DISPLAY and W38_XDOTOOL (scripts/w38-xvfb-diag.sh)"]
fn w38_real_x11_filter_wired_minted_software() {
    wired("software", "Mint page", &MINT_PAGE);
}

/// Whole-diff r1 M-1: the product filter on the message-only child's window,
/// armed with `ui_child = true` (the flag the UI child passes): a real
/// Shift+Tab reaches `modifiers::resync` there too (§5.5: every window
/// Refugium opens, whatever the renderer).
#[test]
#[ignore = "W-38: needs an Xvfb on DISPLAY and W38_XDOTOOL (scripts/w38-xvfb-diag.sh)"]
fn w38_real_x11_filter_wired_message_window_ui_child() {
    use slint::winit_030::winit::keyboard::ModifiersState;
    let xdotool = std::env::var("W38_XDOTOOL").expect("W38_XDOTOOL");
    let display = std::env::var("DISPLAY").expect("DISPLAY");
    assert!(display != ":0" && std::env::var_os("WAYLAND_DISPLAY").is_none());
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .select()
        .unwrap();
    let window = MessageWindow::new().unwrap();
    window.set_message("A constructed message (whole-diff r1 M-1).".into());
    mr_gui::child::arm_first_frame_signal(&window, true);
    window.show().unwrap();
    let record: Arc<Mutex<Vec<ModifiersState>>> = Arc::default();
    let rec = record.clone();
    let driver = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(800));
        for args in [
            vec![
                "search",
                "--sync",
                "--onlyvisible",
                "--name",
                ".",
                "windowfocus",
                "--sync",
                "%1",
            ],
            vec!["key", "--delay", "80", "shift+Tab"],
        ] {
            let st = std::process::Command::new(&xdotool)
                .args(&args)
                .status()
                .unwrap();
            assert!(st.success(), "xdotool {args:?}");
            std::thread::sleep(Duration::from_millis(250));
        }
        slint::invoke_from_event_loop(move || {
            *rec.lock().unwrap() = mr_gui::modifiers::resync_record();
            let _ = slint::quit_event_loop();
        })
        .unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
    driver.join().unwrap();
    let record = record.lock().unwrap().clone();
    eprintln!("MessageWindow (software, ui_child): resync record {record:?}");
    let shift = record.iter().position(|m| *m == ModifiersState::SHIFT);
    assert!(
        shift.is_some_and(|i| record[i + 1..].contains(&ModifiersState::empty())),
        "MessageWindow: the resync record {record:?} holds no SHIFT then empty"
    );
}
