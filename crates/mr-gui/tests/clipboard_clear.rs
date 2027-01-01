//! `ClipboardClear` (§8 step 9: the copied text is cleared 60 seconds later,
//! unless the clipboard holds something else by then). Row
//! rw-clipboard-clear-branch-untested: the "something else" branch.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use mr_gui::clipboard::Clipboard;
use mr_gui::round_fields;
use mr_gui::round_timers::{CLIPBOARD_CLEAR, ClipboardClear};
use mr_gui::ui::{AppWindow, RoundBridge};
use slint::ComponentHandle;

/// A clipboard that holds one text and counts clears.
#[derive(Clone, Default)]
struct Held {
    text: Rc<RefCell<Option<String>>>,
    clears: Rc<RefCell<u32>>,
}

impl Clipboard for Held {
    fn text(&self) -> Option<String> {
        self.text.borrow().clone()
    }
    fn set_text(&self, text: &str) {
        *self.text.borrow_mut() = Some(text.to_owned());
    }
    fn set_text_excluded(&self, text: &str) {
        self.set_text(text);
    }
    fn clear(&self) {
        *self.text.borrow_mut() = None;
        *self.clears.borrow_mut() += 1;
    }
}

#[test]
fn rw_clipboard_clear_branch_untested_other_text_is_kept() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let clip = Held::default();
    let clear = ClipboardClear::default();
    clip.set_text("copied address");
    clear.start(Rc::new(clip.clone()), "copied address".to_owned());
    // The holder copies another text before the 60 seconds are up.
    clip.set_text("something the holder copied later");
    i_slint_backend_testing::mock_elapsed_time(CLIPBOARD_CLEAR);
    assert_eq!(
        clip.text().as_deref(),
        Some("something the holder copied later"),
        "the clear must not wipe a text it did not put there"
    );
    assert_eq!(*clip.clears.borrow(), 0, "no clear call");
}

#[test]
fn rw_clipboard_clear_branch_untested_same_or_empty_is_cleared() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let clip = Held::default();
    let clear = ClipboardClear::default();
    clip.set_text("copied address");
    clear.start(Rc::new(clip.clone()), "copied address".to_owned());
    mock(CLIPBOARD_CLEAR);
    assert_eq!(clip.text(), None, "the copied text is cleared");
    assert_eq!(*clip.clears.borrow(), 1);

    // Nothing held at the deadline (another app emptied it): still cleared.
    let clip = Held::default();
    clear.start(Rc::new(clip.clone()), "copied address".to_owned());
    mock(CLIPBOARD_CLEAR);
    assert_eq!(
        *clip.clears.borrow(),
        1,
        "an empty clipboard is cleared too"
    );
}

/// NT 4.8: at the end of the app the clipboard loses the text a "Copy" button put there, and no
/// other.
#[test]
fn nt_clipboard_cleared_at_end() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    // Nothing copied: nothing is touched.
    round_fields::clear_last_copy();
    let app = AppWindow::new().unwrap();
    let clip = Held::default();
    round_fields::install(&app, Rc::new(clip.clone()));
    let b = app.global::<RoundBridge>();
    clip.set_text("the holder's");
    round_fields::clear_last_copy();
    assert_eq!(clip.text().as_deref(), Some("the holder's"));
    assert_eq!(*clip.clears.borrow(), 0);
    // Both kinds of "Copy".
    for excluded in [false, true] {
        let copy = |t: &str| {
            if excluded {
                b.invoke_copy_excluded(t.into());
            } else {
                b.invoke_copy(t.into());
            }
        };
        *clip.clears.borrow_mut() = 0;
        copy("the policy");
        assert_eq!(clip.text().as_deref(), Some("the policy"));
        round_fields::clear_last_copy();
        assert_eq!(clip.text(), None, "excluded: {excluded}");
        assert_eq!(*clip.clears.borrow(), 1);
        // Another text put there in between stays.
        copy("the policy");
        clip.set_text("the holder's");
        round_fields::clear_last_copy();
        assert_eq!(clip.text().as_deref(), Some("the holder's"));
        // The value was taken: a second end does nothing, whatever the clipboard holds.
        clip.set_text("the policy");
        round_fields::clear_last_copy();
        assert_eq!(clip.text().as_deref(), Some("the policy"));
        assert_eq!(*clip.clears.borrow(), 1);
    }
    // The program calls it when its window has closed, whatever the end was.
    let child = include_str!("../src/child.rs");
    let at = |line: &str| child.find(line).unwrap_or_else(|| panic!("{line}"));
    let (run, clear) = (
        at("let ended = app.run();"),
        at("crate::round_fields::clear_last_copy();"),
    );
    assert!(run < clear && clear < at("match ended {"));
}

fn mock(d: Duration) {
    i_slint_backend_testing::mock_elapsed_time(d);
}
