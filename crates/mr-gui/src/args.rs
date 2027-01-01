//! The command line (addendum G-4, G-5a, G-18).
//!
//! User flags: `--software-render`, `--diagnostic`, `--check-libs`,
//! `--screenshot DIR [SCALE]`, `--version`, `-h`/`--help`. The two
//! `--internal-*` arguments are the launcher's, for its children.
//!
//! Exit codes (the constellation exit-code spec R8, R12, §7k): 0 done; 64 a
//! bad command line; 32 cannot start (no window system, missing libraries, a
//! child that fails to start), a screenshot that cannot be written, or
//! output stdout could not take; 101 a crash. `--help` ends with the spec's
//! legend (R11).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use mr_codec::app::exit_codes;

use crate::diagnostics::{to_stderr, to_stdout};
use crate::launcher::{self, LaunchOptions, Renderer};

/// The `--screenshot` scale range (R1-N1): outside it, a frame is empty or
/// its buffer is gigabytes.
pub const SCALE_MIN: f32 = 0.5;
/// See [`SCALE_MIN`].
pub const SCALE_MAX: f32 = 4.0;

/// The UI child's argument; the renderer name follows it.
pub const UI_CHILD: &str = "--internal-ui-child";
/// The message-only child's argument; the message follows it.
pub const MESSAGE_CHILD: &str = "--internal-message-child";
/// The environment switch for the software renderer (G-4).
pub const SOFTWARE_RENDER_VAR: &str = "REFUGIUM_SOFTWARE_RENDER";
/// `=1` keeps femtovg on native Wayland, for testing (walk H-8 interim).
pub const KEEP_WAYLAND_VAR: &str = "REFUGIUM_FEMTOVG_WAYLAND";
/// The host's `WAYLAND_DISPLAY`, carried to the femtovg UI child under this name while the
/// child itself runs without `WAYLAND_DISPLAY`; the sitting terminal gets it back (walk H-8
/// interim). winit never reads this name.
pub const HOST_WAYLAND_DISPLAY_VAR: &str = "REFUGIUM_HOST_WAYLAND_DISPLAY";

/// What to run.
#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    /// The launcher (the normal start).
    Launch(LaunchOptions),
    /// The UI child.
    UiChild {
        /// The launcher's selected wallet network.
        network: refugium_node::node::Network,
        /// Its renderer.
        renderer: Renderer,
        /// `--diagnostic`.
        diagnostic: bool,
    },
    /// The message-only child.
    MessageChild {
        /// The message.
        message: String,
    },
    /// Print the library check and exit.
    CheckLibs,
    /// Render the shell headlessly to PNGs (G-18).
    Screenshot {
        /// Output directory.
        dir: PathBuf,
        /// Scale factor.
        scale: f32,
    },
    /// Print the version.
    Version,
    /// Print the usage and the exit-code legend (`-h`, `--help`).
    Help,
    /// An unknown argument.
    Usage(String),
}

/// Parse the arguments (without the program name) and the environment switch.
pub fn parse(args: &[String], software_env: bool) -> Mode {
    parse_for(args, software_env, refugium_node::node::MAINNET)
}

/// [`parse`] for a program that offers Bitcoin's main network or not.
pub fn parse_for(args: &[String], software_env: bool, mainnet: bool) -> Mode {
    use refugium_node::node::{Kind, Network};
    let mut opts = LaunchOptions {
        network: Network::startup(mainnet),
        software_only: software_env,
        diagnostic: false,
    };
    let mut i = 0;
    let mut child_renderer = None;
    while let Some(a) = args.get(i) {
        match a.as_str() {
            "--network" => {
                let name = match args.get(i + 1).map(String::as_str) {
                    Some("mainnet") => "main",
                    Some(name) => name,
                    None => "",
                };
                opts.network = match Network::named(name, mainnet) {
                    // The regtest rows' network is never a release build's.
                    Some(n) if n.kind() != Kind::Regtest || cfg!(debug_assertions) => n,
                    _ if name == "main" => {
                        return Mode::Usage(
                            "--network main: this version runs on signet and testnet4 only".into(),
                        );
                    }
                    _ => {
                        return Mode::Usage(format!("--network expects {}", names(mainnet, ", ")));
                    }
                };
                i += 1;
            }
            "--software-render" => opts.software_only = true,
            "--diagnostic" => opts.diagnostic = true,
            "--check-libs" | "--version" | "-h" | "--help" if i + 1 < args.len() => {
                return Mode::Usage(args[i + 1].clone());
            }
            "--check-libs" => return Mode::CheckLibs,
            "--version" => return Mode::Version,
            "-h" | "--help" => return Mode::Help,
            "--screenshot" => {
                let dir = args
                    .get(i + 1)
                    .map_or_else(|| PathBuf::from("."), PathBuf::from);
                let scale = match args.get(i + 2) {
                    None => 1.0,
                    Some(s) => match s.parse::<f32>() {
                        Ok(v) if (SCALE_MIN..=SCALE_MAX).contains(&v) => v,
                        _ => return Mode::Usage(s.clone()),
                    },
                };
                return Mode::Screenshot { dir, scale };
            }
            UI_CHILD => {
                let Some(r) = args.get(i + 1).and_then(|s| Renderer::from_name(s)) else {
                    return Mode::Usage(a.clone());
                };
                child_renderer = Some(r);
                i += 1;
            }
            MESSAGE_CHILD => {
                return Mode::MessageChild {
                    message: args.get(i + 1).cloned().unwrap_or_default(),
                };
            }
            other => return Mode::Usage(other.to_owned()),
        }
        i += 1;
    }
    match child_renderer {
        Some(renderer) => Mode::UiChild {
            network: opts.network,
            renderer,
            diagnostic: opts.diagnostic,
        },
        None => Mode::Launch(opts),
    }
}

