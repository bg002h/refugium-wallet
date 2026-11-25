//! `ClipboardClear` (§8 step 9: the copied text is cleared 60 seconds later,
//! unless the clipboard holds something else by then). Row
//! rw-clipboard-clear-branch-untested: the "something else" branch.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use mr_gui::clipboard::Clipboard;
use mr_gui::round_timers::{CLIPBOARD_CLEAR, ClipboardClear};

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

fn mock(d: Duration) {
    i_slint_backend_testing::mock_elapsed_time(d);
}
