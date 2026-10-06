//! `mr-gui`: the Refugium Wallet desktop app.
// Addendum G-5: no console window on Windows. The launcher attaches to its
// parent's console for `--diagnostic` (G-5a).
#![windows_subsystem = "windows"]
#![deny(clippy::unwrap_used, clippy::expect_used)]

fn main() -> std::process::ExitCode {
    mr_gui::args::main_with(std::env::args_os())
}
