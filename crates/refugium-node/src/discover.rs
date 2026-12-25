//! R2's node discovery (MOH spec 5.1 R2): the candidate nodes on this
//! computer, and the one-or-several rule over those that count.

use std::path::{Path, PathBuf};

use crate::checks::{self, ConnectOutcome};
use crate::cookie::{CookieEnv, Os};
use crate::core::CoreFactory;
use crate::node::{Clock, Network, NodeState, NodeValues};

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
        format!("{} (port {})", self.data_folder.display(), self.port)
    }
}

/// The programs whose running processes are read (`.exe` dropped).
const PROGRAMS: [&str; 4] = ["bitcoind", "bitcoin-node", "bitcoin", "bitcoin-qt"];

/// Core's chain name for a flag, its cookie folder and its default RPC port.
fn chain_facts(chain: &str) -> (&'static str, &'static str, u16) {
    match chain {
        "signet" => ("signet", "signet", 38332),
        "testnet4" => ("testnet4", "testnet4", 48332),
        "regtest" => ("regtest", "regtest", 18443),
        "test" | "testnet" | "testnet3" => ("test", "testnet3", 18332),
        _ => ("main", "", 8332),
    }
}

/// The OS default data folder, when the environment gives one.
fn default_datadir(os: Os, env: &CookieEnv) -> Option<PathBuf> {
    match os {
        Os::Linux => env.home.as_ref().map(|h| h.join(".bitcoin")),
        Os::MacOs => env.home.as_ref().map(|h| {
            h.join("Library")
                .join("Application Support")
                .join("Bitcoin")
        }),
        Os::Windows => env
            .appdata
            .as_ref()
            .or(env.local_appdata.as_ref())
            .map(|a| a.join("Bitcoin")),
    }
}

/// The program's name without its folder and `.exe`.
fn program(argv0: &str) -> &str {
    let name = argv0.rsplit(['/', '\\']).next().unwrap_or(argv0);
    name.strip_suffix(".exe").unwrap_or(name)
}

/// The value of `-name=value` (or `--name=value`) in `args`, the last one.
fn flag_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().rev().find_map(|a| {
        let a = a.strip_prefix("--").or_else(|| a.strip_prefix('-'))?;
        a.strip_prefix(name)?.strip_prefix('=')
    })
}

/// Whether `path` is absolute on `os`, the node's OS: `Path::is_absolute` asks the OS this build runs
/// on. On Windows a path is absolute from a drive's root (`C:\d`) or on a share (`\\server`).
fn is_absolute(path: &Path, os: Os) -> bool {
    let text = path.to_string_lossy();
    let slash = |b: Option<&u8>| matches!(b, Some(b'/' | b'\\'));
    let b = text.as_bytes();
    match os {
        Os::Windows => {
            (b.first().is_some_and(u8::is_ascii_alphabetic)
                && b.get(1) == Some(&b':')
                && slash(b.get(2)))
                || (slash(b.first()) && slash(b.get(1)))
        }
        Os::Linux | Os::MacOs => b.first() == Some(&b'/'),
    }
}

/// The chain a command line names (`-signet`, `-testnet4`, `-regtest`,
/// `-testnet`, `-chain=<name>`), if any. The candidate's network is settled by
/// connecting; this only picks the cookie's folder and the default port.
fn flag_chain(args: &[String]) -> Option<&str> {
    let mut chain = None;
    for a in args {
        let a = a
            .strip_prefix("--")
            .or_else(|| a.strip_prefix('-'))
            .unwrap_or("");
        let (name, value) = a.split_once('=').map_or((a, None), |(n, v)| (n, Some(v)));
        match (name, value) {
            ("chain", Some(v)) => chain = Some(v),
            ("signet" | "testnet4" | "regtest" | "testnet", None | Some("1")) => chain = Some(name),
            ("main", None | Some("1")) => chain = Some("main"),
            _ => {}
        }
    }
    chain
}

