//! Restore, step 6: a month or a code 1 given in this sitting that asks for blocks from before the
//! earliest one Bitcoin Core scanned for the wallet always gets the rescan offer. Every cell of
//! {how the wallet was first scanned} x {what is given after it} x {the same sitting, reopened} x
//! {a network whose floor is 0, signet, testnet4}, on a stand-in node that keeps the block its
//! scans reached back to. Its own test binary: the session network is bound once per process.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Map, Method, Value};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Network, Node, NodeState};
use refugium_view::restore::scan_record::{Mark, MemoryRecords, ScanRecords};
use refugium_view::restore::{RealApi, RestoreModel};
use serde_json::json;
use serde_json::value::RawValue;
use support::{CARD, PLATE0, PLATE1, SC0, SC1};

#[allow(dead_code)]
mod support;
#[path = "watch_support/mod.rs"]
mod ws;

/// A stand-in Bitcoin Core: a block every ten minutes, and one wallet.
#[derive(Clone)]
struct Model {
    chain: &'static str,
    tip: u64,
    /// The median time of block 0.
    genesis: u64,
    /// The `timestamp` the descriptors were imported at, once they are.
    since: Option<u64>,
    /// The earliest block a scan reached back to.
    from: Option<u64>,
    /// The block of the wallet's one payment.
    paid: Option<u64>,
    /// The starts of the rescans, in order.
    rescans: Vec<u64>,
}

impl Model {
    fn mt(&self, h: u64) -> u64 {
        self.genesis + h * 600
    }

    /// The first block at or after `t`.
    fn at(&self, t: u64) -> u64 {
        t.saturating_sub(self.genesis).div_ceil(600).min(self.tip)
    }

    fn scan(&mut self, from: u64) {
        self.from = Some(self.from.map_or(from, |f| f.min(from)));
    }

    /// The payment, once a scan reached back to it.
    fn seen(&self) -> Option<u64> {
        self.paid.filter(|p| self.from.is_some_and(|f| f <= *p))
    }

    fn info(&self) -> Value {
        ws::chain_info(
            self.chain,
            self.tip,
            self.tip,
            ws::NOW,
            self.mt(self.tip).min(ws::TIP_TIME),
        )
    }

    fn answer(&mut self, method: Method, params: &[Value]) -> Value {
        match method {
            Method::GetBlockchainInfo => self.info(),
            Method::ListWallets => json!([ws::N]),
            Method::GetWalletInfo => json!({
                "walletname": ws::N, "private_keys_enabled": false, "descriptors": true,
                "scanning": false, "txcount": u64::from(self.seen().is_some()),
                "lastprocessedblock": { "hash": ws::TIP_HASH, "height": self.tip },
            }),
            Method::ListDescriptors => {
                let held: Vec<Value> = ws::desc_texts(&ws::descriptors())
                    .iter()
                    .filter_map(|d| Some(json!({ "desc": d, "timestamp": self.since? })))
                    .collect();
                json!({ "wallet_name": ws::N, "descriptors": held })
            }
            Method::ImportDescriptors => {
                let objects = params[0].as_array().unwrap();
                let t = objects[0]["timestamp"].as_u64().unwrap();
                self.since = Some(t);
                self.scan(self.at(t));
                ws::import_ok(objects.len())
            }
            Method::RescanBlockchain => {
                let from = params.first().map_or(0, |p| p.as_u64().unwrap());
                self.rescans.push(from);
                self.scan(from);
                json!({ "start_height": from, "stop_height": self.tip })
            }
            Method::ListSinceBlock => {
                let txs: Vec<Value> = self
                    .seen()
                    .map(|h| json!({"txid": format!("{h:064x}"), "confirmations": 1, "blockheight": h}))
                    .into_iter()
                    .collect();
                json!({ "transactions": txs, "removed": [], "lastblock": ws::TIP_HASH })
            }
            Method::GetBlockHash => {
                let h = params[0].as_u64().unwrap();
                assert!(h <= self.tip, "block {h} is above the tip");
                json!(format!("{h:064x}"))
            }
            Method::GetBlockHeader => {
                let h = u64::from_str_radix(params[0].as_str().unwrap(), 16).unwrap();
                json!({ "height": h, "mediantime": self.mt(h) })
            }
            other => panic!("{other:?}"),
        }
    }
}

