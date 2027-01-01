//! Plan lane D23, D23-4, `restore_check.rs`: Restore steps 1 to 5 (UI spec
//! §12.1: the step rail, "What each field accepts", "Step 5, Check" and its
//! state table S5-1 to S5-5) on the real `api::verify` and `api::export`, on
//! the signet test wallets only, over a scripted Core (plan "Test seams").
//!
//! The model is `refugium_view::restore`; each test drives it as the screens
//! do and reads back what the screens show. Every mr call runs on a thread
//! with `STACK_BYTES` of stack (UI §4.1.1), as the GUI's worker does.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/family.rs"]
mod family;
#[path = "support/private_keys.rs"]
mod private_keys;
#[allow(dead_code)]
mod support;
/// Step 6's scripted replies, for T-36's watch leg.
mod watch_support;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mr_codec::api::{
    self, ExportRequest, Failure as MrFailure, Io, Network as MrNetwork, Outcome, Report,
    SeatCheckRequest, VerifyRequest, WatchDescriptor,
};
use mr_codec::seatcheck;
use refugium_node::core::{Failure, Method};
use refugium_node::fake::ScriptedCore;
use refugium_node::job::{JobKind, JobRun};
use refugium_node::node::{Clock, Network, Node, NodeState, Tip};
use refugium_view::balance::BalanceModel;
use refugium_view::create::CreateModel;
use refugium_view::mr_panel::{self, CallState};
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::restore::{self, Call as Which, RestoreApi, RestoreModel, Step5State};
use refugium_view::saveload::file::{OpenFile, OsRandom, SaveServices, StdOps};
use refugium_view::saveload::format::{
    KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_PLATE, KIND_SEAT_CHECK, KdfParams, Password, Record,
};
use refugium_view::saveload::model::{OpenDialog, SaveSession};
use refugium_view::send::SendModel;
use serde_json::{Value, json};
use support::{CARD, PLATE0, PLATE1, SC0, SC1, TIP_HEIGHT, TIP_TIME};

// ---- fixtures ---------------------------------------------------------------

/// This computer's clock in these tests: 296 seconds after the API spec's tip
/// time, so check 7 passes on a reply whose `time` is `NOW`.
const NOW: u64 = 1_790_986_000;

/// The API spec's tip (§8.2): 324,700 / 1,790,985,704.
const TIP: Tip = Tip {
    blocks: TIP_HEIGHT as u64,
    mediantime: TIP_TIME as u64,
};

/// The restore set's set id and card digest (API spec §8.3; `mr verify` at
/// 922027fe prints them).
const SET_ID: &str = "52f7710efc8c50c5";
const DIGEST: &str = "0af3092ecc3e776c";

/// `CARD` with its last character changed (`l` to `q`): the checksum fails.
const MISTYPED: &str =
    "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7q";

/// Another wallet's key at seat @1's path, as an mk1 plate that carries the
/// card's declared fingerprint for seat @1 (`5d388376`): bacon's key at
/// m/270028'/1'/1' (`m15_offline::record("bacon", 1)`, mnemonic-refugium
/// 922027fe, `crates/mr-cli/tests/m15_offline.rs`: the word's 24-word seed,
/// no passphrase, `xpub_at(m/270028'/1'/1')` on Signet), made with mk 0.24.0:
/// `mk encode --xpub tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn
/// --origin-fingerprint 5d388376 --origin-path "m/270028'/1'/1'"
/// --untied` (`PLATE1` is zebra's key and fingerprint with `--tie 55269b14`,
/// as the restore set's kit notes give it). Its
/// seat check at seat @1 is sc:9f9d-1158-58e5-f9b0-2292-0f83-f84c-4f2c, not
/// `SC1`'s. FOLLOWUPS `gui-plan-d23-r1-deferred-minors` tests M-5; D23-4
/// STOP 1.
const OTHER1: &str = "mk1ppx6gcpqp3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eutaeeczv8643wv3ac7hy3jw6n7cn2tjguhk9zvwrcfey3zxzkzr9dnl2c9x mk1ppx6gcppf5c3cwec6s9kvwgztr42ay2tjwez4y0u3v37q592v906dvfp279karrgsutswce57y7ndyv8eu92qvwm4kasksp66";

/// The same key as an mk1 plate with its own fingerprint (`9a6a2580`):
/// the same command with `--origin-fingerprint 9a6a2580`. The restore set's
/// card declares fingerprints, so mr refuses it at seat @1 with or without
/// a seat check (D23-4 STOP 1).
const FOREIGN1: &str = "mk1ppufxrpqpjdx5fvqlcpue0vssqygrqyqsqygrqyqsqyqgdv8eutaeeczv8643wv3ac7hy3jw6n7cn2tjguhk9zvwrcfeys3kwu3ft0tplurz mk1ppufxrppf5c3cwec6s9kvwgztr42ay2tjwez4y0u3v37q592v906dvfp279karrgsutswce57y77ynpnxgnkl9p4n6fj9m9cc";

/// Seat @0's key record (API spec §8.2's `REC0` without its `@0=` label).
const RECORD0: &str = "[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";

const CHECK_LINE: &str = "mr is checking this Refugium. Restore's Refugium plate, key plates and seat checks can change when it ends.";
const CHECKED: &str = "mr checked the Refugium plate, the key plates and every seat.";
const NOT_TIED: &str = "mr checked the Refugium plate and the key plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again.";
const NOTHING: &str = "mr found nothing to watch for this Refugium and these keys.";
/// `plate_refusal`'s words after "Entry <n> is " (spec section 11).
const NOT_A_KEY: &str = "not a key: a key plate begins with mk1, the line from the kit notes with seat key:, and a key from a signing device with [.";
const BARE_REASON: &str = "the fingerprint and path in front of the key are missing";
const NO_KEY_REASON: &str =
    "the key after `]` is missing: scan or paste the brackets and the key together";
const CUT_REASON: &str = "the xpub does not read as an xpub (a character is mistyped, so its checksum fails): copy it again from the signer";
const RESTORE_KEYS_LEGEND: &str = "`--keys` is the field Key plate.";
const RESTORE_SEEDS_LEGEND: &str = "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate instead.";

fn waits(state: &str) -> String {
    format!("Check waits for a synced node (Node: {state}).")
}

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

const CLOCK: FixedClock = FixedClock(NOW);

/// A `getblockchaininfo` result.
fn chain_info(chain: &str, blocks: u64, headers: u64, time: u64, mediantime: u64) -> Value {
    json!({
        "chain": chain,
        "blocks": blocks,
        "headers": headers,
        "time": time,
        "mediantime": mediantime,
        "initialblockdownload": false,
        "pruned": false,
        "signet_challenge": "512103ad",
    })
}

/// A tip read that passes checks 5 to 7.
fn tip_reply(blocks: u64, mediantime: u64) -> Value {
    chain_info("signet", blocks, blocks, NOW, mediantime)
}

fn resolve() -> PathBuf {
    PathBuf::from("/nonexistent/signet/.cookie")
}

/// Run one Connect on `node` with what `sc`'s script holds.
fn connect(node: &mut Node, sc: &ScriptedCore) {
    let f = sc.factory();
    node.connect_with(&f, &CLOCK, &resolve).unwrap();
}

/// A node a Connect gave Synced, its tip at `blocks` (the session tip).
fn connected(blocks: u64) -> (Node, ScriptedCore) {
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(blocks, TIP_TIME as u64),
    );
    let mut node = Node::new(Network::signet(), resolve());
    connect(&mut node, &sc);
    assert_eq!(node.state(), &NodeState::Synced);
    (node, sc)
}

/// A fresh Connect on the same node that gives Synced (row E25).
fn reconnect(node: &mut Node) {
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        tip_reply(100, TIP_TIME as u64),
    );
    connect(node, &sc);
    assert_eq!(node.state(), &NodeState::Synced);
}

/// The Core calls the script got after its Connect's (getnetworkinfo,
/// getblockchaininfo, listwallets).
fn calls_after_connect(sc: &ScriptedCore) -> Vec<Method> {
    sc.calls().into_iter().skip(3).collect()
}

/// Runs `f` on a thread with `STACK_BYTES` of stack (UI §4.1.1).
fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// What one `api::verify` call was given.
#[derive(Clone, Debug)]
struct VerifyCall {
    network: MrNetwork,
    card: Vec<String>,
    digest: Option<String>,
    keys: Vec<String>,
    seat_checks: SeatCheckRequest,
    /// The Core calls made before this call (the script's count).
    core_calls_before: usize,
}

/// What one `api::export` call was given.
#[derive(Clone, Debug)]
struct ExportCall {
    network: MrNetwork,
    card: Vec<String>,
    keys: Vec<String>,
    height: Option<u32>,
    time: Option<u32>,
}

/// A constructed `Outcome` the recorder returns instead of calling mr.
enum Fake {
    /// Code 0 with no descriptor.
    Code0Empty,
    /// Code 1, the failure line `mr: <message>`.
    Refused(&'static str),
    /// Code 2, the failure line `mr: <message>`.
    Usage(&'static str),
}

/// `api::verify` and `api::export`, recorded; a queued `Fake` answers an
/// export instead of mr.
#[derive(Default)]
struct Recorder {
    verifies: Mutex<Vec<VerifyCall>>,
    exports: Mutex<Vec<ExportCall>>,
    export_fakes: Mutex<VecDeque<Fake>>,
    /// The scripted Core whose calls `core_calls_before` counts.
    core: Mutex<Option<ScriptedCore>>,
}

impl Recorder {
    fn watching(sc: &ScriptedCore) -> Recorder {
        let r = Recorder::default();
        *r.core.lock().unwrap() = Some(sc.clone());
        r
    }
    fn verifies(&self) -> Vec<VerifyCall> {
        self.verifies.lock().unwrap().clone()
    }
    fn exports(&self) -> Vec<ExportCall> {
        self.exports.lock().unwrap().clone()
    }
    fn fake_export(&self, f: Fake) {
        self.export_fakes.lock().unwrap().push_back(f);
    }
}

impl RestoreApi for Recorder {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        let core_calls_before = self
            .core
            .lock()
            .unwrap()
            .as_ref()
            .map_or(0, |c| c.calls().len());
        self.verifies.lock().unwrap().push(VerifyCall {
            network,
            card: req.card.clone(),
            digest: req.digest.clone(),
            keys: req.keys.keys.clone(),
            seat_checks: req.seat_checks.clone(),
            core_calls_before,
        });
        api::verify(req, network, io)
    }

    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        self.exports.lock().unwrap().push(ExportCall {
            network,
            card: req.card.clone(),
            keys: req.keys.keys.clone(),
            height: req.height,
            time: req.time,
        });
        let fake = self.export_fakes.lock().unwrap().pop_front();
        match fake {
            None => api::export(req, network, io),
            Some(Fake::Code0Empty) => Outcome {
                report: Report::default(),
                result: Ok((0, Vec::new())),
            },
            Some(Fake::Refused(m)) => Outcome {
                report: Report::default(),
                result: Err(MrFailure::invalid(m)),
            },
            Some(Fake::Usage(m)) => Outcome {
                report: Report::default(),
                result: Err(MrFailure::usage(m)),
            },
        }
    }
}

/// A model with these card lines, plate entries and seat-check entries.
fn model(card: &str, plates: &[&str], seat_checks: &[&str]) -> RestoreModel {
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

/// The restore set of API spec §8.3: `CARD`, `@0=PLATE0`, `@1=PLATE1`,
/// `SC0`, `SC1`.
fn restore_set() -> RestoreModel {
    model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1],
    )
}

/// Press Check with a tip read that passes at `tip` (it is queued whether or
/// not the Check reads it; `sc.clear()` drops it after).
fn check_at(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore, api: &Recorder, tip: Tip) {
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(tip.blocks, tip.mediantime),
    );
    let mut core = sc.clone();
    big(|| m.check(node, &mut core, &CLOCK, api)).unwrap();
    sc.clear();
}

/// Press Check at the API spec's tip.
fn check(m: &mut RestoreModel, node: &mut Node, sc: &ScriptedCore, api: &Recorder) {
    check_at(m, node, sc, api, TIP);
}

/// A node `Node not reachable` after a reply of row R12 (or another of R1 to
/// R4, R13) to a fake Balance read.
fn balance_read_fails(node: &mut Node, sc: &ScriptedCore, failure: Failure) {
    let ticket = node.begin_job(JobKind::BalanceRead).unwrap();
    let mut core = sc.clone();
    sc.fail(Method::GetBlockchainInfo, failure);
    let mut run = JobRun::new(&ticket, &mut core, &CLOCK);
    assert!(run.call(None, Method::GetBlockchainInfo, vec![]).is_err());
    let end = run.end();
    node.finish_job(ticket, end);
    assert_eq!(node.state().name(), "Node not reachable");
}

/// The last line of verify's stdout, from step 5's verify panel.
fn verify_last_line(m: &RestoreModel, node: &Node) -> String {
    let s = m.step5(node);
    let p = s
        .panels
        .iter()
        .find(|p| p.call == Which::Verify)
        .expect("verify's panel");
    p.stdout.last().cloned().unwrap_or_default()
}

fn panel_text(p: &restore::CallPanel) -> String {
    p.shown.panel().copy_all()
}

// ---- What each field accepts --------------------------------------------------

#[test]
fn restore_card_line_mr1() {
    // A card line followed by an mk1 plate's string pasted into Refugium plate strings.
    let mut m = RestoreModel::new();
    assert!(!m.edit_card(&format!("{CARD}\n{}", PLATE0.split(' ').next().unwrap())));
    let refusals = m.card_refusals();
    assert_eq!(
        refusals,
        ["Line 2 is not a Refugium plate string: a Refugium plate string begins with mr1."]
    );
    assert_eq!(refusals[0], restore::card_line_refusal(2));
    // Not echoed: the refusal quotes nothing of the line.
    assert!(!refusals[0].contains("mk1"));
    // Not kept: no request value comes from it.
    assert_eq!(m.card_values(), [CARD]);
    // A seat check pasted there is refused the same way.
    assert!(!m.edit_card(SC0));
    assert_eq!(
        m.card_refusals(),
        ["Line 1 is not a Refugium plate string: a Refugium plate string begins with mr1."]
    );
    assert!(m.card_values().is_empty());
    // Either case passes.
    assert!(!m.edit_card(&CARD.to_uppercase()));
    assert!(m.card_refusals().is_empty());
    assert_eq!(m.card_values(), [CARD.to_uppercase()]);
    assert!(!m.edit_card(&format!("Mr1{}", &CARD[3..])));
    assert!(m.card_refusals().is_empty());
}

#[test]
fn restore_card_capitals_and_spaces() {
    let upper = CARD.to_uppercase();
    // The card in groups of four, one space between groups.
    let grouped: String = CARD
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    let mut m = RestoreModel::new();
    m.edit_card(&grouped);
    assert!(m.card_refusals().is_empty());
    assert_eq!(
        m.card_values(),
        [grouped.as_str()],
        "spaces passed as typed"
    );
    // Capitals pass to mr, and verify passes on them.
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = model(
        &upper,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1],
    );
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(api.verifies()[0].card, [upper.as_str()]);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    assert_eq!(verify_last_line(&m, &node), "verify: passed");
    // Grouped capitals too.
    let mut m = model(
        &grouped.to_uppercase(),
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1],
    );
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(api.verifies()[1].card, [grouped.to_uppercase()]);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
}

#[test]
fn restore_blank_lines() {
    let m = model(
        &format!("\n   \n{CARD}\n\t\n"),
        &["", PLATE0, "   \n "],
        &["", SC0, " "],
    );
    assert!(m.card_refusals().is_empty(), "a blank line is not refused");
    assert_eq!(m.card_values(), [CARD]);
    for i in 0..3 {
        assert_eq!(m.plate_refusal(i), None, "entry {i}");
    }
    assert_eq!(m.plate_values(), [PLATE0]);
    for i in 0..3 {
        assert_eq!(m.seat_check_refusal(i), None, "entry {i}");
    }
    assert_eq!(m.seat_check_values(), [seatcheck::parse(SC0).unwrap()]);
    assert!(
        m.continue_enabled(4),
        "an empty entry does not hold Continue"
    );
    let r = m.verify_request().unwrap();
    assert_eq!(r.card, [CARD]);
    assert_eq!(r.keys.keys, [PLATE0]);
    assert_eq!(r.seat_checks.seat_check.len(), 1);
}

#[test]
fn restore_digest_field() {
    const TEXT: &str = "A Refugium digest is 16 characters, 0 to 9 and a to f, as your kit notes print it after 'card digest'.";
    assert_eq!(restore::DIGEST_REFUSAL, TEXT);
    let mut m = RestoreModel::new();
    for ok in [
        DIGEST,
        "0AF3092ECC3E776C",
        "0af3 092e cc3e 776c",
        " 0AF3 092e\tCC3E 776c ",
    ] {
        assert!(!m.edit_digest(ok));
        assert_eq!(m.digest_refusal(), None, "{ok:?}");
        assert!(m.digest_value().is_some(), "{ok:?}");
    }
    for bad in [
        "0af3092ecc3e776",
        "0af3092ecc3e776cc",
        "0af3092ecc3e776g",
        "0af3-092e-cc3e-776c",
        "card digest 0af3",
    ] {
        assert!(!m.edit_digest(bad));
        assert_eq!(m.digest_refusal(), Some(TEXT), "{bad:?}");
        assert_eq!(m.digest_value(), None, "{bad:?}");
    }
}

#[test]
fn restore_digest_sent_without_spaces() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    m.edit_digest("0af3 092e cc3e 776c");
    assert_eq!(m.digest_value().as_deref(), Some(DIGEST));
    assert_eq!(m.verify_request().unwrap().digest.as_deref(), Some(DIGEST));
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(api.verifies()[0].digest.as_deref(), Some(DIGEST));
    assert_eq!(m.step5(&node).state, Step5State::Checked);
}

#[test]
fn restore_digest_empty_allowed() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    for empty in ["", "   "] {
        m.edit_digest(empty);
        assert_eq!(m.digest_refusal(), None);
        assert_eq!(m.digest_value(), None);
        assert_eq!(m.verify_request().unwrap().digest, None);
    }
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(api.verifies()[0].digest, None);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
}

