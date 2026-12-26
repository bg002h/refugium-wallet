//! W2 phase A, step A4 (spec §W2-6): starting `mr-sitting` in a terminal, and the
//! "Copy the command" button.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use refugium_view::create::CreateModel;
use refugium_view::create::sitting::{Found, SitCommand, StartText};

use crate::clipboard::Clipboard;

/// The script `/bin/sh -c` runs in the terminal (§W2-6): the values and paths arrive as
/// positional arguments, never inside the text; the shell does not `exec`.
/// The fourth value is what the helper selected by the same private PATH said to
/// `--sitting-format` ([`sitting_format`]). This is a compatibility check, never a
/// trust assertion.
pub const SCRIPT: &str = r#"p=$1 l=$2 x=$3 f=$4; shift 4; helper() { /usr/bin/env -i PATH="$p" TERM="$TERM" ${l:+"LANG=$l"} ${x:+"XDG_RUNTIME_DIR=$x"} mr-sitting "$@"; }; if [ "$1" = sit ] && [ "$f" != refugium-offline-sitting-3 ]; then printf "%s" "The selected mr-sitting did not confirm the required approval format. Check the copy beside Refugium Wallet and the first copy on PATH. Use the mr-sitting from this Refugium Wallet release and try again. "; s=64; else helper "$@"; s=$?; fi; [ "$s" -eq 0 ] && [ "$1" = sit ] || { printf "%s" "Press Enter to close this window."; read -r _; }; exit "$s""#;

/// The variables the terminal gets, each only when set (§W2-6).
const KEPT: [&str; 6] = [
    "HOME",
    "LANG",
    "XDG_RUNTIME_DIR",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XAUTHORITY",
];

/// How long mr-gui watches the terminal (§W2-6).
const WATCH: Duration = Duration::from_secs(2);

/// How long `mr-sitting --sitting-format` may take, its end included (§W2-6).
const PROBE: Duration = Duration::from_secs(10);

/// A snapshot of mr-gui's environment (§W2-6 "Environment and search path").
#[derive(Clone, Debug, Default)]
pub struct EnvSnapshot {
    vars: BTreeMap<String, OsString>,
}

impl EnvSnapshot {
    /// A snapshot of these variables.
    ///
    /// `REFUGIUM_HOST_WAYLAND_DISPLAY` (set by the launcher for a UI child that runs without
    /// `WAYLAND_DISPLAY`, walk H-8 interim) is turned back into `WAYLAND_DISPLAY` and
    /// dropped, so the terminal sees the host's session.
    pub fn from_pairs<I: IntoIterator<Item = (String, OsString)>>(pairs: I) -> EnvSnapshot {
        let mut vars: BTreeMap<String, OsString> = pairs.into_iter().collect();
        if let Some(v) = vars.remove(crate::args::HOST_WAYLAND_DISPLAY_VAR) {
            vars.insert("WAYLAND_DISPLAY".to_owned(), v);
        }
        EnvSnapshot { vars }
    }

    /// The production constructor: the process environment.
    pub fn from_process() -> EnvSnapshot {
        let mut snapshot = EnvSnapshot::from_pairs(
            std::env::vars_os().filter_map(|(k, v)| k.into_string().ok().map(|k| (k, v))),
        );
        // Prefer a paired install even if another release is first on the login PATH.
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
            && find(&[dir.to_owned()], "mr-sitting").is_some()
        {
            let mut dirs = snapshot.search_dirs();
            dirs.insert(0, dir.to_owned());
            if let Ok(path) = std::env::join_paths(dirs) {
                snapshot.vars.insert("PATH".into(), path);
            }
        }
        snapshot
    }

