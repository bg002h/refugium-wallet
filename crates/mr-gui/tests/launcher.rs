//! The launcher's paths, on the real binary (addendum G-4 "Tests force each
//! path", G-5a; plan U1 Done-when: "a provoked crash and a provoked start
//! failure show the spec's texts verbatim, with no log file written").
//!
//! Faults are injected through `REFUGIUM_TEST_HOOK` (debug builds only, see
//! `mr_gui::test_hooks`). Desktop helpers are fakes on a private `PATH` that
//! record their arguments outside the watched directories.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_mr-gui");
const SENTINEL: &str = "PLANTED-PAYLOAD";

struct Sandbox {
    /// HOME, XDG dirs, TMPDIR and the cwd live here; it must stay empty.
    watched: PathBuf,
    bin: PathBuf,
    log: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("launcher")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        let watched = root.join("watched");
        for d in [
            "home", "config", "cache", "data", "state", "runtime", "tmp", "cwd",
        ] {
            std::fs::create_dir_all(watched.join(d)).unwrap();
        }
        let (bin, log) = (root.join("bin"), root.join("log"));
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(&log).unwrap();
        Sandbox { watched, bin, log }
    }

    /// A fake helper that records its arguments and exits with `status`.
    fn helper(&self, name: &str, status: i32) {
        let p = self.bin.join(name);
        let script = format!(
            "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\0' \"$a\"; done > '{}/{name}.args'\nexit {status}\n",
            self.log.display()
        );
        std::fs::write(&p, script).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn helper_args(&self, name: &str) -> Option<Vec<String>> {
        let raw = std::fs::read(self.log.join(format!("{name}.args"))).ok()?;
        Some(
            raw.split(|b| *b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .collect(),
        )
    }

    fn run(&self, hooks: &str, args: &[&str], extra: &[(&str, &str)]) -> Output {
        let w = &self.watched;
        let mut cmd = Command::new(EXE);
        cmd.args(args)
            .current_dir(w.join("cwd"))
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", w.join("home"))
            .env("XDG_CONFIG_HOME", w.join("config"))
            .env("XDG_CACHE_HOME", w.join("cache"))
            .env("XDG_DATA_HOME", w.join("data"))
            .env("XDG_STATE_HOME", w.join("state"))
            .env("XDG_RUNTIME_DIR", w.join("runtime"))
            .env("TMPDIR", w.join("tmp"))
            .env("REFUGIUM_TEST_HOOK", hooks)
            .env("REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS", "3000");
        for (k, v) in extra {
            cmd.env(k, v);
        }
        cmd.output().unwrap()
    }

    /// No file anywhere under the watched directories (G-4 no-write test;
    /// UI §10.3 "No log file is written").
    /// The launcher never saves, so save/load leaves this test unchanged; the
    /// save side's files are proved by `slp1_residual_writes_named`
    /// (`save_load_behaviour.rs`).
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

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[test]
fn provoked_crash_shows_the_crash_text_verbatim() {
    let s = Sandbox::new("crash");
    s.helper("zenity", 0);
    let o = s.run(
        "assume-window-system,ui-crash-after-first-frame,message-child-fail",
        &[],
        &[],
    );
    assert_eq!(
        o.status.code(),
        Some(101),
        "a crash is internal (exit-code spec R12)"
    );
    let err = stderr(&o);
    let head = format!(
        "Refugium Wallet stopped unexpectedly.\n\nVersion {}, at crates/mr-gui/src/child.rs:",
        version()
    );
    assert!(err.contains(&head), "stderr: {err}");
    // Hardware graphics were in use and the crash came at once: the hint.
    assert!(
        err.contains("\n\nTry starting it with --software-render.\n"),
        "stderr: {err}"
    );
    // The helper got the same text, after the message-only child failed.
    let args = s.helper_args("zenity").unwrap();
    let msg = args.last().unwrap();
    assert!(msg.starts_with(&head), "{msg}");
    assert!(
        msg.ends_with("Try starting it with --software-render."),
        "{msg}"
    );
    // Never the panic payload (G-5a), anywhere.
    assert!(!err.contains(SENTINEL));
    assert!(!msg.contains(SENTINEL));
    assert!(!String::from_utf8_lossy(&o.stdout).contains(SENTINEL));
    s.assert_nothing_written();
}

#[test]
fn crash_of_the_software_child_has_no_hint() {
    // --software-render: the software renderer has already been tried.
    let s = Sandbox::new("crash-software");
    let o = s.run(
        "assume-window-system,ui-crash-after-first-frame,message-child-ok",
        &["--software-render"],
        &[],
    );
    assert_eq!(
        o.status.code(),
        Some(101),
        "a crash is internal (exit-code spec R12)"
    );
    let err = stderr(&o);
    assert!(
        err.contains("Refugium Wallet stopped unexpectedly."),
        "{err}"
    );
    assert!(!err.contains("--software-render"), "{err}");
    s.assert_nothing_written();
}

#[test]
fn software_switch_by_environment() {
    let s = Sandbox::new("crash-software-env");
    let o = s.run(
        "assume-window-system,ui-crash-after-first-frame,message-child-ok",
        &[],
        &[("REFUGIUM_SOFTWARE_RENDER", "1")],
    );
    assert_eq!(o.status.code(), Some(101));
    let err = stderr(&o);
    assert!(
        err.contains("Refugium Wallet stopped unexpectedly."),
        "{err}"
    );
    assert!(!err.contains("--software-render"), "{err}");
    s.assert_nothing_written();
}

#[test]
fn provoked_start_failure_shows_the_start_text_verbatim() {
    let s = Sandbox::new("start-failure");
    s.helper("zenity", 1); // fails: the next helper is tried
    s.helper("kdialog", 0);
    let o = s.run(
        "assume-window-system,ui-fail-before-first-frame,message-child-fail",
        &[],
        &[],
    );
    assert_eq!(
        o.status.code(),
        Some(32),
        "cannot start (exit-code spec R12)"
    );
    let err = stderr(&o);
    let head = format!(
        "Refugium Wallet could not start on this computer.\n\nVersion {}, at crates/mr-gui/src/child.rs:",
        version()
    );
    assert!(err.contains(&head), "{err}");
    assert!(
        err.contains("To see why, run mr-gui --diagnostic from a terminal."),
        "{err}"
    );
    // Never the software hint on a start failure (UI §10.3).
    assert!(!err.contains("--software-render"), "{err}");
    assert!(!err.contains(SENTINEL));
    assert!(s.helper_args("zenity").is_some(), "zenity was tried first");
    let msg = s.helper_args("kdialog").unwrap().last().unwrap().clone();
    assert!(msg.starts_with(&head), "{msg}");
    s.assert_nothing_written();
}

#[test]
fn start_failure_with_no_helper_still_reaches_stderr() {
    let s = Sandbox::new("start-failure-no-helper");
    let o = s.run(
        "assume-window-system,ui-fail-before-first-frame,message-child-fail",
        &[],
        &[],
    );
    assert_eq!(
        o.status.code(),
        Some(32),
        "cannot start (exit-code spec R12)"
    );
    assert!(stderr(&o).contains("Refugium Wallet could not start on this computer."));
    s.assert_nothing_written();
}

#[test]
fn femtovg_failure_falls_back_to_software() {
    let s = Sandbox::new("fallback");
    s.helper("zenity", 0);
    let o = s.run(
        "assume-window-system,ui-femtovg-fails",
        &["--diagnostic"],
        &[],
    );
    assert!(o.status.success(), "{}", stderr(&o));
    let err = stderr(&o);
    assert!(err.contains("femtovg child ended: BeforeFrame"), "{err}");
    assert!(err.contains("software child ended: AfterFrame"), "{err}");
    assert!(s.helper_args("zenity").is_none(), "no message on success");
    assert!(!err.contains(SENTINEL));
    s.assert_nothing_written();
}

#[test]
fn a_hang_before_the_first_frame_times_out_and_falls_back() {
    let s = Sandbox::new("hang");
    let o = s.run(
        "assume-window-system,ui-hang,message-child-ok",
        &["--diagnostic"],
        &[("REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS", "800")],
    );
    let err = stderr(&o);
    assert!(
        err.contains("femtovg child ended: BeforeFrame { timed_out: true"),
        "{err}"
    );
    assert!(
        err.contains("software child ended: BeforeFrame { timed_out: true"),
        "{err}"
    );
    assert!(
        err.contains("Refugium Wallet could not start on this computer."),
        "{err}"
    );
    assert_eq!(
        o.status.code(),
        Some(32),
        "cannot start (exit-code spec R12)"
    );
}

#[test]
fn missing_gl_skips_femtovg() {
    let s = Sandbox::new("no-gl");
    let o = s.run(
        "assume-window-system,assume-no-gl,ui-exit-cleanly",
        &["--diagnostic"],
        &[],
    );
    assert!(o.status.success());
    let err = stderr(&o);
    assert!(!err.contains("femtovg child"), "{err}");
    assert!(err.contains("software child ended: AfterFrame"), "{err}");
}

#[test]
fn missing_xkbcommon_x11_names_it_and_its_package() {
    // Addendum G-4 tests: a missing xkbcommon-x11, with a fake helper on PATH.
    let s = Sandbox::new("missing-lib");
    s.helper("zenity", 0);
    let o = s.run(
        "",
        &[],
        &[("REFUGIUM_TEST_MISSING_SONAME", "libxkbcommon-x11.so.0")],
    );
    assert_eq!(
        o.status.code(),
        Some(32),
        "cannot start (exit-code spec R12)"
    );
    let err = stderr(&o);
    assert!(
        err.starts_with("Refugium Wallet could not start on this computer."),
        "{err}"
    );
    assert!(
        err.contains("libxkbcommon-x11.so.0 (libxkbcommon-x11-0 / libxkbcommon-x11)"),
        "{err}"
    );
    let msg = s.helper_args("zenity").unwrap().last().unwrap().clone();
    assert!(msg.contains("libxkbcommon-x11.so.0"));
    s.assert_nothing_written();
}

#[test]
fn missing_library_with_no_helper_goes_to_stderr() {
    let s = Sandbox::new("missing-lib-no-helper");
    let o = s.run(
        "",
        &[],
        &[("REFUGIUM_TEST_MISSING_SONAME", "libxkbcommon-x11.so.0")],
    );
    assert_eq!(
        o.status.code(),
        Some(32),
        "cannot start (exit-code spec R12)"
    );
    assert!(stderr(&o).contains("libxkbcommon-x11.so.0"));
}

#[test]
fn diagnostics_only_on_request() {
    let s = Sandbox::new("quiet");
    let o = s.run("assume-window-system,ui-exit-cleanly", &[], &[]);
    assert!(o.status.success());
    assert_eq!(stderr(&o), "", "nothing on stderr without --diagnostic");
    s.assert_nothing_written();
}

#[test]
fn check_libs_prints_the_sets() {
    let s = Sandbox::new("check-libs");
    let o = s.run(
        "",
        &["--check-libs"],
        &[
            ("DISPLAY", ":99"),
            ("REFUGIUM_TEST_MISSING_SONAME", "libxkbcommon-x11.so.0"),
        ],
    );
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("Session: X11"), "{out}");
    assert!(
        out.contains("MISSING libxkbcommon-x11.so.0 (libxkbcommon-x11-0 / libxkbcommon-x11)"),
        "{out}"
    );
    // R1-M11: an incomplete window-system set is a non-zero exit.
    assert_eq!(o.status.code(), Some(32), "{out}");
    let o = s.run("assume-window-system", &["--check-libs"], &[]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    s.assert_nothing_written();
}

#[test]
fn check_libs_without_a_display_fails() {
    let s = Sandbox::new("check-libs-none");
    let o = s.run("", &["--check-libs"], &[]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("no window can open"), "{out}");
    assert_eq!(o.status.code(), Some(32));
}

/// R1-M3: with stderr a closed pipe, writing the text there fails (EPIPE;
/// Rust ignores SIGPIPE). The launcher must not panic on it: the message still
/// reaches the user through the helper.
#[test]
fn a_closed_stderr_does_not_stop_the_message() {
    let s = Sandbox::new("closed-stderr");
    s.helper("zenity", 0);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let w = &s.watched;
    let status = Command::new(EXE)
        .current_dir(w.join("cwd"))
        .env_clear()
        .env("PATH", &s.bin)
        .env("HOME", w.join("home"))
        .env("TMPDIR", w.join("tmp"))
        .env(
            "REFUGIUM_TEST_HOOK",
            "assume-window-system,ui-fail-before-first-frame,message-child-fail",
        )
        .env("REFUGIUM_TEST_FIRST_FRAME_TIMEOUT_MS", "3000")
        .stdout(std::process::Stdio::null())
        .stderr(writer)
        .status()
        .unwrap();
    // A panic would end with status 101 before any helper ran.
    assert_eq!(status.code(), Some(32), "{status:?}");
    let msg = s.helper_args("zenity").expect("the helper was not run");
    assert!(
        msg.last()
            .unwrap()
            .starts_with("Refugium Wallet could not start on this computer."),
        "{msg:?}"
    );
    s.assert_nothing_written();
}

/// R1-I1 on real processes: a child that writes its first-frame record and
/// exits at once is always "after the frame", however the launcher's loop
/// interleaves with it.
#[test]
fn signal_then_immediate_exit_is_never_a_start_failure() {
    use mr_gui::launcher::{ChildEnd, supervise};
    for i in 0..200 {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "echo refugium-first-frame; exit 3"]);
        let end = supervise(cmd, std::time::Duration::from_secs(10)).unwrap();
        assert!(
            matches!(end, ChildEnd::AfterFrame { success: false, .. }),
            "run {i}: {end:?}"
        );
    }
}

