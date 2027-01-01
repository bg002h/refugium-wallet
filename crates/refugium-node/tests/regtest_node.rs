//! Plan lane D23, D23-2, `regtest_node.rs` (PMD-1): the Connect and rows R12
//! and R13 on a real Bitcoin Core, on regtest. `#[ignore]`d: run by
//! `scripts/regtest.sh <core-bin-dir>`, which sets `RW_BITCOIN_BIN`,
//! `RW_REQUIRE_BITCOIND=1` and `RW_CORE_VERSION`. Each node has its own
//! datadir and free ports (FOLLOWUPS gui-plan-d23-r2 build M-1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use refugium_node::http;
use refugium_node::job::{JobKind, JobRun};
use refugium_node::node::{Network, Node, NodeState, SystemClock};
use refugium_node::reply::{Reason, Reply};

/// A regtest bitcoind of its own.
struct Regtest {
    bin: PathBuf,
    datadir: PathBuf,
    rpc_port: u16,
    p2p_port: u16,
    child: Option<Child>,
    /// More arguments of bitcoind.
    more: &'static [&'static str],
}

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

/// `RW_BITCOIN_BIN`, or `None` to skip; with `RW_REQUIRE_BITCOIND=1` a missing
/// Core fails the row instead.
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

impl Regtest {
    fn start(name: &str) -> Option<Regtest> {
        Self::start_with(name, &[])
    }

