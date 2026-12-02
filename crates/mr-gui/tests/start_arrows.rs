//! Walk W3W4 (Brian 2026-11-18): X1c, the arrow keys move the focus between
//! the start screen's buttons; X8, the focus stays on a button that disables
//! itself.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use mr_gui::ui::{AppWindow, NodeBridge, Route, ShellBridge};
use slint::ComponentHandle;
use slint::platform::Key;

fn app() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    app
}

/// The label of the interactive element the one visible focus ring surrounds.
fn focus_label(app: &AppWindow) -> Option<String> {
    let nodes = common::dump(app);
    let rings = common::focus_rings(app);
    let &(x, y, w, h) = rings.first()?;
    nodes
        .into_iter()
        .filter(|n| common::INTERACTIVE.contains(&n.role))
        .filter(|n| {
            n.x >= x - 1.0 && n.y >= y - 1.0 && n.x + n.w <= x + w + 1.0 && n.y + n.h <= y + h + 1.0
        })
        .min_by(|a, b| {
            let gap = |n: &common::Node| {
                (n.x - x).abs() + (n.y - y).abs() + (n.w - w).abs() + (n.h - h).abs()
            };
            gap(a).total_cmp(&gap(b))
        })
        .map(|n| n.label)
}

const START: [&str; 4] = [
    "Create a Refugium",
    "Open a Refugium from its plates",
    "Open saved work",
    "Connect to your node",
];

#[test]
fn x1c_up_and_down_move_the_focus_between_the_start_buttons() {
    let app = app();
    app.global::<ShellBridge>().set_route(Route::Start);
    common::tab(app.window());
    assert_eq!(focus_label(&app).as_deref(), Some(START[0]), "Tab");
    for want in &START[1..] {
        common::press(app.window(), Key::DownArrow);
        assert_eq!(focus_label(&app).as_deref(), Some(*want), "Down");
    }
    common::press(app.window(), Key::DownArrow);
    assert_eq!(
        focus_label(&app).as_deref(),
        Some(START[3]),
        "Down at the last: stays"
    );
    for want in START[..3].iter().rev() {
        common::press(app.window(), Key::UpArrow);
        assert_eq!(focus_label(&app).as_deref(), Some(*want), "Up");
    }
    common::press(app.window(), Key::UpArrow);
    assert_eq!(
        focus_label(&app).as_deref(),
        Some(START[0]),
        "Up at the first: stays"
    );
}

#[test]
fn x8_the_focus_stays_on_a_button_that_disables_itself() {
    let app = app();
    app.global::<ShellBridge>().set_route(Route::Node);
    let node = app.global::<NodeBridge>();
    node.set_can_connect(true);
    let weak = app.as_weak();
    node.on_connect(move || {
        let a = weak.unwrap();
        a.global::<NodeBridge>().set_can_connect(false);
        a.global::<NodeBridge>().set_job_running(true);
    });
    for _ in 0..40 {
        if focus_label(&app).as_deref() == Some("Connect") {
            break;
        }
        common::tab(app.window());
    }
    assert_eq!(
        focus_label(&app).as_deref(),
        Some("Connect"),
        "Tab to Connect"
    );
    common::press(app.window(), " ");
    assert!(!node.get_can_connect(), "Connect ran");
    assert_eq!(
        focus_label(&app).as_deref(),
        Some("Connect"),
        "while disabled"
    );
    node.set_job_running(false);
    node.set_can_connect(true);
    assert_eq!(
        focus_label(&app).as_deref(),
        Some("Connect"),
        "enabled again"
    );
}

#[test]
fn x1c_an_arrow_key_with_a_modifier_moves_nothing() {
    use slint::platform::WindowEvent;
    let app = app();
    app.global::<ShellBridge>().set_route(Route::Start);
    common::tab(app.window());
    common::press(app.window(), Key::DownArrow);
    assert_eq!(focus_label(&app).as_deref(), Some(START[1]), "set-up");
    let w = app.window();
    for m in [Key::Control, Key::Alt, Key::Meta, Key::Shift] {
        for arrow in [Key::DownArrow, Key::UpArrow] {
            w.dispatch_event(WindowEvent::KeyPressed { text: m.into() });
            common::press(w, arrow);
            w.dispatch_event(WindowEvent::KeyReleased { text: m.into() });
            assert_eq!(
                focus_label(&app).as_deref(),
                Some(START[1]),
                "a modifier + an arrow moves nothing"
            );
        }
    }
}

/// Start actions share one column beside the introduction on desktop and below it on narrow windows.
#[test]
fn start_actions_align_in_both_layouts() {
    let app = app();
    app.global::<ShellBridge>().set_route(Route::Start);
    for width in [1000.0, 700.0] {
        app.window().set_size(slint::LogicalSize::new(width, 700.0));
        let nodes = common::dump(&app);
        let buttons: Vec<_> = nodes
            .iter()
            .filter(|n| {
                n.role == i_slint_backend_testing::AccessibleRole::Button
                    && START.contains(&n.label.as_str())
            })
            .collect();
        assert_eq!(buttons.len(), START.len());
        for button in &buttons {
            assert!((button.x - buttons[0].x).abs() < 1.0);
            assert!((button.w - buttons[0].w).abs() < 1.0);
        }
        let centre = buttons[0].x + buttons[0].w / 2.0;
        if width >= 960.0 {
            assert!(centre > width / 2.0);
        } else {
            assert!((centre - width / 2.0).abs() < 2.0);
        }
    }
}
