//! Plan lane D23, D23-5, `regtest_restore.rs` (PMD-1): Restore steps 5 and 6
//! on a real Bitcoin Core, on regtest, with the real `api::verify` and
//! `api::export` on `Network::Regtest`. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>`, which sets `RW_BITCOIN_BIN`,
//! `RW_REQUIRE_BITCOIND=1` and `RW_CORE_VERSION`. Each node has its own
//! datadir and free ports (FOLLOWUPS gui-plan-d23-r2 build M-1). The rows
//! whose outcome depends on a race hold the window open with a Core wrapper
//! that acts between the run's calls, with a bounded number of attempts
//! (FOLLOWUPS gui-plan-d23-r1 tests M-8).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod watch_support;

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Method, Value};
use refugium_node::http;
use refugium_node::node::{Network, Node, NodeState, NodeValues, SystemClock};
use refugium_node::reply::Reason;
use refugium_view::restore::{RealApi, RestoreModel, Step5State, Step6State};
use serde_json::Map;
use watch_support::{CARD, N, PLATE0, PLATE1, SC0, SC1, model};

// ---- a regtest node of its own ---------------------------------------------------

struct Regtest {
    bin: PathBuf,
    datadir: PathBuf,
    rpc_port: u16,
    p2p_port: u16,
    child: Mutex<Option<Child>>,
}

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

/// `RW_BITCOIN_BIN`, or `None` to skip; with `RW_REQUIRE_BITCOIND=1` a
/// missing Core fails the row instead.
fn core_bin() -> Option<PathBuf> {
    let required = std::env::var("RW_REQUIRE_BITCOIND").is_ok_and(|v| v == "1");
    match std::env::var_os("RW_BITCOIN_BIN") {
        Some(d) if Path::new(&d).join("bitcoind").exists() => Some(PathBuf::from(d)),
        _ => {
            assert!(
                !required,
                "RW_REQUIRE_BITCOIND=1 and no bitcoind in RW_BITCOIN_BIN"
            );
            eprintln!("skipped: no RW_BITCOIN_BIN");
            None
        }
    }
}

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refugium-view")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

impl Regtest {
    fn start(name: &str) -> Option<Arc<Regtest>> {
        let bin = core_bin()?;
        let r = Arc::new(Regtest {
            bin,
            datadir: dir(&format!("regtest-{name}")),
            rpc_port: free_port(),
            p2p_port: free_port(),
            child: Mutex::new(None),
        });
        r.launch();
        // One block at this computer's time: initial block download ends.
        r.mine(1);
        Some(r)
    }