/// A bitcoin.conf's settings of one key that apply to `section`: the values in
/// that section (`[section]` or `section.key`), then the top-level ones.
fn conf_values(text: &str, section: &str, key: &str) -> (Vec<String>, Vec<String>) {
    let (mut in_section, mut top) = (Vec::new(), Vec::new());
    let mut current = String::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = name.trim().to_owned();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim().to_owned());
        if let Some(rest) = k.strip_prefix(section).and_then(|r| r.strip_prefix('.')) {
            if rest == key {
                in_section.push(v);
            }
        } else if k == key {
            if current.is_empty() {
                top.push(v);
            } else if current == section {
                in_section.push(v);
            }
        }
    }
    (in_section, top)
}

/// The candidate one running Core process gives, if its program is Core's.
fn candidate_of(
    network: Network,
    cmd: &[String],
    host: &dyn Host,
    os: Os,
    env: &CookieEnv,
) -> Option<Candidate> {
    let (argv0, args) = cmd.split_first()?;
    if !PROGRAMS.contains(&program(argv0)) {
        return None;
    }
    let chain = flag_chain(args).unwrap_or(network.chain());
    let (section, folder, default_port) = chain_facts(chain);
    // An empty path setting is Core's default (`ArgsManager::GetPathArg`).
    let path_flag = |name: &str| flag_value(args, name).map(|v| (!v.is_empty()).then_some(v));
    let base = path_flag("datadir")
        .flatten()
        .map(PathBuf::from)
        .or_else(|| default_datadir(os, env));
    // The other process's working directory may differ from ours. Never look up
    // a relative data directory or its configuration under the wallet's cwd.
    if base.as_ref().is_some_and(|b| !is_absolute(b, os)) {
        return None;
    }
    // The conf: `-conf`, else the data folder's own `bitcoin.conf`.
    let conf_path = path_flag("conf").flatten().map(|c| {
        let c = PathBuf::from(c);
        match (&base, is_absolute(&c, os)) {
            (Some(b), false) => b.join(c),
            _ => c,
        }
    });
    let conf_path = conf_path.or_else(|| base.as_ref().map(|b| b.join("bitcoin.conf")));
    let conf = conf_path
        .filter(|p| is_absolute(p, os))
        .and_then(|p| host.read_to_string(&p));
    // In the conf the first value of a key counts (Core's `reverse_precedence`).
    let first = |key: &str| -> Option<String> {
        let (sec, top) = conf_values(conf.as_deref()?, section, key);
        sec.into_iter().next().or_else(|| {
            // A top-level rpcport applies to mainnet only (Core's rule).
            if key == "rpcport" && section != "main" {
                None
            } else {
                top.into_iter().next()
            }
        })
    };
    let conf_path_value = |key: &str| first(key).filter(|v| !v.is_empty());
    // An empty `-datadir=` still goes before the conf's.
    let datadir = match path_flag("datadir") {
        Some(_) => base?,
        None => conf_path_value("datadir").map(PathBuf::from).or(base)?,
    };
    if !is_absolute(&datadir, os) {
        return None;
    }
    let chain_dir = if folder.is_empty() {
        datadir.clone()
    } else {
        datadir.join(folder)
    };
    let cookie_file = match path_flag("rpccookiefile") {
        Some(v) => v.map(str::to_owned),
        None => conf_path_value("rpccookiefile"),
    };
    let cookie_file = match cookie_file {
        Some(c) => {
            let c = PathBuf::from(c);
            if is_absolute(&c, os) {
                c
            } else {
                chain_dir.join(c)
            }
        }
        None => chain_dir.join(".cookie"),
    };
    let port = flag_value(args, "rpcport")
        .and_then(|p| p.parse::<u16>().ok())
        .or_else(|| first("rpcport").and_then(|p| p.parse::<u16>().ok()))
        .filter(|p| *p != 0)
        .unwrap_or(default_port);
    Some(Candidate {
        cookie_file,
        port,
        data_folder: datadir,
    })
}

