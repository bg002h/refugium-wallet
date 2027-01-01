//! A new reading follows an earlier requested start automatically. The node supplies blocks
//! only. Check both the first requested block and the local record retained on reopening.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use refugium_node::cookie::Cookie;
use refugium_node::core::{CallResult, Core, Failure, Map, Method, Value};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Network, Node, NodeState};
use refugium_view::restore::RestoreModel;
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
    sc: ScriptedCore,
    start: Option<u64>,
    paid: Option<u64>,
}
impl Model {
    fn prepare(&mut self) {
        let mut c = ws::empty_chain(self.tip);
        c.time = self.mt(self.tip);
        if let Some(h) = self.paid {
            let script =
                refugium_view::local::script_of_index(&ws::descriptors()[0].descriptor, 0).unwrap();
            c.events.push(refugium_node::fake::FakeEvent::Receive {
                height: Some(h),
                txid: format!("{:064x}", 1),
                vout: 0,
                amount: "0.00100000".into(),
                script,
                coinbase: false,
            });
        }
        self.sc.chain(c);
        self.start = None;
    }
    fn mt(&self, h: u64) -> u64 {
        self.genesis + h * 600
    }

    /// The first block at or after `t`.
    fn at(&self, t: u64) -> u64 {
        t.saturating_sub(self.genesis).div_ceil(600).min(self.tip)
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
}
impl Core for Model {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        Err(Failure::CookieMissing)
    }

