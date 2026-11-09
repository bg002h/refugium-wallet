//! The Make a root screen (S4-5). B3 holds only the entry points; the screen
//! itself arrives with B4.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use super::dir;
use crate::ui::SittingWindow;

/// Called on the worker at the start of `draws_core`'s and `root_core`'s work:
/// a test blocks it to hold a core.
pub type CoreGate = Arc<dyn Fn() + Send + Sync>;

/// `open_with` with a no-op gate.
pub fn open(window: &SittingWindow, start: &Result<dir::Sitting, dir::StartError>) {
    open_with(window, start, Arc::new(|| {}));
}

/// Show the screen for `start` in `window`.
pub fn open_with(
    _window: &SittingWindow,
    _start: &Result<dir::Sitting, dir::StartError>,
    _gate: CoreGate,
) {
    unimplemented!("w14s4 B4")
}
