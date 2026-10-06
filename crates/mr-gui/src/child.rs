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
/// notification (Slint notifies before the buffer swap). software: the renderer
/// has no notifier (`Unsupported`), so from a zero-delay timer started in the
/// first winit `RedrawRequested` event, seen through the accessor.
///
/// Note for later screens: `on_winit_window_event` holds ONE filter per window;
/// a later registration (for example plan U1's IME switch) must chain this one.
pub fn arm_first_frame_signal(window: &slint::Window) {
    let sent = Rc::new(Cell::new(false));
    let s = sent.clone();
    let notifier = window.set_rendering_notifier(move |state, _| {
        if matches!(state, RenderingState::AfterRendering) && !s.replace(true) {
            Timer::single_shot(Duration::ZERO, || protocol::send(&Record::FirstFrame));
        }
    });
    if notifier.is_err() {
        window.on_winit_window_event(move |_, event| {
            // The software renderer has no rendering notifier (core
            // `renderer.rs` default returns `Unsupported`). A `Resized` is not
            // guaranteed (no window manager under Xvfb), but every frame is drawn
            // while handling `RedrawRequested`; the zero-delay timer runs after it.
            if matches!(event, WindowEvent::RedrawRequested) && !sent.replace(true) {
                Timer::single_shot(Duration::ZERO, || protocol::send(&Record::FirstFrame));
            }
            EventResult::Propagate
        });
    }
}

/// Exit status for a child that could not show its window.
const START_FAILED: u8 = 3;

/// Run the UI child.
pub fn run_ui_child(renderer: Renderer, diagnostic: bool) -> ExitCode {
    if diagnostic {
        crate::diagnostics::enable();
    }
    install_panic_hook();
    if let Some(code) = provoked(renderer) {
        return code;
    }
    // TODO(plan A5): core dumps and crash reporting off while a secret is held
    // (UI §10.1); the shell holds none.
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
    let _view = shell::install(&app, refugium_view::fixtures::profiles());
    arm_first_frame_signal(app.window());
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
