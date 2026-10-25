//! W-38 diagnosis (walk-2 PR 4): Create step 4 Minted in a real winit window,
//! driven by real X11 key events (XTEST, through `xdotool`), to see whether
//! Tab goes forward again after a real Shift+Tab.
//!
//! Ignored: run by hand under an Xvfb the caller started on a free display
//! (never the desktop's), with WAYLAND_DISPLAY unset:
//! `DISPLAY=:N W38_XDOTOOL=/path/to/xdotool cargo nextest run -p mr-gui
//! --test w38_xvfb --run-ignored only --no-capture`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::INTERACTIVE;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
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
        let role = e.accessible_role();
        let stop = role.is_some_and(|r| INTERACTIVE.contains(&r))
            || (role == Some(AccessibleRole::Text)
                && e.type_name().as_deref() == Some("TextInput"));
        if stop {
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
