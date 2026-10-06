//! The message-only child (addendum G-4): the same binary with the software
//! renderer, holding no secret and loading no profile. It draws one message in
//! a small window with one button, signals its first frame, and exits 0 only
//! when the user closes it.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::process::ExitCode;

use slint::ComponentHandle;

use crate::child::{arm_first_frame_signal, install_panic_hook, select_backend};
use crate::launcher::Renderer;
use crate::protocol::{self, Record};
use crate::ui::MessageWindow;
use crate::{diag, test_hooks};

/// Run the message-only child.
pub fn run(message: &str) -> ExitCode {
    install_panic_hook();
    if test_hooks::on(test_hooks::MESSAGE_CHILD_FAIL) {
        return ExitCode::FAILURE;
    }
    if test_hooks::on(test_hooks::MESSAGE_CHILD_OK) {
        protocol::send(&Record::FirstFrame);
        return ExitCode::SUCCESS;
    }
    if let Err(e) = select_backend(Renderer::Software) {
        diag!("message child: backend selection failed: {e}");
        return ExitCode::FAILURE;
    }
    let window = match MessageWindow::new() {
        Ok(w) => w,
        Err(e) => {
            diag!("message child: window creation failed: {e}");
            return ExitCode::FAILURE;
        }
    };
    window.set_message(message.into());
    window.on_dismiss(|| {
        let _ = slint::quit_event_loop();
    });
    arm_first_frame_signal(window.window());
    match window.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            diag!("message child: event loop failed: {e}");
            ExitCode::FAILURE
        }
    }
}
