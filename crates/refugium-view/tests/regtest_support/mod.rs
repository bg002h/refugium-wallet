//! The regtest rows' harness (plan lane D23, PMD-1; moved here from
//! D23-5's `regtest_restore.rs` in D23-6 so `regtest_balance.rs` shares
//! it): a regtest node of its own (its own datadir and free ports), a Core
//! wrapper that records every call and acts between a job's calls, and a
//! session (its node, its Restore model and the Core factory its jobs use).
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

pub mod cards;

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Method, Value};
use refugium_node::http;
use refugium_node::node::{Network, Node, NodeState, NodeValues, SystemClock};
use refugium_view::local::core::LocalCore;
use refugium_view::restore::{RealApi, RestoreModel, Step5State, Step6State};
use serde_json::Map;

use crate::watch_support::{CARD, PLATE0, PLATE1, SC0, SC1, model};
// ---- a regtest node of its own ---------------------------------------------------

pub struct Regtest {
    pub bin: PathBuf,
    pub datadir: PathBuf,
    pub rpc_port: u16,
    p2p_port: u16,
    pub child: Mutex<Option<Child>>,
}

pub fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

/// `RW_BITCOIN_BIN`, or `None` to skip; with `RW_REQUIRE_BITCOIND=1` a
/// missing Core fails the row instead.
pub fn core_bin() -> Option<PathBuf> {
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

pub fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refugium-view")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

impl Regtest {
    pub fn start(name: &str) -> Option<Arc<Regtest>> {
        Self::start_using(|| dir(&format!("regtest-{name}")))
    }

    /// Launch a separate instance for each attempt. A drill supplies a private
    /// scratch folder so even exceptional exits can be cleaned up by its runner.
    pub fn start_using(fresh_datadir: impl Fn() -> PathBuf) -> Option<Arc<Regtest>> {
        let bin = core_bin()?;
        // `free_port` frees its port before bitcoind binds it, so a parallel row
        // can take the same one: then this bitcoind exits at start, and the
        // next try takes fresh ports.
        let mut last = String::new();
        for _ in 0..5 {
            let r = Arc::new(Regtest {
                bin: bin.clone(),
                datadir: fresh_datadir(),
                rpc_port: free_port(),
                p2p_port: free_port(),
                child: Mutex::new(None),
            });
            match r.try_launch() {
                Ok(()) => {
                    // One block at this computer's time: initial block download ends.
                    r.mine(1);
                    return Some(r);
                }
                Err(e) => last = e,
            }
        }
        panic!("bitcoind exited at start on 5 tries; the last: {last}");
    }

    /// A node of the Core in `bin` with no block of its own: for a row that gives it another
    /// node's chain, and runs it beside a node of `RW_BITCOIN_BIN`.
    pub fn start_bare(bin: PathBuf, name: &str) -> Arc<Regtest> {
        let mut last = String::new();
        for _ in 0..5 {
            let r = Arc::new(Regtest {
                bin: bin.clone(),
                datadir: dir(&format!("regtest-{name}")),
                rpc_port: free_port(),
                p2p_port: free_port(),
                child: Mutex::new(None),
            });
            match r.try_launch() {
                Ok(()) => return r,
                Err(e) => last = e,
            }
        }
        panic!("bitcoind exited at start on 5 tries; the last: {last}");
    }

    pub fn launch(&self) {
        if let Err(e) = self.try_launch() {
            panic!("bitcoind exited at start: {e}");
        }
    }

    /// Start bitcoind; `Err` (with its stderr) if it exits before it writes its
    /// cookie (it writes the cookie only after it has bound its RPC port).
    fn try_launch(&self) -> Result<(), String> {
        let errfile = self.datadir.with_extension("stderr");
        let mut child = Command::new(self.bin.join("bitcoind"))
            .arg("-regtest")
            .arg(format!("-datadir={}", self.datadir.display()))
            .arg(format!("-rpcport={}", self.rpc_port))
            .arg(format!("-port={}", self.p2p_port))
            .args([
                "-server",
                "-listen=0",
                "-networkactive=0",
                "-txindex=0",
                "-fallbackfee=0.0001",
            ])
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(&errfile).unwrap())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(60);
        while !self.cookie().exists() {
            if let Some(st) = child.try_wait().unwrap() {
                let err = std::fs::read_to_string(&errfile).unwrap_or_default();
                return Err(format!("{st}: {}", err.trim()));
            }
            if Instant::now() >= until {
                let _ = child.kill();
                let _ = child.wait();
                panic!("bitcoind wrote no cookie in 60 s");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        *self.child.lock().unwrap() = Some(child);
        self.cli(&["-rpcwait", "-rpcwaittimeout=60", "getblockcount"]);
        Ok(())
    }

    pub fn cookie(&self) -> PathBuf {
        self.datadir.join("regtest").join(".cookie")
    }

    pub fn try_cli(&self, args: &[&str]) -> Result<String, String> {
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

    pub fn cli(&self, args: &[&str]) -> String {
        self.try_cli(args)
            .unwrap_or_else(|e| panic!("bitcoin-cli {args:?}: {e}"))
    }

    pub fn mine(&self, n: u32) {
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
    pub fn stop(&self) {
        let _ = self.try_cli(&["stop"]);
        if let Some(mut c) = self.child.lock().unwrap().take() {
            c.wait().unwrap();
        }
        let until = Instant::now() + Duration::from_secs(30);
        while self.cookie().exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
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

pub type Hook = Arc<dyn Fn(Method) + Send + Sync>;
/// Every call a session's jobs made, with its parameters.
pub type Log = Arc<Mutex<Vec<(Method, Vec<Value>)>>>;

pub struct Wrap {
    pub inner: Box<dyn Core + Send>,
    pub log: Log,
    pub before: Option<Hook>,
    pub after: Option<Hook>,
}

impl Wrap {
    pub fn around(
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
pub struct Session {
    pub node: Node,
    pub m: RestoreModel,
    pub log: Log,
    pub before: Arc<Mutex<Option<Hook>>>,
    pub after: Arc<Mutex<Option<Hook>>>,
}

impl Session {
    pub fn new(r: &Regtest) -> Session {
        Session::with_model(
            r,
            model(
                CARD,
                &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
                &[SC0, SC1],
            ),
        )
    }

    /// A session on `r` for the setup `m` holds (a Connect run).
    pub fn with_model(r: &Regtest, m: RestoreModel) -> Session {
        assert!(Network::regtest().bind_session());
        let mut node = Node::new(Network::regtest(), r.cookie());
        node.edit_port(&r.rpc_port.to_string());
        node.edit_cookie_file(r.cookie().to_str().unwrap());
        let mut s = Session {
            node,
            m,
            log: Arc::default(),
            before: Arc::default(),
            after: Arc::default(),
        };
        s.connect();
        s
    }

    /// What a job of the program talks to: `LocalCore` on Bitcoin Core. The log and the hooks see
    /// the job's own calls.
    pub fn core(&self, v: &NodeValues) -> Box<dyn Core + Send> {
        let core = LocalCore::new((http::factory())(v), self.m.local_wallet().clone());
        Box::new(Wrap {
            inner: Box::new(core),
            log: self.log.clone(),
            before: self.before.lock().unwrap().clone(),
            after: self.after.lock().unwrap().clone(),
        })
    }

    pub fn connect(&mut self) {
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

    pub fn check(&mut self) {
        self.check_as(Step5State::Checked);
    }

    /// Step 5's Check, expecting `want` (a setup with no seat check reads `NotEveryTied`).
    pub fn check_as(&mut self, want: Step5State) {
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
            want,
            "{:?}",
            self.m.step5(&self.node).panels
        );
    }

    pub fn run(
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

    /// Independent reference for the regtest comparisons only. The application
    /// reads the local wallet and is never given this Core wallet's name.
    pub fn reference_wallet(&self, r: &Regtest) -> String {
        let name = "test-reference";
        let flag = format!("-rpcwallet={name}");
        let names: Vec<String> = serde_json::from_str(&r.cli(&["listwallets"])).unwrap();
        if !names.iter().any(|n| n == name) {
            let kept = self.m.kept(&self.node).unwrap();
            assert!(!names.contains(&kept.wallet));
            r.cli(&["createwallet", name, "true", "true"]);
            let imports: Vec<_> = kept
                .descriptors
                .iter()
                .map(|d| {
                    serde_json::json!({
                        "desc":d.descriptor,"range":[0,99],"timestamp":0
                    })
                })
                .collect();
            let result: Vec<Value> = serde_json::from_str(&r.cli(&[
                &flag,
                "importdescriptors",
                &serde_json::json!(imports).to_string(),
            ]))
            .unwrap();
            assert_eq!(result.len(), imports.len());
            assert!(result.iter().all(|v| v["success"] == true), "{result:?}");
        }
        r.cli(&["syncwithvalidationinterfacequeue"]);
        name.into()
    }

    pub fn watch(&mut self) {
        self.run(|m, n| m.begin_watch(n));
    }

    pub fn state(&self) -> Step6State {
        self.m.step6(&self.node, Duration::ZERO).state
    }

    pub fn methods(&self) -> Vec<Method> {
        self.log.lock().unwrap().iter().map(|(m, _)| *m).collect()
    }
}

pub fn expected_version() -> u64 {
    std::env::var("RW_CORE_VERSION").unwrap().parse().unwrap()
}

/// A first session that reads the chain and reaches Watching.
pub fn first_session(r: &Regtest) -> Session {
    first_session_of(Session::new(r), Step5State::Checked)
}

/// [`first_session`] for a session already made (its own card); step 5 reads `want`.
pub fn first_session_of(mut s: Session, want: Step5State) -> Session {
    assert_eq!(
        s.node.version(),
        Some(expected_version()),
        "RW_CORE_VERSION"
    );
    s.check_as(want);
    s.watch();
    assert_eq!(
        s.state(),
        Step6State::Watching,
        "{:?}",
        s.m.step6(&s.node, Duration::ZERO).lines
    );
    s
}
