//! A long screen on the real window size (UI §5.5; addendum §3, G-19): every
//! control can be reached, by Tab with its focus ring in view and by scrolling
//! to the end. The other keyboard tests list the controls on a very tall window
//! (the testing API skips elements a Flickable clips away); these run at
//! 1440 x 1080 and 720 x 1080, where the dashboard and the wizard's steps are
//! taller than the window (the dashboard and wizard reports left this open).
//!
//! Slint 1.18.1 scrolls a Flickable to a control that takes the focus:
//! `i-slint-core` `window.rs` `publish_focus_item` calls
//! `ItemRc::try_scroll_into_visible` (`item_tree.rs`) on every accepted
//! focus-in, Tab included, and that calls `Flickable::reveal_points` on each
//! Flickable ancestor. It can only scroll as far as the Flickable's
//! `content-height` allows, which is what these tests check.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use common::{INTERACTIVE, Node, focus_rings, tab};
use mr_gui::screenshot::{self, NARROW, WIDE};
use mr_gui::ui::AppWindow;
use mr_gui::{shell, wizard};
use refugium_view::fixtures::{self, wizard as fx};
use slint::ComponentHandle;
use slint::platform::WindowEvent;
use slint::platform::software_renderer::MinimalSoftwareWindow;

/// The footer's top edge: the scrolled content ends above it. This round's screens have no footer
/// (SPEC_screens_plan E21): then the window's bottom.
fn footer_top(app: &AppWindow) -> f32 {
    match i_slint_backend_testing::ElementQuery::from_root(app)
        .match_descendants()
        .match_type_name("Footer")
        .find_first()
    {
        Some(f) => f.absolute_position().y,
        None => {
            app.window()
                .size()
                .to_logical(app.window().scale_factor())
                .height
        }
    }
}

fn interactive(app: &AppWindow) -> Vec<Node> {
    common::dump(app)
        .into_iter()
        .filter(|n| INTERACTIVE.contains(&n.role))
        .collect()
}

/// The labels of every control, listed on a window tall enough to show all.
fn all_controls(app: &AppWindow, window: &MinimalSoftwareWindow, width: u32) -> Vec<String> {
    screenshot::capture(window, (width, 8000), 1.0);
    let mut v: Vec<String> = interactive(app).into_iter().map(|n| n.label).collect();
    v.sort();
    v.dedup();
    v
}

/// Tab through every control at `size`; each time, exactly one ring is
/// visible and it lies inside the window above the footer.
fn tab_keeps_the_ring_in_view(app: &AppWindow, window: &MinimalSoftwareWindow, size: (u32, u32)) {
    let all = all_controls(app, window, size.0);
    screenshot::capture(window, size, 1.0);
    let mut reached = std::collections::BTreeSet::new();
    // Labels repeat (a column per setup), so the budget is generous.
    for step in 0..all.len() * 4 + 20 {
        tab(app.window());
        screenshot::capture(window, size, 1.0);
        let rings = focus_rings(app);
        assert_eq!(
            rings.len(),
            1,
            "Tab {step} at {size:?}: the focus ring is out of view ({rings:?}); reached so far {reached:?}"
        );
        let (x, y, w, h) = rings[0];
        let bottom = footer_top(app);
        assert!(
            x >= -0.5 && y >= -0.5 && x + w <= size.0 as f32 + 0.5 && y + h <= bottom + 0.5,
            "Tab {step} at {size:?}: ring {:?} not inside the content area (bottom {bottom})",
            rings[0]
        );
        if let Some(n) = interactive(app).into_iter().find(|n| {
            (n.x - 4.0 - x).abs() < 0.5
                && (n.y - 4.0 - y).abs() < 0.5
                && (n.w + 8.0 - w).abs() < 0.5
                && (n.h + 8.0 - h).abs() < 0.5
        }) {
            reached.insert(n.label);
        }
        if all.iter().all(|l| reached.contains(l)) {
            break;
        }
    }
    let missing: Vec<&String> = all.iter().filter(|l| !reached.contains(*l)).collect();
    assert!(
        missing.is_empty(),
        "never focused in view at {size:?}: {missing:?}"
    );
}

