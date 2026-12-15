//! R2's node discovery (MOH spec 5.1 R2): the candidate nodes on this
//! computer, and the one-or-several rule over those that count.

use std::path::{Path, PathBuf};

use crate::checks::ConnectOutcome;
use crate::cookie::{CookieEnv, Os};
use crate::core::CoreFactory;
use crate::node::{Clock, Network};

/// One running process, as the process reader gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proc {
    /// Whether the process is the app's own user's.
    pub own_user: bool,
    /// Its command line (the program first), or `None` when it cannot be read.
    pub cmdline: Option<Vec<String>>,
}

/// What discovery reads of the computer: the running processes and files.
pub trait Host {
    /// Every running process.
    fn processes(&self) -> Vec<Proc>;
    /// A file's text, or `None` when it cannot be read.
    fn read_to_string(&self, path: &Path) -> Option<String>;
}

/// One node candidate: where its cookie is and which port it listens on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// The cookie file.
    pub cookie_file: PathBuf,
    /// The RPC port.
    pub port: u16,
    /// The data folder the list shows.
    pub data_folder: PathBuf,
}

impl Candidate {
    /// The list's radio label: `<data folder> (port <port>)`.
    pub fn label(&self) -> String {
        todo!("W11 GREEN")
    }
}

/// The candidates the running Core processes give (source 3).
pub fn process_candidates(
    _network: Network,
    _host: &dyn Host,
    _os: Os,
    _env: &CookieEnv,
) -> Vec<Candidate> {
    todo!("W11 GREEN")
}

/// Every candidate, in order: the remembered cookie files (source 1), the
/// session chain's default cookie under each OS default folder (source 2),
/// then the processes' (source 3); the same cookie and port once.
pub fn gather(
    _network: Network,
    _remembered: &[PathBuf],
    _os: Os,
    _env: &CookieEnv,
    _exists: &dyn Fn(&Path) -> bool,
    _host: &dyn Host,
) -> Vec<Candidate> {
    todo!("W11 GREEN")
}

/// A candidate that counts, with the Connect it gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The candidate.
    pub candidate: Candidate,
    /// Its Connect.
    pub outcome: ConnectOutcome,
}

/// What the search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Discovery {
    /// No candidate counts.
    None,
    /// Exactly one counts and is synced.
    One(Found),
    /// Exactly one counts and is not synced.
    Unsynced(Found),
    /// Two or more count, in candidate order.
    Several(Vec<Found>),
}

/// Try each candidate with today's checks; one counts only when its chain is
/// the session's and `getblockhash 0` is the session network's genesis.
pub fn discover(
    _network: Network,
    _candidates: &[Candidate],
    _make: &CoreFactory,
    _clock: &dyn Clock,
) -> Discovery {
    todo!("W11 GREEN")
}
