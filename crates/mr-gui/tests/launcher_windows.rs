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
//! - Nothing is written under the profile, AppData or temp directories.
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
        Sandbox { watched }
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
    use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Console::{
        AllocConsole, CONSOLE_SCREEN_BUFFER_INFO, COORD, FreeConsole, GetConsoleScreenBufferInfo,
        GetStdHandle, ReadConsoleOutputCharacterW, STD_ERROR_HANDLE, STD_HANDLE, STD_INPUT_HANDLE,
        STD_OUTPUT_HANDLE, SetStdHandle,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetExitCodeProcess, INFINITE,
        PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject,
    };

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Run `exe args` with no inherited handles; its exit code.
    pub fn spawn_without_handles(cmd: &std::process::Command) -> u32 {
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
        // is to a live, NUL-terminated buffer owned by this frame.
        unsafe {
            let mut si: STARTUPINFOW = std::mem::zeroed();
            si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
            let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
            let ok = CreateProcessW(
                std::ptr::null(),
                line.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0, // bInheritHandles: FALSE, as a shell starting a GUI program
                CREATE_UNICODE_ENVIRONMENT,
                env.as_ptr().cast(),
                cwd.as_ptr(),
                &si,
                &mut pi,
            );
            assert!(ok != 0, "CreateProcessW failed");
            WaitForSingleObject(pi.hProcess, INFINITE);
            let mut code = 0u32;
            GetExitCodeProcess(pi.hProcess, &mut code);
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
            code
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
    let term_code = console::spawn_without_handles(&term.command(
        "ui-crash-after-first-frame,message-box-readback",
        &["--diagnostic"],
    ));
    let screen = console::screen();

    // From Explorer: no console to attach to. The output is lost and nothing
    // else changes: same exit status, nothing written.
    let explorer = Sandbox::new("diag-explorer");
    console::no_console();
    let crash_code = console::spawn_without_handles(&explorer.command(
        "ui-crash-after-first-frame,message-box-readback",
        &["--diagnostic"],
    ));
    let clean_code =
        console::spawn_without_handles(&explorer.command("ui-exit-cleanly", &["--diagnostic"]));
    // Assert only with the harness's own handles back.
    console::restore(saved);

    assert_eq!(term_code, 1);
    assert!(
        screen.contains("refugium: panic at "),
        "the child's line is not on the console: {:?}",
        screen.trim_end()
    );
    assert!(!screen.contains(SENTINEL));
    term.assert_nothing_written();
    assert_eq!(crash_code, 1);
    assert_eq!(clean_code, 0);
    explorer.assert_nothing_written();
}
