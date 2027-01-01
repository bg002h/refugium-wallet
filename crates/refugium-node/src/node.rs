//! The node, this round (UI §4.2.1): the Node screen's fields, "Which values
//! a job uses", the node states (rows N1 to N7 and Not connected), the job
//! lock, the session tip and the signet challenge line. It has no timer of
//! any kind (ruling S1): the state changes only when a job the holder started
//! ends, and nothing runs between jobs.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::checks::{self, ConnectOutcome, PRUNED_TEXT};
use crate::cookie::Cookie;
use crate::core::{Core, CoreFactory};
use crate::job::{Busy, JobEnd, JobKind, JobLock, JobToken};
use crate::reply::{Reason, Reply};

/// The Port default: Core's signet RPC port.
pub const DEFAULT_PORT: u16 = 38332;
/// Shown under a field that differs from the latest Connect's value.
pub const NOT_USED: &str = "Not used until you press Connect.";
/// Shown under Port while it holds no port (D23-2 STOP 1, PROVISIONAL:
/// §12.3 Fee rate's form; `design/agent-reports/gui-d23-2-stops-decided.md`).
pub const PORT_REFUSAL: &str = "Port: from 1 to 65535.";

/// Whether this program offers Bitcoin's main network (Cargo feature `mainnet`).
pub const MAINNET: bool = cfg!(feature = "mainnet");

/// Which Bitcoin network. Every site that treats networks differently matches on this, without a
/// `_` arm, so that a new one cannot fall through to another one's rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Bitcoin's main network.
    Main,
    /// The default signet.
    Signet,
    /// Testnet4.
    Testnet4,
    /// Regtest: only the regtest rows construct it.
    Regtest,
}

/// The exact Bitcoin Core chain a wallet session uses for every job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Network {
    kind: Kind,
    default_port: u16,
    genesis: &'static str,
}

/// A GUI process owns one wallet network for its lifetime, including its worker threads.
static SESSION_NETWORK: std::sync::OnceLock<Network> = std::sync::OnceLock::new();

impl Default for Network {
    fn default() -> Self {
        Self::signet()
    }
}

impl Network {
    /// The network chosen when this wallet process started.
    pub fn session() -> Self {
        SESSION_NETWORK.get().copied().unwrap_or_default()
    }

    /// Set by the UI child before any wallet models or workers are created.
    pub fn bind_session(self) -> bool {
        *SESSION_NETWORK.get_or_init(|| self) == self
    }

    /// Bitcoin's main network: its RPC port and genesis block.
    pub const fn mainnet() -> Self {
        Self {
            kind: Kind::Main,
            default_port: 8332,
            genesis: "000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f",
        }
    }

    /// Testnet4's RPC defaults and BIP94 genesis block.
    pub const fn testnet4() -> Self {
        Self {
            kind: Kind::Testnet4,
            default_port: 48332,
            genesis: "00000000da84f2bafbbc53dee25a72ae507ff4914b867c565be350b0da8bf043",
        }
    }

    /// Signet.
    pub const fn signet() -> Self {
        Network {
            kind: Kind::Signet,
            default_port: DEFAULT_PORT,
            genesis: "00000008819873e925422c1ff0f99f7cc9bbb232af63a077a480a3633bee1ef6",
        }
    }

    /// Regtest (chain `regtest`, port 18443), for the regtest rows only.
    #[cfg(feature = "test-regtest")]
    pub const fn regtest() -> Self {
        Network {
            kind: Kind::Regtest,
            default_port: 18443,
            genesis: "0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206",
        }
    }

    /// The networks a window can be opened for, in the order Start lists them.
    pub fn offered(mainnet: bool) -> Vec<Network> {
        let mut v = vec![Self::signet(), Self::testnet4()];
        if mainnet {
            v.insert(0, Self::mainnet());
        }
        v
    }

    /// The network without `--network`: main where it is offered, else signet.
    pub fn startup(mainnet: bool) -> Network {
        if mainnet {
            Self::mainnet()
        } else {
            Self::signet()
        }
    }

