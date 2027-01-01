//! Shared fixtures of `restore_watch.rs` and `restore_run.rs` (plan lane
//! D23, D23-5): the restore set on the real `api::verify` and `api::export`,
//! a scripted Core for step 6's items (plan "Test seams"), a constructed
//! "other setup" for the one-setup rows, and a live run on its own thread
//! whose progress the test feeds to the model by hand.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use mr_codec::api::{
    self, ExportRequest, Io, Network as MrNetwork, Outcome, Report, ScriptedIo, VerifyRequest,
    WatchDescriptor,
};
use refugium_node::core::{Failure, Method};
use refugium_node::fake::{Event, ScriptedCore};
use refugium_node::job::{JobKind, JobRun};
use refugium_node::node::{Clock, Network, Node, NodeState};
use refugium_view::create::{CreateModel, Gate};
use refugium_view::restore::{self, Progress, RealApi, RestoreApi, RestoreModel, RunCall, RunDone};
use serde_json::{Value, json};

// ---- the restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.2, §8.3)

pub const CARD: &str =
    "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
pub const PLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
pub const PLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
pub const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
pub const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
/// Seat @0's key record (API spec §8.2's `REC0`).
pub const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
/// Seat @1's key record (API spec §8.2's `REC1`).
pub const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";

/// The restore set's set id (`mr verify` at 922027fe prints it).
pub const SET_ID: &str = "52f7710efc8c50c5";
/// Its watch wallet, §12.1 item 1: `watch-` and the set id's first 8 characters.
pub const N: &str = "watch-52f7710e";

/// Another setup's set id and its wallet (a constructed `Outcome`, [`SetApi::other`]).
pub const OTHER_ID: &str = "0aeaa2ea11223344";
pub const OTHER_N: &str = "watch-0aeaa2ea";

/// This computer's clock: 296 seconds after the API spec's tip time.
pub const NOW: u64 = 1_790_986_000;
pub const TIP_HEIGHT: u64 = 324_700;
pub const TIP_TIME: u64 = 1_790_985_704;

// ---- texts, verbatim from UI spec §12.1 and §4.2.1 ------------------------------

pub const RUN_LINE: &str = "Bitcoin Core is setting up this Refugium's wallet. Restore's Refugium plate, key plates and seat checks can change when it ends.";
pub const WALLET_FILE: &str = "Bitcoin Core's wallet file will hold every public key, address, balance and transaction of this Refugium, unencrypted.";
/// [W3b] The line under it.
pub const WALLET_FILE_NEXT: &str = "Press 'Create the wallet' to create it in Bitcoin Core and start watching this Refugium. 'Back' creates nothing.";
/// §12.1 item 5c: the rescan text (rescan ruling 2026-10-21).
pub const RESCAN: &str = "Bitcoin Core is scanning the whole chain for this Refugium's wallet again, as you asked (hours without -blockfilterindex=1). Amounts and addresses show when it ends.";
/// §12.1 item 5a: the rescan offer (rescan ruling 2026-10-21).
pub const OFFER: &str = "Refugium Wallet has no record that Bitcoin Core finished a scan of the chain for this Refugium's wallet in this session or the last 24 hours. If a scan was cut short, amounts and addresses can miss payments. A rescan scans the whole chain again: hours without -blockfilterindex=1, and amounts and addresses wait until it ends. You can go on watching without one.";
pub const IMPORTING: &str =
    "Bitcoin Core is importing this Refugium's descriptors and scanning the chain for them.";
pub const BLOCKFILTER: &str = "a node with -blockfilterindex=1 (Core v25 or later) makes the \
repeated passes cheap; building that index on an existing node itself takes hours, and each \
rescan takes hours without it";
pub const AGAIN: &str = "Bitcoin Core is scanning again: it found transactions.";
pub const KEEP_OPEN: &str = "Core is scanning; this can take hours; keep Refugium Wallet open.";
pub const IMPORT_FAILED: &str = "Bitcoin Core could not import a descriptor:";

pub fn unusable(n: &str) -> String {
    format!(
        "Your node has a wallet named {n} that is not a watch-only descriptor wallet. Refugium Wallet will not use it; rename or unload it in Bitcoin Core."
    )
}

pub fn scanning(p: u32) -> String {
    format!(
        "Bitcoin Core is already scanning the chain for this Refugium's wallet (not started by this run): {p} %. Press Check again when it has finished."
    )
}