impl Core for Model {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        Err(Failure::CookieMissing)
    }

    fn call(&mut self, _: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        let v = self.answer(method, &params);
        RawValue::from_string(v.to_string()).map_err(|_| Failure::NoReply)
    }

    fn call_named(&mut self, _: Option<&str>, _: Method, _: Map<String, Value>) -> CallResult {
        Err(Failure::NoReply)
    }

    fn check_cookie(&mut self) -> Result<(), Failure> {
        Ok(())
    }
}

/// A network of the table.
#[derive(Clone, Copy)]
struct Net {
    name: &'static str,
    session: Network,
    tip: u64,
    floor: u64,
    /// The year of a date from before the floor (from before block 0 where the floor is 0).
    before_floor: i32,
}

impl Net {
    fn model(self) -> Model {
        Model {
            chain: self.session.chain(),
            tip: self.tip,
            genesis: ws::TIP_TIME - self.tip * 600,
            since: None,
            from: None,
            paid: None,
            rescans: Vec::new(),
        }
    }
}

/// How the wallet came to be scanned in the first sitting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum First {
    /// No month and no birth: from the floor.
    Floor,
    /// July 2026 typed: from the first of June.
    Month,
    /// As `Month`, then "Nothing is missing".
    MonthNothingMissing,
    /// As `Month`, then "Scan again from block <floor>", to its end.
    ScanAgain,
    /// A code 1 born 2026-07-10.
    Birth,
    /// Core had the descriptors already, from the end of June 2026; a code 1 born 2026-07-10.
    Held,
}

/// What the holder gives after that scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Later {
    MonthBeforeFloor,
    /// May 2026: after the floor, before the first scan from July's month or birth.
    EarlierMonth,
    /// September 2026, after every first scan (the birth: 2026-08-10).
    CoveredMonth,
    BirthBeforeFloor,
    EarlierBirth,
    CoveredBirth,
    Nothing,
}

const FIRSTS: [First; 6] = [
    First::Floor,
    First::Month,
    First::MonthNothingMissing,
    First::ScanAgain,
    First::Birth,
    First::Held,
];
const LATERS: [Later; 7] = [
    Later::MonthBeforeFloor,
    Later::EarlierMonth,
    Later::CoveredMonth,
    Later::BirthBeforeFloor,
    Later::EarlierBirth,
    Later::CoveredBirth,
    Later::Nothing,
];

fn utc(y: i32, m: u32, d: u32) -> u64 {
    let day = chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap();
    u64::try_from(day.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp()).unwrap()
}

fn iso(t: u64) -> String {
    chrono::DateTime::from_timestamp(i64::try_from(t).unwrap(), 0)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string()
}

fn code1(core: &Model, (y, m, d): (i32, u32, u32)) -> String {
    let h = core.at(utc(y, m, d));
    format!(
        "wallet birth: {} {h} {y:04}-{m:02}-{d:02} Owner and Heir",
        core.chain
    )
}

fn connect(core: &Model) -> Node {
    let sc = ScriptedCore::new().synced_but(ws::NOW, Method::GetBlockchainInfo, core.info());
    let mut node = Node::new(Network::session(), ws::resolve());
    node.connect_with(&sc.factory(), &ws::CLOCK, &ws::resolve)
        .unwrap();
    assert_eq!(node.state(), &NodeState::Synced);
    node
}

fn check(m: &mut RestoreModel, node: &mut Node, core: &mut Model) {
    ws::big(|| m.check(node, core, &ws::CLOCK, &RealApi)).unwrap();
    assert!(m.step5(node).state.watchable());
}

