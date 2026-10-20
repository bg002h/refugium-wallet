//! The round's two local timers (plan lane D23, "D23 crates and seams"): the
//! elapsed-time display's once-a-minute redraw (UI §12.1, Brian's ruling
//! MD24-2; D23-5) and, from D23-6, the clipboard's 60-second clear. Neither
//! makes a Core call: each only redraws, or clears, from this computer's
//! monotonic clock ([`crate::clock::MonotonicClock`]), so neither is a poll
//! (§4.2.1 "No background watching"). No other module of the round holds a
//! timer.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use slint::{Timer, TimerMode};

/// The elapsed-time display is redrawn once a minute.
pub const ELAPSED_REDRAW: Duration = Duration::from_secs(60);

/// The elapsed-time display's redraw: runs while the display runs.
#[derive(Default)]
pub struct ElapsedRedraw {
    timer: Timer,
}

impl ElapsedRedraw {
    /// Start the once-a-minute `redraw` when `shown` and it is not running;
    /// stop it when not `shown`.
    pub fn keep(&self, shown: bool, redraw: impl FnMut() + 'static) {
        if shown && !self.timer.running() {
            self.timer
                .start(TimerMode::Repeated, ELAPSED_REDRAW, redraw);
        } else if !shown && self.timer.running() {
            self.timer.stop();
        }
    }

    /// Whether the redraw runs.
    pub fn running(&self) -> bool {
        self.timer.running()
    }
}
