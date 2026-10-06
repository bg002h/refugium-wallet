//! Fault injection for the launcher's tests (addendum G-4 "Tests force each
//! path"; plan U1 "a provoked crash and a provoked start failure").
//!
//! Compiled in only with debug assertions (`dev` and `test` profiles). A release
//! build has none: every function here returns "off", so the shipped binary
//! reads no such variable.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

/// The variable holding a comma-separated list of hook names.
pub const HOOK_VAR: &str = "REFUGIUM_TEST_HOOK";
/// Names one soname the library check must report missing.
pub const MISSING_SONAME_VAR: &str = "REFUGIUM_TEST_MISSING_SONAME";
/// Overrides the first-frame timeout, in milliseconds.
pub const TIMEOUT_VAR: &str = "REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS";
/// A window (UI or message-only child) quits its event loop this many
/// milliseconds after its first-frame signal, as if the user closed it.
pub const CLOSE_AFTER_VAR: &str = "REFUGIUM_TEST_CLOSE_AFTER_MS";

/// The UI child signals its first frame, then panics (a crash).
pub const UI_CRASH_AFTER_FIRST_FRAME: &str = "ui-crash-after-first-frame";
/// The UI child panics before its first frame, under every renderer.
pub const UI_FAIL_BEFORE_FIRST_FRAME: &str = "ui-fail-before-first-frame";
/// The UI child signals its first frame and exits cleanly (a user's close).
pub const UI_EXIT_CLEANLY: &str = "ui-exit-cleanly";
/// The UI child never signals (a hang before the first frame).
pub const UI_HANG: &str = "ui-hang";
/// The UI child panics only under femtovg; the software child exits cleanly.
pub const UI_FEMTOVG_FAILS: &str = "ui-femtovg-fails";
/// The UI child panics inside its first draw notification, before its
/// first-frame signal, with Slint, the window and the renderer started (a real
/// start failure, for the Xvfb tests).
pub const UI_FAIL_AT_FIRST_DRAW: &str = "ui-fail-at-first-draw";
/// The UI child panics from a timer in the running event loop, 300 ms after its
/// first-frame signal (a real crash after a frame, for the Xvfb tests).
pub const UI_CRASH_AFTER_DRAWN: &str = "ui-crash-after-drawn";
/// Windows: a thread reads the real `MessageBoxW` window's caption and text
/// back, prints them to stdout and closes the box (see `launcher.rs`).
pub const MESSAGE_BOX_READBACK: &str = "message-box-readback";
/// The library check passes whatever the host has.
pub const ASSUME_WINDOW_SYSTEM: &str = "assume-window-system";
/// The library check finds no GL library.
pub const ASSUME_NO_GL: &str = "assume-no-gl";
/// The message-only child fails before its first frame.
pub const MESSAGE_CHILD_FAIL: &str = "message-child-fail";
/// The message-only child signals and exits 0, as if the user closed it.
pub const MESSAGE_CHILD_OK: &str = "message-child-ok";

/// Whether the hook `name` is on.
pub fn on(name: &str) -> bool {
    #[cfg(debug_assertions)]
    {
        std::env::var(HOOK_VAR).is_ok_and(|v| v.split(',').any(|h| h.trim() == name))
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = name;
        false
    }
}

/// A soname the library check must report missing.
pub fn missing_soname() -> Option<String> {
    #[cfg(debug_assertions)]
    {
        std::env::var(MISSING_SONAME_VAR)
            .ok()
            .filter(|s| !s.is_empty())
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// A first-frame timeout override.
pub fn first_frame_timeout() -> Option<Duration> {
    #[cfg(debug_assertions)]
    {
        std::env::var(TIMEOUT_VAR)
            .ok()?
            .parse()
            .ok()
            .map(Duration::from_millis)
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// The close-after override (see [`CLOSE_AFTER_VAR`]).
pub fn close_after_ms() -> Option<u64> {
    #[cfg(debug_assertions)]
    {
        std::env::var(CLOSE_AFTER_VAR).ok()?.parse().ok()
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}