fn watch(m: &mut RestoreModel, node: &mut Node, core: &mut Model) {
    m.watch(node, core, &ws::CLOCK, Duration::ZERO).unwrap();
}

/// A wallet whose codes were read, `code` among them, and checked.
fn read(
    core: &mut Model,
    records: &Arc<MemoryRecords>,
    code: Option<&str>,
) -> (Node, RestoreModel) {
    let mut node = connect(core);
    let mut m = RestoreModel::new();
    m.set_scan_records(records.clone());
    let codes = code.into_iter().chain([CARD]);
    let codes = codes.chain(PLATE0.split(' ')).chain(PLATE1.split(' '));
    for s in codes.chain([SC0, SC1]) {
        m.scan_public_records(&node, s).unwrap();
    }
    check(&mut m, &mut node, core);
    (node, m)
}

/// The scan record as it is now, apart from what later sittings write: an offer not taken stays.
fn copy(records: &MemoryRecords) -> Arc<MemoryRecords> {
    let c = MemoryRecords::default();
    for (key, mark) in records.lines() {
        match mark {
            Mark::Ended(at) => c.record(&key, at),
            Mark::Pending => c.pending(&key).unwrap(),
        }
    }
    Arc::new(c)
}

/// Close the sitting and open the saved wallet in another one, 200 blocks later.
fn reopen(
    core: &mut Model,
    records: &Arc<MemoryRecords>,
    m: &RestoreModel,
) -> (Node, RestoreModel) {
    core.tip += 200;
    let mut node = connect(core);
    let mut r = RestoreModel::new();
    r.set_scan_records(records.clone());
    assert!(r.from_setup(&m.to_draft()));
    check(&mut r, &mut node, core);
    (node, r)
}

fn state(m: &RestoreModel) -> Value {
    serde_json::from_slice(&m.wallet_state_record().unwrap()).unwrap()
}

fn first_sitting(
    first: First,
    core: &mut Model,
    records: &Arc<MemoryRecords>,
) -> (Node, RestoreModel) {
    let born = code1(core, (2026, 7, 10));
    let code = matches!(first, First::Birth | First::Held).then_some(&*born);
    if first == First::Held {
        // Another sitting, whose state was not saved: August 2026 typed.
        let (mut node, mut m) = read(core, records, None);
        m.set_month(8, "2026");
        watch(&mut m, &mut node, core);
    }
    let (mut node, mut m) = read(core, records, code);
    if matches!(
        first,
        First::Month | First::MonthNothingMissing | First::ScanAgain
    ) {
        m.set_month(7, "2026");
    }
    watch(&mut m, &mut node, core);
    if first == First::ScanAgain {
        m.scan_again(&mut node, core, &ws::CLOCK, Duration::ZERO)
            .unwrap();
    }
    if first == First::MonthNothingMissing {
        m.nothing_is_missing(&mut node, core, &ws::CLOCK, Duration::ZERO)
            .unwrap();
    }
    assert_eq!(m.offer_note(&node), None, "{first:?}: after the first scan");
    (node, m)
}

/// Give what `later` says. `None`: no month field stands on the screen. Else the time it asks
/// for, and how the offer names it.
fn give(
    later: Later,
    net: Net,
    core: &Model,
    node: &Node,
    m: &mut RestoreModel,
) -> Option<Option<(u64, String)>> {
    let y = net.before_floor;
    let month = match later {
        Later::MonthBeforeFloor => (y, 12),
        Later::EarlierMonth => (2026, 5),
        Later::CoveredMonth => (2026, 9),
        Later::BirthBeforeFloor | Later::EarlierBirth | Later::CoveredBirth => {
            let born = match later {
                Later::BirthBeforeFloor => (y, 12, 10),
                Later::EarlierBirth => (2026, 5, 10),
                _ => (2026, 8, 10),
            };
            m.scan_public_records(node, &code1(core, born)).unwrap();
            let t = utc(born.0, born.1, born.2);
            return Some(Some((t, iso(t))));
        }
        Later::Nothing => return Some(None),
    };
    m.month_prompt()?;
    m.set_month(u8::try_from(month.1).unwrap(), &month.0.to_string());
    // The month before the typed one.
    let t = utc(month.0, month.1 - 1, 1);
    Some(Some((t, iso(t)[..7].to_owned())))
}