/// Walk H-8 interim, the real wiring: the femtovg child is tried only when the
/// window system gives it a place to run (X11, or Xwayland under `DISPLAY`).
fn femtovg_tried(env: &[(&str, &str)], name: &str) -> bool {
    let s = Sandbox::new(name);
    s.helper("zenity", 0);
    let o = s.run(
        "assume-window-system,ui-femtovg-fails",
        &["--diagnostic"],
        env,
    );
    assert!(o.status.success(), "{}", stderr(&o));
    let err = stderr(&o);
    assert!(err.contains("software child ended: AfterFrame"), "{err}");
    err.contains("femtovg child ended")
}

#[test]
fn h8_wayland_only_host_runs_software_only() {
    assert!(!femtovg_tried(
        &[("WAYLAND_DISPLAY", "wayland-x")],
        "h8-wayland-only"
    ));
}

#[test]
fn h8_wayland_with_display_tries_femtovg() {
    let both = [("WAYLAND_DISPLAY", "wayland-x"), ("DISPLAY", ":0")];
    assert!(femtovg_tried(&both, "h8-both"));
}

#[test]
fn h8_opt_out_value_must_be_one() {
    let with = |v: &'static str| {
        [
            ("WAYLAND_DISPLAY", "wayland-x"),
            ("REFUGIUM_FEMTOVG_WAYLAND", v),
        ]
    };
    assert!(femtovg_tried(&with("1"), "h8-optout-1"));
    assert!(!femtovg_tried(&with("0"), "h8-optout-0"));
    assert!(!femtovg_tried(&with(""), "h8-optout-empty"));
}

