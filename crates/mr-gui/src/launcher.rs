//! The launcher (addendum G-4, G-5a). `mr-gui` starts here: the parent never
//! opens a window; the UI runs in a child of the same binary.
//!
//! 1. Check the window-system libraries (G-4 step 1, [`crate::libcheck`]).
//! 2. Start the UI child with femtovg; it signals its first frame over a pipe.
//! 3. If it ends or times out before that, kill it, wait, and start the
//!    software child. Two UIs never run at once.
//! 4. If that fails too, show the start-failure message. After a first frame,
//!    an abnormal exit is a crash, shown with the crash message.
//!
//! Nothing is persisted: no flag file, no log file (G-4, G-5a; UI §10.3).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use refugium_view::texts;

use crate::diag;
use crate::libcheck::{self, LibCheck};
use crate::protocol::Record;
use crate::test_hooks;

/// The app's version, in every crash and start-failure message.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How long a child has to signal its first frame (G-4 step 3: "a fixed timeout").
pub const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(20);

/// A crash within this long after the first frame, under femtovg, adds UI
/// §10.3's software-render hint ("within a few seconds").
pub const HINT_WINDOW: Duration = Duration::from_secs(5);

/// The UI child's renderer (G-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    /// Hardware graphics (OpenGL).
    Femtovg,
    /// Slint's software renderer.
    Software,
}

impl Renderer {
    /// Slint's renderer name.
    pub fn name(self) -> &'static str {
        match self {
            Renderer::Femtovg => "femtovg",
            Renderer::Software => "software",
        }
    }

    /// Parse a renderer name given on the child's command line.
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "femtovg" => Some(Renderer::Femtovg),
            "software" => Some(Renderer::Software),
            _ => None,
        }
    }
}

/// The launcher's options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LaunchOptions {
    /// `--software-render` or `REFUGIUM_SOFTWARE_RENDER=1` (G-4).
    pub software_only: bool,
    /// `--diagnostic` (G-5a).
    pub diagnostic: bool,
}

/// How a supervised child ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChildEnd {
    /// It ended, or was killed after the timeout, before its first-frame signal.
    BeforeFrame {
        /// Killed because it sent nothing within the timeout.
        timed_out: bool,
        /// The panic record's location, if it sent one.
        panic_at: Option<String>,
    },
    /// It signalled its first frame, then exited.
    AfterFrame {
        /// Exit status 0.
        success: bool,
        /// The panic record's location, if it sent one.
        panic_at: Option<String>,
        /// Time from the first frame to the exit.
        ran_for: Duration,
    },
}

/// What the launcher decided after the UI children (pure, for tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The user closed the app.
    Clean,
    /// A crash after the first frame: UI §10.3's crash message.
    Crash {
        /// The panic location.
        location: Option<String>,
        /// Whether the software-render hint is added.
        software_hint: bool,
    },
    /// Every renderer failed before its first frame.
    StartFailure {
        /// The last panic location.
        location: Option<String>,
    },
}

/// The renderers to try, in order (G-4).
pub fn renderers(opts: LaunchOptions, libs: &LibCheck) -> Vec<Renderer> {
    if opts.software_only || !libs.gl {
        vec![Renderer::Software]
    } else {
        vec![Renderer::Femtovg, Renderer::Software]
    }
}

/// Decide from the children's ends, in the order they ran. Pure.
pub fn decide(ends: &[(Renderer, ChildEnd)]) -> Verdict {
    let mut last_panic = None;
    for (renderer, end) in ends {
        match end {
            ChildEnd::AfterFrame { success: true, .. } => return Verdict::Clean,
            ChildEnd::AfterFrame {
                success: false,
                panic_at,
                ran_for,
            } => {
                let software_hint = *renderer == Renderer::Femtovg
                    && *ran_for <= HINT_WINDOW
                    && cfg!(any(target_os = "linux", windows));
                return Verdict::Crash {
                    location: panic_at.clone(),
                    software_hint,
                };
            }
            ChildEnd::BeforeFrame { panic_at, .. } => {
                if panic_at.is_some() {
                    last_panic.clone_from(panic_at);
                }
            }
        }
    }
    Verdict::StartFailure {
        location: last_panic,
    }
}