pub fn one_setup(first8: &str) -> String {
    format!(
        "Refugium Wallet watches one Refugium per session, and this session watches Refugium {first8}. To open another Refugium, close Refugium Wallet and open it again."
    )
}

pub fn elapsed(h: u64, mm: u64) -> Vec<String> {
    vec![KEEP_OPEN.to_owned(), format!("Elapsed: {h} h {mm:02} min")]
}

// ---- clocks, the node -------------------------------------------------------------

pub struct FixedClock(pub u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

pub const CLOCK: FixedClock = FixedClock(NOW);

pub fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

pub fn chain_info(chain: &str, blocks: u64, headers: u64, time: u64, mediantime: u64) -> Value {
    json!({
        "chain": chain, "blocks": blocks, "headers": headers, "time": time,
        "mediantime": mediantime, "initialblockdownload": false, "pruned": false,
        "signet_challenge": "512103ad",
    })
}

/// A tip read that passes checks 5 to 7.
pub fn tip_reply(blocks: u64, mediantime: u64) -> Value {
    chain_info("signet", blocks, blocks, NOW, mediantime)
}

pub fn resolve() -> PathBuf {
    PathBuf::from("/nonexistent/signet/.cookie")
}

/// A node a Connect gave Synced (session tip 100), and its scripted Core.
pub fn connected() -> (Node, ScriptedCore) {
    connected_on(310_100)
}

/// [`connected`], on a Core of this `getnetworkinfo` version.
pub fn connected_on(version: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new();
    sc.cookie("__cookie__:aaaa")
        .reply(Method::GetNetworkInfo, json!({ "version": version }))
        .reply(Method::GetBlockchainInfo, tip_reply(100, TIP_TIME))
        .reply(Method::ListWallets, json!([]));
    let mut node = Node::new(Network::signet(), resolve());
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    assert_eq!(node.version(), Some(version));
    (node, sc)
}

/// A fresh Connect on the same node that gives Synced (row E25).
pub fn reconnect(node: &mut Node) {
    let sc =
        ScriptedCore::new().synced_but(NOW, Method::GetBlockchainInfo, tip_reply(100, TIP_TIME));
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
}

/// A Connect that gives Node not reachable (check 1: no cookie).
pub fn connect_not_reachable(node: &mut Node) {
    let sc = ScriptedCore::new();
    node.connect_with(&sc.factory(), &CLOCK, &resolve).unwrap();
    assert_eq!(node.state().name(), "Node not reachable");
}

/// Runs `f` on a thread with `STACK_BYTES` of stack (UI §4.1.1).
pub fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// The methods the script got after its first `skip` calls.
pub fn calls_from(sc: &ScriptedCore, skip: usize) -> Vec<Method> {
    sc.calls().into_iter().skip(skip).collect()
}

/// The events after the first `skip` (the Connect's are 1 cookie read and 3 calls).
pub fn events_from(sc: &ScriptedCore, skip: usize) -> Vec<Event> {
    sc.events().into_iter().skip(skip).collect()
}

// ---- the inputs, Check -----------------------------------------------------------

pub fn model(card: &str, plates: &[&str], seat_checks: &[&str]) -> RestoreModel {
    let mut m = RestoreModel::new();
    assert!(!m.edit_card(card));
    for p in plates {
        let i = m.add_plate();
        assert!(!m.edit_plate(i, p));
    }
    for s in seat_checks {
        let i = m.add_seat_check();
        assert!(!m.edit_seat_check(i, s));
    }
    m
}

/// The restore set: `CARD`, `@0=PLATE0`, `@1=PLATE1`, `SC0`, `SC1`.
pub fn restore_set() -> RestoreModel {
    model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1],
    )
}

/// The restore set without seat checks ("Checked, not every seat tied").
pub fn restore_set_untied() -> RestoreModel {
    model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[],
    )
}

/// The restore set's export at the API spec's tip (mr 922027fe: 34
/// descriptors), computed once.
pub fn descriptors() -> Vec<WatchDescriptor> {
    static D: OnceLock<Vec<WatchDescriptor>> = OnceLock::new();
    D.get_or_init(|| {
        big(|| {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: mr_codec::api::KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: mr_codec::api::SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(TIP_HEIGHT as u32),
                time: Some(TIP_TIME as u32),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let o = api::export(req, MrNetwork::Signet, &mut io);
            o.result.unwrap().1
        })
    })
    .clone()
}

