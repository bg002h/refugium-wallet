//! The UI child (addendum G-4, G-5a): selects the winit backend with the
//! renderer the launcher chose, runs the shell, and signals its first frame.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Duration;

use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::{EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, RenderingState, Timer};

use crate::clock::InstantClock;
use crate::launcher::{Renderer, VERSION};
use crate::protocol::{self, Record};
use crate::ui::AppWindow;
use crate::{diag, shell, test_hooks};

/// Install the panic hook before anything else (G-5a). It writes a fixed,
/// short record to the launcher: the version and the source file and line.
/// It never writes the payload, which could hold data, and it replaces the
/// default hook, which would print the payload to stderr.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let location = info.location().map_or_else(
            || "unknown".to_owned(),
            |l| format!("{}:{}", l.file(), l.line()),
        );
        protocol::send(&Record::Panic {
            version: VERSION.to_owned(),
            location: location.clone(),
        });
        diag!("panic at {location}");
    }));
}

/// Select the winit backend with this renderer (G-4: by name, not by
/// `SLINT_BACKEND`).
pub fn select_backend(renderer: Renderer) -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(renderer.name().into())
        .select()
}

/// Arrange the first-frame signal (G-4 "The first-frame signal, per renderer").
///
/// femtovg: from a zero-delay timer started in the first `AfterRendering`
/// notification (Slint notifies before the buffer swap).
///
/// software: the renderer has no notifier (core `renderer.rs` returns
/// `Unsupported`), and no `Resized` arrives under Xvfb without a window
/// manager, so the timer starts in the first winit `RedrawRequested` seen
/// through the accessor. Slint runs that filter *before* its draw
/// (i-slint-backend-winit 1.18.1 `dispatch_winit_window_event`), so the timer
/// alone would not prove the draw worked (R1-M1). It does by this order, read
/// from the 1.18.1 sources: a draw's `Err` (softbuffer resize, buffer or
/// present, `renderer/sw.rs`) makes `window_event` store the error and call
/// `event_loop.exit()` (`event_loop.rs`); Slint fires timers only in
/// `new_events`, at the start of the *next* loop iteration, which winit does
/// not begin after an exit. So the timer runs only if the draw returned `Ok`.
/// It also checks that the window is still shown with a non-zero size, since
/// `sw.rs` returns `Ok` without presenting when it has no surface or size.
///
/// This one winit filter (`on_winit_window_event`), installed on every window
/// armed here and for every renderer, does both jobs: on each
/// `ModifiersChanged` it resyncs Slint's modifier state
/// ([`crate::modifiers::resync`], UI §5.5 "Modifier keys" [D24-E31]), and,
/// when the rendering notifier is unsupported, it runs the first-frame branch
/// on `RedrawRequested` above. It returns `Propagate` for every event.
/// `on_winit_window_event` holds ONE filter per window: any later filter (for
/// example plan U1's IME switch) must be chained into this one.
///
/// `ui_child`: the UI child's debug-only fault hooks apply (never to the
/// message-only child, which inherits the same environment).
pub fn arm_first_frame_signal<C: ComponentHandle + 'static>(component: &C, ui_child: bool) {
    let window = component.window();
    let fail_at_first_draw = ui_child && test_hooks::on(test_hooks::UI_FAIL_AT_FIRST_DRAW);
    let crash_after = ui_child && test_hooks::on(test_hooks::UI_CRASH_AFTER_DRAWN);
    let sent = Rc::new(Cell::new(false));
    let s = sent.clone();
    let weak = component.as_weak();
    let notifier = window.set_rendering_notifier(move |state, _| {
        if matches!(state, RenderingState::AfterRendering) && !s.replace(true) {
            if fail_at_first_draw {
                provoke_panic();
            }
            Timer::single_shot(Duration::ZERO, move || signal_first_frame(crash_after));
        }
    });
    let unsupported = notifier.is_err();
    window.on_winit_window_event(move |w, event| {
        if let WindowEvent::ModifiersChanged(m) = event {
            crate::modifiers::resync(w, m.state());
        }
        if unsupported && matches!(event, WindowEvent::RedrawRequested) && !sent.replace(true) {
            if fail_at_first_draw {
                provoke_panic();
            }
            let weak = weak.clone();
            Timer::single_shot(Duration::ZERO, move || {
                let shown = weak.upgrade().is_some_and(|c| {
                    let w = c.window();
                    let size = w.size();
                    w.is_visible() && size.width > 0 && size.height > 0
                });
                if shown {
                    signal_first_frame(crash_after);
                } else {
                    diag!("first draw left no window; no first-frame signal");
                }
            });
        }
        EventResult::Propagate
    });
}

