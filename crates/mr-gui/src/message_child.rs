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

/// Ask the system to stop this process when its launcher dies (W-I8): a launcher stopped by
/// SIGTERM left its message window open, with nothing to supervise it. A no-op off Linux.
pub fn die_with_parent() {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: prctl with PR_SET_PDEATHSIG takes one signal number and no pointers;
        // getppid takes no arguments.
        unsafe {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            // The launcher may have died before the request took hold (this process now has the
            // init process as its parent): end as the request would have.
            if libc::getppid() == 1 {
                libc::raise(libc::SIGTERM);
            }
        }
    }
}

/// Exit status when the message window cannot be shown: cannot start (32, the
/// constellation exit-code spec R12). The launcher reads only success.
const START_FAILED: u8 = mr_codec::app::exit_codes::IO;

/// Run the message-only child.
pub fn run(message: &str) -> ExitCode {
    install_panic_hook();
    die_with_parent();
    if test_hooks::on(test_hooks::MESSAGE_CHILD_FAIL) {
        return ExitCode::from(START_FAILED);
    }
    if test_hooks::on(test_hooks::MESSAGE_CHILD_OK) {
        protocol::send(&Record::FirstFrame);
        return ExitCode::SUCCESS;
    }
    if let Err(e) = select_backend(Renderer::Software) {
        diag!("message child: backend selection failed: {e}");
        return ExitCode::from(START_FAILED);
    }
    let window = match MessageWindow::new() {
        Ok(w) => w,
        Err(e) => {
            diag!("message child: window creation failed: {e}");
            return ExitCode::from(START_FAILED);
        }
    };
    crate::help::load_appearance(&window.global::<crate::ui::Theme>());
    window.set_message(message.into());
    window.on_dismiss(|| {
        let _ = slint::quit_event_loop();
    });
    arm_first_frame_signal(&window, false);
    match window.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            diag!("message child: event loop failed: {e}");
            ExitCode::from(START_FAILED)
        }
    }
}