    /// The offered network of this Core chain name.
    pub fn named(chain: &str, mainnet: bool) -> Option<Network> {
        #[cfg(feature = "test-regtest")]
        if chain == "regtest" {
            return Some(Self::regtest());
        }
        Self::offered(mainnet)
            .into_iter()
            .find(|n| n.chain() == chain)
    }

    /// Which network.
    pub const fn kind(self) -> Kind {
        self.kind
    }

    /// Network name used in window titles and buttons.
    pub const fn label(self) -> &'static str {
        match self.kind {
            Kind::Main => "Mainnet",
            Kind::Signet => "Signet",
            Kind::Testnet4 => "Testnet4",
            Kind::Regtest => "Regtest",
        }
    }

    /// Network name inside a sentence.
    pub const fn text_name(self) -> &'static str {
        match self.kind {
            Kind::Main => "mainnet",
            Kind::Signet => "signet",
            Kind::Testnet4 => "testnet4",
            Kind::Regtest => "regtest",
        }
    }

    /// Bitcoin Core's chain name (check 5), also the name in saved data.
    pub const fn chain(self) -> &'static str {
        match self.kind {
            Kind::Main => "main",
            Kind::Signet => "signet",
            Kind::Testnet4 => "testnet4",
            Kind::Regtest => "regtest",
        }
    }

    /// The Port field's default.
    pub fn default_port(self) -> u16 {
        self.default_port
    }

    /// The genesis block's hash (`getblockhash 0`): a scan that starts there
    /// covers the whole chain (UI §12.1 "The scan's end from earlier
    /// sessions", erratum D24-E6).
    pub fn genesis(self) -> &'static str {
        self.genesis
    }

    /// A block that only this network has: its height and hash. Every signet has the same genesis
    /// block (BIP 325), so signet is told apart by the public signet's block 1.
    pub(crate) fn known_block(self) -> (u64, &'static str) {
        match self.kind() {
            Kind::Signet => (
                1,
                "00000086d6b2636cb2a392d45edc4ec544a10024d30141c9adf4bfd9de533b53",
            ),
            Kind::Main | Kind::Testnet4 | Kind::Regtest => (0, self.genesis),
        }
    }
}

/// A chain name, or an mr network name, as a sentence shows it: `main` is `mainnet`, every other
/// name is itself.
pub fn chain_text(chain: &str) -> &str {
    if chain == "main" { "mainnet" } else { chain }
}

/// This computer's wall clock, in seconds since 1970 (check 7, row R14).
pub trait Clock: Send + Sync {
    /// Now.
    fn now(&self) -> u64;
}

/// The system's wall clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
}

/// The port and cookie-file path a job uses, and, for every job but a
/// Connect, the cookie the latest Connect read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeValues {
    /// The port at 127.0.0.1.
    pub port: u16,
    /// The cookie file.
    pub cookie_file: PathBuf,
    /// `None` for a Connect (it reads the cookie at check 1); the latest
    /// Connect's cookie for every other job (rows R12 and R13).
    pub connect_cookie: Option<Cookie>,
}

/// A tip a job read: `getblockchaininfo`'s `blocks` and `mediantime`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tip {
    /// The height.
    pub blocks: u64,
    /// The median time.
    pub mediantime: u64,
}

/// The node state (UI §4.2.1 "Node states").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeState {
    /// Before the first Connect has ended.
    NotConnected,
    /// Checks 1 to 9 passed.
    Synced,
    /// Checks 1, 2, 2a, 3, or rows R1 to R4, R12, R13.
    NotReachable(Reason),
    /// Check 4.
    TooOld {
        /// `getnetworkinfo`'s `version`.
        version: u64,
        /// Required Core version for the selected network.
        minimum: u64,
    },
    /// Check 5.
    WrongNetwork {
        /// `getblockchaininfo`'s `chain`.
        chain: String,
        /// Network the caller selected before connecting.
        expected: Network,
    },
    /// Check 6.
    Syncing {
        /// `blocks`.
        blocks: u64,
        /// `headers`.
        headers: u64,
    },
    /// Check 7.
    TipOld,
    /// Check 9.
    Pruned,
    /// Any other failure of a call in checks 2a to 9.
    NodeError {
        /// The port the Connect used.
        port: u16,
        /// The HTTP status, or the RPC error's code and message.
        detail: String,
    },
}