/// rw-walkd-open-in-restore-no-plates: with the card and no key plate, Check still checks
/// the card, and in place of mr's export refusal (command-line flags) says what to type.
#[test]
fn check_with_no_key_plate_says_what_to_type() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = model(CARD, &[], &[]);
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    let shown = format!("{:?}{:?}", s.lead, s.panels);
    assert!(!shown.contains("--keys"), "{shown}");
    assert_eq!(
        s.lead,
        [
            "To watch this wallet, type or paste the key plates' mk1 strings at step 3, then run Check again."
        ]
    );
    assert_eq!(s.panels.len(), 1, "verify's panel stays");
    assert_eq!(s.panels[0].call, Which::Verify);
    assert!(s.card_digest.is_some(), "the card is still checked");
    let watch = m.watch_gate(&node);
    assert!(!watch.enabled);
    assert_eq!(watch.reason, None);
}

#[test]
fn restore_set_id_in_digest() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    m.edit_digest(SET_ID);
    assert_eq!(m.digest_refusal(), None, "16 hex digits pass the field");
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    let line = format!(
        "mr: the card digest is {DIGEST}, not {SET_ID}: {SET_ID} is this card's set id, not its \
         digest: give it with `--set-id`"
    );
    assert_eq!(s.lead, [line]);
    let p = &s.panels[0];
    assert_eq!(p.call, Which::Verify);
    assert!(
        p.legend
            .contains(&"`--set-id`: this version does not ask for it.")
    );
    assert!(api.exports().is_empty(), "export not run");
}

#[test]
fn restore_plate_entries() {
    let m = model(
        "",
        &[
            PLATE0,
            &format!("@1={PLATE1}"),
            &PLATE0.to_uppercase(),
            &PLATE1.replace(' ', "\n"),
        ],
        &[],
    );
    for i in 0..4 {
        assert_eq!(m.plate_refusal(i), None, "entry {i}");
    }
    assert_eq!(
        m.plate_values(),
        [
            PLATE0.to_owned(),
            format!("@1={PLATE1}"),
            PLATE0.to_uppercase(),
            PLATE1.to_owned(),
        ]
    );
    // A key from a signing device (kits slice 1 spec section 11) is kept,
    // with or without a seat label.
    for entry in [
        RECORD0.to_owned(),
        format!("@0={RECORD0}"),
        format!("@12={RECORD0}"),
    ] {
        let m = model("", &[PLATE0, &entry], &[]);
        assert_eq!(m.plate_refusal(1), None, "{entry:?}");
        assert_eq!(m.plate_values(), [PLATE0.to_owned(), entry]);
    }
    let not_plate = |n: usize| format!("Entry {n} is {NOT_A_KEY}");
    for (entry, want) in [
        (
            "tpubDCCa6we38HRkaGX8Xt358".to_owned(),
            device_refusal("Entry 2", BARE_REASON),
        ),
        (SC0.to_owned(), not_plate(2)),
        (CARD.to_owned(), not_plate(2)),
        ("@=mk1qpe88".to_owned(), not_plate(2)),
    ] {
        let m = model("", &[PLATE0, &entry], &[]);
        assert_eq!(m.plate_refusal(0), None);
        assert_eq!(m.plate_refusal(1), Some(want), "{entry:?}");
        assert_eq!(restore::plate_refusal(2), not_plate(2));
        assert_eq!(m.plate_values(), [PLATE0], "{entry:?} is not kept");
    }
}

#[test]
fn restore_seat_check_entries() {
    let want = seatcheck::parse(SC0).unwrap();
    for typed in [
        SC0.to_owned(),
        format!("`--seat-check {SC0}`"),
        format!("--seat-check {SC0}"),
        format!("`{SC0}`"),
        format!("  `--seat-check   {SC0}`  "),
        format!(
            "set 52f7710efc8c50c5, seat @0's seat check: `--seat-check {SC0}` (give it to every \
             `mr member`, `mr address`, `mr verify` and `mr export`; compare it with the seat \
             holder's before the first deposit)"
        ),
        format!("`--seat-check {SC0}"),
        format!("set 52f7710efc8c50c5, seat @0's seat check: `--seat-check {SC0}"),
    ] {
        let m = model("", &[], &[&typed]);
        assert_eq!(m.seat_check_refusal(0), None, "{typed:?}");
        assert_eq!(
            m.seat_check_values(),
            std::slice::from_ref(&want),
            "{typed:?}"
        );
        assert!(m.continue_enabled(4), "{typed:?}");
    }
    for bad in [
        "sc:c400",
        "`--seat-check @0=sc:zz`",
        "52f7710e:@0=sc:c400-b6d1",
    ] {
        let stripped = bad
            .trim_matches('`')
            .strip_prefix("--seat-check ")
            .unwrap_or(bad.trim_matches('`'));
        let err = seatcheck::parse(stripped).unwrap_err();
        let mut m = model("", &[], &[SC1]);
        let i = m.add_seat_check();
        m.edit_seat_check(i, bad);
        assert_eq!(m.seat_check_refusal(i).as_deref(), Some(err), "{bad:?}");
        assert!(!m.continue_enabled(4), "{bad:?}: Continue disabled");
        assert_eq!(m.seat_check_values(), [seatcheck::parse(SC1).unwrap()]);
        // Corrected: Continue enabled again.
        m.edit_seat_check(i, SC0);
        assert!(m.continue_enabled(4));
    }
}

#[test]
fn restore_seat_check_many() {
    let line = |i: u8| {
        format!(
            "set 52f7710efc8c50c5, seat @{i}'s seat check: `--seat-check {SC0}` (give it to every \
             `mr member`, `mr address`, `mr verify` and `mr export`; compare it with the seat \
             holder's before the first deposit)"
        )
    };
    let two = format!("{} {}", line(0), line(1));
    let m = model("", &[], &[&two]);
    assert_eq!(
        m.seat_check_refusal(0),
        Some(
            "This entry holds more than one seat check: give one per entry, with Add another."
                .to_owned()
        )
    );
    assert!(!m.continue_enabled(4));
    for mixed in [
        format!("{SC1} {}", line(0)),
        format!("{} --seat-check {SC1}", line(0)),
        format!("--seat-check {SC0} --seat-check {SC1}"),
    ] {
        let m = model("", &[], &[&mixed]);
        assert_eq!(
            m.seat_check_refusal(0).as_deref(),
            Some(
                "This entry holds more than one seat check: give one per entry, with Add another."
            ),
            "{mixed:?}"
        );
        assert!(!m.continue_enabled(4), "{mixed:?}");
    }
}

#[test]
fn restore_request_fields_exhaustive() {
    let mut m = restore_set();
    m.edit_digest(DIGEST);
    let v = m.verify_request().unwrap();
    let VerifyRequest {
        card,
        seat_lines,
        set_id,
        digest,
        against,
        keys,
        seeds,
        seat_checks,
        chain,
        hot_record,
        hot_key,
        hot_parent_passphrase,
        passphrase,
        passphrase_flag,
        hot_parent_fp,
        sibling,
        sibling_keys,
        bundle_card,
        retire_child,
        compromised,
        first_hot_child,
        hot_on,
        card_order,
        key_owner,
    } = &v;
    assert_eq!(*card, [CARD]);
    assert_eq!(digest.as_deref(), Some(DIGEST));
    assert_eq!(keys.keys, [format!("@0={PLATE0}"), format!("@1={PLATE1}")]);
    assert_eq!(keys.keys_file, None);
    assert_eq!(
        seat_checks.seat_check,
        [
            seatcheck::parse(SC0).unwrap(),
            seatcheck::parse(SC1).unwrap()
        ]
    );
    // Every other field keeps its default (API spec §3.6).
    assert_eq!(*seat_lines, None);
    assert_eq!(*set_id, None);
    assert_eq!(*against, None);
    assert!(seeds.seeds.is_empty());
    assert!(seeds.seed_language.is_empty());
    assert!(seeds.accept_seed_language.is_empty());
    assert!(chain.card.is_empty());
    assert_eq!(*hot_record, None);
    assert!(hot_key.is_empty());
    assert_eq!(*hot_parent_passphrase, None);
    assert!(passphrase.is_empty());
    assert!(passphrase_flag.is_empty());
    assert_eq!(*hot_parent_fp, None);
    assert!(sibling.is_empty());
    assert!(sibling_keys.is_empty());
    assert!(bundle_card.is_empty());
    assert!(retire_child.is_empty());
    assert!(compromised.is_empty());
    assert!(first_hot_child.is_empty());
    assert!(hot_on.is_empty());
    assert!(card_order.is_empty());
    assert!(key_owner.is_empty());

    let e = m.export_request(TIP).unwrap();
    let ExportRequest {
        card,
        more,
        keys,
        seeds,
        height,
        time,
        horizon,
        epochs,
        exhaustive,
        next,
        history,
        child,
        try_seatings,
        heir_file,
        no_child_discovery,
        accept_unconfirmed_seeds,
        passphrase,
        passphrase_flag,
        seat_checks,
    } = &e;
    assert_eq!(*card, [CARD]);
    assert_eq!(keys.keys, [format!("@0={PLATE0}"), format!("@1={PLATE1}")]);
    assert_eq!(keys.keys_file, None);
    assert_eq!(seat_checks.seat_check.len(), 2);
    assert_eq!(*height, Some(TIP_HEIGHT));
    assert_eq!(*time, Some(TIP_TIME));
    assert!(more.is_empty());
    assert!(seeds.seeds.is_empty());
    assert!(seeds.seed_language.is_empty());
    assert!(seeds.accept_seed_language.is_empty());
    assert_eq!(*horizon, None);
    assert_eq!(*epochs, None);
    assert!(!*exhaustive);
    assert!(next.is_empty());
    assert!(!*history);
    assert!(child.is_empty());
    assert_eq!(*try_seatings, None);
    assert_eq!(*heir_file, None);
    assert!(!*no_child_discovery);
    assert!(!*accept_unconfirmed_seeds);
    assert!(passphrase.is_empty());
    assert!(passphrase_flag.is_empty());
}

// ---- Step 5, Check ---------------------------------------------------------------

/// Run through scripts/creator-sheet-drill.sh, which generates the fixture from
/// the mr-sitting renderer and passes it through the standalone offline reader.
#[test]
#[ignore = "requires the public kit exported by the standalone creator-sheet drill"]
fn restore_creator_photo_public_kit() {
    let bytes =
        std::fs::read_to_string(std::env::var_os("MR_CREATOR_TEST_PUBLIC_KIT").unwrap()).unwrap();
    assert!(bytes.starts_with("# Refugium public kit v1\n"));
    assert!(
        !bytes.contains("ms1")
            && !bytes.contains("passphrase")
            && !bytes.contains("refugium-sheet")
    );
    let mut m = RestoreModel::new();
    let (mut node, sc) = connected(100);
    m.scan_public_records(&node, &bytes).unwrap();
    assert_eq!(m.plate_values().len(), 2);
    assert_eq!(m.seat_check_values().len(), 2);
    check(&mut m, &mut node, &sc, &Recorder::default());
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    assert!(m.watch_gate(&node).enabled);
}

#[test]
fn check_s5_1_checked() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert_eq!(s.text, Some(CHECKED));
    assert_eq!(verify_last_line(&m, &node), "verify: passed");
    let w = m.watch_gate(&node);
    assert!(w.enabled, "{:?}", w.reason);
    assert_eq!(restore::WATCH_LABEL, "Watch this Refugium");
}

#[test]
fn check_s5_2_not_every_seat_tied() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0],
    );
    check(&mut m, &mut node, &sc, &api);
    let last = verify_last_line(&m, &node);
    assert!(last.starts_with("verify: passed, but "), "{last}");
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NotEveryTied);
    assert_eq!(
        m.rail_status(&node, 4),
        refugium_view::create::RailStatus::None
    );
    assert!(s.state.amber());
    assert_eq!(s.text, Some(NOT_TIED));
    assert!(m.watch_gate(&node).enabled);
}

#[test]
fn check_s5_3_nothing_to_watch() {
    // No fixture at 922027fe gives export code 0 with no descriptor on the
    // restore set: a constructed `Outcome`.
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    api.fake_export(Fake::Code0Empty);
    let mut m = restore_set();
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NothingToWatch);
    assert_eq!(s.text, Some(NOTHING));
    let calls: Vec<Which> = s.panels.iter().map(|p| p.call).collect();
    assert_eq!(calls, [Which::Verify, Which::Export]);
    assert!(!m.watch_gate(&node).enabled);
}

#[test]
fn check_s5_4_export_refused() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    // Code 1: §4.1.1's refusal state, for export.
    api.fake_export(Fake::Refused("export refuses this run"));
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::ExportRefused(CallState::Refused));
    assert_eq!(s.lead, ["mr: export refuses this run"]);
    assert_eq!(s.text, None);
    let calls: Vec<Which> = s.panels.iter().map(|p| p.call).collect();
    assert_eq!(
        calls,
        [Which::Verify, Which::Export],
        "verify's panel first"
    );
    assert_eq!(s.panels[0].shown.state(), CallState::Success);
    assert!(panel_text(&s.panels[0]).ends_with("verify: passed"));
    assert_eq!(panel_text(&s.panels[1]), "mr: export refuses this run");
    let w = m.watch_gate(&node);
    assert!(!w.enabled);
    assert_eq!(w.reason.as_deref(), Some(mr_panel::REFUSED_REASON));
    // Code 2: its usage state.
    api.fake_export(Fake::Usage("export: a usage error"));
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::ExportRefused(CallState::Usage));
    assert_eq!(s.lead, [mr_panel::USAGE_TEXT]);
    let calls: Vec<Which> = s.panels.iter().map(|p| p.call).collect();
    assert_eq!(calls, [Which::Verify, Which::Export]);
    assert!(!m.watch_gate(&node).enabled);
}

#[test]
fn check_missing_plate_refused_at_verify() {
    let (mut node, sc) = connected(100);
    let api = Recorder::watching(&sc);
    let mut m = model(CARD, &[&format!("@0={PLATE0}")], &[SC0, SC1]);
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    let line = s.lead.last().unwrap();
    assert!(
        line.starts_with(
            "mr: seat @1, letter P: no seed and no plate given: give seat @1's seed with \
             `--seeds` or its mk1 plate with `--keys`; "
        ),
        "{line}"
    );
    let p = &s.panels[0];
    assert_eq!(p.call, Which::Verify);
    assert_eq!(p.shown.panel().top(), [line.as_str()]);
    assert!(p.legend.contains(&RESTORE_KEYS_LEGEND), "{:?}", p.legend);
    assert!(p.legend.contains(&RESTORE_SEEDS_LEGEND), "{:?}", p.legend);
    assert_eq!(s.panels.len(), 1, "export not run");
    assert!(api.exports().is_empty());
    assert!(calls_after_connect(&sc).is_empty(), "no Core call");
    assert!(!m.watch_gate(&node).enabled);
}

#[test]
fn check_s5_5_verify_refused() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = model(
        MISTYPED,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1],
    );
    assert_eq!(
        m.rail_status(&node, 2),
        refugium_view::create::RailStatus::None
    );
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    assert_eq!(
        m.rail_status(&node, 2),
        refugium_view::create::RailStatus::None
    );
    let line = s.lead.last().unwrap();
    assert!(
        line.starts_with(
            "mr: the mr1 checksum does not verify (mr repair corrects up to 4 substituted \
             characters)"
        ),
        "{line}"
    );
    assert!(
        s.panels[0].legend.contains(
            &"`mr repair`: not part of this version: re-read the string from the steel and \
              type it again."
        ),
        "{:?}",
        s.panels[0].legend
    );
    assert_eq!(s.panels.len(), 1);
    assert!(api.exports().is_empty(), "export not run");
}

#[test]
fn check_set_id_and_digest_lines() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    m.edit_digest(DIGEST);
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert_eq!(restore::SET_ID_LABEL, "Set id");
    assert_eq!(restore::CARD_DIGEST_LABEL, "Refugium digest");
    assert_eq!(s.set_id.as_deref(), Some(SET_ID));
    assert_eq!(
        s.card_digest.as_deref(),
        Some(DIGEST),
        "the first such line"
    );
    let lines: Vec<String> = s.panels[0]
        .shown
        .panel()
        .lines()
        .iter()
        .map(|l| l.text.clone())
        .collect();
    assert!(lines.contains(&"card digest: matches".to_owned()));
    // With no digest typed, the same two lines and no "matches".
    let mut m = restore_set();
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.set_id.as_deref(), Some(SET_ID));
    assert_eq!(s.card_digest.as_deref(), Some(DIGEST));
    assert!(!panel_text(&s.panels[0]).contains("card digest: matches"));
}

#[test]
fn check_wrong_digest() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    m.edit_digest("0000000000000000");
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    assert_eq!(
        s.lead,
        [format!(
            "mr: the card digest is {DIGEST}, not 0000000000000000: this is not that engraving"
        )]
    );
    assert!(api.exports().is_empty(), "export not run");
}

#[test]
fn check_plates_unbound_any_order() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = model(CARD, &[PLATE1, PLATE0], &[SC0, SC1]);
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(api.verifies()[0].keys, [PLATE1, PLATE0], "passed as typed");
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    let text = panel_text(&s.panels[0]);
    assert!(text.contains("plate 1 → seat @1"), "{text}");
    assert!(text.contains("plate 2 → seat @0"), "{text}");
}

