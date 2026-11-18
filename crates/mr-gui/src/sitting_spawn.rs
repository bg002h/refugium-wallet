//! W2 phase A, step A4 (spec §W2-6): starting `mr-sitting` in a terminal, and the
//! "Copy the command" button.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::ffi::OsString;

use refugium_view::create::CreateModel;
use refugium_view::create::sitting::{Found, SitCommand, StartText};

use crate::clipboard::Clipboard;

/// A snapshot of mr-gui's environment (§W2-6 "Environment and search path").
#[derive(Clone, Debug, Default)]
pub struct EnvSnapshot {
    vars: BTreeMap<String, OsString>,
}

impl EnvSnapshot {
    /// A snapshot of these variables.
    pub fn from_pairs<I: IntoIterator<Item = (String, OsString)>>(pairs: I) -> EnvSnapshot {
        EnvSnapshot {
            vars: pairs.into_iter().collect(),
        }
    }

    /// The production constructor: the process environment.
    pub fn from_process() -> EnvSnapshot {
        EnvSnapshot::default()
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

/// Start the sitting in a terminal (§W2-6).
pub fn launch(env: &EnvSnapshot, cmd: &SitCommand) -> Launch {
    let _ = (env, cmd);
    Launch::NotFound(Found {
        terminal: false,
        mr_sitting: false,
    })
}

/// Start `mr-sitting` with these arguments (`sit ...` or `verify ...`) in a terminal.
pub fn launch_args(_env: &EnvSnapshot, _args: &[String]) -> Launch {
    Launch::NotFound(Found {
        terminal: false,
        mr_sitting: false,
    })
}

/// What the sitting section shows after `launch` (§W2-6).
pub fn shown_after(_m: &CreateModel, _l: &Launch) -> Option<StartText> {
    None
}

/// "Copy the command": put the command shown on the clipboard (public text).
pub fn copy_command(_clip: &dyn Clipboard, _shown: &StartText) {}
