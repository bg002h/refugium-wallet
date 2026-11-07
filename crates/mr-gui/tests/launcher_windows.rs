//! The launcher's Windows paths on the real binary (REVIEW R1 I11; addendum
//! G-4 "How the launcher shows a message", G-5a "`--diagnostic` on Windows").
//!
//! - The crash and start-failure messages go through the real `MessageBoxW`.
//!   The `message-box-readback` hook (debug builds only) reads the box's caption
//!   and text back off the real window, prints them to stdout and closes it; the
//!   tests compare them with the spec's texts.
//! - G-5a's three cases for the CHILD's `--diagnostic` output: redirected to a
//!   file (pipe), from a terminal (the launcher attaches to its parent's
//!   console; the test reads that console's screen buffer back), and from
//!   Explorer (no console anywhere: the output is lost and nothing else
//!   changes).
//! - Nothing is written under the profile, AppData or temp directories: the
//!   redirected ones, and the real `%LOCALAPPDATA%`/`%APPDATA%` too, which the
//!   Known Folder API returns whatever the environment says.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use refugium_view::texts;

const EXE: &str = env!("CARGO_BIN_EXE_mr-gui");
const SENTINEL: &str = "PLANTED-PAYLOAD";

fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

struct Sandbox {
    watched: PathBuf,
    /// The REAL per-user folders, as they were before the run (R2 A-M6).
    known: KnownFolders,
}

/// The real `%LOCALAPPDATA%` and `%APPDATA%` trees (path, size, mtime), as
/// this test process sees them. The sandbox redirects those variables, but
/// `SHGetKnownFolderPath`/`SHGetFolderPath` ignore the environment, so a
/// dependency writing through them (a driver's shader cache, a crash
/// collector) would land here unseen by the watched tree (R2 A-M6). The
/// test's own temp dir and target dir are left out: the harness writes there.
///
/// The shared runner's real `<root>\Temp` is written all the time by other
/// processes (the C toolchain's `cc*` scratch files, `rustc*` link
/// directories, other test binaries' `refugium-shapes-*.txt`), so inside
/// `<root>\Temp` a change is attributed to those writers by name and
/// ignored ([`foreign_temp_writer`]); anything else there, and everything
/// elsewhere under the roots, still counts as the launcher's.
struct KnownFolders {
    roots: Vec<PathBuf>,
    skip: Vec<PathBuf>,
    files: std::collections::BTreeMap<PathBuf, (u64, Option<std::time::SystemTime>)>,
}