#[test]
fn check_plate_of_another_wallet() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    // With a seat check: mr refuses the key.
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={OTHER1}")],
        &[SC0, SC1],
    );
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    // Plate 1 names the wallet that it makes with the right plate of seat @1.
    assert_eq!(s.lead[0], refugium_words::restore::KEY_PLATES_NOT_OF_ONE);
    assert!(
        s.lead[1]
            .starts_with("mr: seat @1: plate 2 has sc:9f9d-1158-58e5-f9b0-2292-0f83-f84c-4f2c"),
        "{:?}",
        s.lead
    );
    assert!(api.exports().is_empty());
    // Without one: the plates alone show it.
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={OTHER1}")],
        &[],
    );
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    assert_eq!(s.lead[0], refugium_words::restore::KEY_PLATES_NOT_OF_ONE);
    assert!(api.exports().is_empty());
    // With a key record at seat @0 no plate names a wallet: verify's last line says the
    // seat is only filled (amber).
    let mut m = model(
        CARD,
        &[&format!("@0={RECORD0}"), &format!("@1={OTHER1}")],
        &[],
    );
    check(&mut m, &mut node, &sc, &api);
    let last = verify_last_line(&m, &node);
    assert!(last.starts_with("verify: passed, but "), "{last}");
    assert!(last.contains("@1"), "{last}");
    not_tied(
        &m,
        &node,
        refugium_words::restore::NO_WALLET_NOT_TIED_TEXT,
        &[],
        "another key at seat @1",
    );
    // The same key under its own fingerprint: the card declares 5d388376 for
    // seat @1, so mr refuses it even without a seat check (STOP 1).
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={FOREIGN1}")],
        &[],
    );
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    assert!(
        s.lead[0].starts_with("mr: the seating rule fails: plate 2 at seat @1's path"),
        "{:?}",
        s.lead
    );
}

#[test]
fn check_export_after_verify_only() {
    // The session tip is the Connect's: blocks 100.
    let (mut node, sc) = connected(100);
    assert_eq!(node.session_tip().unwrap().blocks, 100);
    let api = Recorder::watching(&sc);
    let mut m = restore_set();
    // Check is a job: while it runs, its line, and every input disabled.
    let call = m.begin_check(&mut node).unwrap();
    assert_eq!(node.running(), Some(JobKind::Check));
    assert_eq!(m.check_gate(&node).reason.as_deref(), Some(CHECK_LINE));
    assert_eq!(m.inputs_gate(&node).reason.as_deref(), Some(CHECK_LINE));
    assert!(!m.inputs_gate(&node).enabled);
    assert_eq!(m.step5(&node).state, Step5State::Working);
    assert_eq!(m.step5(&node).text, Some(mr_panel::WORKING));
    sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP.blocks, TIP.mediantime),
    );
    let mut core = sc.clone();
    let done = big(|| restore::run_check(call, &mut core, &CLOCK, &api));
    m.finish_check(&mut node, done);
    assert_eq!(node.running(), None);
    // api::verify first, with no Core call before it; then the tip read;
    // then api::export at that read's blocks and mediantime.
    assert_eq!(api.verifies().len(), 1);
    assert_eq!(
        api.verifies()[0].core_calls_before,
        3,
        "the Connect's calls only"
    );
    assert_eq!(api.verifies()[0].network, MrNetwork::Signet);
    assert_eq!(
        api.verifies()[0].seat_checks.seat_check,
        [
            seatcheck::parse(SC0).unwrap(),
            seatcheck::parse(SC1).unwrap()
        ]
    );
    assert_eq!(calls_after_connect(&sc), [Method::GetBlockchainInfo]);
    let e = api.exports();
    assert_eq!(e.len(), 1);
    assert_eq!(
        e[0].height,
        Some(TIP_HEIGHT),
        "the Check's own read, not 100"
    );
    assert_eq!(e[0].time, Some(TIP_TIME));
    assert_eq!(e[0].network, MrNetwork::Signet);
    assert_eq!(e[0].card, [CARD]);
    assert_eq!(e[0].keys, [format!("@0={PLATE0}"), format!("@1={PLATE1}")]);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    assert_eq!(node.session_tip(), Some(TIP), "the Check's tip read");
    // verify's code 1: no Core call and no export.
    let (mut node, sc) = connected(100);
    let api = Recorder::watching(&sc);
    let mut m = model(
        MISTYPED,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1],
    );
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(api.verifies().len(), 1);
    assert!(calls_after_connect(&sc).is_empty(), "no tip read");
    assert!(api.exports().is_empty(), "no export");
    assert_eq!(node.running(), None, "the job ended");
}

#[test]
fn check_waits_for_synced() {
    let api = Recorder::default();
    let mut m = restore_set();
    // Not connected yet.
    let mut node = Node::new(Network::signet(), resolve());
    let g = m.check_gate(&node);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(waits("Not connected").as_str()));
    // Syncing.
    let sc = ScriptedCore::new().synced_but(
        NOW,
        Method::GetBlockchainInfo,
        chain_info("signet", 10, 20, NOW, TIP_TIME as u64),
    );
    connect(&mut node, &sc);
    assert_eq!(node.state().name(), "Syncing");
    let g = m.check_gate(&node);
    assert!(!g.enabled);
    assert_eq!(g.reason.as_deref(), Some(waits("Syncing").as_str()));
    let mut core = sc.clone();
    assert!(big(|| m.check(&mut node, &mut core, &CLOCK, &api)).is_err());
    assert!(api.verifies().is_empty(), "no mr call");
    // Synced: enabled.
    reconnect(&mut node);
    assert!(m.check_gate(&node).enabled);
    // Synced while another job runs, each kind a case: that job's line.
    for kind in JobKind::ALL {
        let ticket = if kind == JobKind::Connect {
            node.begin_connect(&resolve).unwrap()
        } else {
            node.begin_job(kind).unwrap()
        };
        let g = m.check_gate(&node);
        assert!(!g.enabled, "{kind:?}");
        assert_eq!(g.reason.as_deref(), Some(kind.line()), "{kind:?}");
        assert!(m.begin_check(&mut node).is_err(), "{kind:?}");
        node.abandon(ticket);
        assert_eq!(node.state(), &NodeState::Synced);
        assert!(m.check_gate(&node).enabled, "{kind:?}");
    }
}

#[test]
fn check_waits_when_not_reachable() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let mut m = restore_set();
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    let made = api.verifies().len();
    // Row R12 to a fake Balance read: Node not reachable (rows N6, E18).
    balance_read_fails(&mut node, &sc, Failure::CookieMissing);
    let g = m.check_gate(&node);
    assert!(!g.enabled);
    assert_eq!(
        g.reason.as_deref(),
        Some(waits("Node not reachable").as_str())
    );
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::WaitsForCheck, "no results (row E18)");
    assert!(s.panels.is_empty());
    assert_eq!(s.set_id, None);
    assert_eq!(s.card_digest, None);
    assert!(!m.watch_gate(&node).enabled);
    let mut core = sc.clone();
    assert!(big(|| m.check(&mut node, &mut core, &CLOCK, &api)).is_err());
    assert_eq!(api.verifies().len(), made, "no mr call starts");
    // A Connect gives Synced (row E25): Check enabled, step 5 waits for Check.
    reconnect(&mut node);
    assert!(m.check_gate(&node).enabled);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::WaitsForCheck);
    assert!(s.panels.is_empty());
    // Row E25 alone: a Connect after a Check clears step 5's results.
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    reconnect(&mut node);
    assert_eq!(m.step5(&node).state, Step5State::WaitsForCheck);
    assert!(m.step5(&node).panels.is_empty());
    assert!(!m.watch_gate(&node).enabled);
}

/// Added row (FOLLOWUPS `gui-plan-d24-r1-deferred-minors` tests M-9, its
/// D23-4 part; secret-handling class): every Restore field runs §4.6.1's
/// seed rule first (§12.1 "What each field accepts"): seed words or an ms1
/// string are refused and cleared, with the rule's text, and give no value.
#[test]
fn restore_fields_take_seed_rule() {
    use refugium_view::field_guard::SEED_RULE_TEXT;
    let words = "bacon bacon bacon bacon bacon bacon";
    let ms1 = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx";
    for seed in [words, ms1] {
        let mut m = restore_set();
        assert!(m.edit_card(&format!("{CARD}\n{seed}")), "card: {seed}");
        assert_eq!(m.card_field().text(), "");
        assert_eq!(m.card_field().refusal(), Some(SEED_RULE_TEXT));
        assert!(m.card_values().is_empty());
        assert!(m.edit_digest(seed), "digest: {seed}");
        assert_eq!(m.digest_field().text(), "");
        assert_eq!(m.digest_field().refusal(), Some(SEED_RULE_TEXT));
        assert!(m.edit_plate(0, seed), "plate: {seed}");
        assert_eq!(m.plates()[0].text(), "");
        assert_eq!(m.plates()[0].refusal(), Some(SEED_RULE_TEXT));
        assert_eq!(m.plate_values(), [format!("@1={PLATE1}")]);
        assert!(m.edit_seat_check(0, seed), "seat check: {seed}");
        assert_eq!(m.seat_checks()[0].text(), "");
        assert_eq!(m.seat_checks()[0].refusal(), Some(SEED_RULE_TEXT));
        assert_eq!(m.seat_check_values(), [seatcheck::parse(SC1).unwrap()]);
    }
}

// ---- D23-4 STOP decisions (`design/agent-reports/gui-d23-4-stops-decided.md`) --

/// STOP 1 (BOUND, step 5's table): another wallet's plate under its own
/// fingerprint is refused at verify with seat checks and without; the card
/// declares fingerprints (FOLLOWUPS `gui-d23-4-stop-1-spec-text`).
#[test]
fn stop_1_foreign_plate_refused_either_way() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    for seat_checks in [&[][..], &[SC0, SC1][..]] {
        let mut m = model(
            CARD,
            &[&format!("@0={PLATE0}"), &format!("@1={FOREIGN1}")],
            seat_checks,
        );
        check(&mut m, &mut node, &sc, &api);
        let s = m.step5(&node);
        assert_eq!(
            s.state,
            Step5State::VerifyRefused(CallState::Refused),
            "seat checks: {}",
            seat_checks.len()
        );
        assert!(
            s.lead[0].starts_with(
                "mr: the seating rule fails: plate 2 at seat @1's path m/270028'/1'/1' carries \
                 fingerprint 9a6a2580, but the card declares 5d388376 for seat @1: most likely \
                 another wallet's plate"
            ),
            "{:?}",
            s.lead
        );
        assert!(!m.watch_gate(&node).enabled);
    }
    assert_eq!(api.verifies().len(), 2);
    assert!(api.exports().is_empty(), "export not run");
}

/// STOP 2 (A, ratified, Brian 2026-10-21 ratification batch): `<n>` in "Line <n>" and "Entry <n>" counts every
/// line and entry shown, blank lines and empty entries included.
#[test]
fn stop_2_numbers_count_empty_values() {
    let m = model(&format!("\n{CARD}\n\nmk1qq"), &["", "   ", "xyz"], &[]);
    assert_eq!(
        m.card_refusals(),
        ["Line 4 is not a Refugium plate string: a Refugium plate string begins with mr1."]
    );
    assert_eq!(m.plate_refusal(0), None);
    assert_eq!(m.plate_refusal(1), None);
    assert_eq!(
        m.plate_refusal(2).as_deref(),
        Some(format!("Entry 3 is {NOT_A_KEY}").as_str())
    );
    let m = model(CARD, &["", "[9a6a2580/270028h/1h/0h]tpub"], &[]);
    assert_eq!(
        m.plate_refusal(1),
        Some(device_refusal("Entry 2", CUT_REASON))
    );
}

/// STOP 3(i) (A, ratified, Brian 2026-10-21 ratification batch): a refused card line stays in the field as
/// typed (not cleared at an edit, a Check press or a step change) and gives
/// no request value.
#[test]
fn stop_3_refused_line_stays_typed() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let typed = format!("{CARD}\n{SC0}");
    let mut m = model(&typed, &[&format!("@0={PLATE0}")], &[]);
    assert_eq!(m.card_field().text(), typed);
    assert_eq!(m.card_values(), [CARD]);
    let mut core = sc.clone();
    assert!(big(|| m.check(&mut node, &mut core, &CLOCK, &api)).is_err());
    assert!(m.open_step(3));
    assert!(m.open_step(2));
    assert_eq!(m.card_field().text(), typed, "kept as typed");
    assert_eq!(m.card_refusals(), [restore::card_line_refusal(2)]);
    assert!(api.verifies().is_empty(), "not sent");
}

/// STOP 3(ii) (A, ratified; the missing card's text is ratification batch
/// item 29, erratum D24-E11): Check is disabled while a value of steps 2 to
/// 4 is refused, with the first refusal's text in the steps' order, and
/// with "Check waits for the Refugium plate: type or paste its strings at step 2."
/// while no card line is given; nothing is sent.
#[test]
fn stop_3_check_disabled_while_refused() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let p0 = format!("@0={PLATE0}");
    let p1 = format!("@1={PLATE1}");
    type Case<'a> = (String, Vec<&'a str>, Vec<&'a str>, Option<String>);
    let cases: [Case; 5] = [
        // A refused card line, then a refused digest, plate and seat check.
        (
            format!("{CARD}\nmk1qq"),
            vec![&p0, "xyz"],
            vec!["nonsense"],
            Some(restore::card_line_refusal(2)),
        ),
        (
            CARD.to_owned(),
            vec![&p0, "xyz"],
            vec!["nonsense"],
            Some(restore::DIGEST_REFUSAL.to_owned()),
        ),
        (
            CARD.to_owned(),
            vec![&p0, "xyz"],
            vec!["nonsense"],
            Some(restore::plate_refusal(2)),
        ),
        (
            CARD.to_owned(),
            vec![&p0, &p1],
            vec![SC0, "nonsense"],
            seatcheck::parse("nonsense").err().map(str::to_owned),
        ),
        // No card line: disabled with the card's text (item 29).
        (
            " \n".to_owned(),
            vec![&p0, &p1],
            vec![SC0, SC1],
            Some(
                "Check waits for the Refugium plate: type or paste its strings at step 2."
                    .to_owned(),
            ),
        ),
    ];
    for (i, (card, plates, seat_checks, reason)) in cases.into_iter().enumerate() {
        let mut m = model(&card, &plates, &seat_checks);
        if i == 1 {
            m.edit_digest("12345");
        }
        let g = m.check_gate(&node);
        assert!(!g.enabled, "case {i}");
        assert_eq!(g.reason, reason, "case {i}");
        assert!(m.verify_request().is_none(), "case {i}");
        let mut core = sc.clone();
        assert!(
            big(|| m.check(&mut node, &mut core, &CLOCK, &api)).is_err(),
            "case {i}"
        );
    }
    assert!(api.verifies().is_empty(), "no mr call");
    assert!(calls_after_connect(&sc).is_empty(), "no Core call");
}

/// MOH R3 (RW-5b): the panel checks only when the card, every key plate and the
/// check of every seat the card leaves untied are read; CHECKED_TEXT shows only
/// for Checked.
#[test]
fn moh_r3_waits_for_seat_checks_and_refuses_substituted_plate() {
    let (mut node, sc) = connected(100);
    let api = Recorder::default();
    let n = Node::new(Network::signet(), resolve());
    let (p0, p1): (Vec<&str>, Vec<&str>) = (
        PLATE0.split_whitespace().collect(),
        PLATE1.split_whitespace().collect(),
    );

    // The card and both plates, no checks: no auto-check, both codes listed.
    let mut m = RestoreModel::new();
    let mut last = String::new();
    for r in [CARD, p0[0], p0[1], p1[0], p1[1]] {
        last = m.scan_public_records(&n, r).unwrap();
        assert!(!m.auto_check_due(), "{last}");
    }
    assert!(last.contains("code 3 (Seat check B)"), "{last}");
    assert!(last.contains("code 4 (Seat check P)"), "{last}");

    // Today's manual check of such a page (E28): amber, Watch kept, never CHECKED.
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NotEveryTied);
    assert_eq!(s.text, Some(NOT_TIED));
    assert!(m.watch_gate(&node).enabled);

    // Plus one check: still waiting; plus both: due, and Checked.
    let mut m = RestoreModel::new();
    for r in [CARD, p0[0], p0[1], p1[0], p1[1], SC0] {
        m.scan_public_records(&n, r).unwrap();
    }
    assert!(!m.auto_check_due());
    m.scan_public_records(&n, SC1).unwrap();
    assert!(m.auto_check_due());
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::Checked);
    assert_eq!(s.text, Some(CHECKED));
    assert!(m.watch_gate(&node).enabled);
    assert!(!m.auto_check_due(), "a result exists: no second auto-check");

    // A substituted plate at seat @1 with both checks: due, then refused, Watch off.
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={OTHER1}")],
        &[SC0, SC1],
    );
    assert!(m.auto_check_due());
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::VerifyRefused(CallState::Refused));
    assert_ne!(s.text, Some(CHECKED));
    assert!(!m.watch_gate(&node).enabled);
}

// ---- RS-04: private keys (kits slice 1 spec section 11) -----------------------

/// RS-04, word for word.
const RS_04: &str = "This is a private key. Refugium Wallet never takes one, and nothing was kept. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

/// UI 8.3's `owner-heir` with keys typed by hand: it has key fields.
fn create_with_key_fields() -> CreateModel {
    let mut m = CreateModel::new();
    m.set_now(NOW);
    support::records_everywhere(&mut m);
    assert!(m.start_toggle_preset("owner-heir").is_ok());
    let p = m.people();
    m.set_person_name(p[0], "Ann");
    m.set_person_name(p[1], "Ben");
    m.set_sibling_tick(true);
    support::records_everywhere(&mut m);
    m
}

