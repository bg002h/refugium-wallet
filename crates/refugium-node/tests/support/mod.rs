//! Shared helpers for refugium-node's tests (plan lane D23, D23-2, "Test
//! seams"): a fake wall clock, the checks' replies, cookie files under the
//! target's temporary directory, and a Connect that gave Synced over the fake
//! HTTP server.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod fake_http;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use refugium_node::core::{Core, Method};
use refugium_node::http;
use refugium_node::job::{JobEnd, JobKind, JobRun};
use refugium_node::node::{Clock, Network, Node, NodeState, NodeValues};
use refugium_node::reply::Reply;
use serde_json::{Value, json};

use fake_http::{Answer, FakeHttp};

/// The signet test tip's time (API spec §8.2, the tip 324,700 / 1,790,985,704).
pub const TIP_TIME: u64 = 1_790_985_704;
/// The fake clock's start: one minute after the tip.
pub const NOW: u64 = TIP_TIME + 60;

/// A wall clock the test sets by hand.
pub struct FakeClock(pub AtomicU64);

impl FakeClock {
    pub fn new() -> Self {
        FakeClock(AtomicU64::new(NOW))
    }
    pub fn advance(&self, secs: u64) {
        self.0.fetch_add(secs, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// A fresh directory under the target's temporary directory.
pub fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refugium-node")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A cookie file holding `cookie`, in its own directory.
pub fn cookie(name: &str, cookie: &str) -> PathBuf {
    let p = dir(name).join(".cookie");
    std::fs::write(&p, cookie).unwrap();
    p
}

/// `getnetworkinfo`'s result.
pub fn networkinfo(version: u64) -> Value {
    json!({ "version": version, "subversion": "/Satoshi/", "protocolversion": 70016 })
}

/// `getblockchaininfo`'s result for a synced signet node whose tip is `TIP_TIME`.
pub fn bci() -> Value {
    json!({
        "chain": "signet",
        "blocks": 324_700,
        "headers": 324_700,
        "bestblockhash": "00",
        "time": TIP_TIME,
        "mediantime": TIP_TIME - 600,
        "initialblockdownload": false,
        "pruned": false,
        "signet_challenge": "512103ad",
    })
}

/// [`bci`] with fields replaced.
pub fn bci_with(fields: Value) -> Value {
    let mut v = bci();
    for (k, x) in fields.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

/// The three answers of a Connect that passes checks 1 to 9 (Core 31.1).
pub fn push_synced(s: &FakeHttp) {
    s.push(Answer::result(networkinfo(310_100)));
    s.push(Answer::result(bci()));
    s.push(Answer::result(json!([])));
}

/// A Node over the fake server's port, its cookie file at `cookie`.
pub fn node_at(port: u16, cookie: &Path) -> Node {
    let mut n = Node::new(Network::signet(), cookie.to_path_buf());
    n.edit_port(&port.to_string());
    n
}

/// One Connect with the Node screen's values, over the HTTP client.
pub fn connect(n: &mut Node, clock: &dyn Clock) {
    let keep = PathBuf::from(n.cookie_field());
    n.connect_with(&http::factory(), clock, &move || keep.clone())
        .unwrap();
}

/// A fake server, its cookie and a Node that a Connect left Synced.
pub struct Synced {
    pub server: FakeHttp,
    pub cookie: PathBuf,
    pub node: Node,
    pub clock: FakeClock,
}

pub fn synced(name: &str) -> Synced {
    let server = FakeHttp::start();
    let cookie = cookie(name, "__cookie__:aaaa");
    let clock = FakeClock::new();
    push_synced(&server);
    let mut node = node_at(server.port(), &cookie);
    connect(&mut node, &clock);
    assert_eq!(*node.state(), NodeState::Synced, "the Connect gave Synced");
    assert_eq!(server.count(), 3);
    Synced {
        server,
        cookie,
        node,
        clock,
    }
}

/// Whether a method is called on the setup's wallet (`/wallet/<N>`).
pub fn on_wallet(m: Method) -> Option<&'static str> {
    match m {
        Method::GetNetworkInfo
        | Method::GetBlockchainInfo
        | Method::ListWallets
        | Method::ListWalletDir
        | Method::LoadWallet
        | Method::CreateWallet
        | Method::DeriveAddresses
        | Method::ValidateAddress => None,
        _ => Some("w"),
    }
}

/// What a fake job's calls gave, and how it ended.
pub struct Ran {
    pub results: Vec<Result<String, Reply>>,
    pub end: JobEnd,
    /// Requests the server received during the job.
    pub sent: usize,
}

impl Ran {
    /// The reply that ended the job, if a row ended it.
    pub fn ended(&self) -> Option<&Reply> {
        self.end.reply.as_ref()
    }
}

/// A fake job of `kind` on a Synced node: the server gets `answers`, then the
/// job makes each call of `calls` in order (a call after the job has ended
/// is still attempted: the job must not send it). The job then finishes.
pub fn job(h: &mut Synced, kind: JobKind, calls: &[Method], answers: Vec<Answer>) -> Ran {
    for a in answers {
        h.server.push(a);
    }
    let before = h.server.count();
    let ticket = h.node.begin_job(kind).unwrap();
    let mut core: Box<dyn Core + Send> = (http::factory())(ticket.values());
    let mut run = JobRun::new(&ticket, core.as_mut(), &h.clock);
    let mut results = Vec::new();
    for &m in calls {
        results.push(
            run.call(on_wallet(m), m, vec![])
                .map(|r| r.get().to_owned()),
        );
    }
    let end = run.end();
    h.node.finish_job(ticket, end.clone());
    let sent = h.server.count() - before;
    Ran { results, end, sent }
}

/// The values a job of `kind` would use (a ticket taken and given back).
pub fn values_of(n: &mut Node, kind: JobKind) -> NodeValues {
    let t = n.begin_job(kind).unwrap();
    let v = t.values().clone();
    n.finish_job(t, JobEnd::default());
    v
}

/// The Balance read's calls (UI §4.2.1 jobs table).
pub const BALANCE: [Method; 4] = [
    Method::GetBlockchainInfo,
    Method::GetWalletInfo,
    Method::ListUnspent,
    Method::GetBalances,
];
