//! A Mainnet window on a real Bitcoin Core on the main chain, with no network: Connect, Watch and
//! Receive. `#[ignore]`d: run by `scripts/regtest.sh <core-bin-dir>`. The node is this test's own,
//! in its own folder on free ports, with no peers: it holds the genesis block and nothing else. It
//! never uses a node of this computer. The keys are the signet fixtures' public keys written as
//! mainnet records.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/c69.rs"]
mod c69;
#[allow(dead_code)]
#[path = "support/menu_records.rs"]
mod menu_records;
mod regtest_support;
#[allow(dead_code)]
mod support;
mod watch_support;

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::str::FromStr;
use std::time::{Duration, Instant};

use miniscript::bitcoin::NetworkKind;
use miniscript::bitcoin::bip32::Xpub;
use mr_codec::api::Network as MrNetwork;
use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Method, Value};
use refugium_node::fake::ScriptedCore;
use refugium_node::http;
use refugium_node::node::{Network, Node, NodeState, NodeValues, SystemClock};
use refugium_view::balance::{BalanceModel, ClockTime, RealAddressApi, ReceiveState};
use refugium_view::create::RealApi as CreateApi;
use refugium_view::local::core::LocalCore;
use refugium_view::restore::{RealApi, RestoreModel, Step5State, Step6State};
use refugium_view::saveload::format::{
    KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_KIT_NOTES, KIND_NETWORK, KIND_PLATE, KIND_SEAT_CHECK,
    Record,
};
use regtest_support::{core_bin, dir, free_port};
use serde_json::{Map, json};

