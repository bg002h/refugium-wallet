//! The round's local timers (plan lane D23, "D23 crates and seams"): the
//! elapsed-time display's once-a-minute redraw (UI §12.1, Brian's ruling
//! MD24-2; D23-5), the clipboard's 60-second clear (§12.2 Receive's "Copy",
//! §8 step 9; D23-6). None makes a Core call: one redraws from this
//! computer's monotonic clock ([`crate::clock::MonotonicClock`]) and one
//! clears the clipboard, so none is a poll of Core (§4.2.1 "No background
//! watching"). No other module of the round holds a timer.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::rc::Rc;
use std::time::Duration;

use slint::{Timer, TimerMode};

use crate::clipboard::Clipboard;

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

/// Watch the local files the offline sitting returns after minting.
#[derive(Default)]
pub(crate) struct BackupResultWatch {
    timer: Timer,
}

impl BackupResultWatch {
    pub(crate) fn start(&self, check_files: impl FnMut() + 'static) {
        self.timer
            .start(TimerMode::Repeated, Duration::from_secs(1), check_files);
    }
}

/// A copied address is cleared after this long (§8 step 9).
pub const CLIPBOARD_CLEAR: Duration = Duration::from_secs(60);

/// The clipboard's clear: 60 seconds after a Copy, the copied text is
/// cleared, unless the clipboard holds something else by then (the holder
/// copied another text). A later Copy restarts it.
#[derive(Default)]
pub struct ClipboardClear {
    timer: Timer,
}

impl ClipboardClear {
    /// `text` was just put on `clipboard`: clear it in 60 seconds.
    pub fn start(&self, clipboard: Rc<dyn Clipboard>, text: String) {
        self.timer.start(
            TimerMode::SingleShot,
            CLIPBOARD_CLEAR,
            move || match clipboard.text() {
                Some(held) if held != text => {}
                _ => clipboard.clear(),
            },
        );
    }

    /// Whether a clear is pending.
    pub fn running(&self) -> bool {
        self.timer.running()
    }
}

/// The autosave of an open save file (save/load SL-4): a change is in the
/// file no later than this after the first due change (half of the spec's
/// 2 s bound).
pub const AUTOSAVE_DELAY: Duration = Duration::from_secs(1);

/// The autosave's one-shot: started by the first due change of Create's
/// draft, it runs `save` once, [`AUTOSAVE_DELAY`] later. It makes no Core
/// call: the save writes a local file on a worker thread.
#[derive(Default)]
pub struct AutosaveDelay {
    timer: Timer,
}

impl AutosaveDelay {
    /// Run `save` in [`AUTOSAVE_DELAY`].
    pub fn start(&self, save: impl FnMut() + 'static) {
        self.timer
            .start(TimerMode::SingleShot, AUTOSAVE_DELAY, save);
    }

    /// Whether a save waits.
    pub fn running(&self) -> bool {
        self.timer.running()
    }
}
