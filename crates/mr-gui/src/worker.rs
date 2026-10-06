//! Addendum G-6, the UI-thread rule: lane A's blocking calls (RPC, signer I/O,
//! scans, key derivation) run off the UI thread, and their results come back
//! with `slint::invoke_from_event_loop`. Nothing in the shell blocks yet; this
//! is the one pattern the screens use when something does.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use crate::diag;

/// Why blocking work could not be started.
#[derive(Debug)]
pub enum WorkerError {
    /// The OS refused a thread.
    Spawn(std::io::Error),
}

/// Run `work` on a new thread, then `done(result)` on the UI thread.
///
/// `done` typically holds a `slint::Weak` of the window, which it upgrades on
/// the UI thread. If the event loop has ended by then, the result is dropped.
pub fn spawn_blocking<T, W, D>(work: W, done: D) -> Result<(), WorkerError>
where
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    D: FnOnce(T) + Send + 'static,
{
    std::thread::Builder::new()
        .name("refugium-worker".into())
        .spawn(move || {
            let result = work();
            if slint::invoke_from_event_loop(move || done(result)).is_err() {
                diag!("worker result dropped: the event loop has ended");
            }
        })
        .map(|_| ())
        .map_err(WorkerError::Spawn)
}
