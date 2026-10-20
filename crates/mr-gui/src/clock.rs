//! The monotonic clock seam (plan lane D23, "Test seams", *Clocks*): the
//! round's local timers (D23-5's elapsed-time display, D23-6's clipboard
//! clear) read the time from a `MonotonicClock` given to `shell::install`,
//! so tests can move it by hand (the Slint testing backend's mock time does
//! not move `std::time::Instant`).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

/// A monotonic clock: the time since a fixed start.
pub trait MonotonicClock {
    /// The time since this clock's start.
    fn since_start(&self) -> Duration;
}

/// The production clock: `std::time::Instant`, from when it was made.
#[derive(Clone, Copy, Debug)]
pub struct InstantClock {
    start: Instant,
}

impl InstantClock {
    /// A clock starting now.
    pub fn new() -> Self {
        InstantClock {
            start: Instant::now(),
        }
    }
}

impl Default for InstantClock {
    fn default() -> Self {
        InstantClock::new()
    }
}

impl MonotonicClock for InstantClock {
    fn since_start(&self) -> Duration {
        self.start.elapsed()
    }
}