/// Whether `rel`, a path below `<root>\Temp`, is the work of a writer that
/// is not the launcher: `cc` plus six letters or digits, bare or with a
/// `.cdtor.c`/`.cdtor.o` suffix (gcc), anything under `rustc` plus six letters
/// or digits (rustc's link directory), or `refugium-shapes-<pid>-<n>.txt`
/// (`refugium-view`'s `write_shapes`, from the test binaries running beside).
fn foreign_temp_writer(rel: &Path) -> bool {
    let Some(first) = rel.components().next().and_then(|c| c.as_os_str().to_str()) else {
        return false;
    };
    let six = |s: &str| s.len() == 6 && s.bytes().all(|b| b.is_ascii_alphanumeric());
    let only = rel.components().count() == 1;
    if let Some(r) = first.strip_prefix("rustc") {
        return six(r);
    }
    if let Some(r) = first.strip_prefix("cc") {
        let stem = r.split('.').next().unwrap_or("");
        let suffix = &r[stem.len()..];
        return only && six(stem) && ["", ".cdtor.c", ".cdtor.o"].contains(&suffix);
    }
    if let Some(r) = first.strip_prefix("refugium-shapes-") {
        let Some(r) = r.strip_suffix(".txt") else {
            return false;
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        return only
            && r.split_once('-')
                .is_some_and(|(p, n)| digits(p) && digits(n));
    }
    false
}

impl KnownFolders {
    fn roots() -> Vec<PathBuf> {
        ["LOCALAPPDATA", "APPDATA"]
            .iter()
            .filter_map(|k| std::env::var_os(k).map(PathBuf::from))
            .filter(|p| p.is_dir())
            .collect()
    }

    fn skipped(&self, p: &Path) -> bool {
        self.skip.iter().any(|s| p.starts_with(s))
            || self.roots.iter().any(|r| {
                p.strip_prefix(r.join("Temp"))
                    .is_ok_and(foreign_temp_writer)
            })
    }

    fn snapshot() -> Self {
        Self::snapshot_of(
            Self::roots(),
            vec![
                std::env::temp_dir(),
                PathBuf::from(env!("CARGO_TARGET_TMPDIR")),
            ],
        )
    }

    fn snapshot_of(roots: Vec<PathBuf>, skip: Vec<PathBuf>) -> Self {
        fn scan(dir: &Path, out: &mut KnownFolders) {
            let Ok(rd) = std::fs::read_dir(dir) else {
                return; // unreadable (ACLs): nothing to compare there
            };
            for e in rd.flatten() {
                let p = e.path();
                if out.skipped(&p) {
                    continue;
                }
                let Ok(m) = std::fs::symlink_metadata(&p) else {
                    continue;
                };
                if m.is_dir() {
                    scan(&p, out);
                } else {
                    out.files.insert(p, (m.len(), m.modified().ok()));
                }
            }
        }
        let mut k = KnownFolders {
            roots,
            skip,
            files: Default::default(),
        };
        for r in k.roots.clone() {
            scan(&r, &mut k);
        }
        k
    }

    /// Files added or changed since `self` was taken.
    fn changed_since(&self) -> Vec<PathBuf> {
        let now = Self::snapshot_of(self.roots.clone(), self.skip.clone());
        now.files
            .into_iter()
            .filter(|(p, v)| self.files.get(p) != Some(v))
            .map(|(p, _)| p)
            .collect()
    }
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("launcher-windows")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        let watched = root.join("watched");
        for d in ["profile", "appdata", "localappdata", "temp", "cwd"] {
            std::fs::create_dir_all(watched.join(d)).unwrap();
        }
        Sandbox {
            watched,
            known: KnownFolders::snapshot(),
        }
    }

    /// Windows needs SystemRoot and its PATH; every per-user location is
    /// redirected into the watched tree.
    fn command(&self, hooks: &str, args: &[&str]) -> Command {
        let w = &self.watched;
        let mut cmd = Command::new(EXE);
        cmd.args(args).current_dir(w.join("cwd")).env_clear();
        for k in [
            "SystemRoot",
            "SystemDrive",
            "windir",
            "PATH",
            "PATHEXT",
            "COMSPEC",
        ] {
            if let Ok(v) = std::env::var(k) {
                cmd.env(k, v);
            }
        }
        cmd.env("USERPROFILE", w.join("profile"))
            .env("HOMEPATH", w.join("profile"))
            .env("APPDATA", w.join("appdata"))
            .env("LOCALAPPDATA", w.join("localappdata"))
            .env("TEMP", w.join("temp"))
            .env("TMP", w.join("temp"))
            .env("REFUGIUM_TEST_HOOK", hooks)
            .env("REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS", "5000");
        cmd
    }

    fn run(&self, hooks: &str, args: &[&str]) -> Output {
        self.command(hooks, args).output().unwrap()
    }

    fn assert_nothing_written(&self) {
        let mut files = Vec::new();
        walk(&self.watched, &mut files);
        assert!(files.is_empty(), "files written: {files:?}");
        let real = self.known.changed_since();
        assert!(
            real.is_empty(),
            "files written in the REAL per-user folders (Known Folder API): {real:?}"
        );
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// The `refugium-message-box` line the readback hook printed: (caption, text).
fn message_box(o: &Output) -> (String, String) {
    let out = String::from_utf8_lossy(&o.stdout);
    let line = out
        .lines()
        .find_map(|l| l.strip_prefix("refugium-message-box "))
        .unwrap_or_else(|| {
            panic!(
                "no message box was read back; stdout: {out}; stderr: {}",
                String::from_utf8_lossy(&o.stderr)
            )
        });
    // Two Rust `{:?}` strings separated by one space.
    let (caption, rest) = unquote(line);
    let (text, tail) = unquote(rest.strip_prefix(' ').unwrap());
    assert!(tail.is_empty(), "{line}");
    (caption, text)
}

/// Parse one Rust `{:?}` string literal at the start of `s`.
fn unquote(s: &str) -> (String, &str) {
    let mut chars = s.char_indices();
    assert_eq!(chars.next().map(|c| c.1), Some('"'), "{s}");
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return (out, &s[i + 1..]),
            '\\' => match chars.next().unwrap().1 {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                '\'' => out.push('\''),
                '0' => out.push('\0'),
                'u' => {
                    let rest = &s[i + 2..];
                    let end = rest.find('}').unwrap();
                    let n = u32::from_str_radix(&rest[1..end], 16).unwrap();
                    out.push(char::from_u32(n).unwrap());
                    for _ in 0..=end {
                        chars.next();
                    }
                }
                e => panic!("unexpected escape \\{e} in {s}"),
            },
            c => out.push(c),
        }
    }
    panic!("unterminated string: {s}")
}