pub fn desc_texts(d: &[WatchDescriptor]) -> Vec<String> {
    d.iter().map(|w| w.descriptor.clone()).collect()
}

/// A constructed setup (no mr call): verify passes (its last line
/// `last_line`) with this set id and digest, and export gives these
/// descriptors. [`SetApi::restore`] stands for the restore set's real
/// outcome (the same set id and export), [`SetApi::other`] for another setup.
pub struct SetApi {
    pub set_id: String,
    pub last_line: String,
    pub descriptors: Vec<WatchDescriptor>,
}

impl SetApi {
    /// The restore set, as mr 922027fe checks it with its seat checks.
    pub fn restore() -> SetApi {
        SetApi {
            set_id: SET_ID.to_owned(),
            last_line: "verify: passed".to_owned(),
            descriptors: descriptors(),
        }
    }

    /// Another setup with `count` distinct descriptors (item 6's batches).
    pub fn other(count: usize) -> SetApi {
        let descriptors = (0..count)
            .map(|i| WatchDescriptor {
                label: if i % 2 == 0 {
                    format!("member (0, {}) [card 0aeaa2ea]", i / 2)
                } else {
                    String::new()
                },
                descriptor: format!("addr(tb1qother{i:05})#aaaaaaaa"),
                change: i % 2 == 1,
                discovery: false,
            })
            .collect();
        SetApi {
            set_id: OTHER_ID.to_owned(),
            last_line: "verify: passed".to_owned(),
            descriptors,
        }
    }

    /// The same, but verify's last line says a seat is only filled.
    pub fn untied(mut self) -> SetApi {
        self.last_line = "verify: passed, but seats @0, @1 are only filled: give each seat's                           `--seat-check` to tie it"
            .to_owned();
        self
    }

    /// The same with only the first `n` descriptors.
    pub fn first(mut self, n: usize) -> SetApi {
        self.descriptors.truncate(n);
        self
    }
}

impl RestoreApi for SetApi {
    fn verify(&self, _: VerifyRequest, _: MrNetwork, _: &mut dyn Io) -> Outcome<()> {
        let mut report = Report::default();
        report.out = vec![
            format!("set id: {}", self.set_id),
            "card digest: 1122334455667788".to_owned(),
            // As mr prints them for the restore set's two plates.
            "plate 1 → seat @0".to_owned(),
            "plate 2 → seat @1".to_owned(),
            self.last_line.clone(),
        ];
        Outcome {
            report,
            result: Ok((0, ())),
        }
    }
    fn export(
        &self,
        _: ExportRequest,
        _: MrNetwork,
        _: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        Outcome {
            report: Report::default(),
            result: Ok((0, self.descriptors.clone())),
        }
    }
}

/// A constructed Mint (no mr call): code 0 and a card of this set id.
pub struct MintApi(pub &'static str);

impl refugium_view::create::CreateApi for MintApi {
    fn create(
        &self,
        _: mr_codec::api::CreateRequest,
        _: MrNetwork,
        _: &mut dyn Io,
    ) -> Outcome<Option<mr_codec::api::MintedCard>> {
        let mut report = Report::default();
        report.out = vec![format!("set id: {}", self.0)];
        Outcome {
            report,
            result: Ok((
                0,
                Some(mr_codec::api::MintedCard {
                    strings: vec![CARD.to_owned()],
                    set_id: self.0.to_owned(),
                    digest: "1122334455667788".to_owned(),
                }),
            )),
        }
    }
}

/// Press Check with a tip read that passes at `blocks` (the script keeps
/// nothing of it after).
pub fn check_at(
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn RestoreApi,
    blocks: u64,
) {
    check_at_time(m, node, sc, api, blocks, TIP_TIME);
}

/// [`check_at`] with the tip's median time.
pub fn check_at_time(
    m: &mut RestoreModel,
    node: &mut Node,
    sc: &ScriptedCore,
    api: &dyn RestoreApi,
    blocks: u64,
    mediantime: u64,
) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(blocks, mediantime));
    let mut core = sc.clone();
    big(|| m.check(node, &mut core, &CLOCK, api)).unwrap();
    sc.clear();
}

