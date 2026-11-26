//! Diagnostics: stderr only, and only with `--diagnostic` (addendum G-5a; UI
//! §10.3, P-16: "No log file is written. Diagnostics go to the terminal only,
//! on request, with wallet data redacted").
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Turn diagnostics on (the `--diagnostic` flag).
pub fn enable() {
    ENABLED.store(true, Ordering::Relaxed);
}

/// Whether `--diagnostic` was given.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Write one diagnostic line to stderr when `--diagnostic` is on. Never pass a
/// wallet value: no secret, descriptor, xpub, address, amount or label.
pub fn line(msg: std::fmt::Arguments<'_>) {
    if enabled() {
        to_stderr(format_args!("refugium: {msg}\n"));
    }
}

/// Write to stderr, ignoring a failed write. `eprintln!` panics when the write
/// fails (a closed pipe: Rust ignores SIGPIPE, so the write returns EPIPE), and
/// this runs in the launcher before its message and in the panic hook (R1-M3).
///
/// The message is formatted first and written with one `write_all`: stderr is
/// unbuffered, so `write_fmt` would issue one write per piece, and the launcher
/// and its UI child share one stderr, so their lines interleaved mid-line
/// ("refugium: refugium: child panic at …", seen under Wine).
pub fn to_stderr(msg: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let text = msg.to_string();
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(text.as_bytes());
    let _ = err.flush();
}

/// Write to stdout. The result is the write's: a write error, a full disk, or a
/// stdout that was closed or opened read-only at exec (which std would report as a
/// successful write, see [`probe_std_fds`]) is an error, and the caller adds 32 to its
/// exit code (the constellation exit-code spec R8). A closed pipe (EPIPE, the reader
/// went away) is not an error: the caller keeps its own code (R8).
pub fn to_stdout(msg: std::fmt::Arguments<'_>) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(e) = unwritable() {
        return Err(e);
    }
    let text = msg.to_string();
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        r => r,
    }
}

/// Whether fd 1 was closed at exec ([`probe_std_fds`]).
#[cfg(target_os = "linux")]
static STDOUT_CLOSED: AtomicBool = AtomicBool::new(false);

/// A closed fd 0, 1 or 2 at exec (`mr-gui --help >&-`). std's runtime opens
/// `/dev/null` read-write on each closed standard fd before `main`, so by `main` a
/// closed stdout looks writable and the output is lost at exit 0. `main.rs` runs
/// this earlier, from the initializer list: it records a closed fd 1 and plugs each
/// closed fd with `/dev/null` itself (the lowest free fd, so it lands on that
/// number). The same probe as mr's, ms-cli's and mt-cli's. Linux only (libc is a
/// Linux dependency here); elsewhere nothing.
#[cfg(target_os = "linux")]
pub extern "C" fn probe_std_fds() {
    for fd in 0..=2 {
        // SAFETY: fcntl(F_GETFD), open() of a NUL-terminated literal and close() of
        // the fd just opened take no other pointer; a bad fd or a failed open
        // returns -1.
        unsafe {
            if libc::fcntl(fd, libc::F_GETFD) != -1
                || std::io::Error::last_os_error().raw_os_error() != Some(libc::EBADF)
            {
                continue;
            }
            if fd == 1 {
                STDOUT_CLOSED.store(true, Ordering::Relaxed);
            }
            let n = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
            if n >= 0 && n != fd {
                libc::close(n);
            }
        }
    }
}

/// EBADF when stdout cannot take a write: closed at exec, or opened read-only
/// (std reports EBADF as a successful write). Checked once. Not Linux: `None`.
fn unwritable() -> Option<std::io::Error> {
    #[cfg(target_os = "linux")]
    {
        static RO: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let ro = *RO.get_or_init(|| {
            if STDOUT_CLOSED.load(Ordering::Relaxed) {
                return true;
            }
            // SAFETY: fcntl(F_GETFL) takes no pointer; a bad fd returns -1.
            let fl = unsafe { libc::fcntl(1, libc::F_GETFL) };
            fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY | libc::O_RDWR)
        });
        ro.then(|| std::io::Error::from_raw_os_error(libc::EBADF))
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// `diag!("...", ...)`: [`line()`] with `format_args!`.
#[macro_export]
macro_rules! diag {
    ($($t:tt)*) => { $crate::diagnostics::line(format_args!($($t)*)) };
}

/// Addendum G-5a, "`--diagnostic` on Windows": a `windows_subsystem = "windows"`
/// launcher has no console. When its stderr is unusable it attaches to its
/// parent's console; a redirected stderr is used as is. The UI child inherits
/// the launcher's stderr (Rust's `Stdio::inherit`); it attaches itself only when that
/// inherited handle fails the same check (see `child::run_ui_child`).
#[cfg(windows)]
pub fn attach_parent_console_if_needed() {
    use windows_sys::Win32::Foundation::{GetLastError, INVALID_HANDLE_VALUE, NO_ERROR};
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_UNKNOWN, GetFileType};
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE,
    };
    // SAFETY: plain Win32 calls with constant arguments; no pointers.
    unsafe {
        let h = GetStdHandle(STD_ERROR_HANDLE);
        let unusable = h == 0
            || h == INVALID_HANDLE_VALUE
            || (GetFileType(h) == FILE_TYPE_UNKNOWN && GetLastError() != NO_ERROR);
        if unusable {
            // Fails (and stderr is lost) when started from Explorer: stated in G-5a.
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

/// Not Windows: stderr is whatever the parent gave.
#[cfg(not(windows))]
pub fn attach_parent_console_if_needed() {}

/// The UI child's form of [`attach_parent_console_if_needed`] (a proposed
/// addendum change: G-5a says the child never calls `AttachConsole`; see
/// design/agent-reports/GUI-M1-ci-fix.md). The child's stdout is the
/// launcher's record pipe (first frame, panic location) and its stdin is the
/// launcher's too. Microsoft's `AttachConsole` documentation does not say
/// whether valid standard handles survive the attach, and Rust's `Stdout`
/// reads `GetStdHandle` at each write, so stdin and stdout are saved before
/// and put back after: only stderr may move to the console (R2 A-I3).
#[cfg(windows)]
pub fn attach_parent_console_for_stderr_if_needed() {
    use windows_sys::Win32::System::Console::{
        GetStdHandle, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
    };
    // SAFETY: plain Win32 calls; the handles are the process's own standard
    // handles, put back unchanged.
    unsafe {
        let stdin = GetStdHandle(STD_INPUT_HANDLE);
        let stdout = GetStdHandle(STD_OUTPUT_HANDLE);
        attach_parent_console_if_needed();
        SetStdHandle(STD_INPUT_HANDLE, stdin);
        SetStdHandle(STD_OUTPUT_HANDLE, stdout);
    }
}

/// Not Windows: a no-op.
#[cfg(not(windows))]
pub fn attach_parent_console_for_stderr_if_needed() {}
