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

/// Where a chooser opens when no earlier folder is known: `<home>/sitting` when that
/// directory exists (an alpha-testing default, Brian 2026-12-08), else `home` itself, so
/// the chooser never opens on the empty "Recent" view. `None` when `home` is unknown.
pub fn default_start(home: &Path) -> Option<PathBuf> {
    if home.as_os_str().is_empty() {
        return None;
    }
    let sitting = home.join("sitting");
    Some(if sitting.is_dir() {
        sitting
    } else {
        home.to_path_buf()
    })
}

/// Where a chooser opens: the last folder chosen, else [`default_start`].
pub fn start_dir(last: Option<&Path>, home: &Path) -> Option<PathBuf> {
    last.map(Path::to_path_buf).or_else(|| default_start(home))
}

/// What the sitting section needs of the OS pickers.
pub trait Picker {
    /// "Choose the sitting folder…": the OS folder picker, opened at `start` (the last
    /// folder chosen, if any). The answer comes through `reply`; `None`: cancelled.
    fn pick_folder(&self, start: Option<&Path>, reply: PickReply);
    /// "Read a hand-back from another file…": the OS file picker, opened at `start`,
    /// answered as above.
    fn pick_file(&self, start: Option<&Path>, reply: PickReply);
    /// The folder picker under the caller's window title (kits spec 5.1).
    fn folder_titled(&self, _title: &str, start: Option<&Path>, reply: PickReply) {
        self.pick_folder(start, reply);
    }
    /// The file picker under the caller's window title.
    fn file_titled(&self, _title: &str, start: Option<&Path>, reply: PickReply) {
        self.pick_file(start, reply);
    }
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
            // A panic in the chooser answers `None`, so the caller's chooser never stays open.
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask))
                .ok()
                .flatten();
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

    fn pick_file(&self, start: Option<&Path>, reply: PickReply) {
        let start = start.map(Path::to_path_buf);
        on_thread(
            move || {
                let mut d = rfd::FileDialog::new().set_title("Read a hand-back from another file");
                if let Some(s) = start {
                    d = d.set_directory(s);
                }
                d.pick_file()
            },
            reply,
        );
    }

    fn folder_titled(&self, title: &str, start: Option<&Path>, reply: PickReply) {
        let (title, start) = (title.to_owned(), start.map(Path::to_path_buf));
        on_thread(
            move || {
                let mut d = rfd::FileDialog::new().set_title(title);
                if let Some(s) = start {
                    d = d.set_directory(s);
                }
                d.pick_folder()
            },
            reply,
        );
    }

    fn file_titled(&self, title: &str, start: Option<&Path>, reply: PickReply) {
        let (title, start) = (title.to_owned(), start.map(Path::to_path_buf));
        on_thread(
            move || {
                let mut d = rfd::FileDialog::new().set_title(title);
                if let Some(s) = start {
                    d = d.set_directory(s);
                }
                d.pick_file()
            },
            reply,
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    fn temp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("picker-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn default_start_prefers_home_sitting_when_it_exists() {
        let home = temp("has-sitting");
        std::fs::create_dir_all(home.join("sitting")).unwrap();
        assert_eq!(default_start(&home), Some(home.join("sitting")));
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn default_start_is_home_when_sitting_is_missing() {
        let home = temp("no-sitting");
        assert_eq!(default_start(&home), Some(home.clone()));
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn default_start_is_none_without_a_home() {
        assert_eq!(default_start(Path::new("")), None);
    }

    #[test]
    fn start_dir_keeps_the_last_folder() {
        let last = Path::new("/last");
        assert_eq!(
            start_dir(Some(last), Path::new("/h")),
            Some(PathBuf::from("/last"))
        );
    }

    /// H-4: `on_thread` returns while the chooser is still open, and the answer arrives
    /// later from another thread.
    #[test]
    fn on_thread_returns_before_the_chooser_answers() {
        let (release_tx, release_rx) = channel::<()>();
        let (answer_tx, answer_rx) = channel();
        let caller = std::thread::current().id();
        on_thread(
            move || {
                release_rx.recv_timeout(Duration::from_secs(10)).ok()?;
                Some(PathBuf::from("/chosen"))
            },
            Box::new(move |a| {
                let _ = answer_tx.send((a, std::thread::current().id()));
            }),
        );
        // Still open: nothing answered yet.
        assert!(answer_rx.try_recv().is_err());
        release_tx.send(()).unwrap();
        let (a, on) = answer_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(a, Some(PathBuf::from("/chosen")));
        assert_ne!(on, caller, "the answer came on the caller's thread");
    }

    /// M1: a chooser that panics still answers (`None`), so the caller's chooser-open flag
    /// clears and its buttons come back.
    #[test]
    fn on_thread_answers_none_when_the_chooser_panics() {
        let (answer_tx, answer_rx) = channel();
        on_thread(
            || panic!("the chooser broke"),
            Box::new(move |a| {
                let _ = answer_tx.send(a);
            }),
        );
        let a = answer_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("a panicking chooser never answered");
        assert_eq!(a, None);
    }
}