    fn start_with(name: &str, more: &'static [&'static str]) -> Option<Regtest> {
        let bin = core_bin()?;
        // `free_port` frees its port before bitcoind binds it, so a parallel row
        // can take the same one: then this bitcoind exits at start, and the
        // next try takes fresh ports.
        let mut last = String::new();
        for _ in 0..5 {
            let datadir = support::dir(&format!("regtest-{name}"));
            let mut r = Regtest {
                bin: bin.clone(),
                datadir,
                rpc_port: free_port(),
                p2p_port: free_port(),
                child: None,
                more,
            };
            match r.try_launch() {
                Ok(()) => return Some(r),
                Err(e) => last = e,
            }
        }
        panic!("bitcoind exited at start on 5 tries; the last: {last}");
    }

    fn launch(&mut self) {
        if let Err(e) = self.try_launch() {
            panic!("bitcoind exited at start: {e}");
        }
    }

    /// Start bitcoind; `Err` (with its stderr) if it exits before it writes its
    /// cookie (it writes the cookie only after it has bound its RPC port).
    fn try_launch(&mut self) -> Result<(), String> {
        let errfile = self.datadir.with_extension("stderr");
        let mut child = Command::new(self.bin.join("bitcoind"))
            .arg("-regtest")
            .arg(format!("-datadir={}", self.datadir.display()))
            .arg(format!("-rpcport={}", self.rpc_port))
            .arg(format!("-port={}", self.p2p_port))
            .args(["-server", "-listen=0", "-txindex=0", "-fallbackfee=0.0001"])
            .args(self.more)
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
        self.child = Some(child);
        self.cli(&["-rpcwait", "-rpcwaittimeout=60", "getblockcount"]);
        Ok(())
    }

    fn cookie(&self) -> PathBuf {
        self.datadir.join("regtest").join(".cookie")
    }

    fn cli(&self, args: &[&str]) -> String {
        let o = Command::new(self.bin.join("bitcoin-cli"))
            .arg("-regtest")
            .arg(format!("-datadir={}", self.datadir.display()))
            .arg(format!("-rpcport={}", self.rpc_port))
            .args(args)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "bitcoin-cli {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    }

    /// One block at the current time (leaves initial block download).
    fn mine_one(&self) {
        self.cli(&[
            "generatetoaddress",
            "1",
            "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080",
        ]);
    }

    /// `stop`, then wait until the process has exited and the cookie is gone.
    fn stop(&mut self) {
        self.cli(&["stop"]);
        if let Some(mut c) = self.child.take() {
            c.wait().unwrap();
        }
        let until = Instant::now() + Duration::from_secs(30);
        while self.cookie().exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Regtest {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

fn expected_version() -> u64 {
    std::env::var("RW_CORE_VERSION").unwrap().parse().unwrap()
}

/// A Node on this regtest node: its port and cookie typed into the fields.
fn node_on(r: &Regtest) -> Node {
    let mut n = Node::new(Network::regtest(), r.cookie());
    n.edit_port(&r.rpc_port.to_string());
    n.edit_cookie_file(r.cookie().to_str().unwrap());
    n
}

fn connect(n: &mut Node) {
    n.connect_with(&http::factory(), &SystemClock, &|| PathBuf::new())
        .unwrap();
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_core31_checks_pass() {
    let Some(r) = Regtest::start("core31") else {
        return;
    };
    r.mine_one();
    let mut n = node_on(&r);
    connect(&mut n);
    assert_eq!(*n.state(), NodeState::Synced, "{:?}", n.state().text());
    assert_eq!(n.version(), Some(expected_version()), "RW_CORE_VERSION");
    assert_eq!(n.version(), Some(310_100), "Core 31.1");
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_core29_checks_pass() {
    // A node without wallets will do.
    let Some(r) = Regtest::start_with("core29", &["-disablewallet"]) else {
        return;
    };
    r.mine_one();
    let mut n = node_on(&r);
    connect(&mut n);
    assert_eq!(*n.state(), NodeState::Synced, "{:?}", n.state().text());
    assert_eq!(n.version(), Some(expected_version()), "RW_CORE_VERSION");
    assert_eq!(n.version(), Some(290_000), "Core 29.0");
}

/// A fake Balance read's first call on `n`.
fn balance_first_call(n: &mut Node) -> Result<String, Reply> {
    let t = n.begin_job(JobKind::BalanceRead).unwrap();
    let mut core = (http::factory())(t.values());
    let clock = SystemClock;
    let mut run = JobRun::new(&t, core.as_mut(), &clock);
    let r = run
        .call(None, refugium_node::core::Method::GetBlockchainInfo, vec![])
        .map(|v| v.get().to_owned());
    let end = run.end();
    n.finish_job(t, end);
    r
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn regtest_restart_gives_node_not_reachable() {
    let Some(mut r) = Regtest::start("restart") else {
        return;
    };
    r.mine_one();
    // Two Nodes connected before the stop, so each can start a job (a job
    // other than a Connect starts only while Synced; a Connect after the
    // restart would read the new cookie).
    let mut n = node_on(&r);
    connect(&mut n);
    let mut m = node_on(&r);
    connect(&mut m);
    assert_eq!(*n.state(), NodeState::Synced);
    assert_eq!(*m.state(), NodeState::Synced);
    let first = n.latest_cookie().cloned().unwrap();
    // Stopped: the cookie file is gone; a Balance read's first request finds
    // none and nothing is sent (R12, U1).
    r.stop();
    let e = balance_first_call(&mut n).unwrap_err();
    assert_eq!(
        e,
        Reply::NotReachable {
            reason: Reason::U1 { path: r.cookie() }
        }
    );
    assert!(matches!(
        n.state(),
        NodeState::NotReachable(Reason::U1 { .. })
    ));
    // Restarted: the next job finds another cookie and sends nothing (R13, U7).
    r.launch();
    let e = balance_first_call(&mut m).unwrap_err();
    assert_eq!(e, Reply::NotReachable { reason: Reason::U7 });
    assert_eq!(*m.state(), NodeState::NotReachable(Reason::U7));
    // Retry (a Connect) gives Synced with the new cookie.
    connect(&mut m);
    assert_eq!(*m.state(), NodeState::Synced, "{:?}", m.state().text());
    assert_ne!(m.latest_cookie().cloned().unwrap(), first);
}