/// The message text for a verdict, or `None` for a clean exit.
pub fn message_for(verdict: &Verdict) -> Option<String> {
    match verdict {
        Verdict::Clean => None,
        Verdict::Crash {
            location,
            software_hint,
        } => Some(texts::crash_message(
            VERSION,
            location.as_deref(),
            *software_hint,
        )),
        Verdict::StartFailure { location } => Some(texts::start_failure_message(
            VERSION,
            location.as_deref(),
            cfg!(target_os = "linux"),
            &[],
        )),
    }
}

/// Run the launcher. Returns the process's exit status.
pub fn run(opts: LaunchOptions) -> ExitCode {
    if opts.diagnostic {
        crate::diagnostics::enable();
        crate::diagnostics::attach_parent_console_if_needed();
    }
    let libs = libcheck::check();
    diag!("library check: {libs:?}");
    if !libs.window_system_ok() {
        let msg = texts::start_failure_message(VERSION, None, true, &libs.missing);
        show_message(&msg, false);
        return ExitCode::FAILURE;
    }
    let timeout = test_hooks::first_frame_timeout().unwrap_or(FIRST_FRAME_TIMEOUT);
    let mut ends = Vec::new();
    for renderer in renderers(opts, &libs) {
        let end = match ui_child_command(renderer, opts.diagnostic) {
            Ok(cmd) => supervise(cmd, timeout),
            Err(e) => {
                diag!("cannot find own executable: {e}");
                Err(e)
            }
        };
        let end = end.unwrap_or_else(|e| {
            diag!("could not start the {} child: {e}", renderer.name());
            ChildEnd::BeforeFrame {
                timed_out: false,
                panic_at: None,
            }
        });
        diag!("{} child ended: {end:?}", renderer.name());
        let done = matches!(end, ChildEnd::AfterFrame { .. });
        ends.push((renderer, end));
        if done {
            break;
        }
    }
    let verdict = decide(&ends);
    match message_for(&verdict) {
        None => ExitCode::SUCCESS,
        Some(msg) => {
            show_message(&msg, true);
            ExitCode::FAILURE
        }
    }
}

fn own_exe() -> std::io::Result<Command> {
    Ok(Command::new(std::env::current_exe()?))
}

/// The UI child's command line and environment (G-4).
fn ui_child_command(renderer: Renderer, diagnostic: bool) -> std::io::Result<Command> {
    let mut cmd = own_exe()?;
    cmd.arg(crate::args::UI_CHILD).arg(renderer.name());
    if diagnostic {
        cmd.arg("--diagnostic");
    }
    // The renderer reaches the child as an argument, never as SLINT_BACKEND,
    // which anything the UI spawns would inherit. The launcher clears
    // SLINT_DEFAULT_FONT (G-2) and the user's software-render switch.
    cmd.env_remove("SLINT_BACKEND")
        .env_remove("SLINT_DEFAULT_FONT")
        .env_remove(crate::args::SOFTWARE_RENDER_VAR)
        // G-4 "Caches the child would write": no shader disk caches.
        .env("MESA_SHADER_CACHE_DISABLE", "true")
        .env("MESA_GLSL_CACHE_DISABLE", "true")
        .env("__GL_SHADER_DISK_CACHE", "0");
    Ok(cmd)
}

