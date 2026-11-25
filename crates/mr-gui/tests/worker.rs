//! Addendum G-6: blocking work runs off the UI thread and its result comes
//! back on the UI thread through `slint::invoke_from_event_loop`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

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

/// UI spec §4.1.1 "Calling convention", verbatim.
const WORKING: &str = "mr is working. This can take a minute.";

/// Uses `depth` frames of 64 KiB each: 768 of them need 48 MiB, far more
/// than a default thread's stack (2 MiB for a spawned thread, 8 MiB for
/// Linux's main thread, 1 MiB on Windows), well inside `STACK_BYTES`
/// (64 MiB). On a smaller stack the thread overflows and the test process
/// aborts.
fn deep(depth: u32) -> u8 {
    let frame = std::hint::black_box([depth as u8; 64 << 10]);
    if depth == 0 {
        frame[0]
    } else {
        deep(depth - 1).wrapping_add(std::hint::black_box(frame[frame.len() - 1]))
    }
}

/// The calling thread's stack size as the OS reports it (Linux).
#[cfg(target_os = "linux")]
fn this_thread_stack_bytes() -> usize {
    // SAFETY: `attr` is initialised by pthread_getattr_np before it is read
    // and destroyed once; `pthread_self()` is always a valid thread.
    unsafe {
        let mut attr: libc::pthread_attr_t = std::mem::zeroed();
        assert_eq!(libc::pthread_getattr_np(libc::pthread_self(), &mut attr), 0);
        let mut size = 0usize;
        assert_eq!(libc::pthread_attr_getstacksize(&attr, &mut size), 0);
        libc::pthread_attr_destroy(&mut attr);
        size
    }
}

#[cfg(not(target_os = "linux"))]
fn this_thread_stack_bytes() -> usize {
    mr_codec::par::STACK_BYTES
}

#[test]
fn mr_call_uses_stack_bytes() {
    use common::has_label;
    use slint::ComponentHandle;
    use std::sync::mpsc;

    i_slint_backend_testing::init_integration_test_with_system_time();
    let window = mr_gui::ui::RoundPartsWindow::new().unwrap();
    window.show().unwrap();
    let ui_thread = std::thread::current().id();
    assert!(!has_label(&window, WORKING), "nothing runs yet");

    let (started, started_rx) = mpsc::channel();
    let (go, go_rx) = mpsc::channel::<()>();
    let seen: Arc<Mutex<Vec<&str>>> = Arc::default();
    let s = seen.clone();
    // The GUI's own worker for `api` calls (FOLLOWUPS
    // gui-d23-0-whole-diff-deferred-minors M-1): the helper every screen uses.
    mr_gui::worker::mr_call(
        &window,
        move || {
            let me = std::thread::current().id();
            let stack = this_thread_stack_bytes();
            let probe = deep(768);
            started.send((me, stack, probe)).unwrap();
            go_rx.recv().unwrap();
            21 * 2
        },
        move |w: &mr_gui::ui::RoundPartsWindow, answer| {
            assert_eq!(answer, 42);
            assert_eq!(std::thread::current().id(), ui_thread);
            // The result arrives after the working line has gone.
            assert!(!has_label(w, WORKING));
            s.lock().unwrap().push("done");
            slint::quit_event_loop().unwrap();
        },
    )
    .unwrap();

    // While it runs: the working line, and no Cancel anywhere.
    assert!(has_label(&window, WORKING));
    let (worker, stack, _) = started_rx.recv().unwrap();
    assert_ne!(worker, ui_thread, "the call runs off the UI thread");
    assert_eq!(stack, mr_codec::par::STACK_BYTES, "the worker's stack");
    assert!(has_label(&window, WORKING));
    assert!(
        !common::dump(&window)
            .iter()
            .any(|n| n.label.contains("Cancel") || n.value.contains("Cancel")),
        "no Cancel while mr runs"
    );
    go.send(()).unwrap();
    slint::run_event_loop_until_quit().unwrap();
    assert_eq!(*seen.lock().unwrap(), ["done"]);
    assert!(
        !has_label(&window, WORKING),
        "the line goes when the call ends"
    );
}