/// Press Check on the real mr at the API spec's tip; the state is Checked or
/// "Checked, not every seat tied".
pub fn check(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    check_at(m, node, sc, &RealApi, TIP_HEIGHT);
    assert!(m.step5(node).state.watchable(), "{:?}", m.step5(node).state);
}

/// Press Check on a constructed setup; the state is Checked or "Checked,
/// not every seat tied".
pub fn check_other(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore, api: &SetApi) {
    check_at(m, node, sc, api, TIP_HEIGHT);
    assert!(m.step5(node).state.watchable(), "{:?}", m.step5(node).state);
}

/// Press Check on the restore set's constructed outcome (fast: no mr call).
pub fn check_fast(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    check_other(m, node, sc, &SetApi::restore());
}

// ---- step 6's replies -------------------------------------------------------------

/// `getwalletinfo` on a usable watch wallet, `scanning` false, its
/// `lastprocessedblock` at the tip Check reads ([`TIP_HEIGHT`]).
pub fn walletinfo(txcount: u64) -> Value {
    json!({
        "walletname": N, "private_keys_enabled": false, "descriptors": true,
        "scanning": false, "txcount": txcount,
        "lastprocessedblock": { "hash": TIP_HASH, "height": TIP_HEIGHT },
    })
}

/// A block hash for [`walletinfo`]'s `lastprocessedblock` (its value is not
/// read).
pub const TIP_HASH: &str = "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514";

pub fn listdescriptors(d: &[String]) -> Value {
    let v: Vec<Value> = d.iter().map(|x| json!({ "desc": x })).collect();
    json!({ "wallet_name": N, "descriptors": v })
}

/// `importdescriptors`' result: `n` entries, each `success` true.
pub fn import_ok(n: usize) -> Value {
    Value::Array((0..n).map(|_| json!({ "success": true })).collect())
}

pub fn rescan_ok() -> Value {
    json!({ "start_height": 0, "stop_height": TIP_HEIGHT })
}

/// Items 2 and 3 when N is already loaded: `listwallets` lists it.
pub fn listed(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([N]));
}

/// Items 2 and 3 when N is in the wallet dir, unloaded: `loadwallet`.
pub fn load(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [{ "name": N }] }));
    sc.reply(Method::LoadWallet, json!({ "name": N }));
}

/// Items 2 and 3 up to the wallet-file screen: N nowhere.
pub fn to_screen(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
}

pub fn create(sc: &ScriptedCore) {
    sc.reply(Method::CreateWallet, json!({ "name": N, "warning": "" }));
}

/// Items 4 and 5 (`scanning` false) and `listdescriptors` holding `present`.
pub fn items_4_5(sc: &ScriptedCore, present: &[String]) {
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ListDescriptors, listdescriptors(present));
    // A descriptor missing: the run finds its first import's start before item 6 (MOH R4).
    if desc_texts(&descriptors())
        .iter()
        .any(|d| !present.contains(d))
    {
        start_block(sc);
    }
}

/// MOH R4: a first import with no birth and no month starts at the network's floor (signet,
/// 300,000: the session tip is above it): the one block asked for its median time, the
/// import's timestamp.
pub fn start_block(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockHash, json!(format!("{:064x}", 300_000)));
    sc.reply(
        Method::GetBlockHeader,
        json!({ "height": 300_000, "mediantime": TIP_TIME }),
    );
}

/// MOH 5.3: the birth observation at the end of a first scan that started at the floor: the tip,
/// no transaction, the block T - 144 that dates the birth it rolls to.
pub fn observe_empty(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    sc.reply(
        Method::ListSinceBlock,
        json!({ "transactions": [], "removed": [], "lastblock": TIP_HASH }),
    );
    sc.reply(
        Method::GetBlockHash,
        json!(format!("{:064x}", TIP_HEIGHT - 144)),
    );
    sc.reply(
        Method::GetBlockHeader,
        json!({ "height": TIP_HEIGHT - 144, "mediantime": TIP_TIME - 144 * 600 }),
    );
}

/// Item 6 for `missing` descriptors in one call, then item 7 with no pass.
pub fn import_all(sc: &ScriptedCore, missing: usize) {
    import_all_to_cookie(sc, missing);
    observe_empty(sc);
}