/// What the rule says of a cell whose month field or code 1 can be given.
fn offered(first: First, later: Later, net: Net) -> bool {
    match later {
        Later::Nothing | Later::CoveredMonth | Later::CoveredBirth => false,
        // A scan from block 0 left nothing older; a scan from the floor did.
        Later::MonthBeforeFloor | Later::BirthBeforeFloor => {
            net.floor > 0 || !matches!(first, First::Floor | First::ScanAgain)
        }
        Later::EarlierMonth | Later::EarlierBirth => {
            !matches!(first, First::Floor | First::ScanAgain)
        }
    }
}

fn cell(net: Net, first: First, later: Later, reopened: bool) -> Result<String, String> {
    let records = Arc::new(MemoryRecords::default());
    let mut core = net.model();
    let want = offered(first, later, net);
    if want {
        // A payment after the time given, before every block scanned so far.
        let t = match later {
            Later::EarlierMonth | Later::EarlierBirth => utc(2026, 5, 20),
            _ => utc(net.before_floor + 1, 1, 20),
        };
        core.paid = Some(core.at(t));
    }
    let (mut node, mut m) = first_sitting(first, &mut core, &records);
    assert_eq!(core.seen(), None, "{first:?}: the first scan is too late");
    if reopened {
        (node, m) = reopen(&mut core, &records, &m);
    }
    let Some(asked) = give(later, net, &core, &node, &mut m) else {
        return Ok("no month field (a birth is held)".to_owned());
    };
    let missing = m.missing_line(&node).is_some();
    watch(&mut m, &mut node, &mut core);
    let (lines, note) = (m.step6(&node, Duration::ZERO).lines, m.offer_note(&node));
    let (since, from) = (core.since.unwrap(), core.from.unwrap());

    // The rule itself, from what the node really scanned.
    let older = asked
        .as_ref()
        .is_some_and(|(t, _)| from > 0 && core.mt(from) > *t);
    if older != want {
        return Err(format!(
            "the table says {want}, the node's scan says {older}"
        ));
    }
    if m.missing_line(&node).is_some() != missing {
        return Err("the missing-payments line changed".to_owned());
    }
    if later == Later::Nothing && reopened && core.paid.is_none() {
        // The catch-up of the opening: a held birth rolls on, as without any of this.
        let birth = state(&m)["birth"].clone();
        if !birth.is_null() && birth["height"] != json!(core.tip - 144) {
            return Err(format!("the birth did not roll: {birth}"));
        }
    }
    if !want {
        return match (lines.is_empty(), note) {
            (true, None) => Ok("no offer".to_owned()),
            other => Err(format!("offered for nothing: {lines:?} {other:?}")),
        };
    }
    let (_, asked) = asked.unwrap();
    let (offer, offer_note) = (
        refugium_words::restore::bitcoin_core_may_have_looked_only(&iso(since)[..7], &asked),
        refugium_words::restore::offer_note_looked_only_from(&iso(since)[..7]),
    );
    if lines != [offer] || note != Some(offer_note) {
        return Err(format!("SILENT or other words: {lines:?} {note:?}"));
    }
    // The offer taken, to its end: the older payment shows.
    m.rescan(&mut node, &mut core, &ws::CLOCK, Duration::ZERO)
        .unwrap();
    if core.rescans.last() != Some(&0) || core.seen().is_none() {
        return Err(format!("the rescan began at {:?}", core.rescans.last()));
    }
    Ok(format!("offer from {asked}"))
}