/// Scroll the wheel down over the content until nothing moves; `last` must
/// then be in view.
fn wheel_reaches(app: &AppWindow, window: &MinimalSoftwareWindow, size: (u32, u32), last: &str) {
    screenshot::capture(window, size, 1.0);
    let at = slint::LogicalPosition::new(size.0 as f32 - 40.0, size.1 as f32 / 2.0);
    for _ in 0..200 {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: at,
            delta_x: 0.0,
            delta_y: -120.0,
        });
        screenshot::capture(window, size, 1.0);
    }
    let shown = interactive(app);
    let n = shown.iter().find(|n| n.label == last).unwrap_or_else(|| {
        panic!(
            "{last:?} never scrolled into view at {size:?}; in view: {:?}",
            shown.iter().map(|n| &n.label).collect::<Vec<_>>()
        )
    });
    assert!(
        n.y + n.h <= footer_top(app) + 0.5,
        "{last:?} at {n:?} is under the footer at {size:?}"
    );
}

fn app_on(window: &MinimalSoftwareWindow, size: (u32, u32)) -> AppWindow {
    let app = AppWindow::new().unwrap();
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    screenshot::capture(window, size, 1.0);
    app.invoke_open_profile(0);
    app
}

fn wizard_at_refusals(app: &AppWindow) {
    common::by_label(app, "New setup").invoke_accessible_default_action();
    wizard::load(app, fx::refusals_draft(), &fx::store_clean());
    wizard::with_model(app, |m| {
        let _ = m.proceed();
    });
}

#[test]
fn wizard_long_step_tab_and_wheel_wide() {
    let window = screenshot::headless_window().unwrap();
    let app = app_on(&window, WIDE);
    wizard_at_refusals(&app);
    tab_keeps_the_ring_in_view(&app, &window, WIDE);
}

#[test]
fn wizard_long_step_tab_and_wheel_narrow() {
    let window = screenshot::headless_window().unwrap();
    let app = app_on(&window, NARROW);
    wizard_at_refusals(&app);
    tab_keeps_the_ring_in_view(&app, &window, NARROW);
    wheel_reaches(&app, &window, NARROW, "Continue");
}

#[test]
fn dashboard_tab_and_wheel_wide() {
    let window = screenshot::headless_window().unwrap();
    let app = app_on(&window, WIDE);
    tab_keeps_the_ring_in_view(&app, &window, WIDE);
    wheel_reaches(&app, &window, WIDE, "This computer was lost or compromised");
}

#[test]
fn dashboard_tab_and_wheel_narrow() {
    let window = screenshot::headless_window().unwrap();
    let app = app_on(&window, NARROW);
    tab_keeps_the_ring_in_view(&app, &window, NARROW);
    wheel_reaches(
        &app,
        &window,
        NARROW,
        "This computer was lost or compromised",
    );
}

/// Every step of the clean draft, wide and narrow.
#[test]
fn wizard_every_step_tab() {
    let window = screenshot::headless_window().unwrap();
    for size in [WIDE, NARROW] {
        let app = app_on(&window, size);
        common::by_label(&app, "New setup").invoke_accessible_default_action();
        wizard::load(&app, fx::clean_draft(), &fx::store_clean());
        for n in 1..=9u8 {
            wizard::with_model(&app, |m| {
                while m.current().number() < n && m.proceed().is_ok() {}
            });
            tab_keeps_the_ring_in_view(&app, &window, size);
        }
        app.hide().unwrap();
    }
}

/// One key press and release.
fn press_key(app: &AppWindow, k: slint::platform::Key) {
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
}