impl NodeState {
    /// The state's name (the status bar shows it).
    pub fn name(&self) -> &'static str {
        match self {
            NodeState::NotConnected => "Not connected",
            NodeState::Synced => "Synced",
            NodeState::NotReachable(_) => "Node not reachable",
            NodeState::TooOld { .. } => "Node too old",
            NodeState::WrongNetwork { .. } => "Wrong network",
            NodeState::Syncing { .. } => "Syncing",
            NodeState::TipOld => "Tip old",
            NodeState::Pruned => "Pruned",
            NodeState::NodeError { .. } => "Node error",
        }
    }

    /// The state's text; none for Synced and Not connected.
    pub fn text(&self) -> Option<String> {
        match self {
            NodeState::NotConnected | NodeState::Synced => None,
            NodeState::NotReachable(r) => Some(r.text()),
            NodeState::TooOld { version, minimum } => Some(format!(
                "Your node is Core {}.{}. Refugium Wallet needs Core {}.0 or newer.",
                version / 10_000,
                (version / 100) % 100, minimum / 10_000
            )),
            NodeState::WrongNetwork { chain, expected } => Some(checks::wrong_network_text(chain, *expected, "Retry")),
            NodeState::Syncing { blocks, headers } => Some(checks::syncing_text(*blocks, *headers, "Retry")),
            NodeState::TipOld => Some(
                "Your node's newest block is more than 2 hours old. Check its connection to peers, \
                 then press Retry."
                    .to_owned(),
            ),
            NodeState::Pruned => Some(PRUNED_TEXT.to_owned()),
            NodeState::NodeError { port, detail } => Some(format!(
                "The node at 127.0.0.1:{port} answered with an error: {detail}."
            )),
        }
    }

    /// Every state but Synced shows "Retry" (the states a Connect gives).
    pub fn shows_retry(&self) -> bool {
        !matches!(self, NodeState::Synced | NodeState::NotConnected)
    }
}

/// Why a job could not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A job runs: its line.
    Busy {
        /// The running job.
        running: JobKind,
        /// Its line, verbatim.
        line: &'static str,
    },
    /// A job other than a Connect runs only while the node is Synced.
    NotSynced,
    /// The Port field holds no port (D23-2 STOP 1: [`PORT_REFUSAL`]).
    PortInvalid,
}

impl From<Busy> for Refusal {
    fn from(b: Busy) -> Self {
        Refusal::Busy {
            running: b.running,
            line: b.line,
        }
    }
}

/// A started job: its kind, the values it uses and the lock it holds.
#[derive(Debug)]
pub struct Ticket {
    token: JobToken,
    values: NodeValues,
    network: Network,
    start_up: bool,
    /// The starting button's name when it is not the job kind's own (SP-7).
    button: Option<&'static str>,
}

impl Ticket {
    /// The job.
    pub fn kind(&self) -> JobKind {
        self.token.kind()
    }

    /// The name of the button that started the job, for row R14's text: the one the job was
    /// started as, else its kind's own.
    pub fn button(&self) -> Option<&'static str> {
        self.button.or_else(|| self.kind().button())
    }

    /// The values it uses.
    pub fn values(&self) -> &NodeValues {
        &self.values
    }

    /// The network its checks hold the node to.
    pub fn network(&self) -> Network {
        self.network
    }
}

/// The first-run line (UI §4.2.1 "The first-run line", PROVISIONAL P-5).
pub const FIRST_RUN_LINE: &str = "Refugium Wallet needs your Bitcoin Core node, running on signet on this computer. It did not find the node's cookie file where Bitcoin Core keeps it by default.";
/// The first-run line on Bitcoin's main network.
pub const FIRST_RUN_MAIN_LINE: &str = "Refugium Wallet needs your Bitcoin Core node, running on this computer. It did not find the node's cookie file where Bitcoin Core keeps it by default.";