/// A tip at this computer's time: block 981,900 on 2026-12-27, and one more for each ten minutes
/// since, because mr refuses a tip that is far from the calendar.
fn blocks() -> u64 {
    981_900 + now().saturating_sub(1_798_329_600) / 600
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// A bitcoind on the main chain with no peers.
struct Offline {
    bin: PathBuf,
    datadir: PathBuf,
    rpc_port: u16,
    child: Child,
}

impl Offline {
    fn start() -> Offline {
        let bin = core_bin();
        let mut last = String::new();
        for _ in 0..5 {
            let (datadir, rpc_port, p2p_port) = (dir("mainnet-offline"), free_port(), free_port());
            let errfile = datadir.with_extension("stderr");
            let child = Command::new(bin.join("bitcoind"))
                .arg("-chain=main")
                .arg(format!("-datadir={}", datadir.display()))
                .arg(format!("-rpcport={rpc_port}"))
                .arg(format!("-port={p2p_port}"))
                .args([
                    "-server",
                    "-listen=0",
                    "-connect=0",
                    "-networkactive=0",
                    "-dnsseed=0",
                    "-fixedseeds=0",
                    "-txindex=0",
                ])
                .stdout(Stdio::null())
                .stderr(std::fs::File::create(&errfile).unwrap())
                .spawn()
                .unwrap();
            let mut r = Offline {
                bin: bin.clone(),
                datadir,
                rpc_port,
                child,
            };
            let until = Instant::now() + Duration::from_secs(60);
            // Core keeps the main chain's files in the data folder itself.
            while !r.cookie().exists() {
                if let Some(status) = r.child.try_wait().unwrap() {
                    last = format!("{status}: {}", std::fs::read_to_string(&errfile).unwrap());
                    break;
                }
                assert!(Instant::now() < until, "bitcoind wrote no cookie in 60 s");
                std::thread::sleep(Duration::from_millis(20));
            }
            if r.cookie().exists() {
                r.cli(&["-rpcwait", "-rpcwaittimeout=60", "getblockcount"]);
                return r;
            }
        }
        panic!("bitcoind exited at start on 5 tries; the last: {last}");
    }

    fn cookie(&self) -> PathBuf {
        self.datadir.join(".cookie")
    }

    fn cli(&self, args: &[&str]) -> String {
        let o = Command::new(self.bin.join("bitcoin-cli"))
            .arg("-chain=main")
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

    fn node(&self) -> Node {
        let mut node = Node::new(Network::mainnet(), self.cookie());
        node.edit_port(&self.rpc_port.to_string());
        node.edit_cookie_file(self.cookie().to_str().unwrap());
        node
    }
}

impl Drop for Offline {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The block heights that were asked for.
static ASKED: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

/// The real node, but its tip: `getblockchaininfo` says a synced chain of `blocks()` blocks, and a
/// block above genesis is answered with genesis, the only block it has. Link those copies of
/// genesis for the local scan. Descriptor activity is always the real answer from Core.
struct AtTip(Box<dyn Core + Send>);

impl Core for AtTip {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        self.0.read_cookie()
    }
    fn call(&mut self, wallet: Option<&str>, method: Method, mut params: Vec<Value>) -> CallResult {
        if method == Method::GetBlockHash {
            ASKED.lock().unwrap().extend(params[0].as_u64());
            params = vec![json!(0)];
        }
        let mut reply = self.0.call(wallet, method, params)?;
        if method == Method::GetBlockchainInfo {
            let height = blocks();
            reply = serde_json::value::to_raw_value(&json!({"chain": "main", "blocks": height,
                "headers": height, "time": now(), "mediantime": now() - 3_600,
                "bestblockhash": Network::mainnet().genesis(),
                "initialblockdownload": false, "pruned": false}))
            .unwrap();
        } else if method == Method::GetBlockHeader {
            let mut header: Value = serde_json::from_str(reply.get()).unwrap();
            header["previousblockhash"] = Network::mainnet().genesis().into();
            reply = serde_json::value::to_raw_value(&header).unwrap();
        }
        Ok(reply)
    }
    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult {
        self.0.call_named(wallet, method, params)
    }
    fn check_cookie(&mut self) -> Result<(), Failure> {
        self.0.check_cookie()
    }
}

fn at_tip(v: &NodeValues) -> Box<dyn Core + Send> {
    Box::new(AtTip((http::factory())(v)))
}

fn main_record(record: &str) -> String {
    let (origin, key) = record.split_once(']').unwrap();
    let mut key = Xpub::from_str(key).unwrap();
    key.network = NetworkKind::Main;
    format!(
        "{}]{key}",
        origin
            .replacen("/1h/", "/0h/", 1)
            .replacen("/1'/", "/0'/", 1)
    )
}

/// A card minted from mainnet key records by the real codec, as the records of a setup.
fn setup() -> Vec<Record> {
    let time = now() - 3_600;
    let tip = json!({"chain": "main", "blocks": blocks(), "headers": blocks(), "time": now(),
        "mediantime": time, "initialblockdownload": false, "pruned": false});
    let sc = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, tip.clone());
    let none = || PathBuf::from("/nonexistent/.cookie");
    let mut node = Node::new(Network::mainnet(), none());
    node.connect_with(&sc.factory(), &SystemClock, &none)
        .unwrap();
    let mut m = c69::preset_example();
    m.set_now(now());
    let keys = [support::REC0, support::REC1].map(main_record);
    for (seat, key) in keys.iter().enumerate() {
        m.edit_key(seat, key);
    }
    sc.reply(Method::GetBlockchainInfo, tip);
    let mut core = sc.clone();
    c69::big(|| m.mint(&mut node, &mut core, &SystemClock, &CreateApi)).unwrap();
    let minted = m.minted().unwrap().clone();
    let output: String = minted
        .panel
        .lines()
        .iter()
        .map(|l| format!("{}\n", l.text))
        .collect();
    let card = minted.strings;
    let plates = mr_codec::api::record_plates(
        card.clone(),
        keys.to_vec(),
        MrNetwork::Main,
        mr_codec::api::PlateUse::Cut,
    )
    .unwrap();
    // `<set id>:@<seat>=sc:<8 groups of 4 hex digits>`: the notes also hold placeholders.
    let checks: std::collections::BTreeSet<String> = output
        .split("--seat-check ")
        .skip(1)
        .map(|part| part.chars().take_while(|c| *c != '`').collect::<String>())
        .filter(|v| {
            v.split_once("=sc:").is_some_and(|(_, hex)| {
                hex.len() == 39 && hex.chars().all(|c| c == '-' || c.is_ascii_hexdigit())
            })
        })
        .collect();
    assert_eq!(checks.len(), 2, "{checks:?}");
    let rec = |kind: u16, data: String| Record {
        kind,
        tier: if [KIND_CARD_TEXT, KIND_CARD_DIGEST, KIND_KIT_NOTES].contains(&kind) {
            2
        } else {
            1
        },
        data: data.into_bytes(),
    };
    let mut v = vec![
        rec(KIND_CARD_TEXT, card.join("\n")),
        rec(KIND_CARD_DIGEST, minted.digest),
        rec(KIND_NETWORK, "main".into()),
    ];
    v.extend(plates.into_iter().map(|p| rec(KIND_PLATE, p)));
    v.extend(checks.into_iter().map(|c| rec(KIND_SEAT_CHECK, c)));
    v.push(rec(KIND_KIT_NOTES, output));
    v
}

fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    c69::big(f)
}

