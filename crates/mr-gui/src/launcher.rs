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

use mr_codec::app::exit_codes;
use refugium_node::node::Network;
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
    /// Bitcoin Core chain to pass to every renderer attempt.
    pub network: refugium_node::node::Network,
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

/// The window-system environment the renderer choice depends on (walk H-8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HostEnv {
    /// `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is set and not empty (winit takes either).
    pub wayland: bool,
    /// `DISPLAY` is set and not empty (Xwayland on a Wayland desktop).
    pub display: bool,
    /// `REFUGIUM_FEMTOVG_WAYLAND=1`: keep femtovg on native Wayland.
    pub keep_wayland: bool,
}

impl HostEnv {
    /// Read the values from the process environment.
    pub fn from_env() -> Self {
        Self::from_vars(|k| std::env::var_os(k))
    }

    /// Read the values through `get`.
    pub fn from_vars(get: impl Fn(&str) -> Option<std::ffi::OsString>) -> Self {
        let set = |k: &str| get(k).is_some_and(|v| !v.is_empty());
        HostEnv {
            wayland: set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET"),
            display: set("DISPLAY"),
            keep_wayland: get(crate::args::KEEP_WAYLAND_VAR).is_some_and(|v| v == "1"),
        }
    }
}

/// The renderers to try, in order (G-4).
///
/// Walk H-8 interim, until the Wayland root cause is fixed: femtovg on native
/// Wayland leaves ghost glyphs, while femtovg under X11 (Xwayland) and the
/// software renderer on Wayland are clean. So with Wayland and no `DISPLAY`
/// the order is software only, unless the holder opted out.
pub fn renderers(opts: LaunchOptions, libs: &LibCheck, host: HostEnv) -> Vec<Renderer> {
    let wayland_only = host.wayland && !host.display && !host.keep_wayland;
    if opts.software_only || !libs.gl || wayland_only {
        vec![Renderer::Software]
    } else {
        vec![Renderer::Femtovg, Renderer::Software]
    }
}

