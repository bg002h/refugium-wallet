//! Enter in a dialog's text field presses the dialog's default button, when it
//! is enabled (Brian walk M4f, 2026-11-18: "Enter while in a password field
//! should click open but it doesn't"; verdict: "default button should be
//! pressed with enter key").
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::cell::Cell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use mr_gui::ui::{AppWindow, SaveLoadBridge};
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

/// The guard needs a clipboard; these rows never paste.
struct NoClipboard;

impl mr_gui::clipboard::Clipboard for NoClipboard {
    fn text(&self) -> Option<String> {
        None
    }
    fn set_text(&self, _: &str) {}
    fn set_text_excluded(&self, _: &str) {}
    fn clear(&self) {}
}

fn app(names_a_file: bool) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    // Enter applies the field rules again to the whole value; with no guard
    // installed a field refuses every value.
    mr_gui::round_fields::install(&app, Rc::new(NoClipboard));
    app.global::<SaveLoadBridge>()
        .on_names_a_file(move |_| names_a_file);
    app
}

/// A pointer press and release at the middle of the field labelled `label`.
fn click_field(app: &AppWindow, label: &str) {
    let e = ElementHandle::find_by_accessible_label(app, label)
        .next()
        .unwrap_or_else(|| panic!("no field {label:?}"));
    let (p, s) = (e.absolute_position(), e.size());
    let at = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = app.window();
    w.dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: PointerEventButton::Left,
    });
    w.dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: PointerEventButton::Left,
    });
}

fn counter() -> (Rc<Cell<u32>>, impl Fn() + 'static) {
    let n = Rc::new(Cell::new(0));
    let m = n.clone();
    (n, move || m.set(m.get() + 1))
}

#[test]
fn enter_in_the_open_dialogs_fields_presses_open() {
    for field in ["Open from", "Password, hidden"] {
        let app = app(true);
        let sl = app.global::<SaveLoadBridge>();
        let (open, f) = counter();
        sl.on_open_press(f);
        let (back, g) = counter();
        sl.on_open_cancel(g);
        sl.set_open_from("/home/holder/work.refugium".into());
        sl.set_open_open(true);
        click_field(&app, field);
        common::enter(app.window());
        assert_eq!((open.get(), back.get()), (1, 0), "Enter in {field:?}");
    }
}

#[test]
fn enter_in_the_save_dialogs_fields_presses_save() {
    for field in ["Save to", "Password, hidden", "Password again, hidden"] {
        let app = app(true);
        let sl = app.global::<SaveLoadBridge>();
        let (save, f) = counter();
        sl.on_save_press(f);
        sl.set_save_to("/home/holder/work.refugium".into());
        sl.set_save_open(true);
        click_field(&app, field);
        common::enter(app.window());
        assert_eq!(save.get(), 1, "Enter in {field:?}");
    }
}

/// Ctrl and `k`, as the keyboard sends them.
fn ctrl(app: &AppWindow, k: &str) {
    use slint::platform::Key;
    let w = app.window();
    w.dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    w.dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    w.dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
    slint::platform::update_timers_and_animations();
}

/// Pre-release review B: a paste that a password field refuses for its length,
/// then Ctrl+Z, ended the program (Slint keeps the refused edit's undo item),
/// and with it all unsaved work. GuardedField has the same guard since rw#305.
#[test]
fn undo_after_a_refused_password_does_not_end_the_program() {
    for (open, field) in [
        (false, "Password, hidden"),
        (false, "Password again, hidden"),
        (true, "Password, hidden"),
    ] {
        let app = app(true);
        let sl = app.global::<SaveLoadBridge>();
        if open {
            sl.set_open_open(true);
        } else {
            sl.set_save_open(true);
        }
        click_field(&app, field);
        i_slint_core::context::with_global_context(
            || Err(slint::PlatformError::NoPlatform),
            |ctx| {
                ctx.platform().set_clipboard_text(
                    &"x".repeat(120),
                    i_slint_core::platform::Clipboard::DefaultClipboard,
                );
            },
        )
        .unwrap();
        ctrl(&app, "v");
        let held = if open {
            sl.get_open_password()
        } else if field.starts_with("Password again") {
            sl.get_save_again()
        } else {
            sl.get_save_password()
        };
        assert_eq!(held, "", "120 characters are refused in {field:?}");
        ctrl(&app, "z");
        ctrl(&app, "y");
    }
}

#[test]
fn enter_in_a_field_presses_nothing_while_the_default_is_disabled() {
    let app = app(false);
    let sl = app.global::<SaveLoadBridge>();
    let (open, f) = counter();
    sl.on_open_press(f);
    sl.set_open_open(true);
    click_field(&app, "Password, hidden");
    common::enter(app.window());
    assert_eq!(open.get(), 0, "Open is disabled: Enter presses nothing");
    let (save, g) = counter();
    sl.on_save_press(g);
    sl.set_open_open(false);
    sl.set_save_open(true);
    click_field(&app, "Password again, hidden");
    common::enter(app.window());
    assert_eq!(save.get(), 0, "Save is disabled: Enter presses nothing");
}