/// The source location the launcher reported, from its stderr copy.
fn location(err: &str) -> String {
    let at = err.find(", at ").expect("a location") + 5;
    err[at..].lines().next().unwrap().trim_end().to_owned()
}

#[test]
fn crash_shows_the_crash_text_in_a_real_message_box() {
    let s = Sandbox::new("crash");
    let o = s.run("ui-crash-after-first-frame,message-box-readback", &[]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    let loc = location(&err);
    assert!(
        loc.replace('\\', "/")
            .starts_with("crates/mr-gui/src/child.rs:"),
        "{loc}"
    );
    let (caption, text) = message_box(&o);
    assert_eq!(caption, "Refugium");
    // Hardware graphics were in use and the crash came at once: the hint.
    assert_eq!(text, texts::crash_message(version(), Some(&loc), true));
    assert!(err.contains(&text), "stderr carries the same text: {err}");
    assert!(!err.contains(SENTINEL) && !text.contains(SENTINEL));
    assert!(!String::from_utf8_lossy(&o.stdout).contains(SENTINEL));
    s.assert_nothing_written();
}

#[test]
fn start_failure_shows_the_start_text_in_a_real_message_box() {
    let s = Sandbox::new("start-failure");
    let o = s.run("ui-fail-before-first-frame,message-box-readback", &[]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    let loc = location(&err);
    let (caption, text) = message_box(&o);
    assert_eq!(caption, "Refugium");
    // Windows: no Linux diagnostic pointer, no missing-library list.
    assert_eq!(
        text,
        texts::start_failure_message(version(), Some(&loc), false, &[])
    );
    assert!(!text.contains("--software-render"), "{text}");
    assert!(!err.contains(SENTINEL) && !text.contains(SENTINEL));
    s.assert_nothing_written();
}

#[test]
fn a_clean_run_shows_no_message() {
    let s = Sandbox::new("clean");
    let o = s.run("ui-exit-cleanly,message-box-readback", &[]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(!String::from_utf8_lossy(&o.stdout).contains("refugium-message-box"));
    s.assert_nothing_written();
}

/// G-5a, redirected: `mr-gui --diagnostic 2> file` gets the CHILD's lines.
#[test]
fn diagnostic_redirected_reaches_the_file() {
    let s = Sandbox::new("diag-redirected");
    let o = s.run(
        "ui-crash-after-first-frame,message-box-readback",
        &["--diagnostic"],
    );
    let err = String::from_utf8_lossy(&o.stderr);
    // The child's own panic-hook line, not just the launcher's.
    assert!(err.contains("refugium: panic at "), "{err}");
    assert!(!err.contains(SENTINEL));
    s.assert_nothing_written();
}

mod console {
    //! Spawning the way a shell or Explorer does: `CreateProcessW` with no
    //! standard handles passed (a `windows_subsystem = "windows"` program then
    //! has none), and reading a console's screen buffer back.
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
    use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Console::{
        AllocConsole, CONSOLE_SCREEN_BUFFER_INFO, COORD, FreeConsole, GetConsoleScreenBufferInfo,
        GetStdHandle, ReadConsoleOutputCharacterW, STD_ERROR_HANDLE, STD_HANDLE, STD_INPUT_HANDLE,
        STD_OUTPUT_HANDLE, SetStdHandle,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetExitCodeProcess,
        PROCESS_INFORMATION, ResumeThread, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetDlgItemTextW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
        PostMessageW, WM_CLOSE,
    };

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// What `spawn_without_handles` saw.
    pub struct Spawned {
        /// The exit code, or None if the process tree had to be killed.
        pub code: Option<u32>,
        /// The message box it showed, as (caption, text).
        pub shown: Option<(String, String)>,
        /// On a timeout: every dialog on this desktop, for the failure message.
        pub note: String,
    }

    /// One overall deadline for the whole run: the box is looked for, read and
    /// closed, and the exit awaited, all inside it (review GUI-M1-R4 M3).
    const TOTAL_WAIT_MS: u128 = 90_000;
    const POLL_MS: u32 = 50;

    /// Run `cmd` as a shell or Explorer would and wait for it. Meanwhile, read
    /// the message box it shows (if any) from OUTSIDE the process, as
    /// (caption, text), and close it: the launcher's own stdout is lost when it
    /// has no handles, so its `message-box-readback` hook cannot report here.
    ///
    /// The process and everything it starts run in a kill-on-close job, and
    /// the wait is bounded by one deadline: a box nobody closes, or a launcher
    /// that never exits, ends in a failed test with what was seen, never in a
    /// hang that leaves `mr-gui.exe` running (and locked) after the job. One
    /// polling loop serves both, so a box that appears late (a slow femtovg
    /// frame budget, a scan at start) is still read and closed, and the
    /// launcher then exits.
    pub fn spawn_without_handles(cmd: &std::process::Command) -> Spawned {
        let mut line = format!("\"{}\"", cmd.get_program().to_string_lossy());
        for a in cmd.get_args() {
            line.push_str(&format!(" \"{}\"", a.to_string_lossy()));
        }
        let mut line = wide(std::ffi::OsStr::new(&line));
        let mut env: Vec<u16> = Vec::new();
        for (k, v) in cmd.get_envs() {
            if let Some(v) = v {
                let mut kv = k.to_os_string();
                kv.push("=");
                kv.push(v);
                env.extend(kv.encode_wide());
                env.push(0);
            }
        }
        env.push(0);
        let cwd = wide(cmd.get_current_dir().unwrap().as_os_str());
        // SAFETY: zeroed POD structs with their size set; every pointer passed
        // is to a live, NUL-terminated buffer owned by this frame; the handles
        // are the ones these calls returned, closed once.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            assert!(job != 0, "CreateJobObjectW failed");
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            assert!(
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                ) != 0,
                "SetInformationJobObject failed"
            );
            let mut si: STARTUPINFOW = std::mem::zeroed();
            si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
            let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
            let ok = CreateProcessW(
                std::ptr::null(),
                line.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0, // bInheritHandles: FALSE, as a shell starting a GUI program
                CREATE_UNICODE_ENVIRONMENT | CREATE_SUSPENDED,
                env.as_ptr().cast(),
                cwd.as_ptr(),
                &si,
                &mut pi,
            );
            assert!(ok != 0, "CreateProcessW failed");
            // In the job before it runs, so its child is in it too.
            if AssignProcessToJobObject(job, pi.hProcess) == 0 {
                TerminateProcess(pi.hProcess, 1);
                panic!("AssignProcessToJobObject failed");
            }
            // u32::MAX is -1: the thread was not resumed and nothing will run.
            if ResumeThread(pi.hThread) == u32::MAX {
                TerminateProcess(pi.hProcess, 1);
                panic!("ResumeThread failed: {}", std::io::Error::last_os_error());
            }

            let mut shown = None;
            let mut exited = false;
            let started = std::time::Instant::now();
            while started.elapsed().as_millis() < TOTAL_WAIT_MS {
                if WaitForSingleObject(pi.hProcess, POLL_MS) == WAIT_OBJECT_0 {
                    exited = true;
                    break;
                }
                if shown.is_none() {
                    shown = read_and_close_box(pi.dwProcessId);
                }
            }
            let mut note = String::new();
            let code = if exited {
                let mut code = 0u32;
                GetExitCodeProcess(pi.hProcess, &mut code);
                Some(code)
            } else {
                note = format!(
                    "pid {} did not exit within {} s (box shown: {shown:?}); dialogs on this desktop: {:?}",
                    pi.dwProcessId,
                    TOTAL_WAIT_MS / 1000,
                    all_dialogs()
                );
                None
            };
            // Kills whatever is left of the tree (the launcher's child too).
            TerminateJobObject(job, 1);
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
            CloseHandle(job);
            Spawned { code, shown, note }
        }
    }

    /// Every dialog (`#32770`) on this desktop: (owner pid, visible, caption).
    fn all_dialogs() -> Vec<(u32, bool, String)> {
        let class = wide(std::ffi::OsStr::new("#32770"));
        let mut out = Vec::new();
        let mut after = 0;
        // SAFETY: as in `read_and_close_box`.
        unsafe {
            loop {
                let hwnd = FindWindowExW(0, after, class.as_ptr(), std::ptr::null());
                if hwnd == 0 {
                    return out;
                }
                after = hwnd;
                let mut owner = 0u32;
                GetWindowThreadProcessId(hwnd, &mut owner);
                let mut caption = [0u16; 256];
                let nc = GetWindowTextW(hwnd, caption.as_mut_ptr(), caption.len() as i32);
                out.push((
                    owner,
                    IsWindowVisible(hwnd) != 0,
                    String::from_utf16_lossy(&caption[..nc.max(0) as usize]),
                ));
            }
        }
    }

    /// The first message box (dialog class `#32770`) owned by process `pid`:
    /// its caption and its static text (control 0xFFFF), then WM_CLOSE.
    fn read_and_close_box(pid: u32) -> Option<(String, String)> {
        let class = wide(std::ffi::OsStr::new("#32770"));
        let mut after = 0;
        loop {
            // SAFETY: `class` is NUL-terminated UTF-16 and outlives the call;
            // the out pointer and buffers are live, with their lengths passed.
            unsafe {
                let hwnd = FindWindowExW(0, after, class.as_ptr(), std::ptr::null());
                if hwnd == 0 {
                    return None;
                }
                after = hwnd;
                let mut owner = 0u32;
                GetWindowThreadProcessId(hwnd, &mut owner);
                if owner != pid {
                    continue;
                }
                let mut caption = [0u16; 256];
                let mut text = [0u16; 4096];
                let nc = GetWindowTextW(hwnd, caption.as_mut_ptr(), caption.len() as i32);
                let nt = GetDlgItemTextW(hwnd, 0xFFFF, text.as_mut_ptr(), text.len() as i32);
                // Found while MessageBoxW is still building it (seen under
                // Wine: an empty caption): not ready, look again next poll.
                // Readiness is the caption and text, not IsWindowVisible: on
                // the Windows CI runner (a service, session 0) the finished
                // box reports not visible, as `all_dialogs` showed there, and
                // the in-process readback hook never checked it either.
                if nc <= 0 || nt == 0 {
                    continue;
                }
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
                return Some((
                    String::from_utf16_lossy(&caption[..nc as usize]),
                    String::from_utf16_lossy(&text[..nt as usize]),
                ));
            }
        }
    }

    const STD: [STD_HANDLE; 3] = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];

    /// This process's standard handles, to put back after the console games
    /// (AllocConsole replaces them, and the test harness reports through them).
    pub struct Saved([HANDLE; 3]);

    pub fn save() -> Saved {
        // SAFETY: plain calls with constant arguments.
        Saved(STD.map(|n| unsafe { GetStdHandle(n) }))
    }

    pub fn restore(saved: Saved) {
        // SAFETY: plain calls; the handles are the ones this process started with.
        unsafe {
            FreeConsole();
            for (n, h) in STD.into_iter().zip(saved.0) {
                SetStdHandle(n, h);
            }
        }
    }

    /// A fresh console for this process (detaching any it had).
    pub fn new_console() {
        // SAFETY: plain calls without pointers.
        unsafe {
            FreeConsole();
            assert!(AllocConsole() != 0, "AllocConsole failed");
        }
    }

    /// No console for this process: a child attaching to its parent's fails,
    /// as from Explorer.
    pub fn no_console() {
        // SAFETY: a plain call without pointers.
        unsafe { FreeConsole() };
    }

    /// Everything on this process's console screen buffer.
    pub fn screen() -> String {
        let name = wide(std::ffi::OsStr::new("CONOUT$"));
        // SAFETY: `name` is NUL-terminated; the buffers' sizes are passed.
        unsafe {
            let h: HANDLE = CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                0,
            );
            let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
            assert!(GetConsoleScreenBufferInfo(h, &mut info) != 0);
            let cells = info.dwSize.X as u32 * info.dwSize.Y as u32;
            let mut buf = vec![0u16; cells as usize];
            let mut read = 0u32;
            ReadConsoleOutputCharacterW(
                h,
                buf.as_mut_ptr(),
                cells,
                COORD { X: 0, Y: 0 },
                &mut read,
            );
            CloseHandle(h);
            String::from_utf16_lossy(&buf[..read as usize])
        }
    }
}