/// Whether the UI child runs without `WAYLAND_DISPLAY`, so winit uses X11
/// (walk H-8 interim, see [`renderers`]). Only femtovg is moved.
pub fn drops_wayland(renderer: Renderer, host: HostEnv) -> bool {
    renderer == Renderer::Femtovg && host.wayland && host.display && !host.keep_wayland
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

/// The launcher's exit code for a verdict (the constellation exit-code spec
/// R12): 0 clean; 32 every renderer failed before its first frame (cannot
/// start); 101 a crash after it.
pub fn exit_code(verdict: &Verdict) -> u8 {
    match verdict {
        Verdict::Clean => exit_codes::OK,
        Verdict::StartFailure { .. } => exit_codes::IO,
        Verdict::Crash { .. } => exit_codes::INTERNAL,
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
        return ExitCode::from(exit_codes::IO);
    }
    let timeout = test_hooks::first_frame_timeout().unwrap_or(FIRST_FRAME_TIMEOUT);
    let mut ends = Vec::new();
    let host = HostEnv::from_env();
    for renderer in renderers(opts, &libs, host) {
        let end = match ui_child_command(
            renderer,
            opts.diagnostic,
            host,
            std::env::var_os("WAYLAND_DISPLAY"),
        ) {
            Ok(mut cmd) => {
                cmd.arg("--network").arg(opts.network.chain());
                supervise(cmd, timeout)
            }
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
    if let Some(msg) = message_for(&verdict) {
        show_message(&msg, true);
    }
    ExitCode::from(exit_code(&verdict))
}

fn own_exe() -> std::io::Result<Command> {
    let path = std::env::current_exe()?;
    // After an atomic install Linux reports the unlinked binary's name with " (deleted)".
    // Both the launcher and its child can still execute the running image through procfs.
    #[cfg(target_os = "linux")]
    if !path.is_file() && std::path::Path::new("/proc/self/exe").is_file() {
        return Ok(Command::new("/proc/self/exe"));
    }
    Ok(Command::new(path))
}

/// Carry the working display and rendering mode into a new, network-bound launcher.
fn network_window_command(network: Network, renderer: Renderer) -> std::io::Result<Command> {
    let mut cmd = own_exe()?;
    cmd.arg("--network").arg(network.chain());
    if renderer == Renderer::Software {
        cmd.arg("--software-render");
    }
    if let Some(display) = std::env::var_os(crate::args::HOST_WAYLAND_DISPLAY_VAR) {
        cmd.env("WAYLAND_DISPLAY", display);
    }
    Ok(cmd)
}

pub(crate) fn open_network_window(network: Network, renderer: Renderer) -> std::io::Result<()> {
    let mut child = network_window_command(network, renderer)?
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// The UI child's command line and environment (G-4).
fn ui_child_command(
    renderer: Renderer,
    diagnostic: bool,
    host: HostEnv,
    wayland_display: Option<std::ffi::OsString>,
) -> std::io::Result<Command> {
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
        // A carrier the launcher itself inherited is stale: only this launcher sets it.
        .env_remove(crate::args::HOST_WAYLAND_DISPLAY_VAR)
        // G-4 "Caches the child would write": no shader disk caches.
        .env("MESA_SHADER_CACHE_DISABLE", "true")
        .env("MESA_GLSL_CACHE_DISABLE", "true")
        .env("__GL_SHADER_DISK_CACHE", "0");
    // Walk H-8 interim: femtovg ghosts on native Wayland, so the child uses X11.
    // The terminal the UI starts for a sitting still needs the host's value: it travels
    // under another name, which winit does not read (see `HOST_WAYLAND_DISPLAY_VAR`).
    if drops_wayland(renderer, host) {
        if let Some(v) = wayland_display {
            cmd.env(crate::args::HOST_WAYLAND_DISPLAY_VAR, v);
        }
        cmd.env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET");
    }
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
    supervise_process(&mut child, &rx, timeout)
}

/// What [`supervise`] needs from a running child: a seam, so that tests can
/// order the child's exit and its records deterministically.
pub trait Supervised {
    /// The process id, for diagnostics.
    fn pid(&self) -> u32;
    /// `Some(success)` once it has exited.
    fn poll_exit(&mut self) -> std::io::Result<Option<bool>>;
    /// Wait for it to exit; `success`.
    fn wait_exit(&mut self) -> std::io::Result<bool>;
    /// Kill it (it may already have exited).
    fn kill_now(&mut self);
}

impl Supervised for Child {
    fn pid(&self) -> u32 {
        self.id()
    }
    fn poll_exit(&mut self) -> std::io::Result<Option<bool>> {
        Ok(self.try_wait()?.map(|s: ExitStatus| s.success()))
    }
    fn wait_exit(&mut self) -> std::io::Result<bool> {
        Ok(self.wait()?.success())
    }
    fn kill_now(&mut self) {
        let _ = self.kill();
    }
}

/// The supervision loop over a started child and its record channel.
pub fn supervise_process(
    child: &mut impl Supervised,
    rx: &mpsc::Receiver<Record>,
    timeout: Duration,
) -> std::io::Result<ChildEnd> {
    let started = Instant::now();
    let mut panic_at = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(Record::FirstFrame) => {
                let frame_at = Instant::now();
                diag!("child {}: first frame", child.pid());
                let success = child.wait_exit()?;
                // Measured at the exit, before the drain's wait (R1-N6).
                let ran_for = frame_at.elapsed();
                drain(rx, &mut panic_at);
                return Ok(ChildEnd::AfterFrame {
                    success,
                    panic_at,
                    ran_for,
                });
            }
            Ok(Record::Panic { location, .. }) => panic_at = Some(location),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // The pipe closed: the child is exiting; poll its status gently.
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        if let Some(success) = child.poll_exit()? {
            // The child may have written its first-frame record and exited in
            // the gap since the receive above timed out (G-4's "signal, then
            // exit at once"; R1-I1). Its records are still in the channel.
            if drain(rx, &mut panic_at) {
                diag!("child {}: first frame, then exit", child.pid());
                return Ok(ChildEnd::AfterFrame {
                    success,
                    panic_at,
                    ran_for: Duration::ZERO,
                });
            }
            return Ok(before_frame(panic_at, false));
        }
        if started.elapsed() > timeout {
            // Kill it and wait for it to exit before anything else starts.
            child.kill_now();
            child.wait_exit()?;
            // A record that raced the kill does not count: the child missed its
            // timeout, and it is gone before the next one starts.
            drain(rx, &mut panic_at);
            return Ok(before_frame(panic_at, true));
        }
    }
}

fn before_frame(panic_at: Option<String>, timed_out: bool) -> ChildEnd {
    // A child that exits before its first frame failed, whatever its status.
    ChildEnd::BeforeFrame {
        timed_out,
        panic_at,
    }
}

fn spawn_reader(child: &mut Child) -> mpsc::Receiver<Record> {
    let (tx, rx) = mpsc::channel();
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || read_records(out, &tx));
    }
    rx
}

/// Read records until the pipe closes. A line that is not UTF-8 (anything a
/// library in the child prints) is decoded lossily and ignored like any other
/// non-record line; a read error ends the reader only at end of file (R1-M2).
pub fn read_records(out: impl std::io::Read, tx: &mpsc::Sender<Record>) {
    let mut reader = BufReader::new(out);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {
                if let Some(r) = Record::decode(&String::from_utf8_lossy(&line))
                    && tx.send(r).is_err()
                {
                    break;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}

/// Collect records still in flight after the child exited (its pipe closes).
/// True when one of them was the first-frame signal.
fn drain(rx: &mpsc::Receiver<Record>, panic_at: &mut Option<String>) -> bool {
    let mut first_frame = false;
    let deadline = Instant::now() + Duration::from_secs(1);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(Record::Panic { location, .. }) => *panic_at = Some(location),
            Ok(Record::FirstFrame) => first_frame = true,
            Err(_) => break,
        }
    }
    first_frame
}

/// Show a crash or start-failure message (G-4 "How the launcher shows a
/// message"). It always goes to stderr too. `window_ok`: the window-system
/// libraries are present, so the message-only child may be tried (Linux).
pub fn show_message(msg: &str, window_ok: bool) {
    // Never `eprintln!`: with stderr a closed pipe it would panic before the
    // user saw anything (R1-M3).
    crate::diagnostics::to_stderr(format_args!("{msg}\n"));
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
    let caption = wide("Refugium Wallet");
    if test_hooks::on(test_hooks::MESSAGE_BOX_READBACK) {
        message_box_readback();
    }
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

/// Test hook (debug builds): a thread finds this process's real message box
/// (dialog class `#32770`, caption "Refugium"), prints its caption and text to
/// stdout as `refugium-message-box <caption:?> <text:?>`, and closes it, so a
/// test can read what `MessageBoxW` really showed (REVIEW R1 I11).
#[cfg(windows)]
fn message_box_readback() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetDlgItemTextW, GetWindowTextW, GetWindowThreadProcessId, PostMessageW,
        WM_CLOSE,
    };
    std::thread::spawn(|| {
        let wide = |s: &str| {
            s.encode_utf16()
                .chain(std::iter::once(0))
                .collect::<Vec<u16>>()
        };
        let class = wide("#32770");
        for _ in 0..400 {
            std::thread::sleep(Duration::from_millis(50));
            let mut after = 0;
            loop {
                // SAFETY: `class` is NUL-terminated UTF-16 and outlives the call.
                let hwnd = unsafe { FindWindowExW(0, after, class.as_ptr(), std::ptr::null()) };
                if hwnd == 0 {
                    break;
                }
                after = hwnd;
                let mut pid = 0u32;
                // SAFETY: `pid` is a valid out pointer.
                unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
                if pid != std::process::id() {
                    continue;
                }
                let mut caption = [0u16; 256];
                let mut text = [0u16; 4096];
                // SAFETY: the buffers' lengths are passed with them.
                let (nc, nt) = unsafe {
                    (
                        GetWindowTextW(hwnd, caption.as_mut_ptr(), caption.len() as i32),
                        // 0xFFFF: the message box's static text control.
                        GetDlgItemTextW(hwnd, 0xFFFF, text.as_mut_ptr(), text.len() as i32),
                    )
                };
                let caption = String::from_utf16_lossy(&caption[..nc.max(0) as usize]);
                let text = String::from_utf16_lossy(&text[..nt as usize]);
                let _ = crate::diagnostics::to_stdout(format_args!(
                    "refugium-message-box {caption:?} {text:?}\n"
                ));
                // SAFETY: posting WM_CLOSE to a window handle; no pointers.
                unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
                return;
            }
        }
    });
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
        "zenity" => vec![
            "--error",
            "--no-markup",
            "--title=Refugium Wallet",
            "--text",
            msg,
        ],
        "kdialog" => vec!["--title", "Refugium Wallet", "--error", msg],
        "xmessage" => vec!["-center", msg],
        "notify-send" => vec!["Refugium Wallet", msg],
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn after(success: bool, secs: u64, at: Option<&str>) -> ChildEnd {
        ChildEnd::AfterFrame {
            success,
            panic_at: at.map(str::to_owned),
            ran_for: Duration::from_secs(secs),
        }
    }

    #[test]
    fn new_network_window_carries_its_network_and_renderer() {
        for network in [Network::testnet4(), Network::signet(), Network::mainnet()] {
            for renderer in [Renderer::Femtovg, Renderer::Software] {
                let cmd = network_window_command(network, renderer).unwrap();
                let args = cmd
                    .get_args()
                    .map(|arg| arg.to_str().unwrap().to_owned())
                    .collect::<Vec<_>>();
                assert_eq!(
                    crate::args::parse_for(&args, false, true),
                    crate::args::Mode::Launch(LaunchOptions {
                        network,
                        software_only: renderer == Renderer::Software,
                        diagnostic: false,
                    })
                );
            }
        }
    }

    fn before(at: Option<&str>) -> ChildEnd {
        ChildEnd::BeforeFrame {
            timed_out: false,
            panic_at: at.map(str::to_owned),
        }
    }

    #[test]
    fn verdict_exit_codes() {
        // The constellation exit-code spec R12: 0, 32 (cannot start), 101.
        assert_eq!(exit_code(&Verdict::Clean), 0);
        assert_eq!(exit_code(&Verdict::StartFailure { location: None }), 32);
        assert_eq!(
            exit_code(&Verdict::Crash {
                location: None,
                software_hint: false
            }),
            101
        );
        assert_eq!(
            exit_code(&decide(&[(Renderer::Software, before(None))])),
            32
        );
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
        assert!(msg.starts_with("Refugium Wallet could not start on this computer."));
        assert!(!msg.contains("--software-render"));
    }

    /// A fake child for [`supervise_process`]: on its first poll it has
    /// already exited, and its records arrive only then.
    struct ExitsWithRecords {
        tx: mpsc::Sender<Record>,
        records: Vec<Record>,
        success: bool,
    }

    impl Supervised for ExitsWithRecords {
        fn pid(&self) -> u32 {
            0
        }
        fn poll_exit(&mut self) -> std::io::Result<Option<bool>> {
            for r in self.records.drain(..) {
                let _ = self.tx.send(r);
            }
            Ok(Some(self.success))
        }
        fn wait_exit(&mut self) -> std::io::Result<bool> {
            Ok(self.success)
        }
        fn kill_now(&mut self) {}
    }

    /// R1-I1: the child writes its first-frame record and exits in the gap
    /// between the loop's receive timing out and its exit poll. That is G-4's
    /// "signal, then exit at once" residual, and it is a crash, not a start
    /// failure.
    #[test]
    fn first_frame_then_immediate_exit_is_after_the_frame() {
        let (tx, rx) = mpsc::channel();
        let mut child = ExitsWithRecords {
            tx,
            records: vec![
                Record::FirstFrame,
                Record::Panic {
                    version: VERSION.into(),
                    location: "a.rs:1".into(),
                },
            ],
            success: false,
        };
        let end = supervise_process(&mut child, &rx, Duration::from_secs(5)).unwrap();
        match end {
            ChildEnd::AfterFrame {
                success: false,
                panic_at: Some(at),
                ran_for,
            } => {
                assert_eq!(at, "a.rs:1");
                assert!(ran_for < Duration::from_secs(1), "{ran_for:?}");
            }
            other => panic!("expected AfterFrame, got {other:?}"),
        }
    }

    #[test]
    fn exit_without_a_first_frame_is_before_the_frame() {
        let (tx, rx) = mpsc::channel();
        let mut child = ExitsWithRecords {
            tx,
            records: vec![],
            success: true,
        };
        let end = supervise_process(&mut child, &rx, Duration::from_secs(5)).unwrap();
        assert_eq!(
            end,
            ChildEnd::BeforeFrame {
                timed_out: false,
                panic_at: None
            }
        );
    }

    /// R1-M2: a byte that is not UTF-8 on the child's stdout must not stop
    /// the reader before the first-frame record.
    #[test]
    fn non_utf8_output_does_not_stop_the_reader() {
        let (tx, rx) = mpsc::channel();
        let bytes: &[u8] =
            b"lib says \xff\xfe hi\nrefugium-first-frame\n\xc3\nrefugium-panic 1 b.rs:2\n";
        read_records(bytes, &tx);
        drop(tx);
        let got: Vec<Record> = rx.iter().collect();
        assert_eq!(
            got,
            [
                Record::FirstFrame,
                Record::Panic {
                    version: "1".into(),
                    location: "b.rs:2".into()
                }
            ]
        );
    }

    fn x11_libs() -> LibCheck {
        LibCheck {
            session: libcheck::Session::X11,
            missing: vec![],
            gl: true,
        }
    }

    const X11_HOST: HostEnv = HostEnv {
        wayland: false,
        display: true,
        keep_wayland: false,
    };
    const XWAYLAND: HostEnv = HostEnv {
        wayland: true,
        display: true,
        keep_wayland: false,
    };

    #[test]
    fn software_only_or_no_gl_skips_femtovg() {
        let libs = x11_libs();
        assert_eq!(
            renderers(LaunchOptions::default(), &libs, X11_HOST),
            [Renderer::Femtovg, Renderer::Software]
        );
        let soft = LaunchOptions {
            network: Default::default(),
            software_only: true,
            diagnostic: false,
        };
        assert_eq!(renderers(soft, &libs, X11_HOST), [Renderer::Software]);
        let no_gl = LibCheck { gl: false, ..libs };
        assert_eq!(
            renderers(LaunchOptions::default(), &no_gl, X11_HOST),
            [Renderer::Software]
        );
    }

    #[test]
    fn h8_femtovg_child_drops_wayland_display_when_display_is_set() {
        assert!(drops_wayland(Renderer::Femtovg, XWAYLAND));
        assert!(!drops_wayland(Renderer::Software, XWAYLAND));
        assert!(!drops_wayland(Renderer::Femtovg, X11_HOST));
        let wl = Some(std::ffi::OsString::from("wayland-7"));
        let cmd = ui_child_command(Renderer::Femtovg, false, XWAYLAND, wl.clone()).unwrap();
        let removed = |c: &Command| {
            c.get_envs()
                .any(|(k, v)| k == "WAYLAND_DISPLAY" && v.is_none())
        };
        assert!(removed(&cmd));
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == "WAYLAND_SOCKET" && v.is_none())
        );
        // The host's value travels under another name, for the sitting terminal.
        assert!(cmd.get_envs().any(|(k, v)| {
            k == crate::args::HOST_WAYLAND_DISPLAY_VAR && v == Some("wayland-7".as_ref())
        }));
        let soft = ui_child_command(Renderer::Software, false, XWAYLAND, wl).unwrap();
        assert!(!removed(&soft));
        assert!(
            !soft
                .get_envs()
                .any(|(k, v)| k == crate::args::HOST_WAYLAND_DISPLAY_VAR && v.is_some())
        );
    }

    /// Walk H-8 interim, M-B: a carrier inherited by the launcher is removed from
    /// every child, so a stale one never overrides the real `WAYLAND_DISPLAY`.
    #[test]
    fn h8_inherited_carrier_is_removed_from_every_child() {
        let removed = |c: &Command| {
            c.get_envs()
                .any(|(k, v)| k == crate::args::HOST_WAYLAND_DISPLAY_VAR && v.is_none())
        };
        let soft = ui_child_command(Renderer::Software, false, XWAYLAND, None).unwrap();
        assert!(removed(&soft));
        let femto = ui_child_command(Renderer::Femtovg, false, X11_HOST, None).unwrap();
        assert!(removed(&femto));
        let dropped = ui_child_command(Renderer::Femtovg, false, XWAYLAND, None).unwrap();
        assert!(removed(&dropped));
    }

    #[test]
    fn h8_wayland_without_display_runs_software_only() {
        let host = HostEnv {
            display: false,
            ..XWAYLAND
        };
        assert_eq!(
            renderers(LaunchOptions::default(), &x11_libs(), host),
            [Renderer::Software]
        );
        assert!(!drops_wayland(Renderer::Femtovg, host));
        // Xwayland present: femtovg first, software second, as before.
        assert_eq!(
            renderers(LaunchOptions::default(), &x11_libs(), XWAYLAND),
            [Renderer::Femtovg, Renderer::Software]
        );
    }

    #[test]
    fn h8_opt_out_keeps_native_wayland_femtovg() {
        let with = HostEnv {
            keep_wayland: true,
            ..XWAYLAND
        };
        assert!(!drops_wayland(Renderer::Femtovg, with));
        let cmd = ui_child_command(Renderer::Femtovg, false, with, None).unwrap();
        assert!(
            !cmd.get_envs()
                .any(|(k, v)| k == "WAYLAND_DISPLAY" && v.is_none())
        );
        let no_display = HostEnv {
            display: false,
            ..with
        };
        assert_eq!(
            renderers(LaunchOptions::default(), &x11_libs(), no_display),
            [Renderer::Femtovg, Renderer::Software]
        );
    }

    #[test]
    fn h8_software_switch_keeps_its_meaning() {
        let soft = LaunchOptions {
            network: Default::default(),
            software_only: true,
            diagnostic: false,
        };
        assert_eq!(renderers(soft, &x11_libs(), XWAYLAND), [Renderer::Software]);
        let cmd = ui_child_command(Renderer::Software, false, XWAYLAND, None).unwrap();
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == crate::args::SOFTWARE_RENDER_VAR && v.is_none())
        );
    }

    fn vars(pairs: &[(&str, &str)]) -> HostEnv {
        let pairs: Vec<(String, std::ffi::OsString)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).into()))
            .collect();
        HostEnv::from_vars(|k| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()))
    }

    #[test]
    fn h8_host_env_reads_the_right_variables() {
        assert_eq!(vars(&[]), HostEnv::default());
        assert!(vars(&[("WAYLAND_DISPLAY", "wayland-1")]).wayland);
        assert!(!vars(&[("WAYLAND_DISPLAY", "wayland-1")]).display);
        assert!(!vars(&[("WAYLAND_DISPLAY", "")]).wayland);
        assert!(!vars(&[("DISPLAY", "wayland-1")]).wayland);
        assert!(vars(&[("WAYLAND_SOCKET", "3")]).wayland);
        assert!(!vars(&[("WAYLAND_SOCKET", "")]).wayland);
        assert!(vars(&[("DISPLAY", ":0")]).display);
        assert!(!vars(&[("DISPLAY", "")]).display);
        assert!(!vars(&[("WAYLAND_DISPLAY", ":0")]).display);
    }

    #[test]
    fn h8_opt_out_is_exactly_one() {
        let k = crate::args::KEEP_WAYLAND_VAR;
        assert!(vars(&[(k, "1")]).keep_wayland);
        assert!(!vars(&[(k, "0")]).keep_wayland);
        assert!(!vars(&[(k, "")]).keep_wayland);
        assert!(!vars(&[(k, "yes")]).keep_wayland);
        assert!(!vars(&[]).keep_wayland);
    }
}