/// Send the first-frame record, then run the debug-only after-frame hooks.
fn signal_first_frame(crash_after: bool) {
    protocol::send(&Record::FirstFrame);
    if crash_after {
        // A crash inside the running event loop, after a real frame (plan U1,
        // G-4 "a forced crash after the first frame"): from a timer, so the
        // event loop, the renderer and the window are all live.
        Timer::single_shot(Duration::from_millis(300), || provoke_panic());
    }
    if let Some(ms) = test_hooks::close_after_ms() {
        // The user closing the window, for the real-window tests.
        Timer::single_shot(Duration::from_millis(ms), || {
            let _ = slint::quit_event_loop();
        });
    }
}

/// Exit status for a child that could not show its window: cannot start (32,
/// the constellation exit-code spec R12). The launcher reads only success.
const START_FAILED: u8 = mr_codec::app::exit_codes::IO;

/// Core dumps off for the whole UI child, from its start (UI §10.1; k-core-dumps): it holds the
/// save password and K1 while a save or an open file is in use. `RLIMIT_CORE` 0, soft and hard:
/// the kernel writes no core file, and systemd-coredump stores none ("Resource limits disable
/// core dumping"). `PR_SET_DUMPABLE` and the Windows and macOS crash-report controls are plan
/// A5b's.
#[cfg(target_os = "linux")]
pub fn dumps_off() -> std::io::Result<()> {
    let zero = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: setrlimit reads `zero`, which lives for the call.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &zero) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// Core dumps off: plan A5b names this system's control; nothing yet.
#[cfg(not(target_os = "linux"))]
pub fn dumps_off() -> std::io::Result<()> {
    Ok(())
}

