//! W2 phase A (spec §W2-6, §W2-7): the OS folder and file pickers behind a small trait,
//! so rows give a stub. The production picker is the `rfd` crate (xdg-portal on Linux).
//!
//! H-4 (host walk 2026-11-20): a chooser never runs on the UI thread. `pick_*` returns at
//! once and the answer comes through the `reply` it was given, from any thread; the caller
//! makes `reply` hop back to the event loop. A stub may answer inside `pick_*`.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The chooser's answer: the path picked, `None` when cancelled. Called once.
pub type PickReply = Box<dyn FnOnce(Option<PathBuf>) + Send + 'static>;

/// What the sitting section needs of the OS pickers.
pub trait Picker {
    /// "Choose the sitting folder…": the OS folder picker, opened at `start` (the last
    /// folder chosen, if any). The answer comes through `reply`; `None`: cancelled.
    fn pick_folder(&self, start: Option<&Path>, reply: PickReply);
    /// "Read a hand-back from another file…": the OS file picker, answered as above.
    fn pick_file(&self, reply: PickReply);
}

/// The OS pickers (`rfd`), each run on its own thread.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemPicker;

/// Run `ask` on a thread, then `reply` with its answer. If the OS refuses a thread the
/// reply is `None` at once (a cancelled chooser), so the caller never waits for ever.
fn on_thread(ask: impl FnOnce() -> Option<PathBuf> + Send + 'static, reply: PickReply) {
    let slot: Arc<Mutex<Option<PickReply>>> = Arc::new(Mutex::new(Some(reply)));
    let theirs = slot.clone();
    let started = std::thread::Builder::new()
        .name("refugium-chooser".into())
        .spawn(move || {
            let answer = ask();
            let taken = theirs.lock().ok().and_then(|mut g| g.take());
            if let Some(reply) = taken {
                reply(answer);
            }
        });
    if started.is_err() {
        let taken = slot.lock().ok().and_then(|mut g| g.take());
        if let Some(reply) = taken {
            reply(None);
        }
    }
}

impl Picker for SystemPicker {
    fn pick_folder(&self, start: Option<&Path>, reply: PickReply) {
        let start = start.map(Path::to_path_buf);
        on_thread(
            move || {
                let mut d = rfd::FileDialog::new().set_title("Choose the sitting folder");
                if let Some(s) = start {
                    d = d.set_directory(s);
                }
                d.pick_folder()
            },
            reply,
        );
    }

    fn pick_file(&self, reply: PickReply) {
        on_thread(
            || {
                rfd::FileDialog::new()
                    .set_title("Read a hand-back from another file")
                    .pick_file()
            },
            reply,
        );
    }
}