/// [`import_all`] up to item 7's last reply: the cookie read comes next (script it, then the
/// observation).
pub fn import_all_to_cookie(sc: &ScriptedCore, missing: usize) {
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::ImportDescriptors, import_ok(missing));
    sc.reply(Method::GetWalletInfo, walletinfo(0));
}

/// Item 5a's pass with no second pass.
pub fn rescan_5a(sc: &ScriptedCore) {
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    sc.reply(Method::RescanBlockchain, rescan_ok());
    sc.reply(Method::GetWalletInfo, walletinfo(0));
    observe_empty(sc);
}

/// A whole first run on a loaded N with nothing in it: import, Watching (E13).
pub fn script_import_run(sc: &ScriptedCore) {
    listed(sc);
    items_4_5(sc, &[]);
    import_all(sc, descriptors().len());
}

/// A whole run from "Rescan the chain" (row E35) on a loaded N holding
/// every descriptor: item 5c's rescan, Watching (E36, E13).
pub fn script_rescan_run(sc: &ScriptedCore) {
    listed(sc);
    items_4_5(sc, &desc_texts(&descriptors()));
    rescan_5a(sc);
}

/// A whole run on a loaded N holding every descriptor, "scanned" held:
/// Watching with no call after `listdescriptors` (E12).
pub fn script_watching_run(sc: &ScriptedCore) {
    listed(sc);
    items_4_5(sc, &desc_texts(&descriptors()));
}

/// "Rescan the chain" (row E35), run on this thread.
pub fn rescan_now(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut core = sc.clone();
    m.rescan(node, &mut core, &CLOCK, Duration::ZERO).unwrap();
}

/// "Watch this Refugium" (row E5), run on this thread.
pub fn watch(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut core = sc.clone();
    m.watch(node, &mut core, &CLOCK, Duration::ZERO).unwrap();
}

/// Try again, Retry or Check again (row E6), run on this thread.
pub fn again(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut core = sc.clone();
    m.again(node, &mut core, &CLOCK, Duration::ZERO).unwrap();
}

/// "Create the wallet" (row E7), run on this thread.
pub fn create_the_wallet(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore) {
    let mut core = sc.clone();
    m.create_the_wallet(node, &mut core, &CLOCK, Duration::ZERO)
        .unwrap();
}

/// The restore set checked and watched to Watching by an import (row E13):
/// "scanned" held, kept results, the session's setup.
pub fn watching() -> (RestoreModel, Node, ScriptedCore) {
    watching_with(check)
}

/// [`watching`] on the constructed outcome (no mr call).
pub fn watching_fast() -> (RestoreModel, Node, ScriptedCore) {
    watching_with(check_fast)
}

fn watching_with(
    check: fn(&mut RestoreModel, &mut Node, &ScriptedCore),
) -> (RestoreModel, Node, ScriptedCore) {
    watching_model(restore_set(), check)
}

/// [`watching`] on the constructed outcome, for the model `m`.
pub fn watching_model(
    mut m: RestoreModel,
    check: fn(&mut RestoreModel, &mut Node, &ScriptedCore),
) -> (RestoreModel, Node, ScriptedCore) {
    let (mut node, sc) = connected();
    check(&mut m, &mut node, &sc);
    script_import_run(&sc);
    watch(&mut m, &mut node, &sc);
    assert_eq!(
        m.step6(&node, Duration::ZERO).state,
        restore::Step6State::Watching
    );
    assert!(m.scanned(&node));
    assert!(m.kept(&node).is_some());
    (m, node, sc)
}

// ---- fake jobs (their models are D23-6's and D23-7's) ------------------------------

/// A fake job of `kind` whose first call gets `reply`; returns the reply it gave.
pub fn fake_job(
    node: &mut Node,
    sc: &ScriptedCore,
    kind: JobKind,
    method: Method,
    reply: Result<Value, Failure>,
) -> Result<(), refugium_node::reply::Reply> {
    let ticket = node.begin_job(kind).unwrap();
    match reply {
        Ok(v) => sc.reply(method, v),
        Err(f) => sc.fail(method, f),
    };
    let mut core = sc.clone();
    let r = {
        let mut run = JobRun::new(&ticket, &mut core, &CLOCK);
        let r = run.call(None, method, vec![]).map(|_| ());
        let end = run.end();
        node.finish_job(ticket, end);
        r
    };
    sc.clear();
    r
}

