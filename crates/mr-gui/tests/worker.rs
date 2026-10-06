//! Addendum G-6: blocking work runs off the UI thread and its result comes
//! back on the UI thread through `slint::invoke_from_event_loop`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

#[test]
fn work_runs_off_the_ui_thread_and_returns_on_it() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui_thread = std::thread::current().id();
    let seen: Arc<Mutex<Vec<(&str, std::thread::ThreadId)>>> = Arc::default();
    let (s1, s2) = (seen.clone(), seen.clone());
    mr_gui::worker::spawn_blocking(
        move || {
            s1.lock()
                .unwrap()
                .push(("work", std::thread::current().id()));
            21 * 2
        },
        move |answer| {
            assert_eq!(answer, 42);
            s2.lock()
                .unwrap()
                .push(("done", std::thread::current().id()));
            slint::quit_event_loop().unwrap();
        },
    )
    .unwrap();
    slint::run_event_loop_until_quit().unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].0, "work");
    assert_ne!(seen[0].1, ui_thread, "the work ran off the UI thread");
    assert_eq!(
        seen[1],
        ("done", ui_thread),
        "the result came back on the UI thread"
    );
}