/// The candidates the running Core processes give (source 3): processes of the
/// app's own user whose command line can be read and whose program is
/// `bitcoind`, `bitcoin-node`, `bitcoin` or `bitcoin-qt`.
pub fn process_candidates(
    network: Network,
    host: &dyn Host,
    os: Os,
    env: &CookieEnv,
) -> Vec<Candidate> {
    host.processes()
        .iter()
        .filter(|p| p.own_user)
        .filter_map(|p| p.cmdline.as_deref())
        .filter_map(|cmd| candidate_of(network, cmd, host, os, env))
        .collect()
}

/// A candidate for a cookie file found in a data folder's chain folder.
fn for_cookie(network: Network, cookie_file: &Path) -> Candidate {
    let parent = cookie_file.parent().unwrap_or(Path::new(""));
    let folder = if parent
        .file_name()
        .is_some_and(|n| n == chain_facts(network.chain()).1)
        && !chain_facts(network.chain()).1.is_empty()
    {
        parent.parent().unwrap_or(parent)
    } else {
        parent
    };
    Candidate {
        cookie_file: cookie_file.to_path_buf(),
        port: network.default_port(),
        data_folder: folder.to_path_buf(),
    }
}

/// Every candidate, in order: the remembered cookie files that exist (source
/// 1), the session chain's default cookie under each OS default folder that
/// exists (source 2), then the processes' (source 3); the same cookie and port
/// once.
pub fn gather(
    network: Network,
    remembered: &[PathBuf],
    os: Os,
    env: &CookieEnv,
    exists: &dyn Fn(&Path) -> bool,
    host: &dyn Host,
) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    let mut add = |c: Candidate| {
        if !out
            .iter()
            .any(|o| o.cookie_file == c.cookie_file && o.port == c.port)
        {
            out.push(c);
        }
    };
    for p in remembered.iter().filter(|p| exists(p)) {
        add(for_cookie(network, p));
    }
    for p in crate::cookie::system_paths(os, env, network.chain())
        .into_iter()
        .filter(|p| exists(p))
    {
        add(for_cookie(network, &p));
    }
    for c in process_candidates(network, host, os, env) {
        add(c);
    }
    out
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

/// Whether the Connect got past check 5, so the node's chain is the session's.
fn chain_matches(state: &NodeState) -> bool {
    matches!(
        state,
        NodeState::Synced
            | NodeState::Syncing { .. }
            | NodeState::TipOld
            | NodeState::WalletsDisabled
            | NodeState::Pruned
    )
}

/// Try each candidate with today's checks; one counts only when its chain is
/// the session's and `getblockhash 0` is the session network's genesis (a
/// custom signet keeps chain "signet" with another genesis, and is dropped).
pub fn discover(
    network: Network,
    candidates: &[Candidate],
    make: &CoreFactory,
    clock: &dyn Clock,
) -> Discovery {
    let mut counted: Vec<Found> = Vec::new();
    for candidate in candidates {
        let values = NodeValues {
            port: candidate.port,
            cookie_file: candidate.cookie_file.clone(),
            connect_cookie: None,
        };
        let mut core = make(&values);
        let outcome = checks::connect(core.as_mut(), &values, network, clock);
        if !chain_matches(&outcome.state) {
            continue;
        }
        let genesis = core
            .getblockhash(vec![serde_json::json!(0)])
            .ok()
            .and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
        if genesis.as_deref() != Some(network.genesis()) {
            continue;
        }
        counted.push(Found {
            candidate: candidate.clone(),
            outcome,
        });
    }
    match counted.len() {
        0 => Discovery::None,
        1 => {
            let one = counted.remove(0);
            if one.outcome.state == NodeState::Synced {
                Discovery::One(one)
            } else {
                Discovery::Unsynced(one)
            }
        }
        _ => Discovery::Several(counted),
    }
}