/// The jobs that read the tip first, as fake jobs here.
pub const FAKE_JOBS: [JobKind; 3] = [JobKind::BalanceRead, JobKind::ReceiveRead, JobKind::Build];

// ---- Create: the §8.3 example, minted on the real mr ------------------------------

/// UI §8.3's example with its two key records (D23-3's `example()`).
pub fn create_example() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let p = m.people();
    m.set_person_name(p[0], "Ann");
    m.set_person_name(p[1], "Ben");
    m.set_sibling_tick(true);
    m.type_keys_by_hand();
    m.edit_key(0, REC0);
    m.edit_key(1, REC1);
    m
}

/// Press Mint with a tip read that passes at the API spec's tip; the card
/// minted has set id `set_id` (a constructed `Outcome`).
pub fn mint(m: &mut CreateModel, node: &mut Node, sc: &ScriptedCore, set_id: &'static str) {
    sc.reply(Method::GetBlockchainInfo, tip_reply(TIP_HEIGHT, TIP_TIME));
    let mut core = sc.clone();
    big(|| m.mint(node, &mut core, &CLOCK, &MintApi(set_id))).unwrap();
    sc.clear();
    assert_eq!(m.minted().map(|c| c.set_id.as_str()), Some(set_id));
}

// ---- a live run --------------------------------------------------------------------

enum Msg {
    P(Progress),
    Done(Box<RunDone>),
}

/// A run on its own thread; the test feeds its progress to the model.
pub struct Live {
    rx: Receiver<Msg>,
    handle: Option<JoinHandle<()>>,
    done: Option<RunDone>,
    /// The script's call count when the run started, then at the latest
    /// `wait_call`: a wait is for a call after it.
    seen: usize,
}

impl Live {
    /// Start a run `begin` gives (E5, E6 or E7), on the scripted Core.
    pub fn start(
        m: &mut RestoreModel,
        node: &mut Node,
        sc: &ScriptedCore,
        begin: impl FnOnce(&mut RestoreModel, &mut Node) -> Result<RunCall, Gate>,
    ) -> Live {
        let call = begin(m, node).unwrap();
        let seen = sc.calls().len();
        let (tx, rx) = channel();
        let mut core = sc.clone();
        let handle = std::thread::spawn(move || {
            let ptx = tx.clone();
            let done = restore::run_watch(call, &mut core, &CLOCK, &mut |p| {
                let _ = ptx.send(Msg::P(p));
            });
            let _ = tx.send(Msg::Done(Box::new(done)));
        });
        Live {
            rx,
            handle: Some(handle),
            done: None,
            seen,
        }
    }

    /// Feed every progress event that has arrived, stamped `now`.
    pub fn pump(&mut self, m: &mut RestoreModel, now: Duration) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::P(p) => m.run_progress(p, now),
                Msg::Done(d) => self.done = Some(*d),
            }
        }
    }

    /// Wait until the script has received `count` calls (or events), feeding
    /// progress stamped `now`; the run's progress for them has then arrived.
    pub fn wait_events(
        &mut self,
        sc: &ScriptedCore,
        count: usize,
        m: &mut RestoreModel,
        now: Duration,
    ) {
        let until = Instant::now() + Duration::from_secs(20);
        while sc.events().len() < count {
            assert!(
                Instant::now() < until,
                "the run did not reach event {count}: {:?}",
                sc.calls()
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        // The progress a run reports before a call is sent before the call.
        self.pump(m, now);
    }

    /// Wait until the script's last call is `method`, a call this run made
    /// after the latest wait, feeding progress.
    pub fn wait_call(
        &mut self,
        sc: &ScriptedCore,
        method: Method,
        m: &mut RestoreModel,
        now: Duration,
    ) {
        let until = Instant::now() + Duration::from_secs(20);
        while sc.calls().len() <= self.seen || sc.calls().last() != Some(&method) {
            assert!(
                Instant::now() < until,
                "the run did not reach {method:?}: {:?}",
                sc.calls()
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        self.seen = sc.calls().len();
        self.pump(m, now);
    }

    /// Wait for the run's end and give it to the model.
    pub fn finish(mut self, m: &mut RestoreModel, node: &mut Node, now: Duration) {
        if let Some(h) = self.handle.take() {
            h.join().unwrap();
        }
        self.pump(m, now);
        let done = self.done.take().expect("the run ended");
        m.finish_run(node, done);
    }
}