fn table(net: Net) {
    assert!(net.session.bind_session());
    let (mut cells, mut wrong) = (0, Vec::new());
    for first in FIRSTS {
        for later in LATERS {
            for reopened in [false, true] {
                let at = format!(
                    "{} | {first:?} | {later:?} | {}",
                    net.name,
                    if reopened { "reopened" } else { "same sitting" }
                );
                cells += 1;
                match cell(net, first, later, reopened) {
                    Ok(shown) => println!("CELL {at} | {shown}"),
                    Err(e) => {
                        println!("WRONG {at} | {e}");
                        wrong.push(at);
                    }
                }
            }
        }
    }
    assert_eq!(cells, FIRSTS.len() * LATERS.len() * 2);
    assert!(
        wrong.is_empty(),
        "{} of {cells} cells: {wrong:#?}",
        wrong.len()
    );
}

#[test]
fn late_start_every_cell_on_signet() {
    table(SIGNET);
}

#[test]
fn late_start_every_cell_on_testnet4() {
    table(Net {
        name: "testnet4",
        session: Network::testnet4(),
        tip: 150_000,
        floor: 120_000,
        before_floor: 2025,
    });
}

/// The floor is 0 while the tip is below it, as on mainnet today: the first scan is of the whole
/// chain. The early date is from before block 0.
#[test]
fn late_start_every_cell_where_the_floor_is_0() {
    table(Net {
        name: "floor 0",
        session: Network::signet(),
        tip: 290_000,
        floor: 0,
        before_floor: 2015,
    });
}

const SIGNET: Net = Net {
    name: "signet",
    session: Network::signet(),
    tip: 335_000,
    floor: 300_000,
    before_floor: 2025,
};

/// Step 6's line and the note of Balance, Receive and Send.
fn shown(m: &RestoreModel, node: &Node) -> (Vec<String>, Option<String>) {
    (m.step6(node, Duration::ZERO).lines, m.offer_note(node))
}

/// A whole rescan found the first payment before the floor: the birth is from before every start
/// the state names. Opened again, that birth is nothing new, nor is the same line read again, nor
/// the card taken out and put back, nor the inputs Create's finish held: no offer. An earlier
/// birth read then is new.
#[test]
fn late_start_a_birth_the_state_brought_is_not_given() {
    let records = Arc::new(MemoryRecords::default());
    let mut core = SIGNET.model();
    let paid = core.at(utc(2026, 1, 10));
    core.paid = Some(paid);
    let (mut node, mut m) = first_sitting(First::Month, &mut core, &records);
    m.set_month(12, "2025");
    watch(&mut m, &mut node, &mut core);
    assert!(m.offer_note(&node).is_some());
    m.rescan(&mut node, &mut core, &ws::CLOCK, Duration::ZERO)
        .unwrap();
    assert_eq!(state(&m)["birth"]["height"], json!(paid - 144));
    assert!(paid < SIGNET.floor && state(&m)["scan_from"].as_u64().unwrap() > SIGNET.floor);

    for way in ["opened", "read again", "card put back", "held and released"] {
        let records = copy(&records);
        let (mut node, mut r) = reopen(&mut core, &records, &m);
        match way {
            "read again" => {
                let own = r.birth_code().unwrap().to_owned();
                r.scan_public_records(&node, &own).unwrap();
            }
            "card put back" => {
                r.edit_card("");
                assert!(r.left_name().is_some());
                r.edit_card(CARD);
                check(&mut r, &mut node, &mut core);
            }
            "held and released" => {
                r.hold(refugium_view::restore::HeldInputs {
                    card: vec![CARD.into()],
                    digest: String::new(),
                    plates: vec![],
                    seat_checks: vec![],
                    born: None,
                });
                r.release_held();
                check(&mut r, &mut node, &mut core);
            }
            _ => {}
        }
        watch(&mut r, &mut node, &mut core);
        assert_eq!(shown(&r, &node), (vec![], None), "{way}");
        let earlier = code1(&core, (2025, 11, 10));
        r.scan_public_records(&node, &earlier).unwrap();
        watch(&mut r, &mut node, &mut core);
        assert!(r.offer_note(&node).is_some(), "{way}, an earlier birth");
    }
}