/// What the shell does after a Connect ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AfterConnect {
    /// The start-up try did not give Synced: the Node screen opens (rows N3
    /// to N5).
    pub open_node_screen: bool,
    /// The Connect gave Synced: the remembered list is written (every
    /// Synced, the list moved or not; D24-E17).
    pub save_remembered: bool,
}

/// The latest Connect's values and what it read.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Latest {
    port: u16,
    cookie_file: PathBuf,
    cookie: Option<Cookie>,
    version: Option<u64>,
    challenge: Option<String>,
    tip: Option<Tip>,
}

/// The node of this session: one in-memory Signet profile, nothing stored.
#[derive(Clone, Debug)]
pub struct Node {
    network: Network,
    port_text: String,
    cookie_text: String,
    cookie_edited: bool,
    /// Moves each time Port or Cookie file is edited, and at each Connect but the start-up one.
    choices: u64,
    state: NodeState,
    latest: Option<Latest>,
    session_tip: Option<Tip>,
    /// Most recent validated observation, including a read-only balance refresh.
    display_tip: Option<Tip>,
    lock: JobLock,
    results_epoch: u64,
    /// The remembered cookie files, most recent first (D24-E17).
    remembered: Vec<PathBuf>,
    /// Whether a cookie file was remembered when Refugium started.
    remembered_at_start: bool,
    /// The first-run line shows (until the next Connect starts).
    first_run: bool,
    /// The node is Synced from the start-up try, which R2 has not yet searched past.
    start_up_synced: bool,
}

impl Node {
    /// A node no Connect has reached yet, the Cookie file field showing
    /// `default_cookie`.
    pub fn new(network: Network, default_cookie: PathBuf) -> Self {
        Node {
            network,
            port_text: network.default_port().to_string(),
            cookie_text: default_cookie.display().to_string(),
            cookie_edited: false,
            choices: 0,
            state: NodeState::NotConnected,
            latest: None,
            session_tip: None,
            display_tip: None,
            lock: JobLock::default(),
            results_epoch: 0,
            remembered: Vec::new(),
            remembered_at_start: false,
            first_run: false,
            start_up_synced: false,
        }
    }

    /// The network this node's session uses.
    pub fn network(&self) -> Network {
        self.network
    }

    /// Once, at start, before the start-up try: the remembered cookie files,
    /// most recent first. The Cookie file field, when the holder has not
    /// edited it, shows the default `resolve` gives with them.
    pub fn load_remembered(&mut self, paths: Vec<PathBuf>, resolve: &dyn Fn() -> PathBuf) {
        self.remembered_at_start = !paths.is_empty();
        self.remembered = paths;
        if !self.cookie_edited {
            self.cookie_text = resolve().display().to_string();
        }
    }

    /// The remembered cookie files, most recent first.
    pub fn remembered(&self) -> &[PathBuf] {
        &self.remembered
    }

    /// The list's rows: every remembered path other than the field's text
    /// (compared as paths, as [`Self::cookie_note`] compares).
    pub fn remembered_rows(&self) -> Vec<PathBuf> {
        let field = PathBuf::from(&self.cookie_text);
        self.remembered
            .iter()
            .filter(|p| **p != field)
            .cloned()
            .collect()
    }

    /// "Use this file": the path put in Cookie file as an edit.
    pub fn use_cookie_path(&mut self, path: &Path) {
        self.edit_cookie_file(&path.display().to_string());
    }

    /// "Forget": the path removed from the list; whether it was there.
    pub fn forget_cookie_path(&mut self, path: &Path) -> bool {
        crate::remembered::forget(&mut self.remembered, path)
    }

    /// Whether the node is Synced from the start-up try (a later Connect, typed or adopted from
    /// R2's search, ends this): R2 still searches for other nodes then (spec 5.1 R2).
    pub fn connected_by_start_up(&self) -> bool {
        self.start_up_synced
    }