/// Run a child that speaks [`Record`]s on its stdout, and wait for its end.
/// Before its first frame it has `timeout`; after it, no limit.
pub fn supervise(mut cmd: Command, timeout: Duration) -> std::io::Result<ChildEnd> {
    // stderr is inherited: the child's diagnostics reach the same terminal, and
    // on Windows the launcher's (possibly attached) handle passes down (G-5a).
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let mut child = cmd.spawn()?;
    let rx = spawn_reader(&mut child);
    let started = Instant::now();
    let mut panic_at = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(Record::FirstFrame) => {
                let frame_at = Instant::now();
                diag!("child {}: first frame", child.id());
                let status = child.wait()?;
                drain(&rx, &mut panic_at);
                return Ok(ChildEnd::AfterFrame {
                    success: status.success(),
                    panic_at,
                    ran_for: frame_at.elapsed(),
                });
            }
            Ok(Record::Panic { location, .. }) => panic_at = Some(location),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // The pipe closed: the child is exiting; poll its status gently.
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        if let Some(status) = child.try_wait()? {
            drain(&rx, &mut panic_at);
            return Ok(before_frame(status, panic_at, false));
        }
        if started.elapsed() > timeout {
            // Kill it and wait for it to exit before anything else starts.
            let _ = child.kill();
            let status = child.wait()?;
            drain(&rx, &mut panic_at);
            return Ok(before_frame(status, panic_at, true));
        }
    }
}

fn before_frame(_status: ExitStatus, panic_at: Option<String>, timed_out: bool) -> ChildEnd {
    // A child that exits before its first frame failed, whatever its status.
    ChildEnd::BeforeFrame {
        timed_out,
        panic_at,
    }
}

fn spawn_reader(child: &mut Child) -> mpsc::Receiver<Record> {
    let (tx, rx) = mpsc::channel();
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                if let Some(r) = Record::decode(&line)
                    && tx.send(r).is_err()
                {
                    break;
                }
            }
        });
    }
    rx
}

/// Collect records still in flight after the child exited (its pipe closes).
fn drain(rx: &mpsc::Receiver<Record>, panic_at: &mut Option<String>) {
    let deadline = Instant::now() + Duration::from_secs(1);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(Record::Panic { location, .. }) => *panic_at = Some(location),
            Ok(Record::FirstFrame) => {}
            Err(_) => break,
        }
    }
}

/// Show a crash or start-failure message (G-4 "How the launcher shows a
/// message"). It always goes to stderr too. `window_ok`: the window-system
/// libraries are present, so the message-only child may be tried (Linux).
pub fn show_message(msg: &str, window_ok: bool) {
    eprintln!("{msg}");
    platform_message(msg, window_ok);
}