#[test]
#[ignore = "needs Bitcoin Core: scripts/regtest.sh"]
fn mainnet_core_connect_watch_receive() {
    let r = Offline::start();
    assert!(Network::mainnet().bind_session());
    let none = || PathBuf::new();

    // The real answers: the main chain's genesis block and checks 1 to 5. A node with no peers is
    // still syncing, so Connect ends there.
    assert_eq!(r.cli(&["getblockhash", "0"]), Network::mainnet().genesis());
    let mut node = r.node();
    node.connect_with(&http::factory(), &SystemClock, &none)
        .unwrap();
    assert!(
        matches!(node.state(), NodeState::Syncing { .. }),
        "{:?}",
        node.state()
    );

    // From here the tip alone is made up.
    let mut node = r.node();
    node.connect_with(&at_tip, &SystemClock, &none).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    let mut m = RestoreModel::new();
    assert!(m.from_setup(&setup()));
    let local = |m: &RestoreModel, v: &NodeValues| -> Box<dyn Core + Send> {
        Box::new(LocalCore::new(at_tip(v), m.local_wallet().clone()))
    };
    let call = m.begin_check(&mut node).unwrap();
    let mut core = local(&m, call.values());
    let done =
        big(|| refugium_view::restore::run_check(call, core.as_mut(), &SystemClock, &RealApi));
    m.finish_check(&mut node, done);
    assert_eq!(
        m.step5(&node).state,
        Step5State::Checked,
        "{:?}",
        m.step5(&node).panels
    );
    // Keep every height from the scan itself, independently of any earlier checks.
    ASKED.lock().unwrap().clear();
    let call = m.begin_watch(&mut node).unwrap();
    let mut core = local(&m, call.values());
    let done = refugium_view::restore::run_watch(call, core.as_mut(), &SystemClock, &mut |_| ());
    m.finish_run(&mut node, done);
    let step6 = m.step6(&node, Duration::ZERO);
    assert_eq!(step6.state, Step6State::Watching, "{:?}", step6.lines);

    // The setup names no birth, so its scan starts at the floor.
    assert_eq!(ASKED.lock().unwrap().first(), Some(&980_000));

    // Core's address and mr's are one, and it is a mainnet address.
    let mut b = BalanceModel::new();
    let call = b.begin_read(&m, &mut node).unwrap();
    let mut core = local(&m, call.values());
    let done = refugium_view::balance::run_read(call, core.as_mut(), &SystemClock, &RealAddressApi);
    let at = ClockTime {
        hour: 14,
        minute: 5,
    };
    b.finish_read(&mut node, done, at);
    let call = b.begin_receive(&m, &mut node).unwrap();
    let mut core = local(&m, call.values());
    let done = big(|| {
        refugium_view::balance::run_receive(call, core.as_mut(), &SystemClock, &RealAddressApi)
    });
    b.finish_receive(&m, &mut node, done);
    let v = b.receive(&m, &node, Duration::ZERO);
    assert_eq!(v.state, ReceiveState::AddressReady, "{:?}", v.lines);
    assert_eq!(v.index, Some(0));
    let warning = refugium_words::balance::no_signer_main_text(0);
    assert!(v.amber_block.contains(&warning), "{:?}", v.amber_block);
    let address = v.address.clone().unwrap();
    assert!(address.starts_with("bc1"), "{address}");
    let info: Value = serde_json::from_str(&r.cli(&["validateaddress", &address])).unwrap();
    assert_eq!(info["isvalid"], true);
}