/// The names `--network` takes, `sep` between them.
fn names(mainnet: bool, sep: &str) -> String {
    refugium_node::node::Network::offered(mainnet)
        .into_iter()
        .map(refugium_node::node::Network::chain)
        .collect::<Vec<_>>()
        .join(sep)
}

/// The usage line, printed by `--help` and after a bad command line.
fn usage() -> String {
    format!(
        "usage: mr-gui [--network {}] [--software-render] [--diagnostic] | --check-libs | \
         --screenshot DIR [SCALE {SCALE_MIN} to {SCALE_MAX}] | --version | --help\n",
        names(refugium_node::node::MAINNET, "|")
    )
}

/// `code`, with 32 added when the stdout output was not written (the constellation
/// exit-code spec R8), and the reason on stderr.
fn exit_after(code: u8, written: std::io::Result<()>) -> ExitCode {
    match written {
        Ok(()) => ExitCode::from(code),
        Err(e) => {
            to_stderr(format_args!("mr-gui: cannot write the output: {e}\n"));
            ExitCode::from(exit_codes::add(code, exit_codes::IO))
        }
    }
}

/// The binary's entry point.
pub fn main_with(args: impl Iterator<Item = OsString>) -> ExitCode {
    let args: Vec<String> = args
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let software_env = std::env::var_os(SOFTWARE_RENDER_VAR).is_some_and(|v| v == "1");
    match parse(&args, software_env) {
        Mode::Launch(opts) => launcher::run(opts),
        Mode::UiChild {
            network,
            renderer,
            diagnostic,
        } => {
            if !network.bind_session() {
                return ExitCode::FAILURE;
            }
            crate::child::run_ui_child(renderer, diagnostic)
        }
        Mode::MessageChild { message } => crate::message_child::run(&message),
        Mode::CheckLibs => {
            let check = crate::libcheck::check();
            let written = to_stdout(format_args!("{}", crate::libcheck::report(&check)));
            // Non-zero when no window can open, so a script or the tarball
            // README's guidance can test it (R1-M11; addendum G-4 step 1).
            let code = if check.window_system_ok() {
                exit_codes::OK
            } else {
                exit_codes::IO
            };
            exit_after(code, written)
        }
        Mode::Screenshot { dir, scale } => match crate::screenshot::run(&dir, scale) {
            Ok(files) => {
                let mut written = Ok(());
                for f in files {
                    let w = to_stdout(format_args!("wrote {}\n", f.display()));
                    if written.is_ok() {
                        written = w;
                    }
                }
                exit_after(exit_codes::OK, written)
            }
            Err(e) => {
                to_stderr(format_args!("screenshot failed: {e}\n"));
                ExitCode::from(exit_codes::IO)
            }
        },
        Mode::Version => {
            // The commit it was built from (build.rs), on this line only:
            // VERSION stays one token for the crash record and texts.
            let written = to_stdout(format_args!(
                "mr-gui {} ({})\n",
                launcher::VERSION,
                env!("MR_GUI_GIT_COMMIT")
            ));
            exit_after(exit_codes::OK, written)
        }
        Mode::Help => {
            let written = to_stdout(format_args!("{}\n{}\n", usage(), exit_codes::LEGEND));
            exit_after(exit_codes::OK, written)
        }
        Mode::Usage(arg) => {
            to_stderr(format_args!(
                "mr-gui: unknown or invalid argument {arg:?}\n{}",
                usage()
            ));
            ExitCode::from(exit_codes::USAGE)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| (*x).to_owned()).collect()
    }

    #[test]
    fn launcher_flags() {
        assert_eq!(
            parse_for(&[], false, false),
            Mode::Launch(LaunchOptions::default())
        );
        assert_eq!(
            parse_for(&s(&["--software-render", "--diagnostic"]), false, false),
            Mode::Launch(LaunchOptions {
                network: Default::default(),
                software_only: true,
                diagnostic: true
            })
        );
        assert_eq!(
            parse_for(&[], true, false),
            Mode::Launch(LaunchOptions {
                network: Default::default(),
                software_only: true,
                diagnostic: false
            })
        );
    }

    #[test]
    fn explicit_network_reaches_the_ui_child() {
        use refugium_node::node::Network;
        for network in [Network::signet(), Network::testnet4()] {
            assert!(matches!(parse(&s(&["--network", network.chain()]), false),
                Mode::Launch(options) if options.network == network));
            assert!(
                matches!(parse(&s(&[UI_CHILD, "software", "--network", network.chain()]), false),
                Mode::UiChild { network: selected, .. } if selected == network)
            );
        }
        let drill = parse(&s(&["--network", "regtest"]), false);
        #[cfg(all(feature = "test-regtest", debug_assertions))]
        assert!(matches!(drill, Mode::Launch(opts) if opts.network == Network::regtest()));
        #[cfg(not(all(feature = "test-regtest", debug_assertions)))]
        assert!(matches!(drill, Mode::Usage(_)));
        for name in ["main", "testnet", "test", ""] {
            assert!(matches!(
                parse_for(&s(&["--network", name]), false, false),
                Mode::Usage(_)
            ));
        }
    }

    /// The program itself, not `parse_for`: mainnet is offered exactly in a build with the Cargo
    /// feature.
    #[test]
    fn mainnet_follows_the_cargo_feature() {
        use refugium_node::node::Network;
        let on = cfg!(feature = "mainnet");
        assert!(matches!(parse(&[], false),
            Mode::Launch(o) if o.network == Network::startup(on)));
        assert_eq!(
            matches!(parse(&s(&["--network", "main"]), false), Mode::Launch(_)),
            on
        );
    }

    #[test]
    fn mainnet_is_the_start_network_only_where_offered() {
        use refugium_node::node::Network;
        let network = |args: &[&str], mainnet| match parse_for(&s(args), false, mainnet) {
            Mode::Launch(o) => Ok(o.network),
            Mode::UiChild { network, .. } => Ok(network),
            Mode::Usage(text) => Err(text),
            other => panic!("{other:?}"),
        };
        assert_eq!(network(&[], false), Ok(Network::signet()));
        assert_eq!(network(&[], true), Ok(Network::mainnet()));
        assert_eq!(
            network(&[UI_CHILD, "software"], true),
            Ok(Network::mainnet())
        );
        for name in ["main", "mainnet"] {
            assert_eq!(network(&["--network", name], true), Ok(Network::mainnet()));
            assert_eq!(
                network(&["--network", name], false),
                Err("--network main: this version runs on signet and testnet4 only".into())
            );
        }
        for mainnet in [false, true] {
            assert_eq!(
                network(&["--network", "signet"], mainnet),
                Ok(Network::signet())
            );
            assert_eq!(
                network(&["--network", "testnet4"], mainnet),
                Ok(Network::testnet4())
            );
        }
        for args in [
            &["--network"][..],
            &["--network", ""],
            &["--network", "test"],
        ] {
            assert_eq!(
                network(args, false),
                Err("--network expects signet, testnet4".into())
            );
            assert_eq!(
                network(args, true),
                Err("--network expects main, signet, testnet4".into())
            );
        }
        assert_eq!(names(false, "|"), "signet|testnet4");
        assert_eq!(names(true, "|"), "main|signet|testnet4");
    }

    #[test]
    fn children() {
        assert_eq!(
            parse_for(&s(&[UI_CHILD, "software", "--diagnostic"]), false, false),
            Mode::UiChild {
                network: Default::default(),
                renderer: Renderer::Software,
                diagnostic: true
            }
        );
        assert_eq!(
            parse(&s(&[UI_CHILD, "skia"]), false),
            Mode::Usage(UI_CHILD.into())
        );
        assert_eq!(
            parse(&s(&[MESSAGE_CHILD, "hi"]), false),
            Mode::MessageChild {
                message: "hi".into()
            }
        );
    }

    #[test]
    fn tools() {
        for tool in ["--help", "-h", "--version", "--check-libs"] {
            for extra in ["--bogus", "extra"] {
                assert_eq!(parse(&s(&[tool, extra]), false), Mode::Usage(extra.into()));
            }
        }
        assert_eq!(parse(&s(&["--version"]), false), Mode::Version);
        assert_eq!(parse(&s(&["--check-libs"]), false), Mode::CheckLibs);
        assert_eq!(parse(&s(&["-h"]), false), Mode::Help);
        assert_eq!(parse(&s(&["--help"]), false), Mode::Help);
        assert_eq!(parse(&s(&["--diagnostic", "--help"]), false), Mode::Help);
        assert_eq!(
            parse(&s(&["--screenshot", "out", "2"]), false),
            Mode::Screenshot {
                dir: "out".into(),
                scale: 2.0
            }
        );
        assert_eq!(
            parse(&s(&["--bogus"]), false),
            Mode::Usage("--bogus".into())
        );
        // R1-N1: NaN, negative, zero and huge scales are refused.
        for bad in ["NaN", "-1", "0", "100", "inf", "x"] {
            assert_eq!(
                parse(&s(&["--screenshot", "out", bad]), false),
                Mode::Usage(bad.into())
            );
        }
        assert_eq!(
            parse(&s(&["--screenshot", "out"]), false),
            Mode::Screenshot {
                dir: "out".into(),
                scale: 1.0
            }
        );
    }
}
