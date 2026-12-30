//! Addendum G-6, the UI-thread rule: lane A's blocking calls (RPC, signer I/O,
//! scans, key derivation) run off the UI thread, and their results come back
//! with `slint::invoke_from_event_loop`. Nothing in the shell blocks yet; this
//! is the one pattern the screens use when something does. An mr `api`
//! call uses [`mr_call`], which also gives the thread mr's stack.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use refugium_view::mr_panel;
use slint::ComponentHandle;

use crate::diag;
use crate::ui::RoundBridge;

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

/// Run one mr `api` call (UI §4.1.1 "Calling convention"): `work` runs on a
/// new thread with `mr_codec::par::STACK_BYTES` of stack (API spec §2.5),
/// never on the UI thread; while it runs, `window`'s `RoundBridge` shows
/// "mr is working. This can take a minute." (no Cancel: a call runs to its
/// end, API spec MD-11 (a)). Then, on the UI thread, the line goes and
/// `done(window, result)` runs. If the window has gone by then, the result
/// is dropped. This is the one helper every screen's `api` call uses.
pub fn mr_call<C, T, W, D>(window: &C, work: W, done: D) -> Result<(), WorkerError>
where
    C: ComponentHandle + 'static,
    for<'a> RoundBridge<'a>: slint::Global<'a, C>,
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    D: FnOnce(&C, T) + Send + 'static,
{
    mr_call_shown(window, Arc::default(), work, done)
}

/// Whether the working line of an mr call was taken away before the call's end.
pub type Hidden = Arc<AtomicBool>;

/// The working line of the call with this mark goes now, once: the window has stopped waiting
/// for it. The call itself runs to its end.
pub fn hide_call<C>(window: &C, hidden: &Hidden)
where
    C: ComponentHandle,
    for<'a> RoundBridge<'a>: slint::Global<'a, C>,
{
    if !hidden.swap(true, Ordering::SeqCst) {
        call_ended(window);
    }
}

/// [`mr_call`] whose working line [`hide_call`] can take away while it runs.
pub fn mr_call_shown<C, T, W, D>(
    window: &C,
    hidden: Hidden,
    work: W,
    done: D,
) -> Result<(), WorkerError>
where
    C: ComponentHandle + 'static,
    for<'a> RoundBridge<'a>: slint::Global<'a, C>,
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    D: FnOnce(&C, T) + Send + 'static,
{
    let theirs = hidden.clone();
    let bridge = window.global::<RoundBridge>();
    bridge.set_working_text(mr_panel::WORKING.into());
    bridge.set_mr_running(bridge.get_mr_running().saturating_add(1));
    let weak = window.as_weak();
    let spawned = std::thread::Builder::new()
        .name("refugium-mr-call".into())
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let result = work();
            let back = slint::invoke_from_event_loop(move || {
                if let Some(w) = weak.upgrade() {
                    hide_call(&w, &theirs);
                    done(&w, result);
                }
            });
            if back.is_err() {
                diag!("mr call result dropped: the event loop has ended");
            }
        });
    match spawned {
        Ok(_) => Ok(()),
        Err(e) => {
            hide_call(window, &hidden);
            Err(WorkerError::Spawn(e))
        }
    }
}

fn call_ended<C>(window: &C)
where
    C: ComponentHandle,
    for<'a> RoundBridge<'a>: slint::Global<'a, C>,
{
    let bridge = window.global::<RoundBridge>();
    bridge.set_mr_running(bridge.get_mr_running().saturating_sub(1).max(0));
}
