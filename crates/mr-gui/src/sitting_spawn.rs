//! W2 phase A, step A4 (spec §W2-6): starting `mr-sitting` in a terminal, and the
//! "Copy the command" button.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use refugium_view::create::CreateModel;
use refugium_view::create::sitting::{Found, Plate, SitCommand, StartText};

use refugium_view::exit_status::{self, Scheme};

use crate::clipboard::Clipboard;

/// The script `/bin/sh -c` runs in the terminal (§W2-6): the values and paths arrive as
/// positional arguments, never inside the text; the shell does not `exec`.
pub const SCRIPT: &str = r#"p=$1 l=$2 x=$3; shift 3; /usr/bin/env -i PATH="$p" TERM="$TERM" ${l:+"LANG=$l"} ${x:+"XDG_RUNTIME_DIR=$x"} mr-sitting "$@"; s=$?; [ "$s" -eq 0 ] && [ "$1" = sit ] || { printf "%s" "Press Enter to close this window."; read -r _; }; exit "$s""#;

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
        EnvSnapshot::from_pairs(
            std::env::vars_os().filter_map(|(k, v)| k.into_string().ok().map(|k| (k, v))),
        )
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

/// `exit status <n>` or `signal <n>` (§W2-6). Under the constellation exit
/// codes (R12, ruling 8) the status is decoded only when `scheme` says the
/// program speaks them: `exit status 34 (an input is invalid; a file, device or
/// helper failed)`; otherwise the bare number.
#[cfg(unix)]
fn describe(s: std::process::ExitStatus, scheme: impl FnOnce() -> Scheme) -> String {
    use std::os::unix::process::ExitStatusExt;
    match (s.code(), s.signal()) {
        (Some(c), _) => exit_status::describe(c, scheme()),
        (None, Some(sig)) => format!("signal {sig}"),
        _ => "ended".to_owned(),
    }
}

/// `exit status <n>` (§W2-6); not Linux: never reached (see `find`).
#[cfg(not(unix))]
fn describe(s: std::process::ExitStatus, scheme: impl FnOnce() -> Scheme) -> String {
    s.code().map_or_else(
        || "ended".to_owned(),
        |c| exit_status::describe(c, scheme()),
    )
}

/// `child`'s status once it ends within `limit`, polled every 20 ms; `None` while it
/// still runs at `limit`. The one poll of this file (the sitting's start watch and the
/// `--help` probe): a real process deadline the mock clock cannot drive.
fn wait_within(
    child: &mut std::process::Child,
    limit: Duration,
) -> std::io::Result<Option<std::process::ExitStatus>> {
    let start = Instant::now();
    loop {
        match child.try_wait()? {
            Some(s) => return Ok(Some(s)),
            None if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            None => return Ok(None),
        }
    }
}

/// How long the `--help` probe may take before the status is shown undecoded.
const PROBE: Duration = Duration::from_secs(2);

/// Which exit codes `program` speaks, from its root `--help` (ruling 8): run
/// with the same search path and an otherwise empty environment, its stdout
/// read to the end; a help that fails, hangs or cannot start is
/// [`Scheme::Undecoded`].
fn scheme_of(program: &std::path::Path, search: &std::ffi::OsStr) -> Scheme {
    use std::io::Read;
    let child = std::process::Command::new(program)
        .arg("--help")
        .env_clear()
        .env("PATH", search)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return Scheme::Undecoded;
    };
    let Some(mut out) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Scheme::Undecoded;
    };
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        out.read_to_string(&mut text).map(|_| text)
    });
    let ok = match wait_within(&mut child, PROBE) {
        Ok(Some(st)) => st.success(),
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            false
        }
    };
    match reader.join() {
        Ok(Ok(text)) if ok => Scheme::of_help(&text),
        _ => Scheme::Undecoded,
    }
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
    let mut c = std::process::Command::new(terminal);
    c.env_clear()
        .env("PATH", &search)
        .args(["-e", "/bin/sh", "-c", SCRIPT, "sh"])
        .arg(&search)
        .arg(value("LANG"))
        .arg(value("XDG_RUNTIME_DIR"))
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
    match wait_within(&mut child, WATCH) {
        Ok(Some(s)) if s.success() => return Launch::Started,
        Ok(Some(s)) => {
            return Launch::EndedEarly(describe(s, || scheme_of(&mr_sitting, &search)));
        }
        Ok(None) => {}
        Err(e) => return Launch::SpawnError(e.to_string()),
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

/// "Check this plate" (§W2-10): put the plan and hand-back files in the exported folder,
/// spawn `mr-sitting verify` as §W2-6 spawns `sit`, and what the section then shows (W2-SI-07
/// in place of W2-SI-02). `None` when there is nothing to check.
pub fn check_plate(env: &EnvSnapshot, m: &CreateModel, plate: Plate) -> Option<StartText> {
    let cmd = match m.prepare_check(plate) {
        Ok(c) => c,
        Err(text) if text.is_empty() => return None,
        Err(text) => {
            return Some(StartText {
                lines: vec![text],
                command: None,
            });
        }
    };
    shown_after_check(m, plate, &launch_args(env, &cmd.args()))
}

/// What the section shows after a check's `launch_args` (§W2-10).
pub fn shown_after_check(m: &CreateModel, plate: Plate, l: &Launch) -> Option<StartText> {
    match l {
        Launch::Started => m.verify_started_text(plate),
        Launch::EndedEarly(e) | Launch::SpawnError(e) => m.verify_spawn_failed_text(plate, e),
        Launch::NotFound(f) => m.verify_start_text(plate, *f),
    }
}

/// "Copy the command": put the command shown on the clipboard (public text).
pub fn copy_command(clip: &dyn Clipboard, shown: &StartText) {
    if let Some(c) = &shown.command {
        clip.set_text(c);
    }
}
