//! MOH W11 (spec 5.1 R2): the node candidates, through a fake process list,
//! file system and conf.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use refugium_node::cookie::{CookieEnv, Os};
use refugium_node::discover::{self, Candidate, Host, Proc};
use refugium_node::node::Network;

struct FakeHost {
    procs: Vec<Proc>,
    files: HashMap<PathBuf, String>,
}

impl Host for FakeHost {
    fn processes(&self) -> Vec<Proc> {
        self.procs.clone()
    }
    fn read_to_string(&self, path: &Path) -> Option<String> {
        self.files.get(path).cloned()
    }
}

fn own(cmd: &[&str]) -> Proc {
    Proc {
        own_user: true,
        cmdline: Some(cmd.iter().map(|s| (*s).to_owned()).collect()),
    }
}

fn cand(cookie: &str, port: u16, folder: &str) -> Candidate {
    Candidate {
        cookie_file: PathBuf::from(cookie),
        port,
        data_folder: PathBuf::from(folder),
    }
}

#[test]
fn moh_r2_candidates_from_processes_and_conf() {
    let env = CookieEnv {
        home: Some(PathBuf::from("/h")),
        appdata: None,
        local_appdata: None,
    };
    let mut files = HashMap::new();
    // A top-level rpcport applies to mainnet only; [signet]'s applies here.
    files.insert(
        PathBuf::from("/c/a.conf"),
        "# a comment\nrpcport=1\ndatadir=/e\n[main]\nrpcport=2\n[signet]\nrpcport=38339\n"
            .to_owned(),
    );
    // The `signet.` prefix form.
    files.insert(
        PathBuf::from("/c/b.conf"),
        "rpcport=1\nsignet.rpcport=38340\n".to_owned(),
    );
    // A top-level rpcport alone does not apply to signet.
    files.insert(PathBuf::from("/c/c.conf"), "rpcport=7\n".to_owned());
    // The default conf of a data folder is read too.
    files.insert(
        PathBuf::from("/g/bitcoin.conf"),
        "[signet]\nrpccookiefile=/k/mycookie\n".to_owned(),
    );
    let host = FakeHost {
        procs: vec![
            own(&["bitcoind", "-signet", "-datadir=/zero", "-rpcport=0"]),
            own(&["bitcoind", "-signet", "-datadir=relative"]),
            own(&["bitcoind", "-signet", "-datadir="]),
            own(&["bitcoind", "-signet", "-datadir=/d"]),
            own(&["/usr/bin/bitcoind", "-signet", "-conf=/c/a.conf"]),
            own(&["bitcoin-qt", "-signet", "-conf=/c/b.conf", "-datadir=/f"]),
            own(&["bitcoin-node", "-signet", "-conf=/c/c.conf", "-datadir=/i"]),
            own(&[
                "bitcoind",
                "-signet",
                "-datadir=/j",
                "-rpcport=38400",
                "-rpccookiefile=/k/c2",
            ]),
            own(&["bitcoind", "-signet", "-datadir=/g"]),
            own(&["bitcoind", "-signet"]),
            // An explicit other-chain flag: tried at its own chain's cookie folder, port and default.
            own(&["bitcoind", "-testnet4", "-datadir=/t"]),
            // Another user's process is skipped.
            Proc {
                own_user: false,
                cmdline: Some(vec![
                    "bitcoind".into(),
                    "-signet".into(),
                    "-datadir=/other".into(),
                ]),
            },
            // An unreadable command line is skipped, and the search goes on.
            Proc {
                own_user: true,
                cmdline: None,
            },
            // Not a Core program.
            own(&["firefox", "-datadir=/x"]),
        ],
        files,
    };
    let got = discover::process_candidates(Network::signet(), &host, Os::Linux, &env);
    assert_eq!(
        got,
        vec![
            cand("/zero/signet/.cookie", 38332, "/zero"),
            cand("/d/signet/.cookie", 38332, "/d"),
            cand("/e/signet/.cookie", 38339, "/e"),
            cand("/f/signet/.cookie", 38340, "/f"),
            cand("/i/signet/.cookie", 38332, "/i"),
            cand("/k/c2", 38400, "/j"),
            cand("/k/mycookie", 38332, "/g"),
            cand("/h/.bitcoin/signet/.cookie", 38332, "/h/.bitcoin"),
            cand("/t/testnet4/.cookie", 48332, "/t"),
        ]
    );
    assert_eq!(got[1].label(), "/d (port 38332)");
}

/// Spec R2: "Same cookie and port twice count once", across the three sources.
#[test]
fn moh_p_r2_same_cookie_and_port_counts_once() {
    let env = CookieEnv {
        home: Some(PathBuf::from("/h")),
        appdata: None,
        local_appdata: None,
    };
    let default = PathBuf::from("/h/.bitcoin/signet/.cookie");
    let host = FakeHost {
        // A running node on the default folder: the same cookie and the same port.
        procs: vec![own(&["bitcoind", "-signet"])],
        files: HashMap::new(),
    };
    let exists = |p: &Path| p == default;
    // The remembered cookie is also the OS default cookie and the running node's.
    let got = discover::gather(
        Network::signet(),
        std::slice::from_ref(&default),
        Os::Linux,
        &env,
        &exists,
        &host,
    );
    assert_eq!(
        got,
        vec![cand("/h/.bitcoin/signet/.cookie", 38332, "/h/.bitcoin")]
    );
    // The same cookie on another port is another candidate.
    let host = FakeHost {
        procs: vec![own(&["bitcoind", "-signet", "-rpcport=38400"])],
        files: HashMap::new(),
    };
    let got = discover::gather(
        Network::signet(),
        std::slice::from_ref(&default),
        Os::Linux,
        &env,
        &exists,
        &host,
    );
    assert_eq!(got.len(), 2, "{got:?}");
}
