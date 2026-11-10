//! The Sitting build (W-14 stage 4): the offline Make a root screen. Compiled
//! only with the `sitting` feature, which the online build never enables.
#![cfg(feature = "sitting")]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod dir;
pub mod files;
pub mod root;
pub mod screen;
pub mod texts;

use std::path::PathBuf;

use slint::ComponentHandle;
use std::process::ExitCode;

/// The Sitting UI child's body: the directory step of S4-12 over the default
/// places, then the window.
pub fn run() -> ExitCode {
    let xdg = std::env::var_os("XDG_RUNTIME_DIR");
    run_with(&dir::default_places(xdg.as_deref()), |start| {
        let window = match crate::ui::SittingWindow::new() {
            Ok(w) => w,
            Err(e) => {
                crate::diag!("window creation failed: {e}");
                return ExitCode::from(START_FAILED);
            }
        };
        screen::open(&window, start);
        crate::child::arm_first_frame_signal(&window, true);
        match window.run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                crate::diag!("event loop failed: {e}");
                ExitCode::from(START_FAILED)
            }
        }
    })
}

/// The exit code of a start that failed (child.rs's `START_FAILED`).
const START_FAILED: u8 = 3;

/// The directory step, `body`, then the removal: `body` gets the start's
/// result; after it returns, an `Ok` sitting's directory goes through
/// `dir::remove_when_idle` and then the lock drops.
pub fn run_with(
    places: &[PathBuf],
    body: impl FnOnce(&Result<dir::Sitting, dir::StartError>) -> ExitCode,
) -> ExitCode {
    let start = dir::start(places);
    let code = body(&start);
    if let Ok(s) = &start
        && let Err(e) = dir::remove_when_idle(s.cores(), s.path())
    {
        crate::diag!("could not remove {}: {e}", s.path().display());
    }
    code
}