    fn launch(&self) {
        let child = Command::new(self.bin.join("bitcoind"))
            .arg("-regtest")
            .arg(format!("-datadir={}", self.datadir.display()))
            .arg(format!("-rpcport={}", self.rpc_port))
            .arg(format!("-port={}", self.p2p_port))
            .args(["-server", "-listen=0", "-txindex=0", "-fallbackfee=0.0001"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        *self.child.lock().unwrap() = Some(child);
        self.cli(&["-rpcwait", "-rpcwaittimeout=60", "getblockcount"]);
    }

    fn cookie(&self) -> PathBuf {
        self.datadir.join("regtest").join(".cookie")
    }

    fn try_cli(&self, args: &[&str]) -> Result<String, String> {
        let o = Command::new(self.bin.join("bitcoin-cli"))
            .arg("-regtest")
            .arg(format!("-datadir={}", self.datadir.display()))
            .arg(format!("-rpcport={}", self.rpc_port))
            .args(args)
            .output()
            .unwrap();
        if o.status.success() {
            Ok(String::from_utf8(o.stdout).unwrap().trim().to_owned())
        } else {
            Err(String::from_utf8_lossy(&o.stderr).trim().to_owned())
        }
    }

    fn cli(&self, args: &[&str]) -> String {
        self.try_cli(args)
            .unwrap_or_else(|e| panic!("bitcoin-cli {args:?}: {e}"))
    }

    fn mine(&self, n: u32) {
        let mut left = n;
        while left > 0 {
            let k = left.min(1000);
            self.cli(&[
                "generatetoaddress",
                &k.to_string(),
                "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080",
            ]);
            left -= k;
        }
    }

    /// `stop`, then wait until the process has exited and the cookie is gone.
    fn stop(&self) {
        let _ = self.try_cli(&["stop"]);
        if let Some(mut c) = self.child.lock().unwrap().take() {
            c.wait().unwrap();
        }
        let until = Instant::now() + Duration::from_secs(30);
        while self.cookie().exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Whether wallet `w` reports a scan in progress.
    fn scanning(&self, w: &str) -> bool {
        self.try_cli(&[&format!("-rpcwallet={w}"), "getwalletinfo"])
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .is_some_and(|v| v["scanning"].is_object())
    }

    fn descs(&self, w: &str) -> Vec<String> {
        let v: Value =
            serde_json::from_str(&self.cli(&[&format!("-rpcwallet={w}"), "listdescriptors"]))
                .unwrap();
        v["descriptors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["desc"].as_str().unwrap().to_owned())
            .collect()
    }
}

impl Drop for Regtest {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.lock().unwrap().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

// ---- a Core wrapper: records, and acts between the run's calls -------------------

type Hook = Arc<dyn Fn(Method) + Send + Sync>;
/// Every call a session's jobs made, with its parameters.
type Log = Arc<Mutex<Vec<(Method, Vec<Value>)>>>;

struct Wrap {
    inner: Box<dyn Core + Send>,
    log: Log,
    before: Option<Hook>,
    after: Option<Hook>,
}

impl Wrap {
    fn around(
        &mut self,
        method: Method,
        f: impl FnOnce(&mut Box<dyn Core + Send>) -> CallResult,
    ) -> CallResult {
        if let Some(h) = &self.before {
            h(method);
        }
        let r = f(&mut self.inner);
        if let Some(h) = &self.after {
            h(method);
        }
        r
    }
}

impl Core for Wrap {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        self.inner.read_cookie()
    }
    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        self.log.lock().unwrap().push((method, params.clone()));
        self.around(method, |c| c.call(wallet, method, params))
    }
    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult {
        self.log
            .lock()
            .unwrap()
            .push((method, vec![Value::Object(params.clone())]));
        self.around(method, |c| c.call_named(wallet, method, params))
    }
    fn check_cookie(&mut self) -> Result<(), Failure> {
        self.inner.check_cookie()
    }
}

/// A session on `r`: its node (a Connect run), its model and the Core factory
/// every job uses.
struct Session {
    node: Node,
    m: RestoreModel,
    log: Log,
    before: Arc<Mutex<Option<Hook>>>,
    after: Arc<Mutex<Option<Hook>>>,
}

impl Session {
    fn new(r: &Regtest) -> Session {
        let mut node = Node::new(Network::regtest(), r.cookie());
        node.edit_port(&r.rpc_port.to_string());
        node.edit_cookie_file(r.cookie().to_str().unwrap());
        let mut s = Session {
            node,
            m: model(
                CARD,
                &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
                &[SC0, SC1],
            ),
            log: Arc::default(),
            before: Arc::default(),
            after: Arc::default(),
        };
        s.connect();
        s
    }

    fn core(&self, v: &NodeValues) -> Box<dyn Core + Send> {
        Box::new(Wrap {
            inner: (http::factory())(v),
            log: self.log.clone(),
            before: self.before.lock().unwrap().clone(),
            after: self.after.lock().unwrap().clone(),
        })
    }

    fn connect(&mut self) {
        let f = http::factory();
        self.node
            .connect_with(&f, &SystemClock, &|| PathBuf::new())
            .unwrap();
        assert_eq!(
            self.node.state(),
            &NodeState::Synced,
            "{:?}",
            self.node.state().text()
        );
    }

    fn check(&mut self) {
        let call = self.m.begin_check(&mut self.node).unwrap();
        let mut core = self.core(call.values());
        let done = std::thread::scope(|s| {
            std::thread::Builder::new()
                .stack_size(mr_codec::par::STACK_BYTES)
                .spawn_scoped(s, || {
                    refugium_view::restore::run_check(call, core.as_mut(), &SystemClock, &RealApi)
                })
                .unwrap()
                .join()
                .unwrap()
        });
        self.m.finish_check(&mut self.node, done);
        assert_eq!(
            self.m.step5(&self.node).state,
            Step5State::Checked,
            "{:?}",
            self.m.step5(&self.node).panels
        );
    }

    fn run(
        &mut self,
        begin: fn(
            &mut RestoreModel,
            &mut Node,
        ) -> Result<refugium_view::restore::RunCall, refugium_view::create::Gate>,
    ) {
        let call = begin(&mut self.m, &mut self.node).unwrap();
        let mut core = self.core(call.values());
        let mut progress = Vec::new();
        let done = refugium_view::restore::run_watch(call, core.as_mut(), &SystemClock, &mut |p| {
            progress.push(p)
        });
        for p in progress {
            self.m.run_progress(p, Duration::ZERO);
        }
        self.m.finish_run(&mut self.node, done);
    }

    fn watch(&mut self) {
        self.run(|m, n| m.begin_watch(n));
    }

    fn state(&self) -> Step6State {
        self.m.step6(&self.node, Duration::ZERO).state
    }

    fn methods(&self) -> Vec<Method> {
        self.log.lock().unwrap().iter().map(|(m, _)| *m).collect()
    }

    /// Watch: through the wallet-file screen (row E7) when it shows.
    fn watch_through(&mut self) {
        self.watch();
        if self.state() == Step6State::WalletFile {
            self.run(|m, n| m.begin_create_the_wallet(n));
        }
    }
}

fn expected_version() -> u64 {
    std::env::var("RW_CORE_VERSION").unwrap().parse().unwrap()
}

/// A first session that creates N and reaches Watching by an import.
fn first_session(r: &Regtest) -> Session {
    let mut s = Session::new(r);
    assert_eq!(
        s.node.version(),
        Some(expected_version()),
        "RW_CORE_VERSION"
    );
    s.check();
    s.watch_through();
    assert_eq!(
        s.state(),
        Step6State::Watching,
        "{:?}",
        s.m.step6(&s.node, Duration::ZERO).lines
    );
    s
}

// ---- the rows ----------------------------------------------------------------------

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_fresh_watching() {
    let Some(r) = Regtest::start("fresh") else {
        return;
    };
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    assert_eq!(
        s.state(),
        Step6State::WalletFile,
        "a fresh node: the wallet-file screen"
    );
    s.run(|m, n| m.begin_create_the_wallet(n));
    assert_eq!(
        s.state(),
        Step6State::Watching,
        "{:?}",
        s.m.step6(&s.node, Duration::ZERO).lines
    );
    let methods = s.methods();
    assert!(methods.contains(&Method::CreateWallet));
    assert!(methods.contains(&Method::ImportDescriptors));
    let kept = s.m.kept(&s.node).unwrap();
    let held = r.descs(N);
    for d in &kept.descriptors {
        assert!(
            held.contains(&d.descriptor),
            "listdescriptors lacks {}",
            d.descriptor
        );
    }
    assert!(s.m.scanned(&s.node));
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_second_session_rescans() {
    let Some(r) = Regtest::start("second") else {
        return;
    };
    let _first = first_session(&r);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    assert_eq!(s.state(), Step6State::Watching);
    let log = s.log.lock().unwrap().clone();
    assert!(
        !log.iter().any(|(m, _)| *m == Method::ImportDescriptors),
        "nothing missing: {log:?}"
    );
    let rescans: Vec<_> = log
        .iter()
        .filter(|(m, _)| *m == Method::RescanBlockchain)
        .collect();
    assert!(!rescans.is_empty(), "item 5a rescans by itself");
    assert_eq!(rescans[0].1, Vec::<Value>::new(), "no arguments");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restore_loading_and_loaded() {
    let Some(r) = Regtest::start("loading") else {
        return;
    };
    drop(first_session(&r));
    // An unloaded N: loadwallet.
    r.cli(&["unloadwallet", N]);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    assert!(s.methods().contains(&Method::LoadWallet));
    assert_eq!(s.state(), Step6State::Watching);

    // A second loadwallet while the first runs: -4 "Wallet already loading."
    // (row R8: Core refused). The first is started by the test just before
    // the run's own loadwallet; at most 5 attempts, each a new session.
    for attempt in 0..5u64 {
        r.cli(&["unloadwallet", N]);
        let mut t = Session::new(&r);
        t.check();
        let bg: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
        let (bg2, r2) = (bg.clone(), r.clone());
        *t.before.lock().unwrap() = Some(Arc::new(move |m| {
            if m == Method::LoadWallet {
                let r3 = r2.clone();
                *bg2.lock().unwrap() = Some(std::thread::spawn(move || {
                    let _ = r3.try_cli(&["loadwallet", N]);
                }));
                std::thread::sleep(Duration::from_millis(50 + 50 * attempt));
            }
        }));
        t.watch();
        *t.before.lock().unwrap() = None;
        if let Some(h) = bg.lock().unwrap().take() {
            h.join().unwrap();
        }
        let s6 = t.m.step6(&t.node, Duration::ZERO);
        if s6.state != Step6State::CoreRefused {
            eprintln!("attempt {attempt}: {:?} {:?}", s6.state, s6.lines);
            continue;
        }
        assert_eq!(
            s6.lines,
            ["Bitcoin Core refused loadwallet: Wallet already loading."]
        );
        // After the first ends: -35 (row R6). The test loads N again just
        // before Retry's own loadwallet (N was not listed at its item 2):
        // the run goes on at item 4.
        r.cli(&["unloadwallet", N]);
        t.log.lock().unwrap().clear();
        let r4 = r.clone();
        *t.before.lock().unwrap() = Some(Arc::new(move |m| {
            if m == Method::LoadWallet {
                r4.cli(&["loadwallet", N]);
            }
        }));
        t.run(|m, n| m.begin_again(n));
        *t.before.lock().unwrap() = None;
        let methods = t.methods();
        let at = methods
            .iter()
            .position(|m| *m == Method::LoadWallet)
            .unwrap();
        assert_eq!(
            methods[at + 1],
            Method::GetWalletInfo,
            "-35: item 4 next: {methods:?}"
        );
        assert_eq!(t.state(), Step6State::Watching);
        return;
    }
    panic!("no attempt met the first loadwallet in progress");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_scanning_ends_run() {
    let Some(r) = Regtest::start("scanning") else {
        return;
    };
    drop(first_session(&r));
    // A chain long enough that a rescan of N lasts past the run's item 5;
    // at most 4 attempts, each with twice the blocks.
    let mut blocks = 2_000;
    for attempt in 0..4 {
        r.mine(blocks);
        let mut s = Session::new(&r);
        s.check();
        let r2 = r.clone();
        let scan = std::thread::spawn(move || {
            let _ = r2.try_cli(&[&format!("-rpcwallet={N}"), "rescanblockchain"]);
        });
        let until = Instant::now() + Duration::from_secs(10);
        while !r.scanning(N) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        s.watch();
        let s6 = s.m.step6(&s.node, Duration::ZERO);
        scan.join().unwrap();
        if s6.state != Step6State::Scanning {
            eprintln!("attempt {attempt}: the scan ended first ({:?})", s6.state);
            blocks *= 2;
            continue;
        }
        assert_eq!(s6.lines.len(), 1);
        assert!(s6.lines[0].starts_with(
            "Bitcoin Core is already scanning the chain for this setup's wallet (not started by this run): "
        ));
        // After the scan ends, "Check again": item 5a's rescan, then Watching.
        s.log.lock().unwrap().clear();
        s.run(|m, n| m.begin_again(n));
        assert!(s.methods().contains(&Method::RescanBlockchain), "item 5a");
        assert_eq!(s.state(), Step6State::Watching);
        return;
    }
    panic!("no attempt held the scan past item 5");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restart_during_import() {
    let Some(r) = Regtest::start("restart") else {
        return;
    };
    r.mine(2_000);
    let mut s = Session::new(&r);
    s.check();
    // Core is stopped during the import: a thread stops it once N reports a
    // scan or the import call has returned; the run gets the import's reply
    // (or none) only after Core has stopped and its cookie is gone.
    let ctl = r.clone();
    let returned = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stopper: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
    let (c1, ret1, st1) = (ctl.clone(), returned.clone(), stopper.clone());
    *s.before.lock().unwrap() = Some(Arc::new(move |m| {
        if m == Method::ImportDescriptors && st1.lock().unwrap().is_none() {
            let (c, ret) = (c1.clone(), ret1.clone());
            *st1.lock().unwrap() = Some(std::thread::spawn(move || {
                let until = Instant::now() + Duration::from_secs(60);
                while !c.scanning(N)
                    && !ret.load(std::sync::atomic::Ordering::SeqCst)
                    && Instant::now() < until
                {
                    std::thread::sleep(Duration::from_millis(5));
                }
                c.stop();
            }));
        }
    }));
    let (ret2, st2) = (returned.clone(), stopper.clone());
    *s.after.lock().unwrap() = Some(Arc::new(move |m| {
        if m == Method::ImportDescriptors {
            ret2.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(h) = st2.lock().unwrap().take() {
                h.join().unwrap();
            }
        }
    }));
    s.watch();
    if s.state() == Step6State::WalletFile {
        s.run(|m, n| m.begin_create_the_wallet(n));
    }
    *s.before.lock().unwrap() = None;
    *s.after.lock().unwrap() = None;
    let state = s.node.state().clone();
    let seen = match &state {
        NodeState::NotReachable(Reason::U2 { .. }) => "R4 (U2)",
        NodeState::NotReachable(Reason::U3) => "R4 (U3)",
        NodeState::NotReachable(Reason::U1 { .. }) => "R12 (U1)",
        NodeState::NotReachable(Reason::U7) => "R13 (U7)",
        other => panic!(
            "the run did not end by row R4, R12 or R13: {other:?}, step 6 {:?}",
            s.state()
        ),
    };
    assert_ne!(s.state(), Step6State::Watching, "{seen}: never Watching");
    assert!(!s.m.scanned(&s.node), "{seen}: \"scanned\" not set");
    assert_eq!(
        s.m.step5(&s.node).state,
        Step5State::WaitsForCheck,
        "{seen}: cleared"
    );
    assert!(s.m.kept(&s.node).is_none(), "{seen}: cleared");
    // Restarted, Retry, Check and "Watch this setup": item 5a rescans by
    // itself, then Watching.
    r.launch();
    s.connect();
    s.check();
    s.log.lock().unwrap().clear();
    s.watch();
    let methods = s.methods();
    assert!(
        methods.contains(&Method::RescanBlockchain),
        "{seen}: item 5a: {methods:?}"
    );
    assert!(
        !methods.contains(&Method::ImportDescriptors),
        "{seen}: nothing missing: {methods:?}"
    );
    assert_eq!(s.state(), Step6State::Watching, "{seen}");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_wallet_unusable() {
    let Some(r) = Regtest::start("unusable") else {
        return;
    };
    // A wallet N with private keys.
    r.cli(&["createwallet", N]);
    let mut s = Session::new(&r);
    s.check();
    s.watch();
    let s6 = s.m.step6(&s.node, Duration::ZERO);
    assert_eq!(s6.state, Step6State::WalletUnusable);
    assert_eq!(s6.lines, [watch_support::unusable(N)]);
}
