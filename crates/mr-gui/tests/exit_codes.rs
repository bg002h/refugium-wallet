//! mr-gui's own exit codes and help under the constellation exit codes
//! (mnemonic-engrave `design/SPEC_constellation_exit_codes.md` R8, R11, R12,
//! §7k): `-h`/`--help` print the usage and exit 0, ending with the legend; a
//! bad command line exits 64; a stdout that cannot take the output (closed,
//! read-only, full) adds 32. (Start failures exit 32 and crashes 101:
//! `launcher.rs`.)

use std::process::Command;
#[cfg(target_os = "linux")]
use std::process::{Output, Stdio};

use mr_codec::app::exit_codes::LEGEND;

const EXE: &str = env!("CARGO_BIN_EXE_mr-gui");

fn norm(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn help_exits_0_and_ends_with_the_legend() {
    for flag in ["-h", "--help"] {
        let o = Command::new(EXE).arg(flag).output().expect("run mr-gui");
        assert_eq!(o.status.code(), Some(0), "{flag}: {o:?}");
        let out = String::from_utf8(o.stdout).expect("utf-8");
        assert!(out.starts_with("usage: mr-gui "), "{flag}: {out}");
        assert!(
            norm(&out).ends_with(&norm(LEGEND)),
            "{flag}: the legend is not the help's last text: {out}"
        );
        assert!(o.stderr.is_empty(), "{flag}");
    }
}

#[test]
fn bad_command_line_exits_64() {
    for args in [&["--bogus"][..], &["--screenshot", "out", "NaN"][..]] {
        let o = Command::new(EXE).args(args).output().expect("run mr-gui");
        assert_eq!(o.status.code(), Some(64), "{args:?}: {o:?}");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains("usage: mr-gui "), "{args:?}: {err}");
    }
}

/// Runs mr-gui with `args` and this stdout; stderr captured.
#[cfg(target_os = "linux")]
fn with_stdout(args: &[&str], stdout: Stdio, close_fd1: bool) -> Output {
    let mut c = Command::new(EXE);
    c.args(args)
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::piped());
    if close_fd1 {
        use std::os::unix::process::CommandExt;
        // SAFETY: close(2) of fd 1 in the child between fork and exec; async-signal-safe.
        unsafe {
            c.pre_exec(|| {
                libc::close(1);
                Ok(())
            });
        }
    }
    c.output().expect("run mr-gui")
}

/// R8: a stdout write error, a closed stdout or a full disk adds 32; the
/// text says why on stderr. Linux (the probe and `/dev/full`).
#[cfg(target_os = "linux")]
#[test]
fn stdout_failure_adds_32() {
    for args in [&["--help"][..], &["-h"][..], &["--version"][..]] {
        let read_only = std::fs::File::open("/dev/null").unwrap();
        let full = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        for (what, o) in [
            ("closed", with_stdout(args, Stdio::null(), true)),
            (
                "read-only",
                with_stdout(args, Stdio::from(read_only), false),
            ),
            ("full", with_stdout(args, Stdio::from(full), false)),
        ] {
            assert_eq!(o.status.code(), Some(32), "{args:?} {what}: {o:?}");
            let err = String::from_utf8_lossy(&o.stderr);
            assert!(
                err.contains("mr-gui: cannot write the output: "),
                "{args:?} {what}: {err}"
            );
        }
    }
    // A writable stdout: 0.
    let o = with_stdout(&["--help"], Stdio::null(), false);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
}