/// Every private form, on every field that has the guard: refused, the field
/// emptied, RS-04 alone. A form is named by its label, never by its text.
#[test]
fn field_guard_private_key() {
    use refugium_view::field_guard::{self, Refused};
    let forms = private_keys::private_forms();
    assert_eq!(forms.len(), 440, "the number of private forms");
    let passed: Vec<&str> = forms
        .iter()
        .filter(|(_, t)| field_guard::check(t) != Err(Refused::PrivateKey))
        .map(|(label, _)| label.as_str())
        .collect();
    assert!(passed.is_empty(), "{} passed: {passed:?}", passed.len());
    assert!(Refused::PrivateKey.text() == RS_04);

    let node = Node::new(Network::signet(), "/unused-cookie".into());
    let mut m = RestoreModel::new();
    m.add_plate();
    m.add_seat_check();
    let mut send = SendModel::new();
    let balance = BalanceModel::new();
    let mut create = create_with_key_fields();
    for (label, t) in &forms {
        assert!(m.edit_card(t), "card: {label}");
        assert!(m.card_field().text().is_empty(), "card: {label}");
        assert!(m.card_field().refusal() == Some(RS_04), "card: {label}");
        assert!(m.edit_digest(t), "digest: {label}");
        assert!(m.digest_field().text().is_empty(), "digest: {label}");
        assert!(m.digest_field().refusal() == Some(RS_04), "digest: {label}");
        assert!(m.edit_plate(0, t), "plate: {label}");
        assert!(m.plates()[0].text().is_empty(), "plate: {label}");
        assert!(m.plates()[0].refusal() == Some(RS_04), "plate: {label}");
        assert!(m.edit_seat_check(0, t), "seat check: {label}");
        assert!(m.seat_checks()[0].text().is_empty(), "seat check: {label}");
        assert!(
            m.seat_checks()[0].refusal() == Some(RS_04),
            "seat check: {label}"
        );
        assert!(send.edit_pay_to(t), "pay to: {label}");
        let pay_to = send.view(&balance, &m, &node, Duration::ZERO).pay_to;
        assert!(pay_to.text.is_empty(), "pay to: {label}");
        assert!(pay_to.refusal.as_deref() == Some(RS_04), "pay to: {label}");
        assert!(create.edit_key(0, t), "key field: {label}");
        assert!(create.key_field(0).text().is_empty(), "key field: {label}");
        assert!(
            create.key_field(0).refusal().as_deref() == Some(RS_04),
            "key field: {label}"
        );
        assert!(create.key_field(0).record().is_none(), "key field: {label}");
        assert!(
            m.scan_public_records(&node, t) == Err(RS_04.to_owned()),
            "scan: {label}"
        );
    }
    assert!(!m.has_input(), "nothing of a key is kept");

    // The seed rule first.
    let both = format!("bacon bacon bacon bacon bacon bacon {}", forms[0].1);
    assert!(field_guard::check(&both) == Err(Refused::Seed));
    assert!(field_guard::check_public_record(&both, false) == Err(Refused::Seed));
    // So for a public record field's own seed forms: a SeedQR's digits.
    let seedqr = format!("{} {}", "0123".repeat(12), forms[0].1);
    assert!(field_guard::check_public_record(&seedqr, false) == Err(Refused::Seed));
    assert!(field_guard::check_public_record(&forms[0].1, true) == Err(Refused::PrivateKey));
}

/// Public texts, private-looking names and records are all kept: the guard
/// against refusing too much.
#[test]
fn field_guard_public_texts() {
    use refugium_view::field_guard;
    let mut texts: Vec<(String, String)> = Vec::new();
    for (net_name, net) in [
        ("main", bitcoin::NetworkKind::Main),
        ("test", bitcoin::NetworkKind::Test),
    ] {
        let a = private_keys::Account::new(net);
        let fp = &a.fingerprint;
        for (v, version) in private_keys::PUBLIC_VERSIONS.into_iter().enumerate() {
            let k = a.public_key(version);
            for (form, t) in [
                k.clone(),
                format!("[{fp}/270028'/1'/0']{k}"),
                format!("@0=[{fp}/270028h/1h/0h]{k}"),
                format!(
                    "wsh(sortedmulti(2,[{fp}/48h/0h/0h/2h]{k}/<0;1>/*,[{fp}/48h/0h/1h/2h]{k}/<0;1>/*))#abcdefgh"
                ),
                k.to_uppercase(),
                private_keys::chunks(&k, 4, " "),
            ]
            .into_iter()
            .enumerate()
            {
                texts.push((format!("{net_name} public {v} form {form}"), t));
            }
        }
    }
    let other = [
        CARD,
        PLATE0,
        PLATE1,
        SC0,
        SC1,
        "tprv",
        "xprv notes",
        "axprv",
        "my xprv backup is in the safe",
        "XPRV-1",
        "yprvonne",
        "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
        "2NBFNJTktNa7GZusGbDbGKRZTxdK9VVez3n",
        "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr",
        "4b5f0f9e8d7c6b5a49382716051423324b5f0f9e8d7c6b5a49382716051423ff",
        "331300",
        "/home/anna/wallets/tprv-old-notes.txt",
    ];
    for (i, t) in other.into_iter().chain(family::LINES).enumerate() {
        texts.push((format!("text {i}"), t.to_owned()));
        texts.push((format!("text {i} upper"), t.to_uppercase()));
        texts.push((
            format!("text {i} groups of 4"),
            private_keys::chunks(t, 4, " "),
        ));
        for width in [20, 30, 64, 76] {
            texts.push((
                format!("text {i} wrapped {width}"),
                private_keys::chunks(t, width, "\n"),
            ));
        }
    }
    texts.push(("the family's lines".into(), family::LINES.join("\n")));
    assert_eq!(texts.len(), 450, "the number of public texts");
    let refused: Vec<&str> = texts
        .iter()
        .filter(|(_, t)| field_guard::check(t).is_err())
        .map(|(label, _)| label.as_str())
        .collect();
    assert!(refused.is_empty(), "{} refused: {refused:?}", refused.len());
}

/// The saved records of the restore set, `key` in the first record of `kind`:
/// what a version without the guard wrote.
fn saved_with(kind: u16, key: &str) -> Vec<Record> {
    let mut m = restore_set();
    m.edit_digest("52f7710efc8c50c5");
    let mut records = m.to_draft();
    let record = records
        .iter_mut()
        .find(|r| r.kind == kind)
        .expect("the record");
    record.data = key.as_bytes().to_vec();
    records
}

/// An older version's private key, in each saved field.
#[test]
fn restore_saved_private_key() {
    let key = private_keys::Account::new(bitcoin::NetworkKind::Test).private_key(0x0435_8394);

    // Open refuses such a file before a model reads it (`save_file.rs`); a
    // model given a key all the same loads nothing.
    for kind in [
        KIND_CARD_TEXT,
        KIND_CARD_DIGEST,
        KIND_PLATE,
        KIND_SEAT_CHECK,
    ] {
        let records = saved_with(kind, &key);
        assert!(!RestoreModel::new().from_draft(&records), "kind {kind}");
        assert!(!RestoreModel::new().from_setup(&records), "kind {kind}");
    }
    // Seed words still make the item unreadable, a key beside them too.
    let words = "bacon bacon bacon bacon bacon bacon";
    for text in [words.to_owned(), format!("{words} {key}")] {
        assert!(!RestoreModel::new().from_draft(&saved_with(KIND_PLATE, &text)));
    }

    // Create's key field.
    let mut saved = create_with_key_fields();
    saved.edit_key(0, "[9a6a2580/270028h/1h/0h]tpubDMARKER");
    let draft = String::from_utf8(saved.to_draft()).unwrap();
    assert!(draft.contains("tpubDMARKER"));
    let draft = draft.replace("tpubDMARKER", &key).into_bytes();
    let mut c = CreateModel::new();
    c.set_now(NOW);
    assert!(c.from_draft(&draft), "the Create draft opens");
    assert!(c.key_field(0).text().is_empty());
    assert!(c.key_field(0).refusal().as_deref() == Some(RS_04));
    assert!(c.key_field(0).record().is_none());
    assert!(!String::from_utf8_lossy(&c.to_draft()).contains(&key));
}

fn save_services() -> SaveServices {
    SaveServices {
        clock: Arc::new(SaveClock),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv::default(),
    }
}

struct SaveClock;
impl refugium_view::saveload::file::Clock for SaveClock {
    fn now_secs(&self) -> u64 {
        1_000
    }
}

const PW: &str = "test";

/// A wallet file holding one item of `kind` with `records`.
fn wallet_file(name: &str, kind: u8, records: Vec<Record>) -> (SaveServices, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("restore_saved_private_key");
    let _ = std::fs::remove_dir_all(dir.join(name));
    std::fs::create_dir_all(dir.join(name)).unwrap();
    let path = dir.join(name).join("work.dat");
    let svc = save_services();
    drop(OpenFile::create(&svc, &path, Password::new(PW), kind, records).unwrap());
    (svc, path)
}

// ---- kits slice 1, chain C: a key from a signing device (spec section 11) ----
//
// The family is `support/family.rs`, with the `mr create` command above it.
// Seats 0 to 7 are letters O E F C J L B H; Bob is seat 2.

/// RS-02 for `who` ("Entry <n>" or "One line").
fn device_refusal(who: &str, reason: &str) -> String {
    format!(
        "{who} is a key from a signing device, but it does not read: {reason}. Enter it as [fingerprint/path] and then the key, with nothing after it."
    )
}

/// The family's card, its four strings on four lines.
fn family_card() -> String {
    family::LINES[8..12].join("\n")
}

/// The family's eight seat checks.
fn family_checks() -> &'static [&'static str] {
    &family::LINES[13..21]
}

/// Seat `i`'s key record, its seat label in front.
fn family_record(i: usize) -> &'static str {
    family::LINES[21 + i]
}

/// Bob's record as his signing device gives it: no seat label.
fn bob() -> &'static str {
    family_record(2).split_once('=').unwrap().1
}

/// A public key of BIP-32's test vector 1 (public seed 00..0f) at `path`.
fn vector_key(path: &str) -> String {
    use miniscript::bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
    use miniscript::bitcoin::secp256k1::Secp256k1;
    let secp = Secp256k1::new();
    let seed: Vec<u8> = (0u8..16).collect();
    let root = Xpriv::new_master(miniscript::bitcoin::Network::Signet, &seed).unwrap();
    let path: DerivationPath = path.parse().unwrap();
    Xpub::from_priv(&secp, &root.derive_priv(&secp, &path).unwrap()).to_string()
}

/// Every seat but Bob's from its `mk1` plate, then `own` in entries of their
/// own.
fn family_plates(own: &[String]) -> Vec<String> {
    (0..8)
        .filter(|&i| i != 2)
        .map(|i| format!("@{i}={}", family::LINES[i]))
        .chain(own.iter().cloned())
        .collect()
}

/// Check of `card`, `plates` and `checks`: the state, and what mr and step 5
/// printed.
fn checked(card: &str, plates: &[String], checks: &[&str]) -> (Step5State, String) {
    let (mut node, sc) = connected(TIP.blocks);
    let api = Recorder::default();
    let plates: Vec<&str> = plates.iter().map(String::as_str).collect();
    let mut m = model(card, &plates, checks);
    for (i, plate) in plates.iter().enumerate() {
        assert_eq!(m.plate_refusal(i), None, "{plate}");
    }
    check(&mut m, &mut node, &sc, &api);
    let s = m.step5(&node);
    let mut text = s.lead.join("\n");
    for p in &s.panels {
        text.push('\n');
        text.push_str(&panel_text(p));
    }
    (s.state, text)
}

/// T-36: a key from a signing device in a key plate field passes Check and the
/// wallet is watched with the three wallets' descriptors.
#[test]
fn restore_device_key() {
    let b = bob();
    for own in [
        b.to_owned(),
        format!("@2={b}"),
        b.replace("270028'/1'/2'", "270028h/1h/2h"),
        b.replace("0d9dbf98", "0D9DBF98"),
    ] {
        let plates = family_plates(std::slice::from_ref(&own));
        let (state, text) = checked(&family_card(), &plates, family_checks());
        assert_eq!(state, Step5State::Checked, "{own}: {text}");
    }
    three_wallets_are_watched(&family_plates(&[b.to_owned()]));

    let nine = format!("[0d9dbf98/270028'/1'/9']{}", vector_key("m/270028'/1'/9'"));
    for (own, want) in [
        (vec![nine], "it is at no seat path of this card"),
        (
            vec![b.replace("0d9dbf98", "00000001")],
            "carries fingerprint 00000001, but the card declares 0d9dbf98",
        ),
        (
            vec![b.to_owned(), b.to_owned()],
            "the same key is given twice; drop one",
        ),
    ] {
        let (state, text) = checked(&family_card(), &family_plates(&own), family_checks());
        assert!(
            matches!(state, Step5State::VerifyRefused(_)) && text.contains(want),
            "{want}: {state:?} {text}"
        );
    }

    // A card without fingerprints: a key of another seed never passes once one
    // seat check is entered.
    let card = family::NOFP_CARD.join("\n");
    let others: Vec<String> = (0..8)
        .filter(|&i| i != 2)
        .map(|i| family_record(i).to_owned())
        .collect();
    let with = |own: String| {
        let mut v = others.clone();
        v.push(own);
        v
    };
    let (state, text) = checked(&card, &with(b.to_owned()), &family::NOFP_CHECKS);
    assert_eq!(state, Step5State::Checked, "{text}");
    let wrong = format!("[00000000/270028'/1'/2']{}", vector_key("m/270028'/1'/2'"));
    let (state, text) = checked(&card, &with(wrong), &family::NOFP_CHECKS[..1]);
    assert!(
        matches!(state, Step5State::VerifyRefused(_)) && text.contains("seat @0"),
        "{state:?} {text}"
    );
}

/// The family checked with `plates`, then watched on a scripted Core: one
/// import of the three wallets' receive and change descriptors.
fn three_wallets_are_watched(plates: &[String]) {
    use watch_support as ws;
    let (mut node, sc) = connected(TIP.blocks);
    let api = Recorder::default();
    let plates: Vec<&str> = plates.iter().map(String::as_str).collect();
    let mut m = model(&family_card(), &plates, family_checks());
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    let set_id = m.step5(&node).set_id.unwrap();
    let wallet = format!("watch-{}", &set_id[..8]);
    sc.reply(Method::ListWallets, json!([wallet]));
    sc.reply(Method::GetWalletInfo, ws::walletinfo(0));
    sc.reply(Method::GetWalletInfo, ws::walletinfo(0));
    sc.reply(Method::ListDescriptors, ws::listdescriptors(&[]));
    ws::start_block(&sc);
    ws::import_all(&sc, 6);
    ws::watch(&mut m, &mut node, &sc);
    let imported: Vec<Value> = sc
        .events()
        .into_iter()
        .filter_map(|e| match e {
            refugium_node::fake::Event::Call {
                method: Method::ImportDescriptors,
                params,
                ..
            } => params.first().and_then(|p| p.as_array().cloned()),
            _ => None,
        })
        .flatten()
        .collect();
    // Wallet k of the card's three: branch 2k receives, branch 2k + 1 is change.
    assert_eq!(imported.len(), 6, "{imported:?}");
    for (branch, d) in imported.iter().enumerate() {
        assert!(
            d["desc"]
                .as_str()
                .is_some_and(|d| d.contains(&format!("/{branch}/*"))),
            "{branch}: {d}"
        );
    }
    let step6 = m.step6(&node, Duration::ZERO);
    assert_eq!(
        step6.state,
        restore::Step6State::Watching,
        "{:?}",
        step6.lines
    );
}

/// The seat-9 and plain cut forms of P-C01's table: each value, and the reason
/// RS-02 gives for it.
fn unreadable_keys() -> Vec<(String, String)> {
    use miniscript::bitcoin::base58;
    use miniscript::bitcoin::bip32::{Xpriv, Xpub};
    use miniscript::bitcoin::secp256k1::Secp256k1;
    let b = bob();
    let (origin, key) = b.split_once(']').unwrap();
    let at = |o: &str| format!("{o}{key}");
    let cut = &b[..b.len() - 4];
    let vpub = {
        let mut d = base58::decode_check(key).unwrap();
        d[..4].copy_from_slice(&[0x02, 0x57, 0x54, 0x83]);
        base58::encode_check(&d)
    };
    let depth0 = {
        let root = Xpriv::new_master(miniscript::bitcoin::Network::Signet, &[1u8; 16]).unwrap();
        Xpub::from_priv(&Secp256k1::new(), &root).to_string()
    };
    let other_path = "the path in front of the key is missing or is not this key's path: compare it with the signing device";
    let wallet_form = "it is in a wallet-specific form (Vpub...); set your signer to its test network and export it as a plain `tpub` key record";
    let no_hardened = "the `'` signs in the path in front of the key are missing: write them as the signing device shows them";
    let no_fingerprint = "the fingerprint in front of the path is missing: write the 8 characters the signing device shows, then `/`, then the path";
    let with_m = "the path begins with `m`: leave out the `m` and the `/` after it";
    [
        (cut.to_owned(), CUT_REASON),
        (format!("@2={cut}"), CUT_REASON),
        (at("[0d9dbf98/270028'/1'/3']"), other_path),
        (at("[0d9dbf98]"), other_path),
        (format!("[0d9dbf98/270028'/1'/2']{depth0}"), other_path),
        (at("[0d9dbf98/270028/1/2]"), no_hardened),
        (at("[m/270028'/1'/2']"), no_fingerprint),
        (at("[0d9dbf98/m/270028'/1'/2']"), with_m),
        (format!("{origin}]"), NO_KEY_REASON),
        (format!("@2={origin}]"), NO_KEY_REASON),
        (key.to_owned(), BARE_REASON),
        (format!("@2={key}"), BARE_REASON),
        (vpub.clone(), wallet_form),
        (format!("{origin}]{vpub}"), wallet_form),
    ]
    .into_iter()
    .map(|(v, r)| (v, r.to_owned()))
    .collect()
}

/// The forms P-C01 leaves to the parser's own words.
fn parser_worded_keys() -> Vec<String> {
    let b = bob();
    let (_, key) = b.split_once(']').unwrap();
    let steps = "/1'".repeat(256);
    vec![
        b.replace("270028'/1'/2'", "270028H/1H/2H"),
        format!("{b}/<0;1>/*"),
        b.replace(']', ""),
        b.replace("0d9dbf98", "0d9dbf9"),
        b.replace("0d9dbf98", "0d9dbf9g"),
        format!("[0d9dbf98{steps}]{key}"),
    ]
}