/// G-5a, from a terminal and from Explorer, in one test: both change this
/// process's console, so they must not run concurrently.
#[test]
fn diagnostic_from_a_terminal_and_from_explorer() {
    let saved = console::save();
    // From a terminal: the launcher has no usable stderr, attaches to its
    // parent's console, and hands that stderr to the child.
    let term = Sandbox::new("diag-terminal");
    console::new_console();
    // The box is read from outside (see `spawn_without_handles`), so no
    // `message-box-readback` hook: the box stays up until the test reads it.
    let term_run = console::spawn_without_handles(
        &term.command("ui-crash-after-first-frame", &["--diagnostic"]),
    );
    let screen = console::screen();

    // From Explorer: no console to attach to. The output is lost and nothing
    // else changes: same verdict, same box, nothing written.
    let explorer = Sandbox::new("diag-explorer");
    console::no_console();
    let crash_run = console::spawn_without_handles(
        &explorer.command("ui-crash-after-first-frame", &["--diagnostic"]),
    );
    let clean_run =
        console::spawn_without_handles(&explorer.command("ui-exit-cleanly", &["--diagnostic"]));
    // Assert only with the harness's own handles back.
    console::restore(saved);

    for (case, run) in [
        ("terminal", &term_run),
        ("explorer", &crash_run),
        ("explorer, clean", &clean_run),
    ] {
        assert!(
            run.code.is_some(),
            "{case}: {}; console: {:?}",
            run.note,
            screen.trim_end()
        );
    }
    // The verdict, not just the exit status: a start failure also exits 1, so
    // a frame record lost on its way to the launcher (the child's stdout is
    // the record pipe, R2 A-I3) would show as "could not start" here.
    assert_eq!(term_run.code, Some(1));
    for (case, shown) in [
        ("terminal", &term_run.shown),
        ("explorer", &crash_run.shown),
    ] {
        let (caption, text) = shown
            .as_ref()
            .unwrap_or_else(|| panic!("{case}: no message box was shown"));
        assert_eq!(caption, "Refugium", "{case}");
        assert!(text.starts_with(texts::CRASH_HEADLINE), "{case}: {text:?}");
        assert!(
            !text.contains(texts::START_FAILURE_HEADLINE),
            "{case}: {text:?}"
        );
    }
    let screen = screen.trim_end();
    assert!(
        screen.contains("refugium: panic at "),
        "the child's line is not on the console: {screen:?}"
    );
    assert!(screen.contains("child ended: AfterFrame"), "{screen:?}");
    assert!(screen.contains(texts::CRASH_HEADLINE), "{screen:?}");
    assert!(
        !screen.contains(texts::START_FAILURE_HEADLINE),
        "{screen:?}"
    );
    assert!(!screen.contains(SENTINEL));
    term.assert_nothing_written();
    assert_eq!(crash_run.code, Some(1));
    assert_eq!(clean_run.code, Some(0));
    assert_eq!(clean_run.shown, None, "a clean run showed a message box");
    explorer.assert_nothing_written();
}