#[test]
fn h8_empty_wayland_display_is_not_wayland() {
    // Empty `WAYLAND_DISPLAY` with no `DISPLAY`: not Wayland, so femtovg is tried.
    assert!(femtovg_tried(&[("WAYLAND_DISPLAY", "")], "h8-empty-wl"));
}

/// Walk H-8 interim, I-A: `run` hands the host's `WAYLAND_DISPLAY` to the femtovg child
/// under the carrier name and takes the real name away; the software child gets neither
/// change. The debug-only hook prints each child's view of both variables.
#[test]
fn h8_run_carries_host_wayland_display_to_the_femtovg_child() {
    let s = Sandbox::new("h8-carrier");
    s.helper("zenity", 0);
    let o = s.run(
        "assume-window-system,ui-femtovg-fails",
        &["--diagnostic"],
        &[("WAYLAND_DISPLAY", "wayland-x"), ("DISPLAY", ":0")],
    );
    assert!(o.status.success(), "{}", stderr(&o));
    let err = stderr(&o);
    assert!(
        err.contains("femtovg child env: carrier=Some(\"wayland-x\") wayland=None"),
        "{err}"
    );
    assert!(
        err.contains("software child env: carrier=None wayland=Some(\"wayland-x\")"),
        "{err}"
    );
}