/// P-C01, the key plate field: RS-02 with its reason; a good record stays as
/// typed.
#[test]
fn restore_device_key_unreadable() {
    let good = format!("@1={PLATE1}");
    for (value, why) in unreadable_keys() {
        let m = model("", &[&good, &value], &[]);
        assert_eq!(
            m.plate_refusal(1),
            Some(device_refusal("Entry 2", &why)),
            "{value}"
        );
        assert_eq!(
            m.plate_values(),
            std::slice::from_ref(&good),
            "{value} is not kept"
        );
    }
    for value in parser_worded_keys() {
        let m = model("", &[&good, &value], &[]);
        let got = m.plate_refusal(1).unwrap_or_default();
        let parser = mr_codec::plates::parse_record(1, &value)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        let parser = parser.strip_prefix("key 1: ").unwrap_or(&parser);
        let parser = parser
            .strip_prefix("not a `[fingerprint/path]xpub` record: ")
            .unwrap_or(parser);
        assert!(!parser.is_empty(), "{value}");
        assert_eq!(got, device_refusal("Entry 2", parser), "{value}");
        for no in ["--", "shell", "key 1:"] {
            assert!(!got.contains(no), "{value}: {got}");
        }
    }
    let m = model("", &[&good, "nonsense"], &[]);
    assert_eq!(m.plate_refusal(1), Some(format!("Entry 2 is {NOT_A_KEY}")));
    // The scan window, Paste and Import: the same reasons, "One line".
    let (node, _sc) = connected(TIP.blocks);
    let scan = |value: &str| RestoreModel::new().scan_public_records(&node, value);
    for (value, why) in unreadable_keys() {
        assert_eq!(
            scan(&value),
            Err(device_refusal("One line", &why)),
            "{value}"
        );
    }
    for value in parser_worded_keys() {
        let field = model("", &[&value], &[])
            .plate_refusal(0)
            .unwrap_or_default();
        assert_eq!(
            scan(&value),
            Err(field.replacen("Entry 1", "One line", 1)),
            "{value}"
        );
    }
    assert_eq!(
        scan("nonsense"),
        Err("Unrecognized public record. Scan an mr1, mk1, card digest, public seat-key line, mint-issued seat check or a key from a signing device.".to_owned())
    );
    let typed = bob().replace("270028'/1'/2'", "270028h/1h/2h");
    let m = model("", &[&good, &typed], &[]);
    assert_eq!(m.plate_values(), [good, typed]);
}

/// RS-06 for an unmarked key.
const NO_SEAT: &str = "A key from a signing device fits no seat of this Refugium plate: it comes from another seed, passphrase, path or Refugium. Nothing was added. If step 3 already holds it, empty that field before you scan again.";
/// RS-06 for a key marked `@3=`.
const NOT_SEAT_3: &str = "A key from a signing device does not fit seat @3, the seat marked in front of it: enter it without @3=. Nothing was added. If step 3 already holds it, empty that field before you scan again.";

/// Seat `i`'s `mk1` plate as the scan window takes it, one string a line.
fn family_scan_plate(i: usize) -> String {
    family::LINES[i].replace(' ', "\n")
}

/// A record as the `seat key:` line of the kit notes.
fn seat_key_line(record: &str, seat: u8, letter: char) -> String {
    let (origin, key) = record.split_once(']').unwrap();
    let origin = origin.split_once('[').unwrap().1;
    let (fp, path) = origin.split_once('/').unwrap();
    let path = path.replace('h', "'");
    format!(
        "seat key: seat @{seat} (letter {letter}): origin path m/{path}, xpub {key}, fingerprint {fp}"
    )
}

/// An empty Restore with `lines` scanned, each accepted.
fn scanned<S: AsRef<str>>(node: &Node, lines: &[S]) -> RestoreModel {
    let mut m = RestoreModel::new();
    for line in lines {
        let line = line.as_ref();
        let got = m.scan_public_records(node, line);
        assert!(got.is_ok(), "{line}: {got:?}");
    }
    m
}

/// The family's card and every plate but Bob's, then `checks`.
fn family_scanned(node: &Node, checks: &[&str]) -> RestoreModel {
    let mut lines = vec![family_card()];
    lines.extend((0..8).filter(|&i| i != 2).map(family_scan_plate));
    lines.extend(checks.iter().map(|c| (*c).to_owned()));
    scanned(node, &lines)
}

/// The plate values that hold a key record or a `seat key:` line.
fn record_values(m: &RestoreModel) -> Vec<String> {
    m.plate_values()
        .into_iter()
        .filter(|v| v.contains("tpub"))
        .collect()
}

/// What a scan answered, which must be an acceptance.
fn accepted(got: Result<String, String>) -> String {
    match got {
        Ok(text) => text,
        Err(e) => panic!("refused: {e}"),
    }
}

/// P-C02: a key from a signing device in the scan window, Paste or Import.
#[test]
fn restore_device_key_scan() {
    let (node, _sc) = connected(TIP.blocks);
    let b = bob();
    let marked = format!("@2={b}");

    // The last key of the set: the label names the seat and Check is due.
    let mut m = family_scanned(&node, family_checks());
    assert!(!m.auto_check_due());
    let got = accepted(m.scan_public_records(&node, b));
    assert!(got.starts_with("Public key · seat @2. 1 added"), "{got}");
    assert!(!got.contains("Key plate"), "{got}");
    assert!(m.auto_check_due(), "{got}");
    for again in [b, &marked] {
        let got = accepted(m.scan_public_records(&node, again));
        assert!(got.contains("0 added · 1 already entered"), "{got}");
    }
    // Its `seat key:` line: the wrong seat is refused and the record stays.
    // (mr's reader refuses it: the path names seat 2.)
    let wrong_seat = m.scan_public_records(&node, &seat_key_line(b, 3, 'C'));
    assert_eq!(
        wrong_seat,
        Err("Unreadable public seat-key line.".to_owned())
    );
    assert_eq!(record_values(&m), [b]);
    let got = accepted(m.scan_public_records(&node, &seat_key_line(b, 2, 'F')));
    assert!(got.contains("1 added"), "{got}");
    let kept = record_values(&m);
    assert!(kept.len() == 1 && kept[0].starts_with("@2="), "{kept:?}");
    let got = accepted(m.scan_public_records(&node, b));
    assert!(got.contains("0 added · 1 already entered"), "{got}");
    // The plate takes the line's place.
    accepted(m.scan_public_records(&node, &family_scan_plate(2)));
    assert_eq!(m.plate_values().len(), 8);
    assert!(record_values(&m).is_empty());

    // The plate takes a record's place too.
    let mut m = family_scanned(&node, &[]);
    accepted(m.scan_public_records(&node, b));
    accepted(m.scan_public_records(&node, &family_scan_plate(2)));
    assert_eq!(m.plate_values().len(), 8);
    assert!(record_values(&m).is_empty(), "{:?}", m.plate_values());
    // A record after its own plate is already entered.
    let got = accepted(m.scan_public_records(&node, b));
    assert!(got.contains("0 added · 1 already entered"), "{got}");
    assert!(record_values(&m).is_empty(), "{:?}", m.plate_values());

    // Before the card: kept without a seat, and fitted when the card comes.
    let mut m = RestoreModel::new();
    let got = accepted(m.scan_public_records(&node, b));
    assert!(got.starts_with("Public key. 1 added"), "{got}");
    assert!(got.contains("Read 1 code so far"), "{got}");
    let got = accepted(m.scan_public_records(&node, &family_card()));
    assert!(got.contains("Read 5 codes so far"), "{got}");
    assert!(!got.contains("Key plate F"), "{got}");
    accepted(m.scan_public_records(&node, family_checks()[0]));

    // RS-06, for both beginnings, in three orders.
    let nine = format!("[0d9dbf98/270028'/1'/9']{}", vector_key("m/270028'/1'/9'"));
    for (key, want) in [(nine, NO_SEAT), (format!("@3={b}"), NOT_SEAT_3)] {
        // Card, then key.
        let mut m = scanned(&node, &[family_card()]);
        assert_eq!(m.scan_public_records(&node, &key), Err(want.to_owned()));
        assert!(m.plate_values().is_empty());
        // Key typed, then a seat check.
        let i = m.add_plate();
        assert!(!m.edit_plate(i, &key));
        assert_eq!(
            m.scan_public_records(&node, family_checks()[0]),
            Err(want.to_owned())
        );
        assert!(m.seat_check_values().is_empty());
        assert!(!m.edit_plate(i, ""));
        accepted(m.scan_public_records(&node, family_checks()[0]));
        // Key, then card.
        let mut m = scanned(&node, &[&key]);
        assert_eq!(
            m.scan_public_records(&node, &family_card()),
            Err(want.to_owned())
        );
        assert!(m.card_values().is_empty());
    }

    // A card without fingerprints and another key for Bob's seat.
    let mut m = scanned(&node, &[family::NOFP_CARD.join("\n"), b.to_owned()]);
    let other = format!("[00000000/270028'/1'/2']{}", vector_key("m/270028'/1'/2'"));
    assert_eq!(
        m.scan_public_records(&node, &other),
        Err(restore::conflicting_public_keys_for_seat(2))
    );

    // A marked record's label names its seat; a label past a seat number is
    // refused; a `seat key:` line counts as a code read.
    let mut m = scanned(&node, &[family_card()]);
    let got = accepted(m.scan_public_records(&node, &marked));
    assert!(got.starts_with("Public key · seat @2. 1 added"), "{got}");
    assert_eq!(
        RestoreModel::new().scan_public_records(&node, &format!("@300={b}")),
        Err("Invalid key plate seat label.".to_owned())
    );
    let line = seat_key_line(b, 2, 'F');
    let got = accepted(RestoreModel::new().scan_public_records(&node, &line));
    assert!(got.contains("Read 1 code so far"), "{got}");
    // The next line scanned keeps its own label, not the key's held before it.
    let mut m = family_scanned(&node, &[]);
    accepted(m.scan_public_records(&node, b));
    let got = accepted(m.scan_public_records(&node, family_checks()[2]));
    assert!(!got.starts_with("Public key"), "{got}");

    // A batch with a cut record: nothing of it is kept.
    let mut m = family_scanned(&node, &[]);
    let before = m.plate_values();
    let batch = format!("{}\n{}", family_checks()[2], &b[..b.len() - 4]);
    assert_eq!(
        m.scan_public_records(&node, &batch),
        Err(device_refusal("One line", CUT_REASON))
    );
    assert_eq!(m.plate_values(), before);
    assert!(m.seat_check_values().is_empty());
}

/// P-C10: the wallet restore page holds a record, or a `seat key:` line, as
/// its seat's one code.
#[test]
fn restore_device_key_page() {
    let bare = watch_support::REC1.strip_prefix("@1=").unwrap();
    let line = seat_key_line(bare, 1, 'P');
    for (own, held) in [(bare, watch_support::REC1), (&line, &line)] {
        let (mut node, sc) = connected(TIP.blocks);
        let api = Recorder::default();
        let plate0 = PLATE0.replace(' ', "\n");
        let mut m = scanned(&node, &[CARD, &plate0, own, SC0, SC1]);
        check(&mut m, &mut node, &sc, &api);
        assert_eq!(m.step5(&node).state, Step5State::Checked);
        let codes = m.restored_page(&node).unwrap().codes;
        assert_eq!(codes.len(), 7, "{held}");
        assert_eq!(codes[6].label, "Key plate P");
        assert_eq!(codes[6].string, held);

        let strings: Vec<&str> = codes.iter().map(|c| c.string.as_str()).collect();
        let mut m = RestoreModel::new();
        let mut last = String::new();
        for s in &strings {
            last = accepted(m.scan_public_records(&node, s));
        }
        assert!(last.contains("Read 7 of 7 codes."), "{last}");
        assert!(m.auto_check_due());
        check(&mut m, &mut node, &sc, &api);
        assert_eq!(m.step5(&node).state, Step5State::Checked);
    }
}

/// RS-01's two forms; "; in the brackets leave out the m/" follows "and then
/// the key" (review r2 of the plan, M-2).
fn own_key_text(seat: u8, fingerprint_sentence: bool) -> String {
    let sentence = if fingerprint_sentence {
        "This Refugium plate holds no fingerprint for that seat, so first enter a seat check in step 4, from the kit notes or from another member of this Refugium: without one, a wrong seed or passphrase would go unnoticed. "
    } else {
        ""
    };
    format!(
        "The key for seat @{seat} is still missing. If its key plate is here, scan it or type it in step 3. If it is the key of the person whose kit this is, it is not on the kit's plates: it is in the “seat key:” line of that person's page or kit notes. Without that line, get the key from that person's signing device: choose export, public key, at the path m/270028'/1'/{seat}', and enter it as [fingerprint/path] and then the key; in the brackets leave out the m/. {sentence}Never type a seed plate here: its title begins with SEED."
    )
}

/// P-C03: RS-01 shows when exactly one needed seat has no key.
#[test]
fn restore_own_key_help() {
    let card = family_card();
    let help = |card: &str, plates: &[String], checks: &[&str]| {
        let plates: Vec<&str> = plates.iter().map(String::as_str).collect();
        model(card, &plates, checks).own_key_help()
    };
    let seven = family_plates(&[]);
    assert_eq!(help(&card, &seven, &[]), Some(own_key_text(2, false)));
    assert_eq!(
        help(&card, &seven, family_checks()),
        Some(own_key_text(2, false))
    );
    // A card without fingerprints asks for a seat check until one is entered.
    let nofp = family::NOFP_CARD.join("\n");
    let records: Vec<String> = (0..8)
        .filter(|&i| i != 2)
        .map(|i| family_record(i).to_owned())
        .collect();
    assert_eq!(help(&nofp, &records, &[]), Some(own_key_text(2, true)));
    assert_eq!(
        help(&nofp, &records, &family::NOFP_CHECKS[..1]),
        Some(own_key_text(2, false))
    );

    assert_eq!(help("", &seven, &[]), None, "no card");
    assert_eq!(help(&card, &[], &[]), None, "no key");
    assert_eq!(help(&card, &seven[1..], &[]), None, "six keys");
    let with = |own: &str| {
        let mut v = seven.clone();
        v.push(own.to_owned());
        v
    };
    let plate = format!("@2={}", family::LINES[2]);
    assert_eq!(help(&card, &with(&plate), &[]), None, "all eight");
    assert_eq!(help(&card, &with(bob()), &[]), None, "the record typed");
    let line = seat_key_line(bob(), 2, 'F');
    assert_eq!(help(&card, &with(&line), &[]), None, "seat key line");
    let first = plate.split(' ').next().unwrap();
    assert_eq!(help(&card, &with(first), &[]), None, "a plate read in part");
    let mut m = model(&card, &[], &[]);
    for entry in with("nonsense") {
        let i = m.add_plate();
        let _ = m.edit_plate(i, &entry);
    }
    assert!(m.first_refusal().is_some());
    assert_eq!(m.own_key_help(), None, "a refused entry");
}

/// `record` with its key under the version bytes `version`.
fn reversioned(record: &str, version: [u8; 4]) -> String {
    use miniscript::bitcoin::base58;
    let (origin, key) = record.split_once(']').unwrap();
    let mut data = base58::decode_check(key).unwrap();
    data[..4].copy_from_slice(&version);
    format!("{origin}]{}", base58::encode_check(&data))
}

/// RS-02's reason for a key of the main network.
const MAIN_NETWORK: &str = "it is a key for Bitcoin's main network, and this Refugium is on a test network: set the signing device to its test network and export the key again; it then begins with tpub";

/// A key of Bitcoin's main network is refused where it is entered, in a key
/// plate field and in the scan window, Paste or Import.
#[test]
fn restore_device_key_main_network() {
    let (node, _sc) = connected(TIP.blocks);
    let xpub = reversioned(bob(), [0x04, 0x88, 0xB2, 0x1E]);
    assert!(xpub.contains("]xpub"), "{xpub}");
    for own in [
        xpub.clone(),
        format!("@2={xpub}"),
        xpub.replace(']', "] "),
        xpub.replace(']', "]\n"),
    ] {
        let m = model(&family_card(), &[&own], &[]);
        assert_eq!(
            m.plate_refusal(0),
            Some(device_refusal("Entry 1", MAIN_NETWORK)),
            "{own}"
        );
        assert!(m.plate_values().is_empty(), "{own}");
        let mut m = family_scanned(&node, family_checks());
        assert_eq!(
            m.scan_public_records(&node, &own),
            Err(device_refusal("One line", MAIN_NETWORK)),
            "{own}"
        );
        assert!(record_values(&m).is_empty(), "{own}");
        assert!(!m.auto_check_due(), "{own}");
    }
    let mut m = family_scanned(&node, &[]);
    let before = m.plate_values();
    assert_eq!(
        m.scan_public_records(&node, &seat_key_line(&xpub, 2, 'F')),
        Err(format!("Unreadable public seat-key line: {MAIN_NETWORK}."))
    );
    let typed = model(&family_card(), &[&seat_key_line(&xpub, 2, 'F')], &[]);
    assert_eq!(
        typed.plate_refusal(0),
        Some(format!("Key entry 1: {MAIN_NETWORK}"))
    );
    assert_eq!(m.plate_values(), before);
    accepted(m.scan_public_records(&node, &seat_key_line(bob(), 2, 'F')));
    // The wallet-specific forms of the main network keep their own reason.
    for (prefix, version) in [
        ("ypub", [0x04, 0x9D, 0x7C, 0xB2]),
        ("zpub", [0x04, 0xB2, 0x47, 0x46]),
        ("Ypub", [0x02, 0x95, 0xB4, 0x3F]),
        ("Zpub", [0x02, 0xAA, 0x7E, 0xD3]),
    ] {
        let why = format!(
            "it is in a wallet-specific form ({prefix}...); set your signer to its test network and export it as a plain `tpub` key record"
        );
        let plain = reversioned(bob(), version);
        assert!(plain.contains(&format!("]{prefix}")), "{plain}");
        for own in [plain.clone(), plain.replace(']', "] ")] {
            let m = model("", &[&own], &[]);
            assert_eq!(
                m.plate_refusal(0),
                Some(device_refusal("Entry 1", &why)),
                "{own}"
            );
        }
    }
}