    fn call(&mut self, _: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        if method == Method::GetBlockchainInfo {
            return RawValue::from_string(self.info().to_string()).map_err(|_| Failure::NoReply);
        }
        if method == Method::GetDescriptorActivity
            && self.start.is_none()
            && let Some(hash) = params[0].get(0).and_then(Value::as_str)
        {
            self.start = Some(u64::from_str_radix(hash, 16).unwrap_or(1));
        }
        self.sc.call(None, method, params)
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

            sc: ScriptedCore::new(),
            start: None,
            paid: None,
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
    ws::big(|| m.check(node, core, &ws::CLOCK, &ws::SetApi::restore().first(2))).unwrap();
    assert!(m.step5(node).state.watchable());
}

fn watch(m: &mut RestoreModel, node: &mut Node, core: &mut Model) {
    core.prepare();
    m.watch(node, core, &ws::CLOCK, Duration::ZERO).unwrap();
    assert_eq!(
        m.step6(node, Duration::ZERO).state,
        refugium_view::restore::Step6State::Watching
    );
}
fn item() -> refugium_view::local::ItemKey {
    ("/nonexistent/table".into(), [1; 16])
}
fn saved(m: &RestoreModel) -> Vec<u8> {
    m.local_wallet().due_for(&item(), None, false).unwrap()
}
fn record(m: &RestoreModel) -> Value {
    serde_json::from_slice(&saved(m)).unwrap()
}
/// A wallet whose codes were read, `code` among them, and checked.
fn read(core: &mut Model, code: Option<&str>) -> (Node, RestoreModel) {
    let mut node = connect(core);
    let mut m = RestoreModel::new();
    m.set_held(None, Some(item()));
    let codes = code.into_iter().chain([CARD]);
    let codes = codes.chain(PLATE0.split(' ')).chain(PLATE1.split(' '));
    for s in codes.chain([SC0, SC1]) {
        m.scan_public_records(&node, s).unwrap();
    }
    check(&mut m, &mut node, core);
    (node, m)
}
/// Close the sitting and open the saved wallet in another one, 200 blocks later.
fn reopen(core: &mut Model, m: &RestoreModel) -> (Node, RestoreModel) {
    core.tip += 200;
    let mut node = connect(core);
    let mut r = RestoreModel::new();
    r.set_held(Some(saved(m)), Some(item()));
    assert!(r.from_setup(&m.to_draft()));
    check(&mut r, &mut node, core);
    (node, r)
}
fn first_sitting(first: First, core: &mut Model) -> (Node, RestoreModel) {
    let born = code1(core, (2026, 7, 10));
    let code = matches!(first, First::Birth | First::Held).then_some(&*born);
    if first == First::Held {
        // Another sitting, whose state was not saved: August 2026 typed.
        let (mut node, mut m) = read(core, None);
        m.set_month(8, "2026");
        watch(&mut m, &mut node, core);
    }
    let (mut node, mut m) = read(core, code);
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
    let mut core = net.model();
    let want = offered(first, later, net);
    if want {
        // A payment after the time given, before every block scanned so far.
        let t = match later {
            Later::EarlierMonth | Later::EarlierBirth => utc(2026, 5, 20),
            _ => utc(net.before_floor + 1, 1, 20),
        };
        core.paid = Some(core.at(t).max(1));
    }
    let (mut node, mut m) = first_sitting(first, &mut core);
    assert_eq!(
        record(&m)["coins"],
        json!([]),
        "{first:?}: the first scan is too late"
    );
    let before = record(&m)["from"].as_u64().unwrap();
    if reopened {
        (node, m) = reopen(&mut core, &m);
    }
    let Some(asked) = give(later, net, &core, &node, &mut m) else {
        return Ok("no month field (a birth is held)".to_owned());
    };

    watch(&mut m, &mut node, &mut core);
    let requested = asked.map(|(t, _)| core.at(t).saturating_sub(145).max(1));
    let expected = requested.map_or(before, |s| s.min(before));
    let kept = record(&m);
    assert_eq!(
        kept["from"],
        json!(expected),
        "{first:?} {later:?} {reopened}"
    );
    assert_eq!(
        core.start,
        if expected < before {
            Some(expected)
        } else if reopened {
            Some(core.tip - 199)
        } else {
            None
        }
    );
    assert_eq!(kept["coins"].as_array().unwrap().len(), usize::from(want));
    Ok(format!("from {expected}"))
}
fn table(net: Net) {
    assert!(net.session.bind_session());
    refugium_view::local::few_scripts();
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
#[test]
fn late_start_the_block_of_a_code_1_counts_as_its_date_does() {
    for (height, offer) in [(250_000, true), (320_000, false)] {
        refugium_view::local::few_scripts();
        let mut core = SIGNET.model();
        let (mut node, mut m) = first_sitting(First::Floor, &mut core);
        let code = format!("wallet birth: signet {height} 2026-08-10 Owner and Heir");
        m.scan_public_records(&node, &code).unwrap();
        watch(&mut m, &mut node, &mut core);
        let expected = if offer { height - 144 } else { 300_000 };
        assert_eq!(core.start, offer.then_some(expected));
        assert_eq!(record(&m)["from"], expected);
    }
}
#[test]
fn late_start_an_earlier_month_on_a_node_behind_the_scan_is_read() {
    refugium_view::local::few_scripts();
    let mut core = SIGNET.model();
    let (_, m) = first_sitting(First::Month, &mut core);
    core.tip = record(&m)["from"].as_u64().unwrap() - 1_000;
    let mut node = connect(&core);
    let mut r = RestoreModel::new();
    r.set_held(Some(saved(&m)), Some(item()));
    assert!(r.from_setup(&m.to_draft()));
    check(&mut r, &mut node, &mut core);
    r.set_month(4, "2026");
    watch(&mut r, &mut node, &mut core);
    let expected = core.at(utc(2026, 3, 1)) - 145;
    assert_eq!(core.start, Some(expected));
    assert_eq!(record(&r)["from"], expected);
}
#[test]
fn late_start_an_earlier_birth_read_before_the_returning_card_is_read() {
    refugium_view::local::few_scripts();
    let mut core = SIGNET.model();
    let (_, m) = first_sitting(First::Birth, &mut core);
    let early = (2026, 5, 10);
    for (born, way, offer) in [
        (early, "read", true),
        (early, "taken out again", true),
        (early, "held and released", true),
        (early, "another read after it", false),
        ((2026, 8, 10), "read", false),
    ] {
        let (mut node, mut r) = reopen(&mut core, &m);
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
        let expected = if offer {
            core.at(utc(2026, 5, 10)) - 145
        } else {
            record(&m)["from"].as_u64().unwrap()
        };
        assert_eq!(record(&r)["from"], expected, "{born:?} {way}");
    }
}
/// The earlier birth was read with the card in place; a later one read before the card comes back
/// does not hide it.
#[test]
fn late_start_a_later_birth_read_before_the_returning_card_hides_nothing() {
    refugium_view::local::few_scripts();
    let mut core = SIGNET.model();
    let (_, m) = first_sitting(First::Birth, &mut core);
    let (mut node, mut r) = reopen(&mut core, &m);
    let early = code1(&core, (2026, 5, 10));
    r.scan_public_records(&node, &early).unwrap();
    r.edit_card("");
    r.scan_public_records(&node, &code1(&core, (2026, 8, 10)))
        .unwrap();
    r.scan_public_records(&node, CARD).unwrap();
    assert_eq!(r.birth_code(), Some(&*early));
    check(&mut r, &mut node, &mut core);
    watch(&mut r, &mut node, &mut core);
    assert_eq!(record(&r)["from"], core.at(utc(2026, 5, 10)) - 145);
}