    /// The first-run line, while it shows: no cookie file was remembered at
    /// start and the start-up try gave Node not reachable with reason U1;
    /// it goes when the next Connect starts.
    pub fn first_run_line(&self) -> Option<&'static str> {
        self.first_run.then_some(match self.network.kind() {
            Kind::Main => FIRST_RUN_MAIN_LINE,
            Kind::Testnet4 => "Start Bitcoin Core on Testnet4 on this computer, then enter its RPC port and cookie file.",
            Kind::Signet | Kind::Regtest => FIRST_RUN_LINE,
        })
    }

    /// Moves each time the node's side clears Restore's steps 5 and 6
    /// results (UI §12.1 table "Step 6's run state"): a Connect starts (row
    /// E25), or a job other than a Connect ends by a reply of row R1 to R4,
    /// R12 or R13 (row E18). A result taken at one value is shown only while
    /// the node still gives that value.
    pub fn results_epoch(&self) -> u64 {
        self.results_epoch
    }

    /// The node state.
    pub fn state(&self) -> &NodeState {
        &self.state
    }

    /// The Port field's text.
    pub fn port_field(&self) -> &str {
        &self.port_text
    }

    /// The Cookie file field's text.
    pub fn cookie_field(&self) -> &str {
        &self.cookie_text
    }

    /// The holder edited Port. Nothing else changes until a Connect runs.
    pub fn edit_port(&mut self, text: &str) {
        self.port_text = text.to_owned();
        self.choices += 1;
    }

    /// The holder edited Cookie file: from now on no Connect re-resolves it.
    pub fn edit_cookie_file(&mut self, text: &str) {
        self.cookie_text = text.to_owned();
        self.cookie_edited = true;
        self.choices += 1;
    }

    /// The Port field's port, when it holds one: the text, spaces removed at
    /// both ends, is digits only and from 1 to 65535 (D23-2 STOP 1, as §12.3's
    /// Fee rate: leading zeros are read, no sign or other character is).
    pub fn port(&self) -> Option<u16> {
        let t = self.port_text.trim();
        if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        t.parse::<u16>().ok().filter(|p| *p != 0)
    }

    /// [`PORT_REFUSAL`] under Port while it holds no port.
    pub fn port_refusal(&self) -> Option<&'static str> {
        self.port().is_none().then_some(PORT_REFUSAL)
    }

    /// Whether Connect can run now (no job runs and Port holds a port).
    pub fn can_connect(&self) -> bool {
        self.lock.running().is_none() && self.port().is_some()
    }

    fn differs_note(&self, differs: impl Fn(&Latest) -> bool) -> Option<&'static str> {
        match (&self.state, &self.latest) {
            (NodeState::Synced, Some(l)) if differs(l) => Some(NOT_USED),
            _ => None,
        }
    }

    /// "Not used until you press Connect." under Port, while Synced and Port
    /// differs from the latest Connect's.
    pub fn port_note(&self) -> Option<&'static str> {
        let port = self.port();
        self.differs_note(|l| port != Some(l.port))
    }

    /// The same under Cookie file.
    pub fn cookie_note(&self) -> Option<&'static str> {
        let text = PathBuf::from(&self.cookie_text);
        self.differs_note(|l| text != l.cookie_file)
    }

    /// The signet challenge line of the latest Connect, once it passed check 5.
    pub fn challenge_line(&self) -> Option<&str> {
        self.latest.as_ref()?.challenge.as_deref()
    }

    /// The Connected line (UI §4.2.1 "Connected", D24-E16; PROVISIONAL P-2),
    /// while Synced: the latest Connect's version, as check 4's text writes
    /// it, and its tip height with thousands separators.
    pub fn connected_line(&self) -> Option<String> {
        if self.state != NodeState::Synced {
            return None;
        }
        let latest = self.latest.as_ref()?;
        let version = latest.version?;
        let blocks = latest.tip?.blocks;
        Some(format!(
            "Connected to Bitcoin Core {}.{} on {}, synced to block {}.",
            version / 10_000,
            (version / 100) % 100,
            self.network.text_name(),
            group_thousands(blocks)
        ))
    }

    /// The node mark's second line (architect Q20; board "Block [HEIGHT]"): "Block <height>"
    /// with thousands separators, the tip the latest Connect read (while Synced, the newest tip a
    /// job read). None while no Connect has read a tip.
    pub fn block_line(&self) -> Option<String> {
        let latest = self.latest.as_ref()?;
        let tip = if self.state == NodeState::Synced {
            self.display_tip.or(latest.tip)?
        } else {
            latest.tip?
        };
        Some(format!("Block {}", group_thousands(tip.blocks)))
    }

    /// The latest Connect's `getnetworkinfo` `version`.
    pub fn version(&self) -> Option<u64> {
        self.latest.as_ref()?.version
    }

    /// The port and cookie-file path the latest Connect used (UI §12.1
    /// "The session facts": "scanned" holds only under the same two; rescan
    /// ruling 2026-10-21, STOP 2).
    pub fn connected_to(&self) -> Option<(u16, &Path)> {
        self.latest
            .as_ref()
            .map(|l| (l.port, l.cookie_file.as_path()))
    }

    /// The cookie the latest Connect read.
    pub fn latest_cookie(&self) -> Option<&Cookie> {
        self.latest.as_ref()?.cookie.as_ref()
    }

    /// The session tip: the latest tip a job read.
    pub fn session_tip(&self) -> Option<Tip> {
        self.session_tip
    }

    /// The job that runs.
    pub fn running(&self) -> Option<JobKind> {
        self.lock.running()
    }

    /// The running job's line, as the jobs table has it.
    pub fn job_line(&self) -> Option<&'static str> {
        self.lock.running().map(JobKind::line)
    }

    fn begin(&mut self, resolve: &dyn Fn() -> PathBuf, start_up: bool) -> Result<Ticket, Refusal> {
        if let Some(running) = self.lock.running() {
            return Err(Refusal::Busy {
                running,
                line: running.line(),
            });
        }
        let port = self.port().ok_or(Refusal::PortInvalid)?;
        // Until the holder edits the field, every Connect resolves the
        // default again when it starts, and the field shows that path.
        if !self.cookie_edited {
            self.cookie_text = resolve().display().to_string();
        }
        let token = self.lock.take(JobKind::Connect)?;
        // The first-run line goes when the next Connect starts.
        self.first_run = false;
        // Row E25: a Connect clears steps 5 and 6's results.
        self.results_epoch += 1;
        Ok(Ticket {
            token,
            values: NodeValues {
                port,
                cookie_file: PathBuf::from(&self.cookie_text),
                connect_cookie: None,
            },
            network: self.network,
            start_up,
            button: None,
        })
    }

    /// The Node screen's Connect, or a node state's Retry (row N7): a Connect
    /// with the Node screen's values as they are now.
    pub fn begin_connect(&mut self, resolve: &dyn Fn() -> PathBuf) -> Result<Ticket, Refusal> {
        let ticket = self.begin(resolve, false)?;
        self.choices += 1;
        Ok(ticket)
    }

    /// The count of the node's choices so far: a search that ends compares it with the count at
    /// its start, so a node typed or connected meanwhile stays.
    pub fn choices(&self) -> u64 {
        self.choices
    }

    /// The start-up try (row N1): one Connect with the defaults.
    pub fn begin_start_up(&mut self, resolve: &dyn Fn() -> PathBuf) -> Result<Ticket, Refusal> {
        self.begin(resolve, true)
    }

    /// A Connect ended (rows N2 to N5).
    pub fn finish_connect(&mut self, ticket: Ticket, out: ConnectOutcome) -> AfterConnect {
        let synced = out.state == NodeState::Synced;
        if synced {
            self.session_tip = out.tip;
            self.display_tip = out.tip;
            // Its path moves to the top of the list (D24-E17).
            crate::remembered::remember(&mut self.remembered, &ticket.values.cookie_file);
        }
        self.first_run = ticket.start_up
            && !self.remembered_at_start
            && matches!(out.state, NodeState::NotReachable(Reason::U1 { .. }));
        self.latest = Some(Latest {
            port: ticket.values.port,
            cookie_file: ticket.values.cookie_file.clone(),
            cookie: out.cookie,
            version: out.version,
            challenge: out.challenge,
            tip: out.tip,
        });
        self.state = out.state;
        self.start_up_synced = ticket.start_up && synced;
        let start_up = ticket.start_up;
        self.lock.release(ticket.token);
        AfterConnect {
            open_node_screen: start_up && !synced,
            save_remembered: synced,
        }
    }

    /// Start a job other than a Connect: it uses the latest Connect's port,
    /// cookie-file path and cookie ("Which values a job uses").
    pub fn begin_job(&mut self, kind: JobKind) -> Result<Ticket, Refusal> {
        if let Some(running) = self.lock.running() {
            return Err(Refusal::Busy {
                running,
                line: running.line(),
            });
        }
        let (NodeState::Synced, Some(latest)) = (&self.state, &self.latest) else {
            return Err(Refusal::NotSynced);
        };
        let values = NodeValues {
            port: latest.port,
            cookie_file: latest.cookie_file.clone(),
            connect_cookie: latest.cookie.clone(),
        };
        let token = self.lock.take(kind)?;
        Ok(Ticket {
            token,
            values,
            network: self.network,
            start_up: false,
            button: None,
        })
    }

    /// [`Self::begin_job`] for a job whose starting button is named `button` (row R14's text names
    /// the button that started the job, SP-7).
    pub fn begin_job_as(&mut self, kind: JobKind, button: &'static str) -> Result<Ticket, Refusal> {
        let mut ticket = self.begin_job(kind)?;
        ticket.button = Some(button);
        Ok(ticket)
    }

    /// Stop the Mint that runs, if one does: its wallet was left. The node is free at once and
    /// nothing of that job counts when its last call returns. Returns whether one ran.
    pub fn stop_mint(&mut self) -> bool {
        let runs = self.lock.running() == Some(JobKind::Mint);
        if runs {
            self.lock.stop();
        }
        runs
    }

    /// A job other than a Connect ended. A reply of row R1 to R4, R12 or R13
    /// makes the state Node not reachable (row N6); no other reply changes it.
    /// The end of a stopped job changes nothing.
    pub fn finish_job(&mut self, ticket: Ticket, end: JobEnd) {
        if !self.lock.holds(&ticket.token) {
            return;
        }
        if let Some(Reply::NotReachable { reason }) = end.reply {
            self.state = NodeState::NotReachable(reason);
            // Row E18: steps 5 and 6's results are cleared.
            self.results_epoch += 1;
        }
        if let Some(tip) = end.tip {
            self.display_tip = Some(tip);
            if ticket.kind().sets_session_tip() {
                self.session_tip = Some(tip);
            }
        }
        self.lock.release(ticket.token);
    }

    /// A started job that never ran (its thread could not start): the lock is
    /// given back and nothing else changes.
    pub fn abandon(&mut self, ticket: Ticket) {
        if self.lock.holds(&ticket.token) {
            self.lock.release(ticket.token);
        }
    }

    /// R2's discovery gave this candidate and its Connect: the fields show
    /// them and the Connect ends as if the holder had pressed Connect.
    pub fn adopt_discovered(
        &mut self,
        candidate: &crate::discover::Candidate,
        out: ConnectOutcome,
    ) -> Result<AfterConnect, Refusal> {
        self.edit_port(&candidate.port.to_string());
        self.edit_cookie_file(&candidate.cookie_file.display().to_string());
        let path = candidate.cookie_file.clone();
        let ticket = self.begin_connect(&move || path.clone())?;
        Ok(self.finish_connect(ticket, out))
    }

    /// One whole Connect, on the calling thread (`make` gives its Core).
    pub fn connect_with(
        &mut self,
        make: &CoreFactory,
        clock: &dyn Clock,
        resolve: &dyn Fn() -> PathBuf,
    ) -> Result<AfterConnect, Refusal> {
        let ticket = self.begin_connect(resolve)?;
        let mut core: Box<dyn Core + Send> = make(ticket.values());
        let out = checks::connect(core.as_mut(), ticket.values(), self.network, clock);
        Ok(self.finish_connect(ticket, out))
    }
}

/// `327410` becomes `327,410`.
fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