    /// The search path: `PATH` with every empty or relative entry removed.
    fn search_dirs(&self) -> Vec<PathBuf> {
        self.vars
            .get("PATH")
            .map(|p| {
                std::env::split_paths(p)
                    .filter(|d| d.is_absolute())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Open `path` with the system's default program (K1 Print: the browser). The program is the
    /// first `xdg-open` (or `open`) on the search path; `Err` is the `<os error>`.
    pub fn open_default(&self, path: &std::path::Path) -> Result<(), String> {
        let dirs = self.search_dirs();
        let program = ["xdg-open", "open"]
            .into_iter()
            .find_map(|n| find(&dirs, n))
            .ok_or_else(|| "no program found to open the file".to_owned())?;
        let mut cmd = std::process::Command::new(program);
        cmd.arg(path)
            .env_clear()
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        for k in KEPT {
            if let Some(v) = self.vars.get(k) {
                cmd.env(k, v);
            }
        }
        cmd.spawn().map(drop).map_err(|e| e.to_string())
    }

    /// `XDG_RUNTIME_DIR` when absolute: the session's private folder the terminal also gets, where
    /// mr-sitting marks a result it delivered on this computer.
    pub fn runtime_dir(&self) -> Option<PathBuf> {
        self.vars
            .get("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    }
}

/// What starting the sitting came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Launch {
    /// A program was not found: nothing was spawned.
    NotFound(Found),
    /// The terminal runs (or ended with status 0): W2-SI-02.
    Started,
    /// The terminal ended within 2 seconds with this `<os error>`.
    EndedEarly(String),
    /// The spawn itself failed with this `<os error>`.
    SpawnError(String),
}

/// The first executable regular file called `name` in `dirs`, as `execvp` finds it.
#[cfg(unix)]
fn find(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    dirs.iter().map(|d| d.join(name)).find(|p| {
        std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

/// Not Linux: the model never spawns (`Platform::Other` shows the command), so this only
/// has to compile; a regular file counts.
#[cfg(not(unix))]
fn find(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    dirs.iter()
        .map(|d| d.join(name))
        .find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file()))
}

/// `exit status <n>` or `killed by signal <n>` (§W2-6; the exit-code spec's R12
/// wording). The bare number: it is the terminal's status, not `mr-sitting`'s, so it
/// is not decoded (UI spec [EXIT-1]).
#[cfg(unix)]
fn describe(s: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    match (s.code(), s.signal()) {
        (Some(c), _) => format!("exit status {c}"),
        (None, Some(sig)) => format!("killed by signal {sig}"),
        _ => "ended".to_owned(),
    }
}

/// `exit status <n>` (§W2-6); not Linux: never reached (see `find`).
#[cfg(not(unix))]
fn describe(s: std::process::ExitStatus) -> String {
    s.code()
        .map_or_else(|| "ended".to_owned(), |c| format!("exit status {c}"))
}

/// What `probe --sitting-format` prints, without its trailing line feeds. `None` when it
/// does not start, prints more than one short line's bytes, fails, or has not ended after
/// `limit`; then it and what it started are killed. The clock is ours: no other program
/// is needed for it.
fn sitting_format(mut probe: std::process::Command, limit: Duration) -> Option<String> {
    use std::io::Read;
    use std::process::Stdio;
    const MOST: u64 = 64;
    probe
        .arg("--sitting-format")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // Its own group, so that a wrapper's children end with it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut probe, 0);
    let end = Instant::now() + limit;
    let mut child = probe.spawn().ok()?;
    let (tx, rx) = std::sync::mpsc::channel();
    let reading = child.stdout.take().is_some_and(|out| {
        std::thread::Builder::new()
            .spawn(move || {
                let mut said = Vec::new();
                if out.take(MOST).read_to_end(&mut said).is_ok() {
                    let _ = tx.send(said);
                }
            })
            .is_ok()
    });
    // The output ends first: until then the child is not reaped, so its id stays its own.
    let said = reading.then(|| rx.recv_timeout(limit).ok()).flatten();
    while said.is_some() && Instant::now() < end {
        match child.try_wait() {
            Ok(Some(s)) if s.success() => {
                // It becomes one argument, which holds no NUL.
                let said = String::from_utf8(said?)
                    .ok()
                    .filter(|t| !t.contains('\0'))?;
                return Some(said.trim_end_matches('\n').to_owned());
            }
            Ok(Some(_)) => return None,
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(_) => break,
        }
    }
    #[cfg(target_os = "linux")]
    if let Ok(id) = libc::pid_t::try_from(child.id()) {
        // SAFETY: a plain signal call; the child is not reaped, so the group is still its own.
        unsafe { libc::kill(-id, libc::SIGKILL) };
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

/// Start the sitting in a terminal (§W2-6).
pub fn launch(env: &EnvSnapshot, cmd: &SitCommand) -> Launch {
    launch_args(env, &cmd.args())
}

/// Start `mr-sitting` with these arguments (`sit ...` or `verify ...`) in a terminal.
pub fn launch_args(env: &EnvSnapshot, args: &[String]) -> Launch {
    let dirs = env.search_dirs();
    let terminal = find(&dirs, "x-terminal-emulator");
    let mr_sitting = find(&dirs, "mr-sitting");
    let found = Found {
        terminal: terminal.is_some(),
        mr_sitting: mr_sitting.is_some(),
    };
    let (Some(terminal), Some(mr_sitting)) = (terminal, mr_sitting) else {
        return Launch::NotFound(found);
    };
    let search = std::env::join_paths(&dirs).unwrap_or_default();
    let value = |k: &str| env.vars.get(k).cloned().unwrap_or_default();
    // Only `sit` reads a plan; the script refuses it without the right format.
    let format = if args.first().is_some_and(|a| a == "sit") {
        let mut probe = std::process::Command::new(mr_sitting);
        probe.env_clear().env("PATH", &search);
        for k in ["LANG", "XDG_RUNTIME_DIR"] {
            if let Some(v) = env.vars.get(k).filter(|v| !v.is_empty()) {
                probe.env(k, v);
            }
        }
        sitting_format(probe, PROBE).unwrap_or_default()
    } else {
        String::new()
    };
    let mut c = std::process::Command::new(terminal);
    c.env_clear()
        .env("PATH", &search)
        .args(["-e", "/bin/sh", "-c", SCRIPT, "sh"])
        .arg(&search)
        .arg(value("LANG"))
        .arg(value("XDG_RUNTIME_DIR"))
        .arg(format)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    for k in KEPT {
        if let Some(v) = env.vars.get(k) {
            c.env(k, v);
        }
    }
    let mut child = match c.spawn() {
        Ok(ch) => ch,
        Err(e) => return Launch::SpawnError(e.to_string()),
    };
    let start = Instant::now();
    while start.elapsed() < WATCH {
        match child.try_wait() {
            Ok(Some(s)) if s.success() => return Launch::Started,
            Ok(Some(s)) => return Launch::EndedEarly(describe(s)),
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Launch::SpawnError(e.to_string()),
        }
    }
    // The session can take an hour: mr-gui waits no longer; a thread reaps the child.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Launch::Started
}

/// What the sitting section shows after `launch` (§W2-6).
pub fn shown_after(m: &CreateModel, l: &Launch) -> Option<StartText> {
    match l {
        Launch::Started => m.started_text(),
        Launch::EndedEarly(e) | Launch::SpawnError(e) => m.spawn_failed_text(e),
        Launch::NotFound(f) => m.sitting_start_text(*f),
    }
}

/// "Copy the command": put the command shown on the clipboard (public text).
pub fn copy_command(clip: &dyn Clipboard, shown: &StartText) {
    if let Some(c) = &shown.command {
        clip.set_text(c);
    }
}