/// A scratch "real" root with a `Temp` directory, for the guard's own tests.
fn fake_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("launcher-windows-guard")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Temp")).unwrap();
    root
}

#[test]
fn guard_ignores_unrelated_writers_in_the_real_temp() {
    let root = fake_root("unrelated");
    let k = KnownFolders::snapshot_of(vec![root.clone()], vec![]);
    let t = root.join("Temp");
    // Other processes writing at once: gcc, rustc, a sibling test binary.
    let writers: Vec<_> = (0..4)
        .map(|i| {
            let t = t.clone();
            std::thread::spawn(move || {
                std::fs::write(t.join(format!("ccAbC12{i}")), b"x").unwrap();
                std::fs::write(t.join(format!("ccAbC12{i}.cdtor.o")), b"x").unwrap();
                std::fs::create_dir_all(t.join(format!("rustcAbC12{i}"))).unwrap();
                std::fs::write(t.join(format!("rustcAbC12{i}")).join("symbols.o"), b"x").unwrap();
                std::fs::write(
                    t.join(format!("refugium-shapes-{}-{i}.txt", 4000 + i)),
                    b"x",
                )
                .unwrap();
            })
        })
        .collect();
    for w in writers {
        w.join().unwrap();
    }
    assert_eq!(k.changed_since(), Vec::<PathBuf>::new());
}

#[test]
fn guard_still_flags_a_launcher_write_in_the_real_folders() {
    let root = fake_root("launcher");
    let k = KnownFolders::snapshot_of(vec![root.clone()], vec![]);
    for p in [
        root.join("Temp").join("launcher-cache.bin"),
        root.join("Temp").join("ccshort"),
        root.join("Temp").join("refugium-shapes-x-0.txt"),
        root.join("Temp").join("sub").join("ccAbC123"),
        root.join("shader-cache.bin"),
    ] {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"x").unwrap();
    }
    assert_eq!(k.changed_since().len(), 5);
}
