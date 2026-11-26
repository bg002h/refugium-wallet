//! mr-gui's own exit codes and help under the constellation exit codes
//! (mnemonic-engrave `design/SPEC_constellation_exit_codes.md` R11, R12, §7k):
//! `-h`/`--help` print the usage and exit 0, ending with the legend; a bad
//! command line exits 64. (Start failures exit 32 and crashes 101:
//! `launcher.rs`.)

use std::process::Command;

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
            norm(&out).ends_with(&norm(refugium_view::exit_status::LEGEND)),
            "{flag}: the legend is not the help's last text: {out}"
        );
        assert_eq!(
            refugium_view::exit_status::Scheme::of_help(&out),
            refugium_view::exit_status::Scheme::Bits,
            "{flag}"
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
