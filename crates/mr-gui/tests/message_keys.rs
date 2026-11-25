//! The crash message window's keys (walk I, W-I5): Escape dismisses as Close does.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::cell::Cell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use mr_gui::ui::MessageWindow;
use slint::ComponentHandle;
use slint::platform::Key;

fn dismissals(key: Option<Key>) -> u32 {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
    let w = MessageWindow::new().unwrap();
    w.set_message("Refugium Wallet stopped unexpectedly.".into());
    let n = Rc::new(Cell::new(0_u32));
    let c = n.clone();
    w.on_dismiss(move || c.set(c.get() + 1));
    w.show().unwrap();
    match key {
        Some(k) => common::press(w.window(), k),
        None => ElementHandle::find_by_accessible_label(&w, "Close")
            .next()
            .expect("the Close button")
            .invoke_accessible_default_action(),
    }
    n.get()
}

#[test]
fn walk_i5_message_escape_dismisses() {
    assert_eq!(dismissals(None), 1, "Close dismisses");
    assert_eq!(dismissals(Some(Key::Return)), 1, "Return dismisses");
    assert_eq!(dismissals(Some(Key::Escape)), 1, "Escape dismisses");
}