/// A created wallet's file names no scan start: a code 1 born before the scan Core made here is
/// offered the rescan from that birth, a later one is not.
#[test]
fn late_start_a_created_wallet_given_an_earlier_birth_is_offered() {
    use refugium_view::saveload::format::{KIND_WALLET_STATE, Record};
    for (born, offer) in [((2026, 5, 10), true), ((2026, 8, 10), false)] {
        let records = Arc::new(MemoryRecords::default());
        let mut core = SIGNET.model();
        let (node, mut m) = first_sitting(First::Month, &mut core, &records);
        let height = core.at(utc(2026, 7, 1));
        let approval = json!({
            "network": "signet", "height": height, "tip_source": "node",
            "median_time": core.mt(height),
        });
        let data =
            refugium_view::create::a8::wallet_state_record(&approval, "Owner and Heir", ws::NOW)
                .unwrap();
        let mut draft = m.to_draft();
        draft.retain(|r| r.kind != KIND_WALLET_STATE);
        draft.push(Record {
            kind: KIND_WALLET_STATE,
            tier: 2,
            data,
        });
        drop((node, m));
        let mut node = connect(&core);
        m = RestoreModel::new();
        m.set_scan_records(records.clone());
        assert!(m.from_setup(&draft));
        check(&mut m, &mut node, &mut core);
        assert!(state(&m).get("scan_from").is_none_or(Value::is_null));
        m.scan_public_records(&node, &code1(&core, born)).unwrap();
        watch(&mut m, &mut node, &mut core);
        assert_eq!(m.offer_note(&node).is_some(), offer, "{born:?}");
    }
}

/// A code 1 whose block is older than its date (typed by hand): the scan would start at the block,
/// so the block counts.
#[test]
fn late_start_the_block_of_a_code_1_counts_as_its_date_does() {
    for (height, offer) in [(250_000, true), (320_000, false)] {
        let records = Arc::new(MemoryRecords::default());
        let mut core = SIGNET.model();
        let (mut node, mut m) = first_sitting(First::Floor, &mut core, &records);
        let code = format!("wallet birth: signet {height} 2026-08-10 Owner and Heir");
        m.scan_public_records(&node, &code).unwrap();
        watch(&mut m, &mut node, &mut core);
        assert_eq!(m.offer_note(&node).is_some(), offer, "block {height}");
    }
}

/// The node went back below the block the first scan started at: an earlier month still gets the
/// offer, in its usual words, and no block above the tip is asked for.
#[test]
fn late_start_an_earlier_month_on_a_node_behind_the_scan_is_offered() {
    let records = Arc::new(MemoryRecords::default());
    let mut core = SIGNET.model();
    let (_, m) = first_sitting(First::Month, &mut core, &records);
    core.tip = state(&m)["scan_from"].as_u64().unwrap() - 1_000;
    let mut node = connect(&core);
    let mut r = RestoreModel::new();
    r.set_scan_records(records);
    assert!(r.from_setup(&m.to_draft()));
    check(&mut r, &mut node, &mut core);
    r.set_month(4, "2026");
    watch(&mut r, &mut node, &mut core);
    assert_eq!(shown(&r, &node).0, [ws::OFFER]);
}