/// Run the UI child.
pub fn run_ui_child(renderer: Renderer, diagnostic: bool) -> ExitCode {
    if diagnostic {
        crate::diagnostics::enable();
        // Windows: G-5a hands the launcher's stderr down by inheritance. When
        // that handle is unusable in the child anyway (seen under Wine 11 with
        // a console the launcher attached to), the child applies G-5a's same
        // check and attaches to its parent's console, the launcher's. A usable
        // handle (a file, a pipe) is left alone. stdin and stdout (the
        // launcher's record pipe) are kept as they were. Not Windows: a no-op.
        crate::diagnostics::attach_parent_console_for_stderr_if_needed();
    }
    install_panic_hook();
    // Core dumps off first thing, before the provoked test paths (the test proves the call)
    // and before any password or key can be typed (UI §10.1); plan A5b adds
    // PR_SET_DUMPABLE and the Windows and macOS crash-report controls.
    if let Err(e) = dumps_off() {
        diag!("core dumps not turned off: {e}");
    }
    if let Some(code) = provoked(renderer) {
        return code;
    }
    if let Err(e) = select_backend(renderer) {
        diag!("backend selection failed: {e}");
        return ExitCode::from(START_FAILED);
    }
    let app = match AppWindow::new() {
        Ok(app) => app,
        Err(e) => {
            diag!("window creation failed: {e}");
            return ExitCode::from(START_FAILED);
        }
    };
    // TODO(plan A1, A5): profiles from the encrypted files and the node; fixtures
    // until then. TODO(plan A8): the BOOTSEL watcher and its warning.
    // Plan lane D23 ("Test seams"): the HTTP client's factory (a scripted
    // Core under the debug-only hook `scripted-core-restore-set`), then the
    // start-up try right after install (UI §4.2.1 row N1).
    let scripted = test_hooks::scripted_node();
    let real_node = scripted.is_none();
    let node = scripted.unwrap_or_else(|| Box::new(refugium_node::http::factory()));
    let installed = shell::install_round(
        &app,
        refugium_view::fixtures::profiles(),
        node,
        Rc::new(InstantClock::new()),
    );
    crate::node_screen::install_network_launcher(&app, renderer);
    // The scan record in Refugium's config folder (UI §12.1, erratum
    // D24-E6; STOP 1 ruled): only for a real node, so the scripted-Core
    // test hook writes no file.
    if real_node {
        // R2's discovery reads this computer's own processes and files.
        installed
            .node
            .set_discovery_host(Box::new(refugium_node::procs::SystemHost));
        use refugium_view::restore::scan_record::{ConfigEnv, ConfigOs, FileRecords, record_path};
        if let Some(path) = record_path(ConfigOs::this(), &ConfigEnv::from_process()) {
            // Erratum D24-E10: a write waiting for the lock tries it again
            // at round_timers' pause, so step 6 shows who holds it.
            let pause = std::sync::Arc::new(crate::round_timers::LockPause);
            installed
                .restore
                .set_scan_records(std::sync::Arc::new(FileRecords::at(path).with_pacer(pause)));
        }
    }
    // The remembered cookie files in the same folder (UI §4.2.1
    // "Remembered cookie files", D24-E17): for a real node only; no store
    // when there is no config folder (R-8).
    if real_node {
        use refugium_view::restore::scan_record::{ConfigEnv, ConfigOs, config_dir};
        if let Some(dir) = config_dir(ConfigOs::this(), &ConfigEnv::from_process()) {
            installed
                .node
                .set_cookie_paths(Box::new(refugium_node::remembered::FileStore::new(dir)));
        }
    }
    test_hooks::walk_restore_set(&app, &installed);
    shell::start_up_connect(&app);
    crate::help::launch(&app);
    arm_first_frame_signal(&app, true);
    match app.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            diag!("event loop failed: {e}");
            ExitCode::from(START_FAILED)
        }
    }
}

/// The debug-only provoked paths (see [`crate::test_hooks`]).
fn provoked(renderer: Renderer) -> Option<ExitCode> {
    if test_hooks::on(test_hooks::UI_CRASH_AFTER_FIRST_FRAME) {
        protocol::send(&Record::FirstFrame);
        provoke_panic();
    }
    if test_hooks::on(test_hooks::UI_FAIL_BEFORE_FIRST_FRAME) {
        provoke_panic();
    }
    if test_hooks::on(test_hooks::UI_FEMTOVG_FAILS) {
        // What the launcher left of the Wayland variables in this child (tests only).
        diag!(
            "{} child env: carrier={:?} wayland={:?}",
            renderer.name(),
            std::env::var_os(crate::args::HOST_WAYLAND_DISPLAY_VAR),
            std::env::var_os("WAYLAND_DISPLAY")
        );
        if renderer == Renderer::Femtovg {
            provoke_panic();
        }
        protocol::send(&Record::FirstFrame);
        return Some(ExitCode::SUCCESS);
    }
    if test_hooks::on(test_hooks::UI_EXIT_CLEANLY) {
        protocol::send(&Record::FirstFrame);
        return Some(ExitCode::SUCCESS);
    }
    if test_hooks::on(test_hooks::UI_HANG) {
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    }
    None
}

/// A planted panic whose payload must never leave the process (G-5a).
fn provoke_panic() -> ! {
    std::panic::panic_any("PLANTED-PAYLOAD-must-not-leak 9f3c")
}
