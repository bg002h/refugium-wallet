//! Plan G8 (spec S4-4, S4-5): Build my own's pages on Slint's testing
//! backend. Each row builds the same state in a plain `CreateModel` and
//! checks the screen draws the texts that model returns.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::ElementHandle;
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create::CreateModel;
use refugium_view::create::menu::{self, Band, Offer};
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

/// Open the round's Create and choose Build my own.
fn open_bmo(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    common::keep_create(&installed.create);
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let _ = app.global::<ShellBridge>().get_route();
    app.global::<CreateBridge>()
        .invoke_choose_preset(menu::BMO_CARD.into());
    app
}

fn twin() -> CreateModel {
    CreateModel::new()
}

fn all_shown(app: &AppWindow, texts: &[String]) {
    for t in texts {
        assert!(!t.is_empty(), "an empty expected text matches any screen");
        assert!(has_label(app, t), "the screen does not show {t:?}");
    }
}

/// Tab to the `TextInput` labelled `label`, type "1" then "2", and check the
/// field holds "12": a redraw that rebuilt the field would drop the focus
/// and lose the second key.
fn type_two(app: &AppWindow, label: &str) {
    let field = || {
        ElementHandle::find_by_accessible_label(app, label)
            .find(|e| e.type_name().as_deref() == Some("TextInput"))
            .unwrap_or_else(|| panic!("no text input labelled {label:?}"))
    };
    let inside = || {
        let f = field();
        let (q, z) = (f.absolute_position(), f.size());
        common::focus_rings(app).iter().any(|&(x, y, w, h)| {
            x <= q.x && y <= q.y && q.x + z.width <= x + w && q.y + z.height <= y + h && h < 80.0
        })
    };
    let mut n = 0;
    while !inside() {
        common::tab(app.window());
        n += 1;
        assert!(n < 500, "Tab never reached {label:?}");
    }
    common::press(app.window(), "1");
    common::press(app.window(), "2");
    assert_eq!(
        field().accessible_value().unwrap_or_default().as_str(),
        "12",
        "typing in {label:?} lost the focus"
    );
}

#[test]
fn s4_plane_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    let mut m = twin();
    assert!(m.open_step(3));
    let mut want: Vec<String> = vec![
        menu::AXIS_ABOVE.into(),
        menu::AXIS_BELOW.into(),
        menu::W22_WARNING.into(),
        menu::ADD_REFUGE_HERE.into(),
    ];
    for band in Band::ALL {
        want.push(band.title().into());
        want.push(band.caption().into());
        for o in band.offers() {
            want.push(m.offer_label(*o).unwrap());
        }
    }
    all_shown(&app, &want);
    // An offer adds a refuge with its first path: the card, its path row and buttons.
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = m.paths(r)[0];
    let mut card = vec![
        m.path_row(p),
        "Refuge name".to_string(),
        format!("Edit spending path 1 of {}", m.refuge_name(r)),
        format!("Remove spending path 1 of {}", m.refuge_name(r)),
    ];
    card.push(m.add_path_label(r).into());
    card.push(m.remove_refuge_spoken(r));
    all_shown(&app, &card);
    // Typing in the focused "Refuge name" field keeps the focus.
    type_two(&app, "Refuge name");
    m.set_refuge_name(r, "1");
    m.set_refuge_name(r, "12");
}

/// Press the `nth` element (from 0) labelled `label`.
fn click(app: &AppWindow, label: &str, nth: usize) {
    ElementHandle::find_by_accessible_label(app, label)
        .nth(nth)
        .unwrap_or_else(|| panic!("no element {nth} labelled {label:?}"))
        .invoke_accessible_default_action();
}

// ---- S4 close (FIX_w14s2_s4_close): spoken names (architect s4-close Q4) ----------

// ---- S4 close (FIX_w14s2_s4_close item 8): Build my own's bar primary --------

// ---- S6 (SPEC_w14s2_s6_kits.md): the kit page on screen -----------------------

/// The text inputs labelled `label`, top to bottom.
fn inputs_bmo(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.type_name().as_deref() == Some("TextInput"))
        .collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

/// Tab to the `nth` text input labelled `label` and type `s` key by key.
fn type_nth(app: &AppWindow, label: &str, nth: usize, s: &str) {
    let field = || {
        inputs_bmo(app, label)
            .into_iter()
            .nth(nth)
            .unwrap_or_else(|| panic!("no text input {nth} labelled {label:?}"))
    };
    let inside = || {
        let f = field();
        let (q, z) = (f.absolute_position(), f.size());
        common::focus_rings(app).iter().any(|&(x, y, w, h)| {
            x <= q.x && y <= q.y && q.x + z.width <= x + w && q.y + z.height <= y + h && h < 80.0
        })
    };
    let mut n = 0;
    while !inside() {
        common::tab(app.window());
        n += 1;
        assert!(n < 500, "Tab never reached {label:?} {nth}");
    }
    for c in s.chars() {
        common::press(app.window(), c.to_string());
    }
}

/// Build my own's step 2: each Name field shows its own person's name after a
/// person above is removed.
#[test]
fn bmo_name_fields_follow_their_rows() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    let _ = b.invoke_add_person();
    let _ = b.invoke_add_person();
    settle(&app);
    for (i, name) in ["Ann", "Ben", "Cy"].iter().enumerate() {
        type_nth(&app, "Name", i, name);
    }
    let model_names = |b: &CreateBridge| -> Vec<String> {
        slint::Model::iter(&b.get_people())
            .map(|r| r.name.to_string())
            .collect()
    };
    let shown = |app: &AppWindow| -> Vec<String> {
        inputs_bmo(app, "Name")
            .iter()
            .map(|e| e.accessible_value().unwrap_or_default().to_string())
            .collect()
    };
    assert_eq!(model_names(&b), ["Ann", "Ben", "Cy"]);
    assert_eq!(shown(&app), ["Ann", "Ben", "Cy"]);
    click(&app, "Remove Ann", 0);
    settle(&app);
    assert_eq!(model_names(&b), ["Ben", "Cy"]);
    assert_eq!(
        shown(&app),
        model_names(&b),
        "after removing Ann the Name fields show {:?}, the people hold {:?}",
        shown(&app),
        model_names(&b)
    );
}

// ---- Build my own step 4's "Other Refugium cards" tick on a normal window --
