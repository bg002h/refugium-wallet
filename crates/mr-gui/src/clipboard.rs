//! The system clipboard (plan lane D23: `arboard`, the copy Slint's winit
//! backend links), behind a trait so tests give their own (UI §4.6.1: a
//! field clears the clipboard after a refused paste; §4.1.1 "Copy all").
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;

use crate::diag;

/// What the round's widgets need of a clipboard.
pub trait Clipboard {
    /// Its text, if it holds any.
    fn text(&self) -> Option<String>;
    /// Put `text` on it.
    fn set_text(&self, text: &str);
    /// Leave it empty.
    fn clear(&self);
}

/// The system clipboard. The `arboard` handle is opened on first use and
/// kept, so on X11 what it put there stays served while the app runs.
#[derive(Default)]
pub struct SystemClipboard {
    inner: RefCell<Option<arboard::Clipboard>>,
}

impl SystemClipboard {
    fn with<R>(
        &self,
        f: impl FnOnce(&mut arboard::Clipboard) -> Result<R, arboard::Error>,
    ) -> Option<R> {
        let mut slot = self.inner.borrow_mut();
        if slot.is_none() {
            match arboard::Clipboard::new() {
                Ok(c) => *slot = Some(c),
                Err(e) => {
                    diag!("clipboard unavailable: {e}");
                    return None;
                }
            }
        }
        let c = slot.as_mut()?;
        match f(c) {
            Ok(r) => Some(r),
            Err(e) => {
                diag!("clipboard: {e}");
                None
            }
        }
    }
}

impl Clipboard for SystemClipboard {
    fn text(&self) -> Option<String> {
        self.with(arboard::Clipboard::get_text)
    }

    fn set_text(&self, text: &str) {
        let _ = self.with(|c| c.set_text(text));
    }

    fn clear(&self) {
        let _ = self.with(arboard::Clipboard::clear);
    }
}