/// An opened wallet's card cleared, a code 1 born earlier read, then the same card: the state
/// keeps its own code 1, and the earlier birth still asks for older blocks. It stays with the card
/// when that is taken out again, and with the inputs that Create's finish holds. A later birth read
/// the same way asks for nothing, and neither does the earlier one after another is read.
#[test]
fn late_start_an_earlier_birth_read_before_the_returning_card_is_offered() {
    let records = Arc::new(MemoryRecords::default());
    let mut core = SIGNET.model();
    let (_, m) = first_sitting(First::Birth, &mut core, &records);
    let early = (2026, 5, 10);
    for (born, way, offer) in [
        (early, "read", true),
        (early, "taken out again", true),
        (early, "held and released", true),
        (early, "another read after it", false),
        ((2026, 8, 10), "read", false),
    ] {
        let records = copy(&records);
        let (mut node, mut r) = reopen(&mut core, &records, &m);
        let own = r.birth_code().unwrap().to_owned();
        r.edit_card("");
        r.scan_public_records(&node, &code1(&core, born)).unwrap();
        r.scan_public_records(&node, CARD).unwrap();
        assert_eq!(r.birth_code(), Some(&*own), "the state's own is kept");
        match way {
            "taken out again" => {
                r.edit_card("");
                r.edit_card(CARD);
            }
            "held and released" => {
                r.hold(refugium_view::restore::HeldInputs {
                    card: vec![CARD.into()],
                    digest: String::new(),
                    plates: vec![],
                    seat_checks: vec![],
                    born: None,
                });
                r.release_held();
            }
            "another read after it" => {
                let covered = code1(&core, (2026, 8, 11));
                r.scan_public_records(&node, &covered).unwrap();
            }
            _ => {}
        }
        check(&mut r, &mut node, &mut core);
        watch(&mut r, &mut node, &mut core);
        let since = iso(core.since.unwrap());
        let words =
            refugium_words::restore::bitcoin_core_may_have_looked_only(&since[..7], "2026-05-10");
        let want = offer.then_some(words);
        assert_eq!(shown(&r, &node).0, Vec::from_iter(want), "{born:?} {way}");
        assert_eq!(r.offer_note(&node).is_some(), offer, "{born:?} {way}");
    }
}

/// The earlier birth was read with the card in place; a later one read before the card comes back
/// does not hide it.
#[test]
fn late_start_a_later_birth_read_before_the_returning_card_hides_nothing() {
    let records = Arc::new(MemoryRecords::default());
    let mut core = SIGNET.model();
    let (_, m) = first_sitting(First::Birth, &mut core, &records);
    let (mut node, mut r) = reopen(&mut core, &records, &m);
    let early = code1(&core, (2026, 5, 10));
    r.scan_public_records(&node, &early).unwrap();
    r.edit_card("");
    r.scan_public_records(&node, &code1(&core, (2026, 8, 10)))
        .unwrap();
    r.scan_public_records(&node, CARD).unwrap();
    assert_eq!(r.birth_code(), Some(&*early));
    check(&mut r, &mut node, &mut core);
    watch(&mut r, &mut node, &mut core);
    assert!(r.offer_note(&node).is_some());
}

/// Step 6's line and the note of the other screens speak of the rescan.
fn stands(m: &RestoreModel, node: &Node) -> bool {
    !m.step6(node, Duration::ZERO).lines.is_empty() && m.offer_note(node).is_some()
}

/// "Scan again from block <floor>" under an offer for a date from before the floor: the scan does
/// not reach that date, so the offer stands after it, and the birth does not roll past it.
#[test]
fn late_start_scan_again_from_the_floor_leaves_an_older_date_offered() {
    assert!(SIGNET.session.bind_session());
    for birth in [false, true] {
        let records = Arc::new(MemoryRecords::default());
        let mut core = SIGNET.model();
        core.paid = Some(core.at(utc(2026, 1, 10)));
        let (mut node, mut m) = first_sitting(First::Month, &mut core, &records);
        if birth {
            let code = code1(&core, (2025, 12, 10));
            m.scan_public_records(&node, &code).unwrap();
        } else {
            m.set_month(12, "2025");
        }
        watch(&mut m, &mut node, &mut core);
        assert!(stands(&m, &node), "birth {birth}");
        m.scan_again(&mut node, &mut core, &ws::CLOCK, Duration::ZERO)
            .unwrap();
        assert_eq!(core.seen(), None);
        assert!(stands(&m, &node), "birth {birth}: after the floor scan");
        let (mut node, mut r) = reopen(&mut core, &records, &m);
        watch(&mut r, &mut node, &mut core);
        assert!(stands(&r, &node), "birth {birth}: reopened");
        r.rescan(&mut node, &mut core, &ws::CLOCK, Duration::ZERO)
            .unwrap();
        assert!(core.seen().is_some() && !stands(&r, &node), "{birth}");
    }
}