/// R9 (architect-keyboard-scroll.md; UI §5.5 "Paging keys" [W3a-E1]): with
/// the keyboard focus on a control of the screen `screen` (a component type
/// name), End brings `last` into view above the footer, and Home brings the
/// screen's first control back into view; `exact_home`: to where it was
/// before any key (not where the narrow window's stacked sidebar, which
/// Tab scrolls and Home does not, moved it).
fn end_reaches(
    app: &AppWindow,
    window: &MinimalSoftwareWindow,
    size: (u32, u32),
    screen: &str,
    last: &str,
    exact_home: bool,
) {
    screenshot::capture(window, size, 1.0);
    let bounds = || {
        let e = i_slint_backend_testing::ElementQuery::from_root(app)
            .match_descendants()
            .match_type_name(screen)
            .find_first()
            .expect("the screen");
        let (p, z) = (e.absolute_position(), e.size());
        (p.x, p.y, p.x + z.width, p.y + z.height)
    };
    let inside = |n: &Node| {
        let (l, t, r, b) = bounds();
        n.x >= l - 0.5 && n.x + n.w <= r + 0.5 && n.y >= t - 0.5 && n.y < b
    };
    let first = interactive(app)
        .into_iter()
        .find(|n| inside(n))
        .expect("a control of the screen in view");
    // Tab until the focus ring is on a control of the screen.
    let mut on_screen = false;
    for _ in 0..40 {
        tab(app.window());
        screenshot::capture(window, size, 1.0);
        let (l, t, r, b) = bounds();
        if let Some(&(x, y, _, _)) = focus_rings(app).first()
            && x >= l - 5.0
            && x <= r
            && y >= t - 5.0
            && y < b
        {
            on_screen = true;
            break;
        }
    }
    assert!(on_screen, "Tab never reached a control of {screen}");
    press_key(app, slint::platform::Key::End);
    screenshot::capture(window, size, 1.0);
    let shown = interactive(app);
    let n = shown.iter().find(|n| n.label == last).unwrap_or_else(|| {
        panic!(
            "{last:?} never scrolled into view at {size:?}; in view: {:?}",
            shown.iter().map(|n| &n.label).collect::<Vec<_>>()
        )
    });
    assert!(
        n.y + n.h <= footer_top(app) + 0.5,
        "{last:?} at {n:?} is under the footer at {size:?}"
    );
    press_key(app, slint::platform::Key::Home);
    screenshot::capture(window, size, 1.0);
    let back = interactive(app)
        .into_iter()
        .find(|n| n.label == first.label)
        .unwrap_or_else(|| panic!("{:?} not back in view after Home", first.label));
    if exact_home {
        assert_eq!(
            back.y, first.y,
            "Home: {:?} is back where it was",
            first.label
        );
    }
}

#[test]
fn end_reaches_the_last_control_start() {
    let window = screenshot::headless_window().unwrap();
    let size = (720, 300);
    let app = AppWindow::new().unwrap();
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(refugium_node::fake::ScriptedCore::new().factory()),
        std::rc::Rc::new(mr_gui::clock::InstantClock::new()),
    ));
    app.show().unwrap();
    end_reaches(
        &app,
        &window,
        size,
        "StartScreen",
        "Connect to your node",
        true,
    );
}

#[test]
fn end_reaches_the_last_control_dashboard() {
    let window = screenshot::headless_window().unwrap();
    for size in [WIDE, NARROW] {
        let app = app_on(&window, size);
        end_reaches(
            &app,
            &window,
            size,
            "DashboardScreen",
            "This computer was lost or compromised",
            size == WIDE,
        );
    }
}

#[test]
fn end_reaches_the_last_control_wizard() {
    let window = screenshot::headless_window().unwrap();
    let app = app_on(&window, NARROW);
    wizard_at_refusals(&app);
    end_reaches(
        &app,
        &window,
        NARROW,
        "CreateWizardScreen",
        "Continue",
        false,
    );
}