/// A space or a line break between `]` and the key is no fault: the key is
/// taken, typed and scanned, and passes Check.
#[test]
fn restore_device_key_space() {
    let (node, _sc) = connected(TIP.blocks);
    let b = bob();
    for gap in [" ", "\n", "\r", "\r\n", " \r\n "] {
        for own in [
            b.replace(']', &format!("]{gap}")),
            format!("@2={b}").replace(']', &format!("]{gap}")),
        ] {
            let plates = family_plates(std::slice::from_ref(&own));
            let (state, text) = checked(&family_card(), &plates, family_checks());
            assert_eq!(state, Step5State::Checked, "{own:?}: {text}");

            let mut m = family_scanned(&node, family_checks());
            let got = accepted(m.scan_public_records(&node, &own));
            assert!(got.contains("1 added"), "{own:?}: {got}");
            assert!(m.auto_check_due(), "{own:?}: {got}");
            // The field it fills holds the key with nothing after `]`.
            let held = format!("]{}", b.split_once(']').unwrap().1);
            assert!(
                m.plates().iter().any(|p| p.text().ends_with(&held)),
                "{own:?}"
            );
            let (mut node, sc) = connected(TIP.blocks);
            check(&mut m, &mut node, &sc, &Recorder::default());
            assert_eq!(m.step5(&node).state, Step5State::Checked, "{own:?}");
        }
    }
    // Brackets with no key after them are still refused.
    let origin = format!("{}]", b.split_once(']').unwrap().0);
    let mut m = family_scanned(&node, &[]);
    let batch = format!("{origin}\n{}", family_checks()[2]);
    assert_eq!(
        m.scan_public_records(&node, &batch),
        Err(device_refusal("One line", NO_KEY_REASON))
    );
    // Brackets and a key alone are not joined across an empty line.
    let (_, key) = b.split_once(']').unwrap();
    for gap in ["\n\n", "\r\n\r\n", "\r\r", "\n \t\n"] {
        let mut m = family_scanned(&node, &[]);
        assert_eq!(
            m.scan_public_records(&node, &format!("{origin}{gap}{key}")),
            Err(device_refusal("One line", NO_KEY_REASON)),
            "{gap:?}"
        );
        assert!(record_values(&m).is_empty(), "{gap:?}");
    }
}

/// One key is one entry, whatever parent fingerprint is written beside it.
#[test]
fn restore_device_key_same_key() {
    use miniscript::bitcoin::base58;
    let (node, _sc) = connected(TIP.blocks);
    let (origin, key) = bob().split_once(']').unwrap();
    let mut data = base58::decode_check(key).unwrap();
    data[5..9].copy_from_slice(&[0; 4]);
    let other = format!("{origin}]{}", base58::encode_check(&data));
    assert_ne!(other, bob());

    // After its plate, and after its `seat key:` line.
    for first in [family_scan_plate(2), seat_key_line(bob(), 2, 'F')] {
        let mut m = family_scanned(&node, &[]);
        accepted(m.scan_public_records(&node, &first));
        let got = accepted(m.scan_public_records(&node, &other));
        assert!(got.contains("0 added · 1 already entered"), "{got}");
        assert_eq!(m.plate_values().len(), 8);
    }
    let mut m = family_scanned(&node, &[]);
    accepted(m.scan_public_records(&node, &format!("@2={}", bob())));
    let before = m.plate_values();
    let repeated = accepted(m.scan_public_records(&node, &format!("@0={}", bob())));
    assert!(
        repeated.contains("0 added · 1 already entered"),
        "{repeated}"
    );
    assert!(!repeated.contains("seat @0"), "{repeated}");
    assert_eq!(m.plate_values(), before);
    // Before them: the plate takes its place.
    let mut m = family_scanned(&node, &[]);
    accepted(m.scan_public_records(&node, &other));
    let got = accepted(m.scan_public_records(&node, bob()));
    assert!(got.contains("0 added · 1 already entered"), "{got}");
    accepted(m.scan_public_records(&node, &family_scan_plate(2)));
    assert_eq!(m.plate_values().len(), 8);
    assert!(record_values(&m).is_empty(), "{:?}", m.plate_values());
}

/// Every chain a session can have is a test network: a key of the main network
/// is refused on that ground. A main network session turns this red.
#[test]
fn restore_session_networks_are_test() {
    let source = include_str!("../../refugium-node/src/node.rs");
    let chains: Vec<&str> = source
        .lines()
        .filter_map(|l| l.trim().strip_prefix("chain: \"")?.strip_suffix("\","))
        .collect();
    assert_eq!(chains, ["testnet4", "signet", "regtest"]);
    for network in [Network::signet(), Network::testnet4()] {
        assert_ne!(restore::mr_network(network), MrNetwork::Main);
    }
}

// ---- SPEC_versioning_v0_1.md (plan step 8) ----------------------------------

// The strings are the vector file's (writer-made).
const MR1_V0: &str = "mr1qqtz7g65x9ql27ejqpqggqpsfs2ye5hdsqyeeuq74d3ddemuwdh2";
const MR1_V2: &str = "mr1zqtz7g65x9ql27ejqpqggqpsfs2ye5hdsqyeeuq3pcqkuzf73349";
const MR1_V0_SET: [&str; 2] = [
    "mr1qjvf9sgqypggyq74anyqqpfuts3e79g4gj",
    "mr1qjvf9sgxpqsqrqsuygvaa5l9uxl46wrn",
];
const MR1_CONTENT_V2: [&str; 2] = [
    "mr1pep6yqgqgpggyq74anyqqmq8xtgx64tml3",
    "mr1pep6yqgxpqsqrqsuygv45h5rhf045yuj",
];
const MR1_SINGLE: &str = "mr1pqtz7g65x9ql27ejqpqggqpsfs2ye5hdsqyeeuqdlnd53qja4rke";
/// The data part of the md1 vector `md1-field-4-single`, without its checksum.
const MD1_FIELD_4: &str = "md1pqpm6j8pqqxqz9sg2vsrdu5ptfqxpqw8";
const MK1_V0: [&str; 2] = [
    "mk1qpr5kdpqpcq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kdy653fpz7dw3u3k",
    "mk1qpr5kdppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83uwje5l468g7gzd5g0gtc",
];
const MK1_CONTENT_V2: [&str; 2] = [
    "mk1ppf8q4pqzcq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3k30h60xh48dudjwp",
    "mk1ppf8q4ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83ayuz5nzkneng5hmhcwax",
];
const MK1_RESERVED: [&str; 2] = [
    "mk1pplwgcpqpuq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kv9dazk9mha2xmn7",
    "mk1pplwgcppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83laerqt4gnrxj707k3pjl",
];

/// `mr1-ok-single`'s header, with the path convention off (so the md1 keeps
/// its own paths), over `md1-field-4-single`'s payload symbols: a carried md1
/// field this release does not read (mr's own `versioning_mr_carried_md1`).
fn mr1_carrying_field_4() -> String {
    use mr_codec::{codex32, header, rows::CardRows};
    let symbols = codex32::unwrap(MR1_SINGLE).unwrap();
    let mut h = header::decode(&symbols, &CardRows).unwrap().header;
    h.path_convention = false;
    let mut out = h.encode(&CardRows).unwrap().to_symbols();
    let data = &MD1_FIELD_4[3..MD1_FIELD_4.len() - 13];
    out.extend(data.bytes().map(|c| {
        b"qpzry9x8gf2tvdw0s3jn54khce6mua7l"
            .iter()
            .position(|&a| a == c)
            .unwrap() as u8
    }));
    codex32::wrap(&out).unwrap()
}

const T2: &str = "mr1: the strings say version 1 and their content says version 2";
const T3: &str = "md1 field 0x04 is not one this release reads";

fn scan(text: &str) -> Result<String, String> {
    let node = Node::new(Network::signet(), "/unused-cookie".into());
    RestoreModel::new().scan_public_records(&node, text)
}