/// An offer not taken stands when the wallet is opened again, until a rescan ends; the birth does
/// not roll meanwhile.
#[test]
fn late_start_an_offer_not_taken_stands_when_opened_again() {
    assert!(SIGNET.session.bind_session());
    for (first, later) in [
        (First::Floor, Later::MonthBeforeFloor),
        (First::Floor, Later::BirthBeforeFloor),
        (First::MonthNothingMissing, Later::EarlierMonth),
        (First::MonthNothingMissing, Later::EarlierBirth),
        (First::Held, Later::EarlierBirth),
    ] {
        let what = format!("{first:?}, {later:?}");
        let records = Arc::new(MemoryRecords::default());
        let mut core = SIGNET.model();
        let (mut node, mut m) = first_sitting(first, &mut core, &records);
        give(later, SIGNET, &core, &node, &mut m).unwrap();
        watch(&mut m, &mut node, &mut core);
        assert!(stands(&m, &node), "{what}");
        let born = state(&m)["birth"].clone();
        for _ in 0..2 {
            (node, m) = reopen(&mut core, &records, &m);
            watch(&mut m, &mut node, &mut core);
            assert!(stands(&m, &node), "{what}: reopened");
            assert_eq!(state(&m)["birth"], born, "{what}");
        }
        m.rescan(&mut node, &mut core, &ws::CLOCK, Duration::ZERO)
            .unwrap();
        assert!(!stands(&m, &node), "{what}: rescanned");
        (node, m) = reopen(&mut core, &records, &m);
        watch(&mut m, &mut node, &mut core);
        assert!(!stands(&m, &node), "{what}: rescanned, reopened");
    }
}

/// A state from another computer, whose fixed birth speaks of a payment that Core's wallet here
/// lacks: the scan that ended here started later, and does not take the offer away.
#[test]
fn late_start_a_state_whose_first_payment_core_lacks_is_offered() {
    assert!(SIGNET.session.bind_session());
    for first in [First::Floor, First::ScanAgain] {
        for same_sitting in [true, false] {
            let what = format!("{first:?}, same sitting {same_sitting}");
            let mut there = SIGNET.model();
            there.paid = Some(there.at(utc(2026, 5, 20)));
            let (_, a) = first_sitting(first, &mut there, &Arc::new(MemoryRecords::default()));
            assert_eq!(state(&a)["birth"]["fixed"], json!(true), "{what}");
            let records = Arc::new(MemoryRecords::default());
            let mut here = SIGNET.model();
            here.paid = there.paid;
            let (mut node, mut m) = first_sitting(First::Month, &mut here, &records);
            if !same_sitting {
                node = connect(&here);
                m = RestoreModel::new();
                m.set_scan_records(records.clone());
            }
            assert!(m.from_setup(&a.to_draft()));
            check(&mut m, &mut node, &mut here);
            watch(&mut m, &mut node, &mut here);
            assert_eq!(here.seen(), None);
            assert!(stands(&m, &node), "{what}");
            m.rescan(&mut node, &mut here, &ws::CLOCK, Duration::ZERO)
                .unwrap();
            assert!(here.seen().is_some() && !stands(&m, &node), "{what}");
        }
    }
}