#[cfg(windows)]
fn platform_message(msg: &str, _window_ok: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
    };
    let wide = |s: &str| {
        s.encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<u16>>()
    };
    let text = wide(msg);
    let caption = wide("Refugium");
    // SAFETY: both buffers are NUL-terminated UTF-16 and outlive the call.
    unsafe {
        MessageBoxW(
            0,
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

/// macOS (tier 2, unverified until G-14/G-17): `osascript` from the parent,
/// the text passed as an argument, never spliced into the script.
#[cfg(target_os = "macos")]
fn platform_message(msg: &str, _window_ok: bool) {
    let _ = Command::new("osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            "display alert (item 1 of argv)",
            "-e",
            "end run",
        ])
        .arg(msg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_message(msg: &str, window_ok: bool) {
    if window_ok && message_child(msg) {
        return;
    }
    run_helpers(msg);
}

/// Linux, window-system set present: the message-only child, with its own
/// first-frame signal and timeout. True only when it exited with status 0.
#[cfg(all(unix, not(target_os = "macos")))]
fn message_child(msg: &str) -> bool {
    let Ok(mut cmd) = own_exe() else { return false };
    cmd.arg(crate::args::MESSAGE_CHILD).arg(msg);
    cmd.env_remove("SLINT_BACKEND")
        .env_remove("SLINT_DEFAULT_FONT");
    let timeout = test_hooks::first_frame_timeout().unwrap_or(FIRST_FRAME_TIMEOUT);
    match supervise(cmd, timeout) {
        Ok(ChildEnd::AfterFrame { success: true, .. }) => true,
        other => {
            diag!("message-only child failed: {other:?}");
            false
        }
    }
}

/// The desktop helpers, in G-4's order. Each may fail for the same reason the
/// window did; a failing helper falls through to the next.
pub const HELPERS: &[&str] = &["zenity", "kdialog", "xmessage", "notify-send"];

/// The helper's argument list for a message.
pub fn helper_args(helper: &str, msg: &str) -> Vec<String> {
    let v: Vec<&str> = match helper {
        "zenity" => vec!["--error", "--no-markup", "--title=Refugium", "--text", msg],
        "kdialog" => vec!["--title", "Refugium", "--error", msg],
        "xmessage" => vec!["-center", msg],
        "notify-send" => vec!["Refugium", msg],
        _ => vec![msg],
    };
    v.into_iter().map(str::to_owned).collect()
}

/// Try each helper; true when one succeeded. With none, stderr has it already.
pub fn run_helpers(msg: &str) -> bool {
    for helper in HELPERS {
        let ok = Command::new(helper)
            .args(helper_args(helper, msg))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        diag!(
            "helper {helper}: {}",
            if ok { "shown" } else { "failed or missing" }
        );
        if ok {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(success: bool, secs: u64, at: Option<&str>) -> ChildEnd {
        ChildEnd::AfterFrame {
            success,
            panic_at: at.map(str::to_owned),
            ran_for: Duration::from_secs(secs),
        }
    }

    fn before(at: Option<&str>) -> ChildEnd {
        ChildEnd::BeforeFrame {
            timed_out: false,
            panic_at: at.map(str::to_owned),
        }
    }

    #[test]
    fn clean_close_is_clean() {
        assert_eq!(
            decide(&[(Renderer::Femtovg, after(true, 100, None))]),
            Verdict::Clean
        );
    }

    #[test]
    fn early_femtovg_crash_hints_software() {
        let v = decide(&[(Renderer::Femtovg, after(false, 1, Some("a.rs:1")))]);
        assert_eq!(
            v,
            Verdict::Crash {
                location: Some("a.rs:1".into()),
                software_hint: cfg!(any(target_os = "linux", windows))
            }
        );
    }

    #[test]
    fn late_crash_or_software_crash_never_hints() {
        let v = decide(&[(Renderer::Femtovg, after(false, 60, None))]);
        assert_eq!(
            v,
            Verdict::Crash {
                location: None,
                software_hint: false
            }
        );
        let v = decide(&[
            (Renderer::Femtovg, before(None)),
            (Renderer::Software, after(false, 1, Some("b.rs:2"))),
        ]);
        assert_eq!(
            v,
            Verdict::Crash {
                location: Some("b.rs:2".into()),
                software_hint: false
            }
        );
    }

    #[test]
    fn both_failing_is_a_start_failure_without_hint() {
        let v = decide(&[
            (Renderer::Femtovg, before(Some("f.rs:1"))),
            (Renderer::Software, before(Some("s.rs:2"))),
        ]);
        assert_eq!(
            v,
            Verdict::StartFailure {
                location: Some("s.rs:2".into())
            }
        );
        let msg = message_for(&v).unwrap_or_default();
        assert!(msg.starts_with("Refugium could not start on this computer."));
        assert!(!msg.contains("--software-render"));
    }

    #[test]
    fn software_only_or_no_gl_skips_femtovg() {
        let libs = LibCheck {
            session: libcheck::Session::X11,
            missing: vec![],
            gl: true,
        };
        assert_eq!(
            renderers(LaunchOptions::default(), &libs),
            [Renderer::Femtovg, Renderer::Software]
        );
        let soft = LaunchOptions {
            software_only: true,
            diagnostic: false,
        };
        assert_eq!(renderers(soft, &libs), [Renderer::Software]);
        let no_gl = LibCheck { gl: false, ..libs };
        assert_eq!(
            renderers(LaunchOptions::default(), &no_gl),
            [Renderer::Software]
        );
    }
}