#[test]
fn versioning_rw_restore_names_it() {
    let t1 = |v: u8| format!("mr1 version {v} is not one this release reads (it reads 1)");
    let carried = mr1_carrying_field_4();
    let cases: [(&str, String, String); 7] = [
        ("mr1 version 0", MR1_V0.into(), t1(0)),
        ("mr1 version 2", MR1_V2.into(), t1(2)),
        ("mr1 version 0 chunk", MR1_V0_SET[0].into(), t1(0)),
        (
            "mr1 content version 2",
            MR1_CONTENT_V2.join("\n"),
            T2.into(),
        ),
        ("md1 field in an mr1", carried, T3.into()),
        (
            "mk1 version 0",
            MK1_V0.join("\n"),
            "mk1 version 0 is not one this release reads (it reads 1)".into(),
        ),
        (
            "mk1 content version 2",
            MK1_CONTENT_V2.join("\n"),
            "mk1: the strings say version 1 and their content says version 2".into(),
        ),
    ];
    let mut wrong = Vec::new();
    for (label, text, want) in &cases {
        let got = scan(text);
        if got.as_ref().err() != Some(want) {
            wrong.push(format!("scan {label}: {got:?}"));
        }
    }
    let got = scan(&MK1_RESERVED.join("\n"));
    let want = "mk1: reserved bits are not 0".to_owned();
    if got.as_ref().err() != Some(&want) {
        wrong.push(format!("scan mk1 reserved: {got:?}"));
    }
    // A card string typed into Restore's own field, then a scan: the scan
    // says why the typed entry is not read.
    let node = Node::new(Network::signet(), "/unused-cookie".into());
    let mut m = RestoreModel::new();
    let _ = m.edit_card(MR1_V0);
    let typed = format!(
        "An existing manual entry could not be read. Correct or clear that field before scanning. {}",
        t1(0)
    );
    // The scanned card is a good one: the text says the fault is in the field.
    let got = m.scan_public_records(&node, CARD);
    if got.as_ref().err() != Some(&typed) {
        wrong.push(format!("scan over a typed version 0 card: {got:?}"));
    }
    let _ = m.edit_card("");
    let got = m.scan_public_records(&node, CARD);
    if got.is_err() {
        wrong.push(format!("scan after the field is cleared: {got:?}"));
    }
    // A key typed into Restore's own field, then a scan.
    let mut m = RestoreModel::new();
    let at = m.add_plate();
    let _ = m.edit_plate(at, &MK1_V0.join(" "));
    let got = m.scan_public_records(&node, "card digest: 0123456789abcdef");
    let want = "An existing manual entry could not be read. Correct or clear that field before \
                scanning. mk1 version 0 is not one this release reads (it reads 1)"
        .to_owned();
    if got.as_ref().err() != Some(&want) {
        wrong.push(format!("scan over a typed version 0 key: {got:?}"));
    }
    let mut m = RestoreModel::new();
    let at = m.add_plate();
    let _ = m.edit_plate(at, &MK1_CONTENT_V2.join(" "));
    assert_eq!(
        m.scan_public_records(&node, "card digest: 0123456789abcdef")
            .unwrap_err(),
        "An existing manual entry could not be read. Correct or clear that field before scanning. mk1: the strings say version 1 and their content says version 2"
    );
    // A complete typed card that joins and then is not read (T2, T3): the
    // same beginning, so the fault is not laid on the scanned record.
    for (label, card, said) in [
        ("content version 2", MR1_CONTENT_V2.join("\n"), T2),
        ("md1 field", mr1_carrying_field_4(), T3),
    ] {
        let mut m = RestoreModel::new();
        let _ = m.edit_card(&card);
        let got = m.scan_public_records(&node, "card digest: 0123456789abcdef");
        let want = format!(
            "An existing manual entry could not be read. Correct or clear that field before scanning. {said}"
        );
        if got.as_ref().err() != Some(&want) {
            wrong.push(format!("scan over a typed {label} card: {got:?}"));
        }
    }
    // A chunk of another version after a part of a card is held: it is named
    // for its version, not as another Refugium's plate.
    let mut m = RestoreModel::new();
    let first = m.scan_public_records(&node, MR1_CONTENT_V2[0]);
    let got = m.scan_public_records(&node, MR1_V0_SET[0]);
    if first.is_err() || got.as_ref().err() != Some(&t1(0)) {
        wrong.push(format!(
            "scan version 0 chunk over a held part: {first:?} {got:?}"
        ));
    }
    // Restore's Check.
    for (label, card, want) in [
        ("mr1 version 0", MR1_V0.to_owned(), t1(0)),
        (
            "mr1 version 2 chunk",
            MR1_CONTENT_V2.join("\n"),
            T2.to_owned(),
        ),
        ("md1 field in an mr1", mr1_carrying_field_4(), T3.to_owned()),
    ] {
        let (state, text) = checked(&card, &[], &[]);
        if !matches!(state, Step5State::VerifyRefused(_)) || !text.contains(&want) {
            wrong.push(format!("check {label}: {state:?} {text}"));
        }
    }
    // Open: a Restore draft holding the card does not load.
    for (label, card, want) in [
        ("content-v2", MR1_CONTENT_V2.join("\n"), T2),
        ("field-4", mr1_carrying_field_4(), T3),
    ] {
        let (svc, path) = wallet_file(
            &format!("versioning-{label}"),
            2,
            model(&card, &[], &[]).to_draft(),
        );
        let (mut create, mut restore) = (CreateModel::new(), RestoreModel::new());
        let mut session = SaveSession::new();
        let mut dialog = OpenDialog::new(&svc);
        dialog.set_path(&path.display().to_string());
        dialog.set_password(PW);
        let job = dialog.press_open(&svc).expect("the checks pass");
        let opened = dialog.finish_with(job.run(), &mut create, &mut restore, &mut session);
        // R57: T2 and T3 end as T1 does.
        let want = format!("{want} Nothing in the file has changed.");
        if opened || dialog.message() != Some(want.as_str()) {
            wrong.push(format!("open {label}: {opened} {:?}", dialog.message()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- "verify: passed, but ": what was not compared ---------------------------------

const NOT_COMPARED: &str =
    "Checked, but not everything was compared. mr's message below names what is missing.";

/// mr's ending where some given value was compared and another was not.
const NOT_EVERYTHING: &str =
    "verify: passed, but not everything you gave was compared: the lines above name what was not";

/// Test-network practice cards and keys of mr e4a122f1's own test fixtures
/// (`crates/mr-cli/tests/fj1_common`: N's addendum A over seats @0 and @3, and
/// UK, whose card carries its keys). A uses no key at seat @1, its parent's.
const ADDENDUM: &str =
    "mr1prft47vdtdk4rngupqsyggyqpqrrzft027ejqpqggqpsgvzzshsjxce4v2j50ksey54lqj70usz4jz";
const ADDENDUM_KEYS: [&str; 2] = [
    "[8d8cd58a/270028'/1'/0']tpubDCSyV8fcd1oNEcJw79V5UU7W7FfDM23aWhfGsthryftxeZ2A8eqwpNAAzqSHhNr83JRh68uHnK9tDyz478dHvFyznU8LLcqV7DfAWZAVws1",
    "[2a3ed0c9/270028'/1'/3']tpubDDph5qffE6cweGfhTzhVbQiUtvgniirkXjEQcF1Yb2iEGnxhR1k4tguXpDxJj5mcC6AUHco8C1G6TGZ99hHoUVvycDGpDG8QJ11Mp8Kgpwu",
];
const ADDENDUM_CHECKS: [&str; 2] = [
    "40ca06694f00706b:@0=sc:2c41-6409-109f-8dda-10e7-45b2-b4db-3088",
    "40ca06694f00706b:@3=sc:6852-91fb-3b64-cec8-71d8-1bbc-e6de-7d02",
];
/// Seat @1's right plate, and one with another seed's key under the same fingerprint.
const PARENT_PLATE: &str = "mk1pppv8zpqpj63yqehlcpue0vssqygrqyqsqygrqyqsqyqgdv8e7ha0rgl5vp4kmep93fdzsfzupp0pa922lfswsd0ee40ymmtqfuyxz3n36z4 mk1pppv8zppm5vcuapvy8s525sr0f8e5u3qx4dd59pqu8lnplvnvnkkvv762e3acrl0xma2rd0dmw0qkr3xls7ute3ppzxd6j38s";
const WRONG_PARENT_PLATE: &str = "mk1ppmpw0pqpj63yqehlcpue0vssqygrqyqsqygrqyqsqyqgdv8e7ahmdvsnjp4u9jwq9zk2c4509y7xjzn77me6uka9cmrkdhy9nn745av7ahx mk1ppmpw0pp927cz5d0xw264zgrjf0st59e0sagu3zgp6dsyd2zlzw2yk4f6zd770e5nrx66tnfvjfdsh8anuceh56zyfppxahn3";
const KEYED_CARD: [&str; 6] = [
    "mr1p6mvgpgqy9qqsyzqppyh6hkvsqyzpqqxppsgsc97vgmrx43fk5fqxdaspzh99ntelqqqqqqqyshd3359cgj60at",
    "mr1p6mvgpgxru3g979ydg2t8797mg80p0srmty50khl4etyywlfgmay92ry5cpwjcg9elpvz2e7cq3zdkga43fpmkv",
    "mr1p6mvgpgfwk2u6mtzqhhmesjqe3fvs4lr2v2tf7gy38rz5sqqqqqz3sxkm0yyk9952pytsy9u8sfwzrmkdcwmm5a",
    "mr1p6mvgpgd922lfswsd0ee409hge3e6zcg0pg4fqx7j0nfezqd26mg2zpc0lxr7exe8dvcea54nq7slvywz5nn4zx",
    "mr1p6mvgpgs7uplhnd74pkhkah85qqqqqqdywf2h7m86c6qerudx0pzrcfx5sv9yheamfks3sprns58laqfc5qw27t",
    "mr1p6mvgpg5xc3rmj5n5q4mqs4hhsv6rnr4y4qcpzle4gd4xtkkjj4n4tys5druag30js94lslawdc9hevu465",
];

/// Step 5 after a Check that passed without comparing everything: amber, mr's
/// line as its last, "Watch this Refugium" on, and no done mark at step 4.
#[track_caller]
fn not_everything_compared(m: &RestoreModel, node: &Node, what: &str) {
    let s = m.step5(node);
    assert_eq!(s.state, Step5State::NotEverythingCompared, "{what}");
    assert!(s.state.amber(), "{what}");
    assert_eq!(s.text, Some(NOT_COMPARED), "{what}");
    let w = m.watch_gate(node);
    assert!(w.enabled, "{what}: {:?}", w.reason);
    use refugium_view::create::RailStatus;
    assert_eq!(m.rail_status(node, 4), RailStatus::None, "{what}");
    // Steps 3 and 5 are done only when what is missing is not a key plate.
    let mark = if what == "another Refugium's seat check"
        || what == "a seat check of a parent-only seat"
    {
        RailStatus::Done
    } else {
        RailStatus::None
    };
    assert_eq!(m.rail_status(node, 3), mark, "{what}");
    assert_eq!(m.rail_status(node, 5), mark, "{what}");
}

/// On the real mr: a plate at a seat the card does not use, right or wrong,
/// another Refugium's seat check, and a card given alone never read "Checked".
#[test]
fn check_not_everything_compared() {
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let addendum = |plates: &[&str]| {
        let keys = [&ADDENDUM_KEYS[..], plates].concat();
        model(ADDENDUM, &keys, &ADDENDUM_CHECKS)
    };
    let mut m = addendum(&[]);
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    for (what, plate) in [
        ("the parent's right plate", PARENT_PLATE),
        ("the parent's wrong plate", WRONG_PARENT_PLATE),
    ] {
        let mut m = addendum(&[plate]);
        check(&mut m, &mut node, &sc, &api);
        not_everything_compared(&m, &node, what);
        assert_eq!(verify_last_line(&m, &node), NOT_EVERYTHING, "{what}");
        let text = panel_text(&m.step5(&node).panels[0]);
        assert!(text.contains("seat @1: in no shape of this card"), "{text}");
    }
    // Another Refugium's seat check beside a complete set.
    let foreign = SC1.replace("52f7710efc8c50c5", "0000000000000000");
    let mut m = model(
        CARD,
        &[&format!("@0={PLATE0}"), &format!("@1={PLATE1}")],
        &[SC0, SC1, &foreign],
    );
    check(&mut m, &mut node, &sc, &api);
    not_everything_compared(&m, &node, "another Refugium's seat check");
    assert_eq!(verify_last_line(&m, &node), NOT_EVERYTHING);
    // A card that carries its keys, given alone.
    let mut m = model(&KEYED_CARD.join("\n"), &[], &[]);
    check(&mut m, &mut node, &sc, &api);
    not_everything_compared(&m, &node, "the card alone");
    let last = verify_last_line(&m, &node);
    assert!(
        last.starts_with("verify: passed, but only the card itself was read: "),
        "{last}"
    );
}

/// [`KEYED_CARD`]'s digest, its three seats' key records, and seat @0's check.
const KEYED_DIGEST: &str = "c915607e26b717b7";
const KEYED_RECORDS: [&str; 3] = [
    "@0=[8d8cd58a/270028'/1'/0']tpubDC2Q4xK4XH72GJowD4aqmp7XH2veN5Wg9VReAgPN4n4MjgxG9uwCahiSEASH3ZnyKm3Za58x5uoFvDXGPxYR92e4DH2GXS2YYTm73cQUgHK",
    "@1=[b5120337/270028'/1'/1']tpubDC2Q4xK4XH72L6kncD4wjDaRceDLkK3aysV6cx1jC9wSMmkMxrPQSuesURtVd87LYLVtCnUPdqGg5SYT7BRbt5B7JVxNmiRy3xqz8c6pUK2",
    "@2=[c022b94b/270028'/1'/2']tpubDC2Q4xK4XH72P7qvtRBYDyUyBcQfT457oK5PRfqLhQFA9FzWgkhAdQU2zb3SReRRdMYhSsRN4bz6RUjYdNi1t44Zh1Z3KrbyN3PPcoJT32p",
];
const KEYED_CHECK_0: &str = "a4cfb7df4c2a0789:@0=sc:a327-b975-b498-6595-9717-5267-4cbd-3480";

/// On the real mr: a card that carries its keys passes with a bare "verify:
/// passed" whatever is given with it. Checked stands only when a key plate or
/// key record of every seat was compared.
#[test]
fn check_names_the_seats_no_plate_was_compared_for() {
    use refugium_view::create::RailStatus::{Done, None as NoMark};
    const ALL: &str = "Not checked: the key plates of seat @0 (SEED B), seat @1 (SEED C) and seat @2 (SEED F). No plate or key record of these seats was compared, so their plates can be wrong, unreadable or missing. Add them at step 3 of Restore and check again.";
    const TWO: &str = "Not checked: the key plates of seat @1 (SEED C) and seat @2 (SEED F). No plate or key record of these seats was compared, so their plates can be wrong, unreadable or missing. Add them at step 3 of Restore and check again.";
    const LAST: &str = "Not checked: the key plate of seat @2 (SEED F). No plate or key record of this seat was compared, so its plate can be wrong, unreadable or missing. Add it at step 3 of Restore and check again.";
    /// What is given beside the card: the digest, the key records, the seat checks; and the line.
    type Row = (
        &'static str,
        bool,
        &'static [&'static str],
        &'static [&'static str],
        Option<&'static str>,
    );
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let rows: [Row; 5] = [
        ("the digest alone", true, &[], &[], Some(ALL)),
        ("one key record", true, &KEYED_RECORDS[..1], &[], Some(TWO)),
        (
            "a seat check alone",
            false,
            &[],
            &[KEYED_CHECK_0],
            Some(ALL),
        ),
        (
            "two key records",
            false,
            &KEYED_RECORDS[..2],
            &[],
            Some(LAST),
        ),
        ("every key record", false, &KEYED_RECORDS, &[], None),
    ];
    let mut wrong = Vec::new();
    for (what, digest, records, checks, named) in rows {
        let mut m = model(&KEYED_CARD.join("\n"), records, checks);
        if digest {
            assert!(!m.edit_digest(KEYED_DIGEST));
        }
        check(&mut m, &mut node, &sc, &api);
        let s = m.step5(&node);
        // mr 0.1.0-alpha.7 says it too: its last line names the seats, and
        // step 5 keeps to its own words for them.
        let last = verify_last_line(&m, &node);
        match named {
            None => assert_eq!(last, "verify: passed", "{what}"),
            Some(_) => assert!(
                last.starts_with(
                    "verify: passed, but no plate, record or seed was compared at seat"
                ),
                "{what}: {last}"
            ),
        }
        let (want, text, mark) = match named {
            None => (
                Step5State::Checked,
                "mr checked the Refugium plate, the key plates and every seat.",
                Done,
            ),
            Some(_) => (
                Step5State::NotEverythingCompared,
                "mr checked the Refugium plate, but not every key plate.",
                NoMark,
            ),
        };
        if s.state != want || s.text != Some(text) {
            wrong.push(format!("{what}: {:?} {:?}", s.state, s.text));
        }
        if s.seats.as_deref() != named || !s.lines.is_empty() {
            wrong.push(format!("{what}: {:?} {:?}", s.seats, s.lines));
        }
        // No green mark for a part; watching stays possible.
        let marks = [3, 5].map(|n| m.rail_status(&node, n));
        if marks != [mark; 2] {
            wrong.push(format!("{what}: steps 3 and 5 {marks:?}"));
        }
        assert!(m.watch_gate(&node).enabled, "{what}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The card alone: mr's own ending, and the seats beside it.
    let mut m = model(&KEYED_CARD.join("\n"), &[], &[]);
    check(&mut m, &mut node, &sc, &api);
    assert_eq!(m.step5(&node).seats.as_deref(), Some(ALL));
}

/// A card without keys, given the plate of one seat of two: whatever mr says of
/// it, no text and no mark says that every key plate was checked.
#[test]
fn check_one_plate_of_a_card_without_keys_is_never_checked() {
    use refugium_view::create::RailStatus;
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    for checks in [&[][..], &[SC0][..]] {
        let mut m = model(CARD, &[&format!("@0={PLATE0}")], checks);
        assert!(!m.edit_digest(DIGEST));
        check(&mut m, &mut node, &sc, &api);
        let s = m.step5(&node);
        assert_ne!(s.state, Step5State::Checked, "{checks:?}");
        assert!(
            !s.text.unwrap_or_default().contains("the key plates"),
            "{checks:?}: {:?} {:?}",
            s.state,
            s.text
        );
        if s.state.watchable() {
            assert!(s.seats.is_some_and(|t| t.contains("seat @1")), "{checks:?}");
        }
        assert_eq!(m.rail_status(&node, 3), RailStatus::None, "{checks:?}");
        assert_eq!(m.rail_status(&node, 5), RailStatus::None, "{checks:?}");
    }
}

/// Seat @2's plate, which only the parent uses too, and a plate at a path of
/// no seat (both name no wallet).
const SECOND_PARENT_PLATE: &str = "mk1ppd54vpqpnqz9w2tlcpue0vssqygrqyqsqyg9qyqsqyqgdv8e7vrn6776guj40ak0435pj8c6v7zy8sjdfqc2f0nmkndqw75nslz6fq92683 mk1ppd54vpp3sprnsmzy0w2jwszhvzzk77pngwvw5j5rqytlx4pk5ew6622kw4vjz350n4z972qkh7x62kvz5kv243f33vvw48yj";
const NO_SEAT_PLATE: &str = "mk1ppds00pqp3tp7z68lcpue0vssqygrqyqsqyg0qyqsqyqgdv8e7wxpa5au3eaeugs0waqcrd50lyxp58eduatfj0zzsg867ms8gxmhkj6ux4x mk1ppds00ppz5y8ekmzs23zpqqzy7j28l7j60vcemq9sz6yygq3pt3tdhnqanxnu8wm7hcs744aj9hkc8h5fq9dky7aj7635570w";
const UNUSED_SEAT_1: &str = "seat @1: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it";
const UNUSED_SEAT_2: &str = "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it";
const FOREIGN_CHECK: &str = "0000000000000000:@1=sc:1535-1c29-55a4-1356-e4c9-f3ab-e9cb-9313";
const FOREIGN_WARNING: &str =
    "warning: `--seat-check` value 3 names no card given here, so it checks nothing";

/// On the real mr: step 5 repeats, before mr's last line, every line that names
/// a given value mr did not compare, each once and in mr's order, and no line
/// that only reports the card or a value that passed. A seat of the parent's
/// where nothing was given (@2 beside a plate at @1) is not named.
#[test]
fn check_lines_name_what_was_not_compared() {
    /// What it is, the plates and the seat checks given beside the addendum's
    /// own, and the lines that name them.
    type Row = (
        &'static str,
        &'static [&'static str],
        &'static [&'static str],
        &'static [&'static str],
    );
    let rows: [Row; 7] = [
        (
            "a wrong plate at a parent-only seat",
            &[WRONG_PARENT_PLATE],
            &[],
            &[
                "plate 3 → seat @1",
                UNUSED_SEAT_1,
                "seat @1 (letter C): sits in no shape of this card",
            ],
        ),
        (
            "the right plate there",
            &[PARENT_PLATE],
            &[],
            &[
                "plate 3 → seat @1",
                UNUSED_SEAT_1,
                "seat @1 (letter C): sits in no shape of this card",
            ],
        ),
        (
            "two stray plates",
            &[WRONG_PARENT_PLATE, SECOND_PARENT_PLATE],
            &[],
            &[
                "plate 3 → seat @1",
                "plate 4 → seat @2",
                UNUSED_SEAT_1,
                UNUSED_SEAT_2,
                "seat @1 (letter C): sits in no shape of this card",
                "seat @2 (letter F): sits in no shape of this card",
            ],
        ),
        (
            "a plate at no seat's path",
            &[NO_SEAT_PLATE],
            &[],
            &["plate at m/270028'/1'/7': no seat of this card"],
        ),
        (
            "another Refugium's seat check",
            &[],
            &[FOREIGN_CHECK],
            &[FOREIGN_WARNING],
        ),
        (
            "a seat check of a parent-only seat",
            &[],
            &["40ca06694f00706b:@1=sc:1535-1c29-55a4-1356-e4c9-f3ab-e9cb-9313"],
            &[
                "warning: `--seat-check` value 3 names seat @1, which no shape of this card uses, so it checks nothing",
            ],
        ),
        (
            "a stray plate and another Refugium's seat check",
            &[WRONG_PARENT_PLATE],
            &[FOREIGN_CHECK],
            &[
                "plate 3 → seat @1",
                UNUSED_SEAT_1,
                "seat @1 (letter C): sits in no shape of this card",
                FOREIGN_WARNING,
            ],
        ),
    ];
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    for (what, plates, checks, named) in rows {
        let mut m = model(
            ADDENDUM,
            &[&ADDENDUM_KEYS[..], plates].concat(),
            &[&ADDENDUM_CHECKS[..], checks].concat(),
        );
        check(&mut m, &mut node, &sc, &api);
        not_everything_compared(&m, &node, what);
        let want = [named, &[NOT_EVERYTHING]].concat();
        assert_eq!(m.step5(&node).lines, want, "{what}");
    }
    // A card that carries its keys: alone, mr's last line says it all.
    let mut m = model(&KEYED_CARD.join("\n"), &[], &[]);
    check(&mut m, &mut node, &sc, &api);
    let last = verify_last_line(&m, &node);
    assert_eq!(m.step5(&node).lines, [last], "the card alone");
    // With another Refugium's seat check, "The lines above say why".
    let mut m = model(&KEYED_CARD.join("\n"), &[], &[FOREIGN_CHECK]);
    check(&mut m, &mut node, &sc, &api);
    let last = verify_last_line(&m, &node);
    assert!(last.ends_with("The lines above say why"), "{last}");
    let warning = FOREIGN_WARNING.replace("value 3", "value 1");
    assert_eq!(m.step5(&node).lines, [warning, last]);
    // Checked repeats nothing.
    let mut m = model(ADDENDUM, &ADDENDUM_KEYS, &ADDENDUM_CHECKS);
    check(&mut m, &mut node, &sc, &api);
    assert!(m.step5(&node).lines.is_empty());
}

/// The real check of the restore set, with `before` put before mr's last line,
/// that line replaced by `last` where one is given, and `warning` added.
struct LinesApi {
    before: Vec<String>,
    warning: Option<&'static str>,
    last: Option<&'static str>,
}

impl RestoreApi for LinesApi {
    fn verify(&self, req: VerifyRequest, network: MrNetwork, io: &mut dyn Io) -> Outcome<()> {
        let mut o = restore::RealApi.verify(req, network, io);
        let last = o.report.out.pop().expect("mr's last line");
        o.report.out.extend(self.before.iter().cloned());
        o.report.out.push(self.last.map_or(last, str::to_owned));
        if let Some(w) = self.warning {
            o.report.warn(w);
        }
        o
    }

    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        restore::RealApi.export(req, network, io)
    }
}

/// mr's outcome for a card of several wallets given one key plate of two and no
/// seat check: it passes, and exports the wallets that plate completes.
struct OnePlateApi;

impl RestoreApi for OnePlateApi {
    fn verify(&self, _: VerifyRequest, _: MrNetwork, _: &mut dyn Io) -> Outcome<()> {
        let mut report = Report::default();
        report.out = vec![
            "set id: 52f7710efc8c50c5".to_owned(),
            "plate 1 → seat @0, sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8".to_owned(),
            "verify: passed, but seat @0 is only filled: nothing on this card ties its key"
                .to_owned(),
        ];
        Outcome {
            report,
            result: Ok((0, ())),
        }
    }

    fn export(
        &self,
        req: ExportRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Vec<WatchDescriptor>> {
        watch_support::SetApi::restore().export(req, network, io)
    }
}

/// Not every seat tied, and a seat with no key plate at all: the sentence does
/// not say that the key plates were checked, and the wallet's line names the seat.
#[test]
fn check_not_tied_names_the_seat_without_a_plate() {
    let (mut node, sc) = connected(100);
    let mut m = model(CARD, &[&format!("@0={PLATE0}")], &[]);
    watch_support::check_at(&mut m, &mut node, &sc, &OnePlateApi, TIP_HEIGHT.into());
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NotEveryTied);
    assert_eq!(
        s.text,
        Some(
            "mr checked the Refugium plate, but not every key plate and not every seat. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. The lines below name what was not compared."
        )
    );
    let seats = s.seats.expect("the seat without a plate");
    assert!(
        seats.starts_with("Not checked: the key plate of seat @1 (SEED "),
        "{seats}"
    );
    assert_eq!(
        m.rail_status(&node, 3),
        refugium_view::create::RailStatus::None
    );
}

/// A line of mr's this wallet does not know is shown, once, and so is one that
/// only begins as a known one does; the known reports beside it are not.
#[test]
fn check_unknown_line_is_shown() {
    let unknown = [
        "a line this wallet does not know",
        "seat @0: compared with nothing, for a reason this wallet does not know",
        "seat @1 (letter B): not compared",
        "seat @1 (keyed by the card) was not compared",
        "seat @1: unconfirmed",
        "plate 2 → seat @1 was not compared",
        "plate 2: not compared",
        "shape 1: not compared",
        "seat @1: in no shape of any card given, so plate 2 checks nothing",
    ];
    let known = [
        "horizon: 40 years",
        "shape 1: own wallet: no row marked",
        "seat @1 (letter B): sits in shapes 0 and 1",
        "seat @1: confirmed by the Pubkeys TLV",
        "seat @1 (keyed by the card)",
        "set id: matches",
        "card digest: matches",
    ];
    let before = [&unknown[..], &known[..], &unknown[..1]].concat();
    let api = LinesApi {
        before: before.into_iter().map(str::to_owned).collect(),
        warning: None,
        last: Some(NOT_EVERYTHING),
    };
    let (mut node, sc) = connected(100);
    let mut m = restore_set();
    watch_support::check_at(&mut m, &mut node, &sc, &api, TIP_HEIGHT.into());
    let s = m.step5(&node);
    assert_eq!(s.state, Step5State::NotEverythingCompared);
    assert_eq!(s.lines, [&unknown[..], &[NOT_EVERYTHING]].concat());
}

/// "Not every seat tied" beside a key plate mr did not compare.
const NOT_TIED_NOT_EVERY_KEY: &str = "mr checked the Refugium plate, but not every key plate and not every seat. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. mr's message below names what was not compared.";
/// The same beside a seat check only.
const NOT_TIED_OTHER_VALUE: &str = "mr checked the Refugium plate and the key plates, but nothing ties every seat's key to this wallet: mr's line below says which and why. You can watch this Refugium, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks (step 4), from the kit notes or from another member of this Refugium, and check again. mr's message below names what was not compared.";

/// Step 5 after a Check that ended "not every seat tied": amber, `text`, and
/// `named` then verify's last line; "Watch this Refugium" on, step 4 not done.
#[track_caller]
fn not_tied(m: &RestoreModel, node: &Node, text: &str, named: &[&str], what: &str) {
    use refugium_view::create::RailStatus;
    let s = m.step5(node);
    assert_eq!(s.state, Step5State::NotEveryTied, "{what}");
    let last = verify_last_line(m, node);
    assert_eq!(s.lines, [named, &[last.as_str()]].concat(), "{what}");
    assert_eq!(s.text, Some(text), "{what}");
    let w = m.watch_gate(node);
    assert!(w.enabled, "{what}: {:?}", w.reason);
    assert_eq!(m.rail_status(node, 4), RailStatus::None, "{what}");
}

/// On the real mr, seat checks missing too: a value mr compared with nothing
/// is named as in `check_lines_name_what_was_not_compared`, and the sentence
/// does not say the key plates were checked when one was not. Without such a
/// value nothing changes.
#[test]
fn check_not_tied_names_what_was_not_compared() {
    const LETTER_1: &str = "seat @1 (letter C): sits in no shape of this card";
    let plate_at_1 = ["plate 3 → seat @1", UNUSED_SEAT_1, LETTER_1];
    let foreign = FOREIGN_WARNING.replace("value 3", "value 1");
    let foreign_2 = FOREIGN_WARNING.replace("value 3", "value 2");
    let api = Recorder::default();
    let (mut node, sc) = connected(100);
    let mut run = |plates: &[&str], checks: &[&str], text: &str, named: &[&str], what: &str| {
        let mut m = model(ADDENDUM, &[&ADDENDUM_KEYS[..], plates].concat(), checks);
        check(&mut m, &mut node, &sc, &api);
        not_tied(&m, &node, text, named, what);
    };
    run(&[], &[], NOT_TIED, &[], "no stray value");
    run(
        &[],
        &ADDENDUM_CHECKS[..1],
        NOT_TIED,
        &[],
        "one seat check of two",
    );
    for (what, plate) in [
        ("a wrong plate", WRONG_PARENT_PLATE),
        ("a right plate", PARENT_PLATE),
    ] {
        run(&[plate], &[], NOT_TIED_NOT_EVERY_KEY, &plate_at_1, what);
    }
    run(
        &[WRONG_PARENT_PLATE, SECOND_PARENT_PLATE],
        &[],
        NOT_TIED_NOT_EVERY_KEY,
        &[
            "plate 3 → seat @1",
            "plate 4 → seat @2",
            UNUSED_SEAT_1,
            UNUSED_SEAT_2,
            LETTER_1,
            "seat @2 (letter F): sits in no shape of this card",
        ],
        "two stray plates",
    );
    run(
        &[NO_SEAT_PLATE],
        &[],
        NOT_TIED_NOT_EVERY_KEY,
        &["plate at m/270028'/1'/7': no seat of this card"],
        "a plate at no seat's path",
    );
    run(
        &[],
        &[FOREIGN_CHECK],
        NOT_TIED_OTHER_VALUE,
        &[&foreign],
        "another Refugium's seat check",
    );
    run(
        &[],
        &["40ca06694f00706b:@1=sc:1535-1c29-55a4-1356-e4c9-f3ab-e9cb-9313"],
        NOT_TIED_OTHER_VALUE,
        &[
            "warning: `--seat-check` value 1 names seat @1, which no shape of this card uses, so it checks nothing",
        ],
        "a seat check of a parent-only seat",
    );
    run(
        &[WRONG_PARENT_PLATE],
        &[ADDENDUM_CHECKS[0], FOREIGN_CHECK],
        NOT_TIED_NOT_EVERY_KEY,
        &[plate_at_1[0], plate_at_1[1], plate_at_1[2], &foreign_2],
        "a stray plate and another Refugium's seat check",
    );
    run(
        &[],
        &["0000000000000000:@1=sc:1535-1c29-55a4-1356-e4c9"],
        NOT_TIED_OTHER_VALUE,
        &[
            "warning: `--seat-check` value 1 is a seat check in a former form and names no card given here: re-print that card's kit notes from its kit's re-mint note",
        ],
        "another Refugium's seat check in a former form",
    );
}

/// "Not every seat tied" with lines put before mr's last one: a line this
/// wallet does not know is shown, and as it can mean a plate the sentence does
/// not say the key plates were checked. mr's "filled by" lines, which its last
/// line repeats, are not shown; one that ends another way is. A warning that
/// names no value compared with nothing changes nothing here: it stays with
/// the panels' warnings.
#[test]
fn check_not_tied_unknown_line_is_shown() {
    let filled = "seat @1: filled by plate 2, sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757 (fingerprint-disputed: compare this seat check with the seat holder's)";
    let odd = "seat @1: filled by plate 2, for a reason this wallet does not know";
    let unknown = "a line this wallet does not know";
    for (before, warning, text, named) in [
        (vec![filled], None, NOT_TIED, vec![]),
        (
            vec![unknown, filled],
            None,
            NOT_TIED_NOT_EVERY_KEY,
            vec![unknown],
        ),
        (vec![odd], None, NOT_TIED_NOT_EVERY_KEY, vec![odd]),
        (
            vec![],
            Some("another thing this wallet does not know"),
            NOT_TIED,
            vec![],
        ),
    ] {
        let api = LinesApi {
            before: before.iter().map(|l| (*l).to_owned()).collect(),
            warning,
            last: None,
        };
        let (mut node, sc) = connected(100);
        let mut m = watch_support::restore_set_untied();
        watch_support::check_at(&mut m, &mut node, &sc, &api, TIP_HEIGHT.into());
        let what = format!("{before:?} {warning:?}");
        not_tied(&m, &node, text, &named, &what);
        if let Some(w) = warning {
            let shown = panel_text(&m.step5(&node).panels[0]);
            assert!(shown.contains(&format!("warning: {w}")), "{shown}");
        }
    }
}

/// Every ending of mr's `verify` that begins "verify: passed, but " has its
/// state:only-filled seats keep "Checked, not every seat tied", every other
/// one, an unknown one included, is "not everything compared"; none is Checked.
/// `verify_endings_are_the_pinned_mr_sources` pins mr's list.
#[test]
fn check_every_passed_but_ending_has_its_state() {
    use Step5State::{NotEveryTied, NotEverythingCompared};
    use watch_support::{SetApi, check_other};
    let rows = [
        (
            "seat @1 is only filled: nothing on this card ties its key to this wallet; compare",
            NotEveryTied,
        ),
        (
            "seats @0, @1 are only filled: nothing on this card ties their keys to this wallet",
            NotEveryTied,
        ),
        (
            "not everything you gave was compared: the lines above name what was not",
            NotEverythingCompared,
        ),
        (
            "the first card itself was compared with nothing: add --digest with its card digest",
            NotEverythingCompared,
        ),
        (
            "only the card itself was read: nothing you gave was compared with it.",
            NotEverythingCompared,
        ),
        (
            "only the cards themselves were read: nothing you gave was compared with them.",
            NotEverythingCompared,
        ),
        (
            "the md1 card was compared at seat @0 by fingerprint only: this card's xpub there",
            NotEverythingCompared,
        ),
        (
            "no plate, record or seed was compared at seats @0, @1: a wrong or missing key plate",
            NotEverythingCompared,
        ),
        (
            "the md1 card was compared by template and origin paths only: no seat has",
            NotEverythingCompared,
        ),
        ("an ending this wallet does not know", NotEverythingCompared),
        (
            "seat @0 is only filled by half: an ending this wallet does not know",
            NotEverythingCompared,
        ),
        ("", NotEverythingCompared),
    ];
    let (mut node, sc) = connected(100);
    for (ending, want) in rows {
        let api = SetApi {
            last_line: format!("verify: passed, but {ending}"),
            ..SetApi::restore()
        };
        let mut m = restore_set();
        check_other(&mut m, &mut node, &sc, &api);
        let s = m.step5(&node);
        assert_eq!(s.state, want, "{ending:?}");
        assert!(s.state.amber(), "{ending:?}");
        assert!(m.watch_gate(&node).enabled, "{ending:?}");
        assert_eq!(
            verify_last_line(&m, &node),
            api.last_line,
            "{ending:?}: verbatim"
        );
        // Create's finish watches on Checked only.
        let mut m = RestoreModel::new();
        m.hold(restore::HeldInputs {
            card: vec![CARD.to_owned()],
            digest: DIGEST.to_owned(),
            plates: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
            seat_checks: vec![SC0.to_owned(), SC1.to_owned()],
            born: None,
        });
        check_other(&mut m, &mut node, &sc, &api);
        assert_eq!(m.step5(&node).state, want, "{ending:?}, held");
        assert!(!m.watch_gate(&node).enabled, "{ending:?}, held");
    }
}

#[test]
fn restore_device_key_separates_a_second_key_from_a_broken_line() {
    let key = bob();
    let (origin, body) = key.split_once(']').unwrap();
    let (left, right) = body.split_at(25);
    for (input, why) in [
        (
            format!("{key} Bob"),
            "there is something after the key: leave it out",
        ),
        (
            format!("{key} Bob's phone"),
            "there is something after the key: leave it out",
        ),
        (
            format!("{key} {key}"),
            "this entry holds more than one key: put each key in its own entry",
        ),
        (
            format!("{origin}]{left} {right}"),
            "there is a space inside the key: copy it again without spaces or line breaks",
        ),
        (
            format!("{origin}]{left}\n{right}"),
            "there is a space inside the key: copy it again without spaces or line breaks",
        ),
    ] {
        let m = model(&family_card(), &[&input], &[]);
        assert_eq!(m.plate_refusal(0), Some(device_refusal("Entry 1", why)));
        assert!(m.plate_values().is_empty());
    }
}

#[test]
fn restore_network_alias() {
    use miniscript::bitcoin::NetworkKind;
    let (node, _sc) = connected(TIP.blocks);
    let lines = family_scan_plate(2);
    let mut plate = mk_codec::decode(&lines.split_whitespace().collect::<Vec<_>>()).unwrap();
    plate.xpub.network = NetworkKind::Main;
    let main = mk_codec::encode(&plate).unwrap().join("\n");
    let (origin, key) = bob().split_once(']').unwrap();
    let (fp, path) = origin[1..].split_once('/').unwrap();
    let seat =
        format!("seat key: seat @2 (letter F): origin path m/{path}, xpub {key}, fingerprint {fp}");
    let marked = format!("@2={}", bob());
    for (pair, kept) in [
        ([main.as_str(), bob()], bob()),
        ([bob(), main.as_str()], bob()),
        ([main.as_str(), seat.as_str()], marked.as_str()),
        ([seat.as_str(), main.as_str()], &marked),
    ] {
        let mut m = family_scanned(&node, family_checks());
        for line in pair {
            accepted(m.scan_public_records(&node, line));
        }
        assert_eq!(m.plate_values().len(), 8);
        assert!(m.auto_check_due());
        assert_eq!(record_values(&m), [kept]);
        let (state, text) = checked(&family_card(), &m.plate_values(), family_checks());
        assert_eq!(state, Step5State::Checked, "{text}");
        three_wallets_are_watched(&m.plate_values());
    }
}

/// A key plate of another network is set aside when the device's record names the same key. Check
/// never sees it, so the wallets it names decide nothing at the scan either: not that the plates
/// are of two Refugiums, not that one was made for another wallet, not that they do name one.
#[test]
fn restore_a_plate_set_aside_names_no_wallet_at_the_scan() {
    use miniscript::bitcoin::NetworkKind;
    let (node, _sc) = connected(TIP.blocks);
    let read = |i: usize| {
        let text = family_scan_plate(i);
        mk_codec::decode(&text.split_whitespace().collect::<Vec<_>>()).unwrap()
    };
    let lines = |plate: &mk_codec::KeyCard| mk_codec::encode(plate).unwrap().join("\n");
    let own = read(2).wallet_ties;
    // Whether the other plates name their wallets, or none does.
    for tied in [true, false] {
        let mut start = vec![family_card()];
        start.extend((0..8).filter(|&i| i != 2).map(|i| {
            let mut plate = read(i);
            if !tied {
                plate.wallet_ties.clear();
            }
            lines(&plate)
        }));
        start.extend(family_checks().iter().map(|c| (*c).to_owned()));
        let mut alone = scanned(&node, &start);
        let want = accepted(alone.scan_public_records(&node, bob()));
        for ties in [own.clone(), vec![[0xde, 0xad, 0xbe, 0xef]], vec![]] {
            let mut plate = read(2);
            plate.xpub.network = NetworkKind::Main;
            plate.wallet_ties = ties;
            let main = lines(&plate);
            let mut m = scanned(&node, &start);
            accepted(m.scan_public_records(&node, bob()));
            let said = accepted(m.scan_public_records(&node, &main));
            for line in [
                refugium_words::restore::KEY_PLATES_NAME_NO_WALLET,
                "was made for another wallet",
            ] {
                assert_eq!(said.contains(line), want.contains(line), "{said}\n{want}");
            }
            assert_eq!(m.plate_values(), alone.plate_values());
            let mut m = scanned(&node, &start);
            // Before its record the plate is no alias yet; the record then sets it aside.
            if m.scan_public_records(&node, &main).is_ok() {
                accepted(m.scan_public_records(&node, bob()));
                assert_eq!(record_values(&m), [bob()]);
            }
        }
    }
}

#[test]
fn restore_corrected_origin() {
    let (node, _sc) = connected(TIP.blocks);
    let zero = format!("[00000000/{}", bob().split_once('/').unwrap().1);
    // With no card to ask, the known fingerprint stays in either order, and the card fits it.
    for order in [[bob(), zero.as_str()], [zero.as_str(), bob()]] {
        let mut m = scanned(&node, &order);
        assert_eq!(record_values(&m), [bob()]);
        accepted(m.scan_public_records(&node, &family_card()));
        assert_eq!(record_values(&m), [bob()]);
    }
    // A correction under another seat's mark is none: the first record stays.
    let marked = format!("@2={}", bob());
    let other = format!("@3=[11111111/{}", bob().split_once('/').unwrap().1);
    let mut m = scanned(&node, &[marked.as_str()]);
    let _ = m.scan_public_records(&node, &other);
    assert_eq!(record_values(&m), [marked]);
    let mut m = family_scanned(&node, family_checks());
    accepted(m.scan_public_records(&node, bob()));
    assert!(m.scan_public_records(&node, &zero).is_err());
    assert_eq!(record_values(&m), [bob()]);
}

/// A card made with `--no-fingerprints` asks for `[00000000/...]`: that form takes the known one's
/// place once the card is there, whichever of the three came first.
#[test]
fn restore_zero_fingerprint_card() {
    let (node, _sc) = connected(TIP.blocks);
    let zero = format!("[00000000/{}", bob().split_once('/').unwrap().1);
    let rows: Vec<&str> = family::LINES[8..12].to_vec();
    let net = mr_codec::Network::Signet;
    let card = mr_codec::chunked::decode_strings(&rows, net).unwrap();
    let mut shapes: Vec<_> = (0..card.header.shape_count())
        .map(|k| card.shape(k).unwrap().descriptor().clone())
        .collect();
    for (_, fp) in shapes
        .iter_mut()
        .flat_map(|d| d.tlv.fingerprints.iter_mut().flatten())
    {
        *fp = [0; 4];
    }
    let card = mr_codec::chunked::encode_card_shapes(&card.header, &shapes, net)
        .unwrap()
        .join("\n");
    assert_ne!(card, family_card());
    for order in [
        [card.as_str(), bob(), &zero],
        [bob(), &card, &zero],
        [&zero, bob(), &card],
        [bob(), &zero, &card],
    ] {
        let mut m = scanned(&node, &order);
        accepted(m.scan_public_records(&node, &zero));
        assert_eq!(record_values(&m).len(), 1);
        assert!(
            record_values(&m)[0].ends_with(&zero),
            "{:?}",
            record_values(&m)
        );
    }
}

#[path = "regtest_support/cards.rs"]
mod skp_cards;

#[test]
fn skp_restore() {
    let made = skp_cards::mint(
        "wsh(sortedmulti(2,@0,@1))",
        2,
        324700,
        1_790_985_704,
        skp_cards::Delta::None,
    );
    assert_eq!(made.plates.len(), 2);
    let mut m = made.restore();
    let (mut node, sc) = watch_support::connected();
    watch_support::check(&mut m, &mut node, &sc);
    sc.reply(Method::ListWallets, serde_json::json!([made.wallet()]));
    watch_support::items_4_5(&sc, &[]);
    watch_support::import_all(&sc, 2);
    watch_support::watch(&mut m, &mut node, &sc);
    let shown = m.step6(&node, Duration::ZERO);
    assert_eq!(
        shown.state,
        refugium_view::restore::Step6State::Watching,
        "{:?}",
        shown.lines
    );
    let d = &m.kept(&node).unwrap().descriptors[0];
    let keys = (0..2)
        .map(|s| format!("{}/0/*", skp_cards::record(s).split_once('=').unwrap().1))
        .collect::<Vec<_>>();
    let original = format!("wsh(sortedmulti(2,{}))", keys.join(","));
    let first = |desc: &str| {
        mr_codec::export::addresses(desc, [0, 0], mr_codec::api::Network::Signet)
            .unwrap()
            .remove(0)
    };
    assert_eq!(first(&d.descriptor), first(&original));
    for absent in 0..2 {
        let missing = model(&made.card, &[&made.plates[1 - absent]], &[]);
        assert!(
            missing
                .own_key_help()
                .unwrap()
                .starts_with(&format!("The key for seat @{absent} is still missing."))
        );
        assert!(!missing.watch_gate(&node).enabled);
    }
}
