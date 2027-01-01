//! Screens plan, model rows (the screens plan and its spec).
//! Each row's test is named exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
#[path = "regtest_support/cards.rs"]
mod cards;
#[allow(dead_code)]
mod support;
mod watch_support;

use std::time::Duration;

use balance_support::*;
use refugium_node::job::JobKind;
use refugium_node::node::Node;
use refugium_view::balance::{self, BalanceModel, BalanceView, sbtc};
use refugium_view::restore::RestoreModel;
use watch_support::*;

fn view(b: &BalanceModel, m: &RestoreModel, node: &Node) -> BalanceView {
    b.balance(m, node, Duration::ZERO)
}

/// SP-7: the read button, the read line, item 8 and the Syncing text read "Recheck balance".
#[test]
fn scp_recheck_texts() {
    assert_eq!(balance::RECHECK_LABEL, "Recheck balance", "T-RB-01");
    let (m, node, _) = watching_fast();
    let b = BalanceModel::new();
    assert_eq!(
        view(&b, &m, &node).lines,
        vec!["Press Recheck balance to read this Refugium's amounts.".to_owned()],
        "T-RB-03"
    );
    let (b, m, node, _) = amounts_a();
    let line = view(&b, &m, &node).sums.unwrap().read_line;
    assert!(
        line.starts_with("Read from Bitcoin Core at 14:05, block ")
            && line.ends_with(". Press Recheck balance to read again."),
        "T-RB-02: {line}"
    );
    assert!(!line.contains("Refresh"), "no leftover Refresh: {line}");
    // T-RB-05: a Syncing reply to a Balance read.
    let (mut b, m, mut node, sc) = amounts_a();
    sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        chain_info("signet", 10, 20, NOW, TIP_TIME),
    );
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(
        view(&b, &m, &node).lines,
        vec![
            "Your node is still syncing (block 10 of 20). Press Recheck balance when it has caught up."
                .to_owned()
        ],
        "T-RB-05"
    );
}

/// SP-6: the panel with no read with amounts, the total line and the T-EN-02 button.
#[test]
fn scpp_dashboard_no_sums_panel() {
    // Item 8: no read yet. Total line T-DB-03, no read line, no button.
    let (m, node, _) = watching_fast();
    let b = BalanceModel::new();
    let v = view(&b, &m, &node);
    assert_eq!(
        v.total_line, "Total in this Refugium\nNot read yet",
        "T-DB-03"
    );
    assert_eq!(v.item, Some(8));
    assert!(v.sums.is_none(), "no read line, no sums");
    assert_eq!(v.enter_button, None, "T-EN-02 only with no kept results");
    assert_eq!(v.refresh.enabled, b.refresh_gate(&m, &node).enabled);
    // Item 2: no kept results. The built check-again text and T-EN-02.
    let (b, mut m, node, _) = amounts_a();
    m.edit_seat_check(1, "");
    let v = view(&b, &m, &node);
    assert_eq!(v.item, Some(2));
    assert_eq!(v.lines, vec![CHECK_AGAIN.to_owned()], "Q-03");
    assert_eq!(v.total_line, "Total in this Refugium\nNot read yet");
    assert_eq!(
        v.enter_button.as_deref(),
        Some("Check and open wallet"),
        "T-EN-02"
    );
    // With amounts (0.00150000 confirmed): T-DB-02, no "of which" at zero unconfirmed.
    let (b, m, node, _) = amounts_a();
    let v = view(&b, &m, &node);
    assert_eq!(
        v.total_line,
        format!("Total in this Refugium: {}", sbtc(150_000)),
        "T-DB-02 without the of-which part"
    );
    assert_eq!(v.enter_button, None);
}

/// SP-7 (I-9): a Balance read and a Recheck-started Receive read name "Recheck balance".
#[test]
fn scpp_r14_balance_button() {
    assert_eq!(JobKind::BalanceRead.button(), Some("Recheck balance"));
    assert_eq!(JobKind::ReceiveRead.button(), Some("Recheck balance"));
}

// ---- P1: the pin, the wait text -------------------------------------------------------

/// SP-23: `wait_text` is mr's library form, an own block-to-time conversion is not.
#[test]
fn scpp_wait_text_is_library_form() {
    use refugium_view::dashboard::format::wait_text;
    for (blocks, want) in [
        (1, "1 block (9 to 11 minutes)"),
        (7, "7 blocks (1 to 2 hours)"),
        (160, "160 blocks (1 to 2 days)"),
        (52_560, "52,560 blocks (328 to 402 days)"),
        (65_535, "65,535 blocks (409 to 501 days)"),
    ] {
        assert_eq!(wait_text(blocks), want, "{blocks} blocks");
    }
}

/// SP-2 (P1 (a)): seconds locks keep the built seconds text, a time-axis wait keeps
/// "N days", a block lock reads `wait_text(n)` plus " after each deposit".
#[test]
fn scpp_wait_text_seconds_keep_days() {
    use refugium_view::balance::plain::plain_conditions;
    use refugium_view::dashboard::format::wait_text;
    let l = |paths: &str| {
        format!(
            "member (1, 0) [card 0011aabb]: chain 2, change chain 3; {paths}; shape 1 (id 01020304)"
        )
    };
    let p = |paths: &str| plain_conditions(&l(paths), true);
    assert_eq!(
        p("@0 each UTXO's confirmation + 172,800 seconds").as_deref(),
        Some("Owner: about 2 days after each deposit"),
        "seconds keep days_text"
    );
    assert_eq!(
        p("@0 each UTXO's confirmation + 4,320 blocks").as_deref(),
        Some(format!("Owner: {} after each deposit", wait_text(4_320)).as_str()),
        "a block lock reads wait_text"
    );
    assert!(
        p("@0 each UTXO's confirmation + 4,320 blocks")
            .unwrap()
            .contains("4,320 blocks ("),
        "the library form names the blocks"
    );
}

// ---- P2: the typed no-epoch answer ----------------------------------------------------

/// The restore set's card on the signet at height `height`, shape 0, the default lead.
fn epoch_request(height: u32) -> mr_codec::api::FirstReceivableEpochRequest {
    mr_codec::api::FirstReceivableEpochRequest {
        card: vec![support::CARD.to_owned()],
        tip: mr_codec::api::TipRequest {
            height,
            time: support::TIP_TIME,
            accept_tip: false,
        },
        ..Default::default()
    }
}

fn real_epoch(height: u32) -> balance::FirstEpoch {
    use balance::AddressApi;
    support::on_stack_bytes_worker(move || {
        let mut io = mr_codec::api::ScriptedIo::new("");
        balance::RealAddressApi.first_receivable_epoch(
            epoch_request(height),
            mr_codec::api::Network::Signet,
            &mut io,
        )
    })
}

/// SP-18 (the epoch seam): the real adapter keeps mr's three answers apart.
#[test]
fn scpp_epoch_api_typed_none() {
    use balance::FirstEpoch;
    assert_eq!(
        real_epoch(support::TIP_HEIGHT),
        FirstEpoch::Epoch(0),
        "a receivable epoch"
    );
    assert_eq!(
        real_epoch(499_999_999),
        FirstEpoch::None,
        "no epoch left receivable at the last block height"
    );
    match real_epoch(500_000_000) {
        FirstEpoch::Refused(line) => assert!(line.starts_with("mr: "), "mr's failure line: {line}"),
        other => panic!("a refused tip answers refused, not {other:?}"),
    }
}

// ---- B1: reading a label --------------------------------------------------------------

mod labels {
    //! The labels the SP-20 rows print (verbatim), and the others B1's rows name.
    pub const HEAD: &str = "member (0, 0) [card 0011aabb]: chain 0, change chain 1";
    pub const TAIL: &str = "shape 0 (id 01020304)";
    pub const BAND: &str = "(estimated between 2034-11-27 and 2035-05-26)";

    pub fn label(paths: &str) -> String {
        format!("{HEAD}; {paths}; {TAIL}")
    }
}

use labels::{BAND, label};
use refugium_view::wallet::{self, Card, Dates, Floor, Lead, Subtitle};

fn wd(label: &str, change: bool) -> mr_codec::api::WatchDescriptor {
    mr_codec::api::WatchDescriptor {
        label: label.to_owned(),
        descriptor: format!("wsh({label})"),
        change,
        discovery: false,
    }
}

/// SP-2 Wallet (k, e): the descriptor whose label begins `member (e, 0) ` and whose last part is `shape k (id ...)`.
#[test]
fn scpp_wallet_descriptor_lookup() {
    let l = |e: u64, s: usize, k: usize| {
        format!(
            "member ({e}, {s}) [card 0011aabb]: chain 0, change chain 1; @0 any time; shape {k} (id 0102030{k})"
        )
    };
    let descs = vec![
        wd(&l(2, 0, 0), false),
        wd(&l(2, 1, 1), false),
        wd(&l(2, 0, 1), false),
        wd("", true),
        wd(&l(2, 0, 1), true),
    ];
    let found = wallet::wallet_descriptor(&descs, 1, 2).expect("wallet (1, 2)");
    assert_eq!(found.label, l(2, 0, 1), "member (2, 0) of shape 1");
    assert!(!found.change, "a receive descriptor");
    assert!(
        std::ptr::eq(found, &descs[2]),
        "the first match, not the variant (2, 1)"
    );
    assert_eq!(
        wallet::wallet_descriptor(&descs, 0, 2).unwrap().label,
        l(2, 0, 0)
    );
    assert!(
        wallet::wallet_descriptor(&descs, 1, 3).is_none(),
        "no member"
    );
    assert!(
        wallet::wallet_descriptor(&descs, 2, 2).is_none(),
        "no shape 2"
    );
}

fn rd(paths: &str) -> wallet::Reading {
    wallet::read_label(&label(paths)).unwrap_or_else(|| panic!("unread: {paths}"))
}

/// SP-2 Wait, Label parts, The epoch date, The calendar date: each label read as SP-2 says.
#[test]
fn scpp_label_reading_table() {
    // "1 block" and "N blocks (range)" both read; the range is ignored.
    let r = rd("@0 any time; @1 each UTXO's confirmation + 1 block");
    assert_eq!((r.is_wait, r.wait_blocks), (true, Some(1)));
    assert_eq!(r.wait_words.as_deref(), Some("1 block (9 to 11 minutes)"));
    let r = rd("@0 any time; @1 each UTXO's confirmation + 52,560 blocks (328 to 402 days)");
    assert_eq!(r.wait_blocks, Some(52_560));
    assert_eq!(
        r.wait_words.as_deref(),
        Some("52,560 blocks (328 to 402 days)")
    );
    assert_eq!(r.parts.len(), 2);
    assert_eq!(r.parts[0].kind, wallet::PartKind::Open);
    assert_eq!(r.parts[1].kind, wallet::PartKind::Wait);
    // The smallest block count wins.
    let r =
        rd("@1 each UTXO's confirmation + 288 blocks; @0 each UTXO's confirmation + 144 blocks");
    assert_eq!(r.wait_blocks, Some(144));
    assert_eq!(
        r.wait_words,
        Some(refugium_view::dashboard::format::wait_text(144))
    );
    // A seconds label has no N; its words are the built "N days" text.
    let r = rd("@0 any time; @1 each UTXO's confirmation + 172,800 seconds");
    assert_eq!(
        (r.is_wait, r.seconds_wait, r.wait_blocks),
        (true, true, None)
    );
    assert_eq!(r.wait_words.as_deref(), Some("2 days"));
    // Blocks then seconds, in label order, joined by " or ".
    let r = rd(
        "@0 any time; @1 each UTXO's confirmation + 144 blocks; @1 each UTXO's confirmation + 172,800 seconds",
    );
    assert_eq!(
        r.wait_blocks, None,
        "N only when every relative lock counts blocks"
    );
    assert_eq!(
        r.wait_words,
        Some(format!(
            "{} or 2 days",
            refugium_view::dashboard::format::wait_text(144)
        ))
    );
    let r = rd(
        "@0 any time; @1 each UTXO's confirmation + 172,800 seconds; @1 each UTXO's confirmation + 144 blocks",
    );
    assert_eq!(
        r.wait_words,
        Some(format!(
            "2 days or {}",
            refugium_view::dashboard::format::wait_text(144)
        ))
    );
    // A date part: its date is its latest `from` lock; the epoch date is the smallest across parts.
    let r = rd(&format!("@0 any time; @1 from height 1,260,000 {BAND}"));
    assert_eq!(
        (r.is_wait, r.epoch_date, r.calendar_date.clone()),
        (false, Some(1_260_000), None)
    );
    assert_eq!(r.parts[1].kind, wallet::PartKind::Date);
    let r = rd("@0 any time; @1 from height 1,300,000; @0, @1 from height 1,260,000");
    assert_eq!(r.epoch_date, Some(1_260_000));
    // `from after the year 9999` is no calendar date and no epoch date.
    let r = rd("@0 any time; @1 from after the year 9999");
    assert_eq!((r.epoch_date, r.calendar_date.clone()), (None, None));
    assert_eq!(r.parts[1].kind, wallet::PartKind::Date);
    // A calendar date; the earliest of several.
    let r = rd("@0 any time; @1 from 2033-05-18; @0, @1 from 2031-06-01");
    assert_eq!(r.calendar_date.as_deref(), Some("2031-06-01"));
    // SP-20 scp_label_parts_split_date: wait wallet with the calendar date 2033-05-18.
    let r = rd("@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18");
    assert_eq!(
        (r.is_wait, r.calendar_date.as_deref(), r.floor.clone()),
        (true, Some("2033-05-18"), Floor::None)
    );
    // Its third part gives the date; the first has no `from` lock, so no floor.
    let r = rd(
        "@0, @1 each UTXO's confirmation + 52,560 blocks; 1 of @0, @1 each UTXO's confirmation + 52,560 blocks and from 2033-05-18; @0, @1 from 2033-05-18",
    );
    assert_eq!(r.calendar_date.as_deref(), Some("2033-05-18"));
    assert_eq!(
        r.floor,
        Floor::None,
        "the first part has a wait and no `from` lock"
    );
    assert_eq!(
        r.parts[1].kind,
        wallet::PartKind::Floored,
        "the floored part is never a date part"
    );
    assert_eq!(
        r.parts[1].locks.len(),
        2,
        "a part is never split at ` and ` into two parts"
    );
    // A floor is never a date: calendar floor and height floor.
    let r = rd("@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks");
    assert_eq!(
        (r.floor.clone(), r.calendar_date.clone()),
        (Floor::Calendar("2033-05-18".into()), None)
    );
    let r = rd(&format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 {BAND}"
    ));
    assert_eq!(
        (r.floor.clone(), r.epoch_date, r.ordered),
        (Floor::Height(1_260_000), None, true)
    );
    // Both dates: always separate paths.
    let r = rd(&format!(
        "@0 any time; @1 from height 1,260,000 {BAND}; @1 from 2033-05-18"
    ));
    assert_eq!(
        (r.epoch_date, r.calendar_date.as_deref()),
        (Some(1_260_000), Some("2033-05-18"))
    );
    // A date part with a height in its band holds ` and `: one part.
    assert_eq!(r.parts.len(), 3);
    // Ordered: a `from height` lock beside a wait, no calendar date, no seconds.
    let r = rd(&format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 {BAND}"
    ));
    assert!(r.ordered);
    let r = rd("@0 any time; @1 each UTXO's confirmation + 52,560 blocks");
    assert!(!r.ordered);
    // Not a form the reading knows.
    assert!(wallet::read_label("what is this").is_none());
    assert!(wallet::read_label(&label("@0 any time; @1 frobnicate")).is_none());
}

/// SP-2 A coin's opening: the open height of a coin, the wallet's opening.
#[test]
fn scpp_coin_open_height() {
    // A block wait: h + N.
    let r = rd("@0 any time; @1 each UTXO's confirmation + 52,560 blocks");
    assert_eq!(r.coin_open_height(1_000), Some(53_560));
    // `from height H`: H.
    let r = rd(&format!("@0 any time; @1 from height 1,260,000 {BAND}"));
    assert_eq!(r.coin_open_height(1_000), Some(1_260_000));
    // The later within a part.
    let r = rd(&format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 {BAND}"
    ));
    assert_eq!(
        r.coin_open_height(1_000_000),
        Some(1_260_000),
        "not 1,052,560"
    );
    assert_eq!(r.coin_open_height(1_300_000), Some(1_352_560));
    // The earliest across parts.
    let r = rd(&format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 {BAND}"
    ));
    assert_eq!(r.coin_open_height(1_200_000), Some(1_252_560));
    assert_eq!(r.coin_open_height(1_240_000), Some(1_260_000));
    // None for a seconds label, and for a part that needs a date.
    let r = rd("@0 any time; @1 each UTXO's confirmation + 172_800 seconds"
        .replace('_', ",")
        .as_str());
    assert_eq!(r.coin_open_height(1_000), None);
    let r = rd("@0 any time; @1 from 2033-05-18");
    assert_eq!(r.coin_open_height(1_000), None);
    // The wallet's opening: the oldest counted output's (h = blocks - c + 1), or blocks + 1.
    let r = rd(&format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 {BAND}"
    ));
    assert_eq!(
        wallet::wallet_open_height(&r, 1_250_000, Some(50_001)),
        Some(1_252_560),
        "h = 1,200,000"
    );
    assert_eq!(
        wallet::wallet_open_height(&r, 1_000_000, None),
        Some(1_052_561),
        "h = blocks + 1"
    );
}

/// SP-2 `<DAYS TO DATE>`: `wait_text(H - blocks)`, H above `blocks` only (R2).
#[test]
fn scpp_days_to_date() {
    use refugium_view::dashboard::format::wait_text;
    assert_eq!(
        wallet::days_to_date(1_260_000, 1_207_440).as_deref(),
        Some(wait_text(52_560).as_str())
    );
    assert_eq!(
        wallet::days_to_date(1_000_001, 1_000_000).as_deref(),
        Some(wait_text(1).as_str())
    );
}

/// SP-8 items 1, 2, 4, 5: every fixture label lands in exactly one case; an unreadable one fails.
#[test]
fn scpp_label_reading_is_total() {
    let cases: Vec<(String, Subtitle, Dates, Card, Lead)> = vec![
        (
            label("@0 any time; @1 each UTXO's confirmation + 52,560 blocks"),
            Subtitle::Wait,
            Dates::None,
            Card::Wait,
            Lead::Plain,
        ),
        (
            label("@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18"),
            Subtitle::WaitDated,
            Dates::Calendar("2033-05-18".into()),
            Card::Wait,
            Lead::Plain,
        ),
        (
            label(&format!(
                "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 {BAND}"
            )),
            Subtitle::WaitDated,
            Dates::Epoch(1_260_000),
            Card::Wait,
            Lead::Ordered,
        ),
        (
            label("@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks"),
            Subtitle::Floor,
            Dates::None,
            Card::Wait,
            Lead::CalendarFloor,
        ),
        (
            label(&format!(
                "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 {BAND}"
            )),
            Subtitle::Floor,
            Dates::None,
            Card::Wait,
            Lead::Ordered,
        ),
        (
            label(&format!(
                "@0 any time; @1 from height 1,260,000 {BAND}; @1 from 2033-05-18"
            )),
            Subtitle::Date,
            Dates::Both(1_260_000, "2033-05-18".into()),
            Card::Date,
            Lead::NoSection,
        ),
        (
            label("@0 any time; @1 each UTXO's confirmation + 172,800 seconds"),
            Subtitle::Wait,
            Dates::None,
            Card::Wait,
            Lead::Plain,
        ),
        (
            label(
                "@0 any time; @1 each UTXO's confirmation + 144 blocks; @1 each UTXO's confirmation + 172,800 seconds",
            ),
            Subtitle::Wait,
            Dates::None,
            Card::Wait,
            Lead::Plain,
        ),
        (
            label(&format!("@0 any time; @1 from height 1,260,000 {BAND}")),
            Subtitle::Date,
            Dates::Epoch(1_260_000),
            Card::Date,
            Lead::NoSection,
        ),
        (
            label("@0 any time; @1 from 2031-06-01"),
            Subtitle::Date,
            Dates::Calendar("2031-06-01".into()),
            Card::Date,
            Lead::NoSection,
        ),
        (
            label("@0 any time"),
            Subtitle::Neither,
            Dates::None,
            Card::Date,
            Lead::NoSection,
        ),
        (
            label("@0 any time; @1 from after the year 9999"),
            Subtitle::Neither,
            Dates::None,
            Card::Date,
            Lead::NoSection,
        ),
        (
            label(&format!(
                "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 {BAND}; @1 from 2033-05-18"
            )),
            Subtitle::WaitDated,
            Dates::Both(1_260_000, "2033-05-18".into()),
            Card::Wait,
            Lead::Plain,
        ),
    ];
    for (l, subtitle, dates, card, lead) in cases {
        let r = wallet::read_label(&l).unwrap_or_else(|| panic!("a label that fits no case: {l}"));
        let c = wallet::classes(&r);
        assert_eq!(
            (c.subtitle, c.dates, c.card, c.lead),
            (subtitle, dates, card, lead),
            "{l}"
        );
    }
    assert!(
        wallet::read_label(&label(
            "@0 any time; @1 each UTXO's confirmation + many blocks"
        ))
        .is_none()
    );
}

// ---- B2: d(k), o(k), the kinds, the read job ------------------------------------------

use std::sync::{Arc, Mutex};

use mr_codec::api::{Io, Network, Outcome as MrOutcome};
use refugium_view::balance::{AddressApi, FirstEpoch};
use refugium_view::epoch::{Kind, kind_of};

/// One recorded epoch request: shape, `min_lead`, tip height and time, and the number of Core
/// calls the scripted node had already seen.
type EpochLog = Arc<Mutex<Vec<(Option<usize>, u32, u32, u32, usize)>>>;

/// One recorded `api::address` request: epoch, shape, change, `min_lead`, `accept_deadline`.
type SentRequest = (u64, Option<usize>, bool, u32, bool);

/// One leg of `scp_send_change_in_deposit_epoch`: wallets, From, d(0), d(1), the request's epoch
/// and shape.
type Leg = (
    &'static [(usize, u64)],
    (usize, u64),
    u64,
    u64,
    (u64, Option<usize>),
);

/// A stand-in for `api::first_receivable_epoch` that records each request and answers from a script.
#[derive(Clone)]
struct FakeEpochs {
    weight_refusal: Option<String>,
    weighted: Arc<Mutex<Vec<(usize, u64, usize)>>>,
    log: EpochLog,
    answer: Arc<dyn Fn(Option<usize>, u32) -> FirstEpoch + Send + Sync>,
    core: Option<refugium_node::fake::ScriptedCore>,
    /// Every `api::address` request seen: (epoch, shape, change, min_lead, accept_deadline).
    sent: Arc<Mutex<Vec<SentRequest>>>,
    /// The `slot` of every `api::address` request seen.
    slots: Arc<Mutex<Vec<usize>>>,
    /// What `api::address` answers: `Ok(address)` or `Err(failure message)`; `None` is the old
    /// "no address in this fake".
    address: Option<Result<String, String>>,
    /// Warnings `api::address` prints (mr's panel of the hand-out).
    warnings: Vec<String>,
}

impl FakeEpochs {
    fn new(answer: impl Fn(Option<usize>, u32) -> FirstEpoch + Send + Sync + 'static) -> Self {
        FakeEpochs {
            weight_refusal: None,
            weighted: Arc::default(),
            log: Arc::default(),
            answer: Arc::new(answer),
            core: None,
            sent: Arc::default(),
            slots: Arc::default(),
            address: None,
            warnings: Vec::new(),
        }
    }
    fn sent(&self) -> Vec<SentRequest> {
        self.sent.lock().unwrap().clone()
    }
    fn requests(&self) -> Vec<(Option<usize>, u32, u32, u32, usize)> {
        self.log.lock().unwrap().clone()
    }
}

impl AddressApi for FakeEpochs {
    fn input_weights(
        &self,
        _: Vec<String>,
        shape: usize,
        epoch: u64,
        slot: usize,
        _: Network,
    ) -> Result<Vec<mr_codec::api::InputWeight>, String> {
        self.weighted.lock().unwrap().push((shape, epoch, slot));
        Err(self.weight_refusal.clone().unwrap_or_default())
    }
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        _: Network,
        _: &mut dyn Io,
    ) -> MrOutcome<Option<String>> {
        self.slots.lock().unwrap().push(req.slot);
        self.sent.lock().unwrap().push((
            req.epoch,
            req.shape,
            req.change,
            req.guards.min_lead,
            req.guards.accept_deadline,
        ));
        let result = match &self.address {
            Some(Ok(a)) => Ok((0, Some(a.clone()))),
            Some(Err(m)) => Err(mr_codec::api::Failure::invalid(m)),
            None => Err(mr_codec::api::Failure::invalid("no address in this fake")),
        };
        let mut out = MrOutcome {
            report: Default::default(),
            result,
        };
        out.report.warnings.extend(self.warnings.iter().cloned());
        out
    }
    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        _: Network,
        _: &mut dyn Io,
    ) -> FirstEpoch {
        let seen = self.core.as_ref().map_or(0, |c| c.events().len());
        self.log.lock().unwrap().push((
            req.shape,
            req.min_lead,
            req.tip.height,
            req.tip.time,
            seen,
        ));
        (self.answer)(req.shape, req.min_lead)
    }
}

fn tip() -> refugium_node::node::Tip {
    refugium_node::node::Tip {
        blocks: u64::from(support::TIP_HEIGHT),
        mediantime: u64::from(support::TIP_TIME),
    }
}

/// SP-2, SP-18 item 1: the request has `min_lead` 180 and refuge k's shape (`None` for shape 0).
#[test]
fn scp_deposit_epoch_at_lead_180() {
    let fake = FakeEpochs::new(|_, _| FirstEpoch::Epoch(2));
    let v = balance::epoch_calls(
        &[support::CARD.to_owned()],
        2,
        Network::Signet,
        tip(),
        &fake,
    );
    let at_180: Vec<_> = fake
        .requests()
        .into_iter()
        .filter(|r| r.1 == 180)
        .map(|r| r.0)
        .collect();
    assert_eq!(
        at_180,
        vec![None, Some(1)],
        "shape 0 as None, refuge 1 its own shape"
    );
    assert_eq!(v.d, vec![FirstEpoch::Epoch(2), FirstEpoch::Epoch(2)]);
}

/// SP-2: o = 1, d = 2: epoch 0 open, 1 inside the lead, 2 takes deposits, 3 later.
#[test]
fn scp_epoch_kinds_from_o_and_d() {
    let (o, d) = (FirstEpoch::Epoch(1), FirstEpoch::Epoch(2));
    let kinds: Vec<_> = (0..4).map(|e| kind_of(e, &d, &o)).collect();
    assert_eq!(
        kinds,
        vec![
            Some(Kind::Open),
            Some(Kind::InsideLead),
            Some(Kind::TakesDeposits),
            Some(Kind::Later)
        ]
    );
}

/// SP-7: the read job ends with the epoch calls (refuge 0 at 180 then 0), each with the read's
/// tip, after the Core calls; the read shows amounts; a refusing fake leaves them shown.
#[test]
fn scp_epoch_reads_in_read_job() {
    let (m, mut node, sc) = watching_fast();
    let mut fake = FakeEpochs::new(|_, lead| FirstEpoch::Epoch(if lead == 180 { 2 } else { 1 }));
    fake.core = Some(sc.clone());
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    sc.clear();
    script_read_a(&sc);
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &fake)
        .unwrap();
    let want_tip = (support::TIP_HEIGHT, support::TIP_TIME);
    let got: Vec<_> = fake
        .requests()
        .into_iter()
        .map(|r| (r.0, r.1, r.2, r.3))
        .collect();
    assert_eq!(
        got,
        vec![
            (None, 180, want_tip.0, want_tip.1),
            (None, 0, want_tip.0, want_tip.1)
        ]
    );
    assert!(
        fake.requests().iter().all(|r| r.4 >= 4),
        "after the read's four Core calls: {:?}",
        fake.requests()
    );
    assert!(view(&b, &m, &node).sums.is_some(), "amounts shown");
    let v = b.epoch_values(&m, &node).unwrap();
    assert_eq!(
        (v.d.clone(), v.o.clone()),
        (vec![FirstEpoch::Epoch(2)], vec![FirstEpoch::Epoch(1)])
    );
    // A refusing fake leaves the read's amounts shown.
    let refuse = FakeEpochs::new(|_, _| FirstEpoch::Refused("mr: no".into()));
    let (m, mut node, sc) = watching_fast();
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &refuse)
        .unwrap();
    assert!(
        view(&b, &m, &node).sums.is_some(),
        "amounts shown after a refusal"
    );
    assert_eq!(
        b.epoch_values(&m, &node).unwrap().d,
        vec![FirstEpoch::Refused("mr: no".into())]
    );
}

/// SP-2: the three typed answers; no message text is read.
#[test]
fn scpp_epoch_answers_three_typed() {
    let answers = [
        FirstEpoch::Epoch(3),
        FirstEpoch::None,
        FirstEpoch::Refused("mr: no receivable epoch".into()),
    ];
    for a in answers {
        let want = a.clone();
        let fake = FakeEpochs::new(move |_, _| want.clone());
        let v = balance::epoch_calls(
            &[support::CARD.to_owned()],
            1,
            Network::Signet,
            tip(),
            &fake,
        );
        assert_eq!(
            (v.d.clone(), v.o.clone()),
            (vec![a.clone()], vec![a.clone()])
        );
    }
    // A refusal whose text says "no receivable epoch" is still refused: no kind can be told.
    let refused = FirstEpoch::Refused("mr: no receivable epoch".into());
    assert_eq!(kind_of(0, &refused, &FirstEpoch::Epoch(1)), None);
}

/// SP-2 Kinds when d(k) is none.
#[test]
fn scpp_kinds_when_d_none() {
    let d = FirstEpoch::None;
    let o = FirstEpoch::Epoch(1);
    assert_eq!(
        (0..3).map(|e| kind_of(e, &d, &o)).collect::<Vec<_>>(),
        vec![
            Some(Kind::Open),
            Some(Kind::InsideLead),
            Some(Kind::InsideLead)
        ]
    );
    for o in [FirstEpoch::None, FirstEpoch::Refused("mr: x".into())] {
        assert_eq!(
            (0..3).map(|e| kind_of(e, &d, &o)).collect::<Vec<_>>(),
            vec![Some(Kind::Open); 3],
            "with o {o:?} every epoch is open"
        );
    }
}

/// SP-7: the values and tip of the latest Recheck balance read stay until the next one.
#[test]
fn scpp_epoch_values_until_next_recheck() {
    let (m, mut node, sc) = watching_fast();
    let first = FakeEpochs::new(|_, lead| FirstEpoch::Epoch(if lead == 180 { 2 } else { 1 }));
    let mut b = BalanceModel::new();
    script_read_a(&sc);
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &first)
        .unwrap();
    let before = b.epoch_values(&m, &node).unwrap().clone();
    assert_eq!(before.d, vec![FirstEpoch::Epoch(2)]);
    // A Receive read whose d did not move (2 again, at its own tip) replaces neither, and asks
    // no o (Brian 2026-11-28, superseding `screens-plan-r2-n2` for Receive).
    sc.clear();
    script_receive(
        &sc,
        u64::from(support::TIP_HEIGHT) + 3,
        &[addr(0, 0)],
        &["0.00000000"],
    );
    let same = FakeEpochs::new(|_, lead| FirstEpoch::Epoch(if lead == 180 { 2 } else { 9 }));
    receive_read(&mut b, &m, &mut node, &sc, &same).unwrap();
    assert_eq!(b.epoch_values(&m, &node), Some(&before));
    assert_eq!(
        same.requests().iter().map(|r| r.1).collect::<Vec<_>>(),
        [180],
        "d only"
    );
    // One whose d moved replaces refuge 0's d, o and tip with its own, o asked at that tip.
    sc.clear();
    let h = support::TIP_HEIGHT + 5;
    script_receive(&sc, u64::from(h), &[addr(0, 0)], &["0.00000000"]);
    let moved = FakeEpochs::new(|_, lead| FirstEpoch::Epoch(if lead == 180 { 3 } else { 2 }));
    receive_read(&mut b, &m, &mut node, &sc, &moved).unwrap();
    assert_eq!(
        moved
            .requests()
            .iter()
            .map(|r| (r.0, r.1, r.2, r.3))
            .collect::<Vec<_>>(),
        [
            (None, 180, h, support::TIP_TIME),
            (None, 0, h, support::TIP_TIME)
        ]
    );
    let held = b.epoch_values(&m, &node).unwrap();
    assert_eq!(
        (held.d.clone(), held.o.clone(), held.blocks, held.mediantime),
        (
            vec![FirstEpoch::Epoch(3)],
            vec![FirstEpoch::Epoch(2)],
            u64::from(h),
            u64::from(support::TIP_TIME)
        )
    );
    assert_eq!(
        held.kind(0, 2),
        Some(Kind::InsideLead),
        "kinds from the new o and d"
    );
    // The next Recheck balance read replaces them.
    sc.clear();
    let second = FakeEpochs::new(|_, _| FirstEpoch::None);
    script_read_a(&sc);
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &second)
        .unwrap();
    assert_eq!(b.epoch_values(&m, &node).unwrap().d, vec![FirstEpoch::None]);
}

/// SP-2 A card with no epoch axis: o = d = 0 at every tip, epoch 0 takes deposits.
#[test]
fn scpp_no_epoch_axis_card() {
    let strings = support::on_stack_bytes_worker(|| {
        let mut io = mr_codec::api::ScriptedIo::new("");
        let mut req = support::create_spec_example();
        req.template_preset = None;
        req.template = Some("wsh(or_d(pk(@0),and_v(v:pkh(@1),older(26280))))".into());
        let o = mr_codec::api::create(req, Network::Signet, &mut io);
        o.result
            .ok()
            .and_then(|(_, c)| c)
            .expect("the spec example card")
            .strings
    });
    for height in [support::TIP_HEIGHT, 499_999_999] {
        let t = refugium_node::node::Tip {
            blocks: u64::from(height),
            mediantime: u64::from(support::TIP_TIME),
        };
        let v = support::on_stack_bytes_worker({
            let strings = strings.clone();
            move || balance::epoch_calls(&strings, 1, Network::Signet, t, &balance::RealAddressApi)
        });
        assert_eq!(
            (v.d.clone(), v.o.clone()),
            (vec![FirstEpoch::Epoch(0)], vec![FirstEpoch::Epoch(0)]),
            "at {height}"
        );
        assert_eq!(v.kind(0, 0), Some(Kind::TakesDeposits));
    }
}

// ---- B3a: the wallet screen's content --------------------------------------------------

use refugium_view::dashboard::format::{self as fmt, Dating};
use refugium_view::wallet::{Coin, WalletInput, WalletScreen, wallet_screen};

const WAIT_52560: &str = "52,560 blocks (328 to 402 days)";

struct Wal<'a> {
    paths: &'a str,
    coins: &'a [(u64, u64)],
    blocks: u64,
    kind: Option<Kind>,
    d: FirstEpoch,
    e: u64,
    move_target: bool,
    date_passed: bool,
}

impl<'a> Wal<'a> {
    fn new(paths: &'a str) -> Self {
        Wal {
            paths,
            coins: &[],
            blocks: 1_000_000,
            kind: Some(Kind::TakesDeposits),
            d: FirstEpoch::Epoch(0),
            e: 0,
            move_target: false,
            date_passed: true,
        }
    }
    fn coins(mut self, coins: &'a [(u64, u64)]) -> Self {
        self.coins = coins;
        self
    }
    fn at(mut self, blocks: u64) -> Self {
        self.blocks = blocks;
        self
    }
    fn kind(mut self, kind: Option<Kind>, d: FirstEpoch) -> Self {
        self.kind = kind;
        self.d = d;
        self
    }
    fn epoch(mut self, e: u64) -> Self {
        self.e = e;
        self
    }
    fn date_ahead(mut self) -> Self {
        self.date_passed = false;
        self
    }
    fn target(mut self) -> Self {
        self.move_target = true;
        self
    }
    fn screen(&self) -> WalletScreen {
        let label = label(self.paths);
        let coins: Vec<Coin> = self
            .coins
            .iter()
            .map(|&(sats, confirmations)| Coin {
                sats,
                confirmations,
                block_time: None,
                change: false,
                from_me: None,
            })
            .collect();
        wallet_screen(&WalletInput {
            refuge: "Family vault",
            e: self.e,
            label: &label,
            roles_known: true,
            coins: &coins,
            blocks: self.blocks,
            mediantime: u64::from(support::TIP_TIME),
            kind: self.kind,
            d: &self.d,
            move_target: self.move_target,
            date_passed: self.date_passed,
        })
    }
    /// The short form of a small cell (H1): `block H, about Mon YYYY`.
    fn about(&self, h: u64) -> String {
        fmt::when_about(
            i64::try_from(h).unwrap(),
            Dating::Live(fmt::Tip {
                height: i64::try_from(self.blocks).unwrap(),
                time: i64::from(support::TIP_TIME),
            }),
        )
    }
    fn when(&self, h: u64) -> String {
        fmt::when(
            i64::try_from(h).unwrap(),
            Dating::Live(fmt::Tip {
                height: i64::try_from(self.blocks).unwrap(),
                time: i64::from(support::TIP_TIME),
            }),
        )
    }
}

const WAIT_ONLY: &str = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks";
const DATE_H: &str =
    "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";
const DATE_CAL: &str = "@0 any time; @1 from 2033-05-18";
const WAIT_CAL: &str =
    "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18";
const FLOOR_CAL: &str =
    "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks";
const BOTH_DATES: &str = "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2033-05-18";
const WAIT_BOTH: &str = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2033-05-18";
const WAIT_FROM_H: &str = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";

/// SP-8 item 1: the kind part of the subtitle, the plain line and the label.
#[test]
fn scpp_wallet_header_subtitle() {
    let s = Wal::new(WAIT_FROM_H).epoch(2).screen();
    assert_eq!(s.title, "Family vault");
    assert_eq!(
        s.subtitle,
        format!(
            "Epoch II (epoch 2 in mr) · Main wallet · opens {WAIT_52560} after each deposit or on its date"
        ),
        "T-WS-01"
    );
    assert!(
        s.plain.is_some() && s.label.starts_with("member (0, 0)"),
        "the plain line, the label under Show details"
    );
    let s = Wal::new(WAIT_CAL).screen();
    assert!(
        s.subtitle.ends_with("after each deposit or on its date"),
        "T-WS-01 with a calendar date"
    );
    let s = Wal::new(WAIT_ONLY).screen();
    assert_eq!(
        s.subtitle,
        format!("Origin (epoch 0 in mr) · Main wallet · opens {WAIT_52560} after each deposit"),
        "T-WS-02"
    );
    let s = Wal::new(DATE_H).screen();
    assert_eq!(
        s.subtitle, "Origin (epoch 0 in mr) · Main wallet · opens on a date",
        "T-WS-03"
    );
    assert_eq!(
        Wal::new(DATE_CAL).screen().subtitle,
        s.subtitle,
        "T-WS-03 with a calendar date"
    );
    let s = Wal::new("@0 any time").screen();
    assert_eq!(
        s.subtitle, "Origin (epoch 0 in mr) · Main wallet",
        "neither: no kind and no trailing separator"
    );
    let s = Wal::new(FLOOR_CAL).screen();
    assert_eq!(
        s.subtitle,
        format!(
            "Origin (epoch 0 in mr) · Main wallet · opens {WAIT_52560} after each deposit, not before its date"
        ),
        "T-WS-31"
    );
    // The rule reads none: the label shows itself, unfolded.
    let s = wallet_screen(&WalletInput {
        refuge: "Family vault",
        e: 0,
        label: "member (0, 0) [card 0011aabb]: chain 0, change chain 1; row: x; shape 0 (id 01020304)",
        roles_known: true,
        coins: &[],
        blocks: 1_000_000,
        mediantime: 0,
        kind: Some(Kind::TakesDeposits),
        d: &FirstEpoch::Epoch(0),
        move_target: false,
        date_passed: true,
    });
    assert_eq!(s.plain, None);
    assert!(s.label.contains("row: x"));
}

/// rw-open-kind-claims-anchor-only: an epoch can read Open while no date on the label is
/// reached (an anchor-only axis). Then no text says it opened or that heirs can spend.
#[test]
fn scpp_wallet_open_kind_claims_reached_date_only() {
    let coins = [(50_000, 10)];
    for (case, paths) in [
        ("calendar date ahead", DATE_CAL),
        ("height ahead", DATE_H),
        ("both ahead", BOTH_DATES),
    ] {
        let s = Wal::new(paths)
            .coins(&coins)
            .target()
            .at(1_000_000)
            .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
            .date_ahead()
            .screen();
        let note = s.note.as_ref().map(|n| n.body.as_str()).unwrap_or_default();
        assert!(
            note.ends_with("Move these coins forward before then."),
            "{case}: {note:?}"
        );
        assert!(!note.contains("inside your lead time"), "{case}: {note:?}");
        let all = format!("{s:?}");
        for claim in [
            "opened to",
            "heirs can spend these coins now",
            "Since ",
            "since ",
            "open to your heirs at once",
        ] {
            assert!(!all.contains(claim), "{case}: {claim:?} in {all}");
        }
        assert!(
            s.activity.iter().all(|a| a.opens != "open"),
            "{case}: {:?}",
            s.activity
        );
    }
}

/// SP-8 item 2: exactly one note by kind.
#[test]
fn scpp_wallet_notes_by_kind() {
    let deposit = [(100_000, 6)];
    let open_body = "Origin opened to your heirs at block 1,260,000, and it stays open: coins sent here later are open to your heirs at once.";
    let move_them = "Move them forward to put them back under a later date.";
    let s = Wal::new(DATE_H)
        .coins(&deposit)
        .target()
        .at(1_300_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    let n = s.note.expect("open note");
    assert_eq!(
        n.heading.as_deref(),
        Some("Your heirs can spend these coins now"),
        "T-WS-04"
    );
    assert_eq!(n.body, format!("{open_body} {move_them}"), "T-WS-05");
    assert!(n.solid);
    // d none: the last sentence is absent.
    let s = Wal::new(DATE_H)
        .coins(&deposit)
        .target()
        .at(1_300_000)
        .kind(Some(Kind::Open), FirstEpoch::None)
        .screen();
    assert_eq!(s.note.unwrap().body, open_body);
    // Inside the lead: T-WS-06, outlined.
    let w = Wal::new(DATE_H)
        .coins(&deposit)
        .target()
        .at(1_200_000)
        .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2));
    let n = w.screen().note.expect("lead note");
    assert_eq!(n.heading, None);
    assert_eq!(
        n.body,
        format!(
            "Origin opens to your heirs at {}, {} from now, inside your lead time. Move these coins forward before then.",
            w.when(1_260_000),
            fmt::wait_text(60_000)
        ),
        "T-WS-06"
    );
    assert!(!n.solid);
    // A calendar date: T-WS-21, T-WS-22.
    let n = Wal::new(DATE_CAL)
        .coins(&deposit)
        .target()
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen()
        .note
        .unwrap();
    assert_eq!(
        n.body,
        format!(
            "Origin opened to your heirs on 2033-05-18, and it stays open: coins sent here later are open to your heirs at once. {move_them}"
        ),
        "T-WS-21"
    );
    let n = Wal::new(DATE_CAL)
        .coins(&deposit)
        .target()
        .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2))
        .screen()
        .note
        .unwrap();
    assert_eq!(
        n.body,
        "Origin opens to your heirs on 2033-05-18, inside your lead time. Move these coins forward before then.",
        "T-WS-22"
    );
    // Both dates: open with the height reached: T-WS-28; inside the lead: T-WS-29.
    let n = Wal::new(BOTH_DATES)
        .coins(&deposit)
        .target()
        .at(1_300_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen()
        .note
        .unwrap();
    assert!(n.body.starts_with("Origin opened to your heirs at block 1,260,000 or on 2033-05-18, whichever came first, and it stays open"), "T-WS-28: {}", n.body);
    let w = Wal::new(BOTH_DATES)
        .coins(&deposit)
        .target()
        .at(1_200_000)
        .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2));
    let n = w.screen().note.unwrap();
    assert_eq!(
        n.body,
        format!(
            "Origin opens to your heirs at {} or on 2033-05-18, whichever comes first, inside your lead time. Move these coins forward before then.",
            w.when(1_260_000)
        ),
        "T-WS-29"
    );
    // Open with no `from height` lock reached: the calendar-date text.
    let n = Wal::new(BOTH_DATES)
        .coins(&deposit)
        .target()
        .at(1_000_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen()
        .note
        .unwrap();
    assert!(
        n.body
            .starts_with("Origin opened to your heirs on 2033-05-18, and it stays open"),
        "{}",
        n.body
    );
    // Takes deposits or later: none, except the due note.
    let coin = [(100_000u64, 100_000u64)];
    for kind in [Kind::TakesDeposits, Kind::Later] {
        let w = Wal::new(WAIT_ONLY)
            .at(1_300_000)
            .kind(Some(kind), FirstEpoch::Epoch(0));
        assert_eq!(w.screen().note, None, "no coins: not due");
        let due = Wal::new(WAIT_ONLY)
            .coins(&coin)
            .at(1_300_000)
            .kind(Some(kind), FirstEpoch::Epoch(0));
        let n = due.screen().note.expect("due");
        assert!(n.solid);
        assert_eq!(
            n.body,
            "Your heirs can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again.",
            "T-WS-27"
        );
        let n = due.target().screen().note.unwrap();
        assert_eq!(
            n.body,
            "Your heirs can spend the oldest coins here now: their wait has ended. Move them forward to put them back under a later date.",
            "T-WS-26"
        );
    }
    let young = [(100_000u64, 10u64)];
    assert_eq!(
        Wal::new(WAIT_ONLY)
            .coins(&young)
            .at(1_300_000)
            .screen()
            .note,
        None,
        "not due"
    );
    // d refused: no kind note.
    assert_eq!(
        Wal::new(DATE_H)
            .kind(None, FirstEpoch::Refused("mr: x".into()))
            .screen()
            .note,
        None
    );
    // A floor shows no open or inside-the-lead note.
    for kind in [Kind::Open, Kind::InsideLead] {
        assert_eq!(
            Wal::new(FLOOR_CAL)
                .kind(Some(kind), FirstEpoch::Epoch(2))
                .screen()
                .note,
            None
        );
    }
}

/// A recheck after a full move keeps the date visible but clears the instruction to act.
#[test]
fn wallet_date_note_matches_remaining_coins() {
    for paths in [DATE_H, DATE_CAL, BOTH_DATES] {
        for kind in [Kind::Open, Kind::InsideLead] {
            for coins in [&[][..], &[(100_000, 0)][..], &[(100_000, 1)][..]] {
                for target in [false, true] {
                    let mut wallet = Wal::new(paths)
                        .coins(coins)
                        .at(if kind == Kind::Open {
                            1_300_000
                        } else {
                            1_200_000
                        })
                        .kind(Some(kind), FirstEpoch::Epoch(2));
                    if target {
                        wallet = wallet.target();
                    }
                    let note = wallet.screen().note.expect("keep the opening date");
                    let confirmed = coins.iter().any(|&(_, n)| n > 0);
                    assert!(note.body.contains("heirs"));
                    assert_eq!(note.body.contains("Move "), confirmed && target);
                    assert_eq!(note.heading.is_some(), confirmed && kind == Kind::Open);
                }
            }
        }
    }
}

/// SP-8 item 4: the wait or date card.
#[test]
fn scpp_wallet_cards() {
    let coins = [(150_000u64, 10u64)];
    // h = 1,000,000 - 10 + 1 = 999,991: opens at 1,052,551.
    let w = Wal::new(WAIT_ONLY).coins(&coins);
    assert_eq!(
        w.screen().card,
        vec![format!(
            "The oldest coins here open to your heirs at {}.",
            w.when(1_052_551)
        )],
        "T-WS-07"
    );
    // A wait wallet with a calendar date not reached: T-WS-24 after T-WS-07.
    let w = Wal::new(WAIT_CAL).coins(&coins);
    assert_eq!(
        w.screen().card,
        vec![
            format!(
                "The oldest coins here open to your heirs at {}.",
                w.when(1_052_551)
            ),
            "Origin itself opens to your heirs on 2033-05-18, if that comes first.".to_owned()
        ],
        "T-WS-24"
    );
    // A calendar floor ahead: T-WS-32 in place of T-WS-07.
    let w = Wal::new(FLOOR_CAL).coins(&coins);
    assert_eq!(
        w.screen().card,
        vec![format!(
            "The oldest coins here open to your heirs at {} or on 2033-05-18, whichever comes later.",
            w.when(1_052_551)
        )],
        "T-WS-32"
    );
    // The date wallet: T-WS-09, T-WS-23, T-WS-30.
    let w = Wal::new(DATE_H).coins(&coins);
    assert_eq!(
        w.screen().card,
        vec![format!(
            "At {}, your heirs can spend every coin in this wallet.",
            w.about(1_260_000)
        )],
        "T-WS-09"
    );
    assert_eq!(
        Wal::new(DATE_CAL).coins(&coins).screen().card,
        vec!["On 2033-05-18, your heirs can spend every coin in this wallet.".to_owned()],
        "T-WS-23"
    );
    let w = Wal::new(BOTH_DATES).coins(&coins);
    assert_eq!(
        w.screen().card,
        vec![format!(
            "At {}, or on 2033-05-18, whichever comes first, your heirs can spend every coin in this wallet.",
            w.about(1_260_000)
        )],
        "T-WS-30"
    );
    // No counted output: T-WS-10, for every kind of wallet; T-WS-08 is never shown.
    for paths in [WAIT_ONLY, DATE_H, DATE_CAL, FLOOR_CAL, "@0 any time"] {
        assert_eq!(
            Wal::new(paths).screen().card,
            vec!["This wallet holds no coins.".to_owned()],
            "{paths}"
        );
    }
    let all: Vec<String> = [WAIT_ONLY, WAIT_BOTH, WAIT_FROM_H]
        .iter()
        .flat_map(|p| Wal::new(p).coins(&coins).screen().card)
        .collect();
    assert!(
        all.iter()
            .all(|l| !l.contains("itself opens to your heirs at")),
        "T-WS-08 is retired: {all:?}"
    );
}

/// SP-8 item 5: the deposits lead and one row per counted output, newest first.
#[test]
fn scpp_wallet_deposits() {
    let amount = |s: u64| refugium_view::balance::sbtc(s);
    // T-WS-11 alone for a plain wait wallet.
    assert_eq!(
        Wal::new(WAIT_ONLY).screen().deposits,
        vec![format!(
            "Every deposit into this wallet opens to your heirs {WAIT_52560} after it confirms."
        )],
        "T-WS-11"
    );
    // A calendar date: T-WS-25 after T-WS-11.
    assert_eq!(
        Wal::new(WAIT_CAL).screen().deposits,
        vec![
            format!(
                "Every deposit into this wallet opens to your heirs {WAIT_52560} after it confirms."
            ),
            "Every deposit in this epoch is also open to your heirs from 2033-05-18.".to_owned()
        ],
        "T-WS-25"
    );
    // Both dates (unordered): T-WS-11, T-WS-12 and T-WS-25.
    let w = Wal::new(WAIT_BOTH);
    assert_eq!(
        w.screen().deposits,
        vec![
            format!(
                "Every deposit into this wallet opens to your heirs {WAIT_52560} after it confirms."
            ),
            format!(
                "Every deposit in this epoch is also open to your heirs from {}.",
                w.when(1_260_000)
            ),
            "Every deposit in this epoch is also open to your heirs from 2033-05-18.".to_owned()
        ],
        "T-WS-12"
    );
    // A `from height` heir lock, ordered: T-WS-34 at the next block's opening.
    let w = Wal::new(WAIT_FROM_H);
    assert_eq!(
        w.screen().deposits,
        vec![format!(
            "A deposit confirmed in the next block opens to your heirs at {}.",
            w.when(1_052_561)
        )],
        "T-WS-34"
    );
    // A calendar floor ahead: T-WS-33.
    assert_eq!(
        Wal::new(FLOOR_CAL).screen().deposits,
        vec![format!(
            "Every deposit into this wallet opens to your heirs {WAIT_52560} after it confirms or on 2033-05-18, whichever comes later."
        )],
        "T-WS-33"
    );
    // A date wallet has no deposits section.
    assert!(Wal::new(DATE_H).screen().deposits.is_empty());
    // Rows: newest first, unconfirmed before confirmed.
    let coins = [(300_000u64, 50u64), (50_000, 0), (150_000, 10)];
    let w = Wal::new(WAIT_ONLY).coins(&coins);
    let s = w.screen();
    assert_eq!(
        s.rows,
        vec![
            format!(
                "{} · not confirmed yet: its wait starts when it confirms",
                amount(50_000)
            ),
            format!(
                "{} · opens to your heirs at {}",
                amount(150_000),
                w.when(999_991 + 52_560)
            ),
            format!(
                "{} · opens to your heirs at {}",
                amount(300_000),
                w.when(999_951 + 52_560)
            ),
        ],
        "T-WS-14, T-WS-13"
    );
    assert_eq!(
        (s.confirmed, s.unconfirmed),
        (450_000, 50_000),
        "<CONFIRMED> and <UNCONFIRMED>"
    );
    // A floor row reads <AMOUNT> alone while the floor is ahead.
    let s = Wal::new(FLOOR_CAL).coins(&[(150_000, 10)]).screen();
    assert_eq!(s.rows, vec![amount(150_000)]);
}

/// SP-2 (I-6): the wait is the shortest part; the coin opens at its h plus that wait.
#[test]
fn scp_wait_is_shortest_part() {
    let paths = "@0 any time; @1 each UTXO's confirmation + 288 blocks; @1 each UTXO's confirmation + 144 blocks";
    let w = Wal::new(paths).at(1_000).coins(&[(150_000, 10)]);
    let s = w.screen();
    assert_eq!(
        s.deposits,
        vec![format!(
            "Every deposit into this wallet opens to your heirs {} after it confirms.",
            fmt::wait_text(144)
        )]
    );
    assert_eq!(
        s.rows,
        vec![format!(
            "{} · opens to your heirs at {}",
            refugium_view::balance::sbtc(150_000),
            w.when(1_135)
        )]
    );
}

/// SP-2 (I-6): a seconds wait has no open height.
#[test]
fn scp_seconds_wait_has_no_open_height() {
    let w = Wal::new("@0 any time; @1 each UTXO's confirmation + 172,800 seconds")
        .coins(&[(150_000, 10)]);
    let s = w.screen();
    assert!(
        s.subtitle.ends_with("opens 2 days after each deposit"),
        "{}",
        s.subtitle
    );
    assert_eq!(
        s.rows,
        vec![refugium_view::balance::sbtc(150_000)],
        "<AMOUNT> alone"
    );
    assert_eq!(s.card, Vec::<String>::new(), "no T-WS-07 and no T-WS-08");
    assert_eq!(
        s.deposits,
        vec![
            "Every deposit into this wallet opens to your heirs 2 days after it confirms."
                .to_owned()
        ],
        "T-WS-11 shows"
    );
    let mixed = Wal::new("@0 any time; @1 each UTXO's confirmation + 144 blocks; @1 each UTXO's confirmation + 172,800 seconds").coins(&[(150_000, 10)]);
    let s = mixed.screen();
    assert!(s.deposits[0].contains(&format!(
        "{} or 2 days after it confirms",
        fmt::wait_text(144)
    )));
    assert!(s.card.is_empty());
}

/// SP-2 A coin's opening: with no confirmed counted output the opening is a coin confirmed in the next block.
#[test]
fn scp_coin_opening_no_confirmed() {
    let paths = WAIT_FROM_H;
    let w = Wal::new(paths).at(1_000_000);
    let s = w.screen();
    assert_eq!(
        s.card,
        vec!["This wallet holds no coins.".to_owned()],
        "T-WS-10"
    );
    assert_eq!(
        s.deposits,
        vec![format!(
            "A deposit confirmed in the next block opens to your heirs at {}.",
            w.when(1_052_561)
        )],
        "T-WS-34"
    );
    // One unconfirmed output: T-WS-35 (its height is not known yet, W-E5) and its row T-WS-14.
    let w = Wal::new(paths).at(1_000_000).coins(&[(70_000, 0)]);
    let s = w.screen();
    assert_eq!(
        s.card,
        vec![format!(
            "The oldest coins here open to your heirs {WAIT_52560} after they confirm."
        )]
    );
    assert_eq!(
        s.rows,
        vec![format!(
            "{} · not confirmed yet: its wait starts when it confirms",
            refugium_view::balance::sbtc(70_000)
        )]
    );
}

// ---- B3b: the actions card -------------------------------------------------------------

use refugium_view::send::NO_ANYTIME_TEXT;
use refugium_view::wallet::{Actions, ActionsInput, actions, read_label};

const NO_READ: &str = "Press Recheck balance to read this Refugium's amounts.";

/// One actions card for a wallet the row names.
struct Act<'a> {
    paths: &'a str,
    e: u64,
    d: FirstEpoch,
    kind: Option<Kind>,
    read: bool,
    confirmed: bool,
    descriptor: &'a str,
    target_listed: bool,
}

impl<'a> Act<'a> {
    fn on(paths: &'a str) -> Self {
        Act {
            paths,
            e: 0,
            d: FirstEpoch::Epoch(0),
            kind: Some(Kind::TakesDeposits),
            read: true,
            confirmed: true,
            descriptor: "wsh(or_d(pk(A),and_v(v:pkh(B),older(1))))#aaaaaaaa",
            target_listed: true,
        }
    }
    fn card(&self) -> Actions {
        let label = label(self.paths);
        let r = read_label(&label);
        actions(&ActionsInput {
            refuge: "Family vault",
            e: self.e,
            no_read: (!self.read).then_some(NO_READ),
            reading: r.as_ref(),
            descriptor: self.descriptor,
            confirmed_coins: self.confirmed,
            independent_path_open: self.kind == Some(Kind::Open),
            d: &self.d,
            suggested: match self.d {
                FirstEpoch::Epoch(d) => Some(d),
                _ => None,
            },
            receive_kind: self.kind,
            receive_listed: true,
            receive_ack: false,
            needs_tick_read: false,
            kind: self.kind,
            target_listed: self.target_listed,
            target_pending: false,
            no_any_time_text: NO_ANYTIME_TEXT,
        })
    }
}

/// (label, enabled, line or reason) of the four buttons, in the fixed order Receive, Send, Refresh the wait,
/// Move forward (a date wallet's card lists the last two the other way round: G2-W3, tested on its own).
fn lines(a: &Actions) -> Vec<(String, bool, String)> {
    let rank = |l: &str| {
        ["Receive", "Send", "Refresh the wait", "Move forward"]
            .iter()
            .position(|x| *x == l)
    };
    let mut v: Vec<_> = a
        .controls
        .iter()
        .map(|c| (c.label.clone(), c.enabled, c.line.clone()))
        .collect();
    v.sort_by_key(|c| rank(&c.0));
    v
}

const T_AC_03: &str =
    "Your coins stay in Origin, and each coin's wait starts again when the refresh confirms.";
const T_WS_19: &str = "Refugium Wallet cannot tell which epoch of Family vault takes deposits: mr refused, as shown below.";
const T_SD_10: &str = "Every epoch of Family vault has opened to your heirs or opens within 180 days, so mr names none of them for deposits.";
const T_WS_20: &str = "This wallet has no confirmed coins yet.";

/// SP-8's table: every precondition met (on, its line) and each violated alone (off, its reason).
#[test]
fn scpp_actions_table() {
    let t_ac_07 = "Your coins go to Epoch I (epoch 1 in mr), the next epoch, with a later date.";
    let t_ac_06 = "Your coins go to Epoch II (epoch 2 in mr), the wallet that suits a deposit today, with a later date.";
    let on = |a: &Act<'_>| lines(&a.card());
    let l = |s: &str, on: bool, line: &str| (s.to_owned(), on, line.to_owned());
    // Every precondition met, e = d = 0: Move forward's target is e + 1 (T-AC-07).
    assert_eq!(
        on(&Act::on(WAIT_ONLY)),
        vec![
            l("Receive", true, ""),
            l("Send", true, ""),
            l("Refresh the wait", true, T_AC_03),
            l("Move forward", true, t_ac_07)
        ]
    );
    // e below d: Move forward's target is d (T-AC-06).
    let mut a = Act::on(WAIT_ONLY);
    a.d = FirstEpoch::Epoch(2);
    a.kind = Some(Kind::InsideLead);
    assert_eq!(on(&a)[3], l("Move forward", true, t_ac_06));
    // An open epoch: Refresh also says T-AC-04.
    a.kind = Some(Kind::Open);
    assert_eq!(
        on(&a)[2],
        l(
            "Refresh the wait",
            true,
            &format!("{T_AC_03} Origin stays open to your heirs.")
        )
    );
    // No read with amounts: all four off with the panel's text.
    let mut a = Act::on(WAIT_ONLY);
    a.read = false;
    assert!(
        on(&a).iter().all(|c| !c.1 && c.2 == NO_READ),
        "{:?}",
        on(&a)
    );
    // e is not d(k): Receive off with T-WS-16, T-WS-17 and T-WS-18.
    let mut a = Act::on(WAIT_ONLY);
    a.e = 1;
    a.d = FirstEpoch::Epoch(2);
    a.kind = Some(Kind::InsideLead);
    let card = a.card();
    let r = &card.controls[0];
    assert_eq!(
        (r.enabled, r.line.as_str()),
        (
            false,
            "Receive turns on when the box under Receive here is ticked."
        )
    );
    assert_eq!(
        r.open_epoch,
        Some(("Open Epoch II".to_owned(), 2)),
        "T-WS-17"
    );
    assert_eq!(r.note, None);
    // With no deposit epoch, consent is needed and Move forward stays off.
    let mut a = Act::on(WAIT_ONLY);
    a.d = FirstEpoch::None;
    a.kind = Some(Kind::InsideLead);
    let v = on(&a);
    assert_eq!(
        (v[0].1, v[0].2.as_str()),
        (
            false,
            "Receive turns on when the box under Receive here is ticked."
        )
    );
    assert_eq!((v[3].1, v[3].2.as_str()), (false, T_SD_10));
    assert!(v[1].1 && v[2].1, "Send and Refresh stay on");
    // d refused: Receive, Refresh and Move forward off with T-WS-19; mr's panel shows once.
    let mut a = Act::on(WAIT_ONLY);
    a.d = FirstEpoch::Refused("mr: x".into());
    a.kind = None;
    let card = a.card();
    let v = lines(&card);
    for i in [0, 2, 3] {
        assert_eq!((v[i].1, v[i].2.as_str()), (false, T_WS_19), "{}", v[i].0);
    }
    assert!(v[1].1, "Send does not read d");
    assert!(card.panel);
    // No confirmed coins: Send, Refresh and Move forward off with T-WS-20.
    let mut a = Act::on(WAIT_ONLY);
    a.confirmed = false;
    let v = on(&a);
    for i in [1, 2, 3] {
        assert_eq!((v[i].1, v[i].2.as_str()), (false, T_WS_20), "{}", v[i].0);
    }
    assert!(v[0].1, "Receive does not need coins");
    // A taproot descriptor and a label with no any-time part: the built texts.
    let mut a = Act::on("@1 each UTXO's confirmation + 52,560 blocks");
    a.descriptor = "tr(A)#aaaaaaaa";
    assert_eq!(on(&a)[1].2, NO_ANYTIME_TEXT);
    let a = Act::on("@0 each UTXO's confirmation + 52,560 blocks");
    assert_eq!(on(&a)[1].2, NO_ANYTIME_TEXT);
    // The foot.
    assert_eq!(
        Act::on(WAIT_ONLY).card().foot,
        "Each shows you what changes and the fee, then saves the transaction for signing. Nothing moves until it is signed and sent."
    );
}

/// G2-W3 (canvas C3b, D4 board): a date wallet lists Move forward before Refresh the wait; a wait wallet
/// keeps Refresh first (board D3).
#[test]
fn canvas_c3b_g2_w3_date_wallet_move_forward_first() {
    let labels = |a: &Act<'_>| {
        a.card()
            .controls
            .iter()
            .map(|c| c.label.clone())
            .collect::<Vec<_>>()
    };
    for paths in [DATE_H, DATE_CAL] {
        assert_eq!(
            labels(&Act::on(paths)),
            ["Receive", "Send", "Move forward", "Refresh the wait"],
            "date wallet {paths}"
        );
    }
    assert_eq!(
        labels(&Act::on(WAIT_ONLY)),
        ["Receive", "Send", "Refresh the wait", "Move forward"],
        "wait wallet"
    );
}

/// SP-8: a card with no epoch axis (the export lists no member at any epoch but 0): Move forward off with T-AC-08.
#[test]
fn scp_move_forward_off_one_epoch() {
    let mut a = Act::on(WAIT_ONLY);
    a.target_listed = false;
    let v = lines(&a.card());
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (
            false,
            "Family vault has one epoch only, so there is no later date to move to."
        ),
        "T-AC-08"
    );
    assert!(v[2].1, "Refresh is not affected");
}

/// SP-8: Refresh the wait on a date wallet is off: T-AC-05 with a date, T-AC-34 with none.
#[test]
fn scp_refresh_off_date_wallet() {
    for paths in [DATE_H, DATE_CAL] {
        let v = lines(&Act::on(paths).card());
        assert_eq!(
            (v[2].1, v[2].2.as_str()),
            (
                false,
                "Family vault opens by date, so there is no wait to start again. Move forward moves these coins to a later date."
            ),
            "T-AC-05 on {paths}"
        );
    }
    let v = lines(&Act::on("@0 any time; @1 from after the year 9999").card());
    assert_eq!(
        (v[2].1, v[2].2.as_str()),
        (false, "Family vault has no wait to start again."),
        "T-AC-34"
    );
}

// ---- C1: the Receive picker ------------------------------------------------------------

use refugium_view::wallet::{ChoiceInput, PickerRow, picker_row};

/// One picker row for wallet (0, d) of "Family vault" with the label `paths` at `blocks`.
fn pick(paths: &str, d: FirstEpoch, blocks: u64) -> PickerRow {
    let label = label(paths);
    picker_row(&ChoiceInput {
        k: 0,
        refuge: "Family vault",
        e: match d {
            FirstEpoch::Epoch(e) => e,
            _ => unreachable!(),
        },
        kind: Kind::TakesDeposits,
        suggested: true,
        date_passed: false,
        label: &label,
        roles_known: true,
        blocks,
        mediantime: u64::from(support::TIP_TIME),
    })
}

/// `when(h)` at the read's tip.
fn when_at(blocks: u64, h: u64) -> String {
    fmt::when(
        i64::try_from(h).unwrap(),
        Dating::Live(fmt::Tip {
            height: i64::try_from(blocks).unwrap(),
            time: i64::from(support::TIP_TIME),
        }),
    )
}

/// SP-9: each picker row's text by wallet kind (T-RC-03, -05 to -12), d none and refused greyed
/// (T-RS-05, T-WS-19), T-RC-04 never. A refuge whose wallet (k, d)
/// the kept export lacks reads T-RS-04; a wait wallet with an epoch date and no open height (a
/// seconds wait) reads T-RC-05.
#[test]
fn scpp_picker_rows() {
    let blocks = 1_000_000;
    let r = |s: &str| format!("Family vault, Epoch I, suggested: Deposits go to Epoch I{s}");
    let at = |h: u64| when_at(blocks, h);
    let row = |paths: &str| pick(paths, FirstEpoch::Epoch(1), blocks);
    let cases: Vec<(&str, &str, String)> = vec![
        (
            "T-RC-03",
            DATE_H,
            r(&format!(
                ", which opens to your heirs at {}.",
                at(1_260_000)
            )),
        ),
        (
            "T-RC-07",
            DATE_CAL,
            r(", which opens to your heirs on 2033-05-18."),
        ),
        (
            "T-RC-09",
            BOTH_DATES,
            r(&format!(
                ", which opens to your heirs at {} or on 2033-05-18, whichever comes first.",
                at(1_260_000)
            )),
        ),
        ("T-RC-06", "@0 any time", r(".")),
        (
            "T-RC-05",
            WAIT_ONLY,
            r(&format!(
                ". Each deposit opens to your heirs {WAIT_52560} after it arrives."
            )),
        ),
        (
            "T-RC-08",
            WAIT_CAL,
            r(&format!(
                ". Each deposit opens to your heirs {WAIT_52560} after it arrives, or on 2033-05-18 if that comes first."
            )),
        ),
        (
            "T-RC-10",
            WAIT_BOTH,
            r(&format!(
                ". Each deposit opens to your heirs {WAIT_52560} after it arrives, at {} or on 2033-05-18, whichever comes first.",
                at(1_260_000)
            )),
        ),
        (
            "T-RC-11",
            FLOOR_CAL,
            r(&format!(
                ". Each deposit opens to your heirs {WAIT_52560} after it arrives or on 2033-05-18, whichever comes later."
            )),
        ),
        (
            "T-RC-12",
            WAIT_FROM_H,
            r(&format!(
                ". A deposit confirmed in the next block opens to your heirs at {}.",
                at(1_052_561)
            )),
        ),
        (
            "T-RC-12 (height floor)",
            "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)",
            r(&format!(
                ". A deposit confirmed in the next block opens to your heirs at {}.",
                at(1_260_000)
            )),
        ),
    ];
    for (name, paths, want) in cases {
        let got = row(paths);
        assert_eq!(got.label, want, "{name} on {paths}");
        assert!(got.enabled, "{name} is enabled");
        assert_eq!((got.k, got.e), (0, 1), "{name} opens wallet (0, 1)");
        assert_eq!(got.refuge, "Family vault");
        assert!(
            !got.label.contains("after it arrives, or at"),
            "{name}: T-RC-04 is retired"
        );
    }
    // With no listed descriptor the picker must not open a wallet, even for d=1.
    for (d, expected) in [
        (
            FirstEpoch::None,
            "No wallet is suggested: mr names no epoch of Family vault for deposits today.",
        ),
        (
            FirstEpoch::Refused("mr: no".into()),
            "Refugium Wallet cannot tell which epoch of Family vault takes deposits: mr refused, as shown below.",
        ),
        (
            FirstEpoch::Epoch(1),
            "Epoch I suits a deposit today, but the watch list kept so far does not hold it. Run Check again, then Watch this Refugium.",
        ),
    ] {
        let g = disabled_picker_row(d);
        assert!(!g.enabled);
        assert_eq!(g.label, expected);
    }
}
fn disabled_picker_row(d: FirstEpoch) -> PickerRow {
    use refugium_view::{
        epoch::EpochValues,
        wallet::{ReceiveEntry, picker::entry},
    };
    let v = EpochValues {
        d: vec![d],
        ..Default::default()
    };
    let ReceiveEntry::Pick(p) = entry(&[(0, "Family vault")], &[], &v, true, &[]) else {
        panic!("picker expected")
    };
    assert_eq!(p.rows.len(), 1);
    p.rows[0].clone()
}

/// D1 board (canvas C3b item 4, boards win; H1): a picker row is the refuge's name as its own heading, a glyph by
/// its kind and the sentence `Deposits go to <E>, ...` below it, the dates in the short form with the full form
/// as hover text; the accessible label stays the whole sentence with the refuge's name.
#[test]
fn canvas_c3b_d1_picker_row_heading_and_sentence() {
    let blocks = 1_000_000;
    let d = pick(DATE_H, FirstEpoch::Epoch(1), blocks);
    let about = fmt::when_about(
        1_260_000,
        Dating::Live(fmt::Tip {
            height: blocks as i64,
            time: i64::from(support::TIP_TIME),
        }),
    );
    assert_eq!(d.refuge, "Family vault");
    assert_eq!(d.heading, "Family vault, Epoch I");
    assert_eq!(
        d.text,
        format!("Deposits go to Epoch I, which opens to your heirs at {about}.")
    );
    assert!(d.text.starts_with(
        "Deposits go to Epoch I, which opens to your heirs at block 1,260,000, about "
    ));
    assert_eq!(
        d.hover,
        format!(
            "Deposits go to Epoch I, which opens to your heirs at {}.",
            when_at(blocks, 1_260_000)
        ),
        "H1: the range on hover"
    );
    assert_eq!(
        d.label,
        format!(
            "Family vault, Epoch I, suggested: Deposits go to Epoch I, which opens to your heirs at {}.",
            when_at(blocks, 1_260_000)
        )
    );
    assert_eq!(d.wait, Some(false), "a date refuge: the calendar");
    let w = pick(WAIT_ONLY, FirstEpoch::Epoch(1), blocks);
    assert_eq!(
        w.text,
        format!(
            "Deposits go to Epoch I. Each deposit opens to your heirs {WAIT_52560} after it arrives."
        )
    );
    assert_eq!(w.hover, "", "no date, no hover");
    assert_eq!(w.wait, Some(true), "a wait refuge: the stopwatch");
    let g = disabled_picker_row(FirstEpoch::None);
    assert_eq!(
        (g.text.as_str(), g.hover.as_str(), g.wait),
        (g.label.as_str(), "", None)
    );
}

/// SP-2 Label parts: a part is read by what it contains (never split at ` and `), the calendar
/// date comes from a date part and a floor is never one.
#[test]
fn scp_label_parts_split_date() {
    let blocks = 1_000_000;
    // A wait wallet with the calendar date 2033-05-18: picker T-RC-08, wait card T-WS-07 then T-WS-24.
    let row = pick(WAIT_CAL, FirstEpoch::Epoch(0), blocks);
    assert_eq!(
        row.label,
        format!(
            "Family vault, Origin, suggested: Deposits go to Origin. Each deposit opens to your heirs {WAIT_52560} after it arrives, or on 2033-05-18 if that comes first."
        ),
        "T-RC-08"
    );
    let w = Wal::new(WAIT_CAL).coins(&[(50_000, 5)]);
    assert_eq!(
        w.screen().card,
        vec![
            format!(
                "The oldest coins here open to your heirs at {}.",
                w.when(999_996 + 52_560)
            ),
            "Origin itself opens to your heirs on 2033-05-18, if that comes first.".to_owned()
        ],
        "T-WS-07 then T-WS-24"
    );
    // The date is the third part's; the second part (a floored wait) holds a floor, never a date,
    // and the first part has no `from` lock, so the label has no floor.
    let r = read_label(&label(
        "@0, @1 each UTXO's confirmation + 52,560 blocks; 1 of @0, @1 each UTXO's confirmation + 52,560 blocks and from 2033-05-18; @0, @1 from 2033-05-18",
    ))
    .expect("the label reads");
    assert_eq!(r.calendar_date.as_deref(), Some("2033-05-18"));
    assert_eq!(
        r.floor,
        Floor::None,
        "no floor: the first part has no from lock"
    );
}

/// SP-2 A coin's opening (Brian 2026-11-19): the oldest counted output opens first; the picker's
/// T-RC-12 is a deposit in the next block. Fixture decision: the wallet's coins confirmed at
/// 1,200,000 and 1,240,000 at tip 1,250,000 (confirmations 50,001 and 10,001).
#[test]
fn scp_coin_opening_oldest() {
    let w = Wal::new(WAIT_FROM_H)
        .at(1_250_000)
        .coins(&[(50_000, 50_001), (70_000, 10_001)]);
    let s = w.screen();
    assert_eq!(
        s.card,
        vec![format!(
            "The oldest coins here open to your heirs at {}.",
            w.when(1_252_560)
        )],
        "T-WS-07 names block 1,252,560 (the oldest coin's wait first)"
    );
    assert_eq!(
        s.rows,
        vec![
            format!(
                "{} · opens to your heirs at {}",
                sbtc(70_000),
                w.when(1_260_000)
            ),
            format!(
                "{} · opens to your heirs at {}",
                sbtc(50_000),
                w.when(1_252_560)
            ),
        ],
        "coin rows 1,260,000 (newest first) and 1,252,560"
    );
    let row = pick(WAIT_FROM_H, FirstEpoch::Epoch(0), 1_250_000);
    assert_eq!(
        row.label,
        format!(
            "Family vault, Origin, suggested: Deposits go to Origin. A deposit confirmed in the next block opens to your heirs at {}.",
            w.when(1_260_000)
        ),
        "T-RC-12 at block 1,260,000 (a deposit in the next block, 1,250,001 + 52,560, is later)"
    );
    // Refresh: the oldest coin now confirmed at 1,250,010, read at tip 1,250,020.
    let w = Wal::new(WAIT_FROM_H).at(1_250_020).coins(&[(120_000, 11)]);
    assert_eq!(
        w.screen().card,
        vec![format!(
            "The oldest coins here open to your heirs at {}.",
            w.when(1_260_000)
        )],
        "T-WS-07 names block 1,260,000 at the next read"
    );
}

// ---- C2: Receive here and the hand-out -------------------------------------------------

use refugium_node::core::Method;
use refugium_view::balance::ReceiveState;
use refugium_view::restore::{RestoreModel as Restore, Step6State};

/// A constructed setup of the restore set's set id with these descriptors, checked and watched
/// (an import), Balance showing amounts of none.
fn watching_descs(
    descs: Vec<mr_codec::api::WatchDescriptor>,
) -> (
    BalanceModel,
    Restore,
    Node,
    refugium_node::fake::ScriptedCore,
) {
    watching_descs_in(restore_set(), descs)
}

/// [`watching_descs`] on the restore set `m`.
fn watching_descs_in(
    mut m: Restore,
    descs: Vec<mr_codec::api::WatchDescriptor>,
) -> (
    BalanceModel,
    Restore,
    Node,
    refugium_node::fake::ScriptedCore,
) {
    let (mut node, sc) = connected();
    let n = descs.len();
    let api = SetApi {
        set_id: SET_ID.to_owned(),
        last_line: "verify: passed".to_owned(),
        descriptors: descs,
    };
    check_other(&mut m, &mut node, &sc, &api);
    listed(&sc);
    items_4_5(&sc, &[]);
    import_all(&sc, n);
    watch(&mut m, &mut node, &sc);
    sc.clear();
    assert_eq!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    let mut b = BalanceModel::new();
    script_empty_read(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    sc.clear();
    assert!(b.balance(&m, &node, Duration::ZERO).sums.is_some());
    (b, m, node, sc)
}

/// The receive and change descriptors of wallet (k, e) of the constructed card.
fn wallet_descs(k: usize, e: u64) -> Vec<mr_codec::api::WatchDescriptor> {
    let label = format!(
        "member ({e}, 0) [card 7cd98b1f]: chain 0, change chain 1; shape {k} (id 4452bccb)"
    );
    let mut recv = wd(&label, false);
    recv.descriptor = format!("addr(tb1qw{k}e{e})#aaaaaaaa");
    let mut change = wd("", true);
    change.descriptor = format!("addr(tb1qw{k}e{e}c)#aaaaaaab");
    vec![recv, change]
}

fn receive_view(b: &BalanceModel, m: &Restore, node: &Node) -> refugium_view::balance::ReceiveView {
    b.receive(m, node, Duration::ZERO)
}

/// SP-9: a press of T-RH-02 sends `epoch` d(k), `slot` 0, `shape` k (`None` for 0), `change` false,
/// `guards.min_lead` 180 and `guards.accept_deadline` false. Two refuges: wallet (0, 2) with
/// d = 2 (the TRACE leg) and wallet (1, 3) with d(1) = 3.
#[test]
fn scp_receive_hands_out_deposit_epoch() {
    let mut descs = wallet_descs(0, 2);
    descs.extend(wallet_descs(1, 3));
    let (mut b, m, mut node, sc) = watching_descs(descs);
    for (wallet, shape) in [((0usize, 2u64), None), ((1, 3), Some(1usize))] {
        sc.clear();
        script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
        let rec = Recording::deposit_epochs(&[2, 3]);
        receive_read_wallet(
            &mut b,
            &m,
            &mut node,
            &sc,
            &rec,
            wallet,
            refugium_view::balance::ReceiveStart::ShowNext,
        )
        .unwrap();
        let v = rec.0.lock().unwrap();
        assert_eq!(v.len(), 1, "one api::address request for {wallet:?}");
        let r = &v[0];
        assert_eq!(
            (r.epoch, r.slot, r.shape, r.change, r.index),
            (wallet.1, 0, shape, false, 0),
            "the request of wallet {wallet:?}"
        );
        assert_eq!(
            (r.min_lead, r.accept_deadline),
            (180, false),
            "guards of {wallet:?}"
        );
    }
}

/// SP-9: No unused address (T-RH-04), Addresses disagree (T-RH-05) and No member (T-RH-06) each
/// name the wallet `<W>` ("<R>, <E>").
#[test]
fn scpp_receive_state_texts() {
    let (mut b, m, mut node, sc) = watching_descs(wallet_descs(0, 0));
    let w = |e: u64| {
        let rows = b.balance(&m, &node, Duration::ZERO).sums.unwrap();
        let row = rows
            .rows
            .iter()
            .chain(&rows.empty_rows)
            .find(|r| r.key == Some((0, 0)))
            .expect("the row of wallet (0, 0)")
            .clone();
        format!("{}, {}", row.refuge, fmt::epoch_title(e))
    };
    let (w0, w5) = (w(0), w(5));
    assert!(!w0.starts_with(", "), "a refuge name: {w0}");
    use refugium_view::balance::ReceiveStart::ShowNext;
    // T-RH-06: no receive descriptor for wallet (0, 5): no Core call, no api::address call.
    let rec = Recording::default();
    receive_read_wallet(&mut b, &m, &mut node, &sc, &rec, (0, 5), ShowNext).unwrap();
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NoMember00);
    assert_eq!(
        r.lines,
        [format!(
            "mr listed no receive descriptor for {w5}. This version cannot hand out an address for it."
        )]
    );
    assert_eq!(rec.count(), 0);
    // T-RH-04: every address 0 to 999 has received a payment.
    let addresses: Vec<String> = (0..1000).map(|i| format!("tb1qused{i:04}")).collect();
    script_receive(&sc, TIP_HEIGHT, &addresses, &["0.00010000"; 1000]);
    receive_read_wallet(&mut b, &m, &mut node, &sc, &rec, (0, 0), ShowNext).unwrap();
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NoUnusedAddress);
    assert_eq!(
        r.lines,
        [format!(
            "Every address 0 to 999 of {w0} has received a payment. This version cannot hand out another."
        )]
    );
    // T-RH-05: mr and Core derived different addresses.
    sc.clear();
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    let other = Constructed::address("tb1qnotcore");
    receive_read_wallet(&mut b, &m, &mut node, &sc, &other, (0, 0), ShowNext).unwrap();
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::AddressesDisagree);
    assert_eq!(
        r.lines,
        [format!(
            "Refugium Wallet (mr) and Bitcoin Core derived different addresses for {w0}, address 0. Do not deposit to either. This is a bug in Refugium Wallet."
        )]
    );
}

/// SP-7: with an address shown, one Recheck balance press runs the Balance read then, when it
/// ends with amounts, the Receive read for the same wallet; the button stays dimmed until the
/// second ends. A Balance read that ends without amounts runs no Receive read.
#[test]
fn scpp_recheck_reruns_receive() {
    use refugium_view::balance::ReceiveStart::Recheck;
    let (mut b, m, mut node, sc, address) = address_ready();
    assert_eq!(b.chain_wallet(&m, &node), Some((0, 0)), "an address shows");
    let wallet = b.chain_wallet(&m, &node);
    b.set_chain(wallet);
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(
        b.chain_follow_up(&m, &node),
        Some((0, 0)),
        "the Balance read ended with amounts: the Receive read follows"
    );
    script_receive_at(&sc, 0);
    let call = b
        .begin_receive_wallet(&m, &mut node, 0, 0, Recheck)
        .unwrap();
    let gate = b.refresh_gate(&m, &node);
    assert_eq!(
        (gate.enabled, gate.reason.as_deref()),
        (false, Some(JobKind::BalanceRead.line())),
        "dimmed with no other text while the second job runs"
    );
    let mut core = sc.clone();
    let done = big(|| refugium_view::balance::run_receive(call, &mut core, &CLOCK, &REAL));
    b.finish_receive(&m, &mut node, done);
    assert!(
        b.refresh_gate(&m, &node).enabled,
        "on again when the second ends"
    );
    assert_eq!(b.chain_follow_up(&m, &node), None, "the chain is spent");
    let r = receive_view(&b, &m, &node);
    assert_eq!(
        r.address,
        Some(addr(0, 0)),
        "the same index until a payment"
    );
    assert_ne!(r.address, None);
    let _ = address;
    // A Balance read that ends without amounts: no Receive read.
    b.set_chain(Some((0, 0)));
    script_read_scanning(&sc, "0.4");
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(
        b.chain_follow_up(&m, &node),
        None,
        "no amounts, no Receive read"
    );
    assert!(b.refresh_gate(&m, &node).enabled);
}

/// rw143-s1-m1: the Balance read itself can already rule out Receive, even with amounts.
#[test]
fn scpp_recheck_drops_receive_when_balance_rules_it_out() {
    for d in [
        FirstEpoch::Epoch(1),
        FirstEpoch::None,
        FirstEpoch::Refused("mr: no".into()),
    ] {
        let (mut b, m, mut node, sc, _) = address_ready();
        let wallet = b.chain_wallet(&m, &node);
        assert_eq!(wallet, Some((0, 0)));
        b.set_chain(wallet);
        script_read_a(&sc);
        let api = Constructed::none().first(d);
        b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &api)
            .unwrap();
        assert!(view(&b, &m, &node).sums.is_some());
        assert!(!b.wallet_actions(&m, &node, 0, 0, "Origin").controls[0].enabled);
        assert_eq!(b.chain_follow_up(&m, &node), None);
        assert!(b.refresh_gate(&m, &node).enabled);

        // Even if Origin becomes eligible again, a fresh Receive press is required.
        script_read_a(&sc);
        read(&mut b, &m, &mut node, &sc).unwrap();
        assert!(b.wallet_actions(&m, &node, 0, 0, "Origin").controls[0].enabled);
        assert_eq!(b.chain_follow_up(&m, &node), None);
        assert!(receive_view(&b, &m, &node).address.is_none());
    }
}

/// FOLLOWUP `receive-refusal-printed-command-fails`, the race through Recheck balance: an address
/// shows for (0, 0); the press's Balance read ends with amounts and chains the Receive read, whose
/// own tip has passed epoch 0's deadline (mr's first receivable epoch is 1 there). The chained read
/// asks no hand-out and shows T-WS-16, not mr's refusal; the address goes and the chain is spent.
#[test]
fn scpp_recheck_receive_epoch_moved() {
    use refugium_view::balance::ReceiveStart::Recheck;
    let (mut b, m, mut node, sc, _) = address_ready();
    let wallet = b.chain_wallet(&m, &node);
    assert_eq!(wallet, Some((0, 0)), "an address shows");
    b.set_chain(wallet);
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    assert_eq!(b.chain_follow_up(&m, &node), Some((0, 0)));
    let n = sc.events().len();
    script_receive_at(&sc, 0);
    let api = AskingFirst::over(
        Constructed::failing(1, "a refusal whose `--lead L` fails as printed")
            .first(FirstEpoch::Epoch(1)),
    );
    let call = b
        .begin_receive_wallet(&m, &mut node, 0, 0, Recheck)
        .unwrap();
    let mut core = sc.clone();
    let done = big(|| refugium_view::balance::run_receive(call, &mut core, &CLOCK, &api));
    b.finish_receive(&m, &mut node, done);
    assert_eq!(*api.inner.calls.lock().unwrap(), 0, "no api::address call");
    assert_eq!(
        methods_from(&sc, n),
        [Method::GetBlockchainInfo],
        "the tip only"
    );
    let asked = api.asked.lock().unwrap().clone();
    assert_eq!(
        asked.len(),
        2,
        "d moved: o asked at the same tip (Brian 2026-11-28)"
    );
    assert_eq!(
        (asked[0].1, asked[0].5, asked[0].6),
        (None, 180, mr_codec::api::Network::Signet),
        "refuge 0 at min_lead 180 on signet"
    );
    assert_eq!(
        (asked[1].1, asked[1].2, asked[1].3, asked[1].5),
        (None, asked[0].2, asked[0].3, 0),
        "o at the d request's tip"
    );
    let held = b.epoch_values(&m, &node).unwrap();
    assert_eq!(
        (held.d.clone(), held.blocks),
        (vec![FirstEpoch::Epoch(1)], u64::from(asked[0].2)),
        "the Receive read's d and tip are held"
    );
    assert_eq!(b.chain_follow_up(&m, &node), None, "the chain is spent");
    let refuge = m.kept(&node).unwrap().refuges[0].clone();
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NotDepositEpoch);
    assert_eq!(
        r.lines,
        [refugium_view::wallet::texts::not_deposit_epoch(
            &refuge, "Epoch I"
        )]
    );
    assert_eq!((r.address, r.shown), (None, None), "the address goes");
    assert_eq!(r.wallet, Some((0, 0)));
    let a = b.wallet_actions(&m, &node, 0, 0, &refuge);
    let rc = a.controls.iter().find(|c| c.label == "Receive").unwrap();
    assert!(!rc.enabled, "the card agrees with the panel at once");
    assert_eq!(rc.line, r.lines[0]);
    assert_eq!(rc.open_epoch.as_ref().map(|o| o.1), Some(1), "T-WS-17");
    assert!(b.refresh_gate(&m, &node).enabled);
}

/// The tip went backwards (a reorg, or a node behind the first) since d(0) = 1: at the read's tip
/// mr's first receivable epoch is 0, below the wallet's e = 1. The address is withheld, as the
/// wallet screen turns Receive off for e != d (SP-9), with T-WS-16 naming epoch 0.
#[test]
fn scpp_receive_tip_back_withholds() {
    let (mut b, m, mut node, sc) = watching_descs(wallet_descs(0, 1));
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    let api = Constructed::address(&addr(0, 0)).first(FirstEpoch::Epoch(0));
    receive_read_wallet(
        &mut b,
        &m,
        &mut node,
        &sc,
        &api,
        (0, 1),
        refugium_view::balance::ReceiveStart::ShowNext,
    )
    .unwrap();
    assert_eq!(*api.calls.lock().unwrap(), 0, "no api::address call");
    let refuge = m.kept(&node).unwrap().refuges[0].clone();
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NotDepositEpoch);
    assert_eq!(
        r.lines,
        [refugium_view::wallet::texts::not_deposit_epoch(
            &refuge, "Origin"
        )]
    );
    assert_eq!((r.address, r.wallet), (None, Some((0, 1))));
}

/// Refuge k = 1: the read asks `first_receivable_epoch` with `shape` Some(1) at `min_lead` 180 on
/// signet; an epoch moved to 4 shows T-WS-16 with refuge 1's name.
#[test]
fn scpp_receive_refuge_1_epoch_moved() {
    let mut descs = wallet_descs(0, 0);
    descs.extend(wallet_descs(1, 3));
    // A card with two refuges, so that refuge 1 has its own name.
    let (mut b, m, mut node, sc) = watching_descs_in(restore_set_in(send_support::TWO_CARD), descs);
    script_receive(&sc, TIP_HEIGHT, &[addr(0, 0)], &["0.00000000"]);
    let api = AskingFirst::over(Constructed::address(&addr(0, 0)).first(FirstEpoch::Epoch(4)));
    receive_read_wallet(
        &mut b,
        &m,
        &mut node,
        &sc,
        &api,
        (1, 3),
        refugium_view::balance::ReceiveStart::ShowNext,
    )
    .unwrap();
    assert_eq!(*api.inner.calls.lock().unwrap(), 0, "no api::address call");
    let asked = api.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 2, "d moved: o asked too (Brian 2026-11-28)");
    assert_eq!(
        (asked[0].1, asked[0].5, asked[0].6),
        (Some(1), 180, mr_codec::api::Network::Signet),
        "shape 1 at min_lead 180 on signet"
    );
    assert_eq!(
        (asked[1].1, asked[1].2, asked[1].5),
        (Some(1), asked[0].2, 0),
        "o of shape 1 at the same tip"
    );
    // Refuge 1's values are replaced; refuge 0's stay the Recheck balance read's.
    let held = b.epoch_values(&m, &node).unwrap();
    assert_eq!(
        (held.d.clone(), held.o.clone()),
        (
            vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(4)],
            vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(4)]
        )
    );
    let refuges = m.kept(&node).unwrap().refuges;
    let refuge = refuges[1].clone();
    assert!(!refuge.is_empty() && refuge != refuges[0], "{refuges:?}");
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.state, ReceiveState::NotDepositEpoch);
    assert_eq!(
        r.lines,
        [refugium_view::wallet::texts::not_deposit_epoch(
            &refuge, "Epoch IV"
        )]
    );
    assert_eq!((r.address, r.wallet), (None, Some((1, 3))));
}

/// SP-9: the address stays across a Balance read that does not re-run Receive and goes when the
/// holder leaves the screen.
#[test]
fn scpp_receive_address_stays() {
    let (mut b, m, mut node, sc, address) = address_ready();
    script_read_a(&sc);
    read(&mut b, &m, &mut node, &sc).unwrap();
    let r = receive_view(&b, &m, &node);
    assert_eq!(r.address.as_deref(), Some(address.as_str()), "stays");
    assert_eq!(r.wallet, Some((0, 0)));
    b.forget_receive();
    let r = receive_view(&b, &m, &node);
    assert_eq!((r.address, r.state), (None, ReceiveState::Waiting), "gone");
}

/// SP-7, row R14: a Syncing reply to a Receive read names the button that started it: T-RH-02's
/// "Receive", or "Recheck balance" for a Recheck-started read.
#[test]
fn scpp_r14_receive_buttons() {
    use refugium_view::balance::ReceiveStart::{Recheck, ShowNext};
    for (start, button) in [(ShowNext, "Receive"), (Recheck, "Recheck balance")] {
        let (mut b, m, mut node, sc) = amounts_a();
        sc.reply(
            Method::GetBlockchainInfo,
            chain_info("signet", 10, 20, NOW, TIP_TIME),
        );
        receive_read_wallet(&mut b, &m, &mut node, &sc, &REAL, (0, 0), start).unwrap();
        let r = receive_view(&b, &m, &node);
        assert_eq!(
            r.lines,
            [format!(
                "Your node is still syncing (block 10 of 20). Press {button} when it has caught up."
            )],
            "{start:?}"
        );
    }
}

// ---- Phase D: Send in the new shell --------------------------------------------------------

mod send_support;

/// SP-10 / T-SD: the texts the Send screen carries (erratum E7).
#[test]
fn scp_texts_q18() {
    use refugium_view::send::{
        COINS_GONE_TEXT, EVERYTHING_LABEL, FROM_NOTE, LEAD_TEXT, SAME_COINS_TEXT,
    };
    assert_eq!(
        SAME_COINS_TEXT,
        "A PSBT you build before this one confirms spends the same coins: only one of them can confirm."
    );
    assert_eq!(
        COINS_GONE_TEXT,
        "Balance's latest read no longer shows every coin this PSBT spends as confirmed. If this PSBT was signed and sent, that payment spent them: do not build it again. Otherwise this PSBT, and any copy saved, is refused by Bitcoin Core; build a new one."
    );
    assert!(!SAME_COINS_TEXT.contains("may") && !COINS_GONE_TEXT.contains("may"));
    assert_eq!(EVERYTHING_LABEL, "Send everything from this wallet");
    assert_eq!(
        LEAD_TEXT,
        "Refugium builds the transaction and saves it as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version."
    );
    assert_eq!(
        FROM_NOTE,
        "Send spends only from this wallet. To send from another one, open it from the dashboard."
    );
}

/// SP-10: From is a fixed card (T-SD-03, the plain line, "Show details" holding the label,
/// T-SD-04); a hidden variant member holding counted coins adds one T-SD-05 line, one with none
/// adds none.
#[test]
fn scpp_send_from_card() {
    // Member (0, 0) holds 0.0015 (receive) and 0.0005 (change chain); variant member (0, 1) holds
    // 0.003: the stays line names it.
    let (mut s, b, m, node, _sc) = send_support::amounts_send();
    s.open_wallet(&b, &m, &node, 0, 0);
    let v = send_support::view(&s, &b, &m, &node);
    let card = v.from_card.expect("the From card");
    let refuge = "Owner and heir or emergency key";
    assert_eq!(
        card.line,
        format!("{refuge}, Origin, Main wallet: 0.00200000 sBTC")
    );
    assert_eq!(card.note, refugium_view::send::FROM_NOTE);
    assert_eq!(card.label, balance_support::label(0));
    assert!(card.plain.is_some(), "the plain line");
    assert_eq!(
        card.stays,
        ["Variant 1's 0.00300000 sBTC in this epoch stays where it is."]
    );
    assert_eq!(v.chosen, Some(0), "the wallet's member is From");

    // No coins on the variant: no stays line.
    let (mut s, b, m, node, _sc) = send_support::watching_set(
        descriptors(),
        &[send_support::out(1, 0, "0.00150000", 3, &[&d(0)])],
    );
    s.open_wallet(&b, &m, &node, 0, 0);
    let card = send_support::view(&s, &b, &m, &node)
        .from_card
        .expect("the From card");
    assert_eq!(
        card.line,
        format!("{refuge}, Origin, Main wallet: 0.00150000 sBTC")
    );
    assert!(card.stays.is_empty(), "{:?}", card.stays);
}

// ---- D2: the change goes to the deposit epoch ----------------------------------------------

use refugium_node::fake::{Event, ScriptedCore};
use refugium_view::send::SendModel;
use serde_json::json;

type SendFixture = (SendModel, BalanceModel, Restore, Node, ScriptedCore);

/// The receive and change descriptors of wallet (k, e), as a Send From member lists them
/// (`wsh(`, an "any time" part, the shape part).
fn send_descs(k: usize, e: u64) -> Vec<mr_codec::api::WatchDescriptor> {
    send_descs_paths(k, e, "@0 any time")
}

/// [`send_descs`] with the label's spending paths given (the `; `-joined parts between the head
/// and the shape part).
fn send_descs_paths(k: usize, e: u64, paths: &str) -> Vec<mr_codec::api::WatchDescriptor> {
    let label = format!(
        "member ({e}, 0) [card 0011aabb]: chain 0, change chain 1; {paths}; shape {k} (id 0102030{k})"
    );
    vec![
        send_support::wd(&label, &format!("wsh(k{k}e{e})#aaaaaaaa"), false),
        send_support::wd("", &format!("wsh(k{k}e{e}c)#aaaaaaab"), true),
    ]
}

/// A restore set holding these wallets, with 0.0015 sBTC confirmed on wallet `coins`.
fn send_wallets(wallets: &[(usize, u64)], coins: (usize, u64)) -> SendFixture {
    let descs = wallets
        .iter()
        .flat_map(|&(k, e)| send_descs(k, e))
        .collect();
    let parent = format!("wsh(k{}e{})#aaaaaaaa", coins.0, coins.1);
    let out = send_support::out(1, 0, "0.00150000", 3, &[&parent]);
    send_support::watching_set(descs, &[out])
}

const CHANGE: &str = "tb1q3gw54sa3f2e4fhluq28vtufql9aak0fl6plun3cp3x4p3ftavjqqaqmt8d";

/// Core's replies of a Build from `coins`' wallet; `change` adds the change address's calls
/// (the first change address unused) and the change output.
fn script_d2(sc: &ScriptedCore, coins: (usize, u64), change: bool) {
    script_d2_head(sc);
    script_d2_rest(sc, coins, change);
}

/// Core's replies up to `getaddressinfo`.
fn script_d2_head(sc: &ScriptedCore) {
    send_support::script_tip(sc);
    send_support::script_validate(sc, send_support::PAY, true);
    send_support::script_addressinfo(sc, send_support::PAY, false);
}

/// Core's replies after `getaddressinfo`.
fn script_d2_rest(sc: &ScriptedCore, coins: (usize, u64), change: bool) {
    if change {
        sc.reply(Method::DeriveAddresses, json!([CHANGE]));
        sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    }
    let parent = format!("wsh(k{}e{})#aaaaaaaa", coins.0, coins.1);
    send_support::script_unspent(sc, &[send_support::out(1, 0, "0.00150000", 3, &[&parent])]);
    if change {
        send_support::script_built(
            sc,
            "0.00000141",
            1,
            &[(send_support::PAY, "0.00100000"), (CHANGE, "0.00049859")],
            &["0.00150000"],
            "0.00000141",
        );
    } else {
        send_support::script_built(
            sc,
            "0.00000141",
            -1,
            &[(send_support::PAY, "0.00149859")],
            &["0.00150000"],
            "0.00000141",
        );
    }
}

/// Build from wallet `from` of `wallets`, d answered by `d` per shape (at `min_lead` 180),
/// `address` the answer of the change `api::address`.
fn d2_build(
    wallets: &[(usize, u64)],
    from: (usize, u64),
    d: impl Fn(Option<usize>) -> FirstEpoch + Send + Sync + 'static,
    everything: bool,
    address: Option<Result<String, String>>,
) -> (FakeEpochs, SendFixture) {
    let (mut s, b, m, mut node, sc) = send_wallets(wallets, from);
    s.open_wallet(&b, &m, &node, from.0, from.1);
    assert!(!s.edit_pay_to(send_support::PAY));
    if everything {
        s.set_everything(true);
    } else {
        assert!(!s.edit_amount("0.001"));
    }
    assert!(!s.edit_fee("1.5"));
    assert!(s.build_gate(&b, &m, &node).enabled);
    script_d2(&sc, from, !everything);
    let mut fake = FakeEpochs::new(move |shape, lead| {
        if lead == 180 {
            d(shape)
        } else {
            FirstEpoch::None
        }
    });
    fake.core = Some(sc.clone());
    fake.address = address;
    send_support::build(&mut s, &b, &m, &mut node, &sc, &fake).unwrap();
    (fake, (s, b, m, node, sc))
}

/// SP-10 Change: the request has `epoch` c = max(e, d(k)), `change` true, `shape` k (`None` for
/// 0), `guards.min_lead` 180, `guards.accept_deadline` false; the change descriptor is wallet
/// (k, c)'s; d is read after Build's tip call and before the change step.
#[test]
fn scp_send_change_in_deposit_epoch() {
    // (wallets, from, d(0), d(1), the change request's epoch and shape)
    let legs: [Leg; 5] = [
        (&[(0, 0), (0, 2)], (0, 0), 2, 9, (2, None)),
        (&[(0, 1), (0, 2)], (0, 1), 2, 9, (2, None)),
        (&[(0, 4)], (0, 4), 2, 9, (4, None)),
        (&[(0, 2)], (0, 2), 2, 9, (2, None)),
        // the refuge 1 leg of the plan: two refuges, d(1) = 3, Build from wallet (1, 1)
        (&[(0, 0), (1, 1), (1, 3)], (1, 1), 2, 3, (3, Some(1))),
    ];
    for (wallets, from, d0, d1, (epoch, shape)) in legs {
        let (fake, (s, b, m, node, sc)) = d2_build(
            wallets,
            from,
            move |shape| FirstEpoch::Epoch(if shape == Some(1) { d1 } else { d0 }),
            false,
            Some(Ok(CHANGE.to_owned())),
        );
        assert_eq!(
            fake.sent(),
            [(epoch, shape, true, 180, false)],
            "the change request of Build from {from:?}"
        );
        let asked = fake.requests();
        assert_eq!(asked.len(), 1, "one epoch call: {asked:?}");
        assert_eq!((asked[0].0, asked[0].1), (shape, 180), "d of refuge k");
        let events = sc.events();
        let derive = events
            .iter()
            .position(|e| {
                matches!(
                    e,
                    Event::Call {
                        method: Method::DeriveAddresses,
                        ..
                    }
                )
            })
            .unwrap();
        let tip_call = events
            .iter()
            .rposition(|e| {
                matches!(
                    e,
                    Event::Call {
                        method: Method::GetBlockchainInfo,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(
            tip_call < asked[0].4 && asked[0].4 <= derive,
            "d is read after the tip call and before the change step"
        );
        let Event::Call { params, .. } = &events[derive] else {
            unreachable!()
        };
        assert_eq!(
            params[0],
            json!(format!("wsh(k{}e{}c)#aaaaaaab", from.0, epoch)),
            "the change descriptor of wallet ({}, {epoch})",
            from.0
        );
        assert!(
            send_support::view(&s, &b, &m, &node).review.is_some(),
            "built from {from:?}"
        );
    }
}

/// SP-2, SP-10: d refused stops a Build that needs change before any hand-out, with mr's line;
/// with the everything choice on, Build needs no d and builds.
#[test]
fn scp_send_change_d_refused() {
    let line = "mr: the tip's lead overflows".to_owned();
    let l = line.clone();
    let (fake, (s, b, m, node, sc)) = d2_build(
        &[(0, 0)],
        (0, 0),
        move |_| FirstEpoch::Refused(l.clone()),
        false,
        Some(Ok(CHANGE.to_owned())),
    );
    assert!(fake.sent().is_empty(), "no AddressRequest");
    let v = send_support::view(&s, &b, &m, &node);
    assert_eq!(v.result, std::slice::from_ref(&line));
    assert!(v.review.is_none());
    let calls = sc.calls();
    let tip = calls.iter().rposition(|c| *c == Method::GetBlockchainInfo);
    let after = &calls[tip.expect("Build's tip call")..];
    assert_eq!(
        after,
        [
            Method::GetBlockchainInfo,
            Method::ValidateAddress,
            Method::GetAddressInfo
        ],
        "stopped before any hand-out"
    );

    let l = line.clone();
    let (fake, (s, b, m, node, _)) = d2_build(
        &[(0, 0)],
        (0, 0),
        move |_| FirstEpoch::Refused(l.clone()),
        true,
        None,
    );
    assert!(fake.sent().is_empty() && fake.requests().is_empty());
    assert!(send_support::view(&s, &b, &m, &node).review.is_some());
}

/// SP-10: with the everything choice on, Build sends no epoch call and no change request and
/// builds with no change.
#[test]
fn scpp_send_change_everything_no_change() {
    let (fake, (s, b, m, node, sc)) = d2_build(
        &[(0, 0), (0, 2)],
        (0, 0),
        |_| FirstEpoch::Epoch(2),
        true,
        Some(Ok(CHANGE.to_owned())),
    );
    assert!(fake.requests().is_empty(), "no epoch call");
    assert!(fake.sent().is_empty(), "no change request");
    let calls = sc.calls();
    assert!(!calls.contains(&Method::DeriveAddresses), "{calls:?}");
    let v = send_support::view(&s, &b, &m, &node);
    let review = v.review.expect("built");
    assert_eq!(review.outputs.len(), 1);
    assert!(!review.outputs[0].change);
}

/// SP-10: a refusal of the epoch-2 change request stops Build with mr's refusal and sends no
/// second request (no retry at epoch e).
#[test]
fn scp_send_change_refusal_is_not_fallback() {
    let (fake, (s, b, m, node, _)) = d2_build(
        &[(0, 0), (0, 2)],
        (0, 0),
        |_| FirstEpoch::Epoch(2),
        false,
        Some(Err(
            "mr: epoch 2 is beyond the heir's default scan".to_owned()
        )),
    );
    assert_eq!(
        fake.sent(),
        [(2, None, true, 180, false)],
        "one request, epoch 2"
    );
    let v = send_support::view(&s, &b, &m, &node);
    assert!(v.review.is_none());
    assert!(v.shown.is_some(), "mr's refusal panel");
}

/// SP-10: the change mark stays the built text; the states name wallet (k, c).
#[test]
fn scpp_send_change_mark_stays() {
    // the mark
    let (_, (s, b, m, node, _)) = d2_build(
        &[(0, 0), (0, 2)],
        (0, 0),
        |_| FirstEpoch::Epoch(2),
        false,
        Some(Ok(CHANGE.to_owned())),
    );
    let v = send_support::view(&s, &b, &m, &node);
    let review = v.review.expect("built");
    assert!(
        review.lines.iter().any(|l| l
            == &format!(
                "{CHANGE}: 0.00049859 sBTC (Change, Owner and heir or emergency key, Epoch II)"
            )),
        "{:?}",
        review.lines
    );
    // The wallet's name: the From card's, with c's epoch title.
    let card = v.from_card.expect("the From card");
    let tail = format!(", {}, Main wallet: 0.00150000 sBTC", fmt::epoch_title(0));
    let refuge = card
        .line
        .strip_suffix(&tail)
        .expect("the card line")
        .to_owned();
    let w = |c: u64| format!("{refuge}, {}", fmt::epoch_title(c));

    // T-RH-06: no member (0, 2) in the export.
    let (_, (s, b, m, node, _)) = d2_build(
        &[(0, 0)],
        (0, 0),
        |_| FirstEpoch::Epoch(2),
        false,
        Some(Ok(CHANGE.to_owned())),
    );
    assert_eq!(
        send_support::view(&s, &b, &m, &node).result,
        [format!(
            "mr listed no receive descriptor for {}. This version cannot hand out an address for it.",
            w(2)
        )]
    );
    // T-RH-05: mr and Core disagree.
    let (_, (s, b, m, node, _)) = d2_build(
        &[(0, 0), (0, 2)],
        (0, 0),
        |_| FirstEpoch::Epoch(2),
        false,
        Some(Ok("tb1qnotcore".to_owned())),
    );
    assert_eq!(
        send_support::view(&s, &b, &m, &node).result,
        [format!(
            "Refugium Wallet (mr) and Bitcoin Core derived different addresses for {}, address 0. Do not deposit to either. This is a bug in Refugium Wallet.",
            w(2)
        )]
    );
}

// ---- D3: the change fallback ---------------------------------------------------------------

use refugium_view::dashboard::format::Tip as FmtTip;
use refugium_view::send::fallback::{Ack, FallbackKind, fallback_text};

const SENTENCE: &str = "I know my heir can spend this immediately";
const FB_T_SD_10: &str = "Every epoch of Refuge has opened to your heirs or opens within 180 days, so mr names none of them for deposits.";

fn fb_label(paths: &str) -> String {
    format!(
        "member (0, 0) [card 0011aabb]: chain 0, change chain 1; {paths}; shape 0 (id 01020304)"
    )
}

/// The block's heading and body for a wallet of refuge "Refuge", epoch `e`.
fn fb(paths: &str, e: u64, kind: FallbackKind) -> refugium_view::send::fallback::FallbackText {
    fallback_text(
        "Refuge",
        e,
        &fb_label(paths),
        kind,
        u64::from(support::TIP_HEIGHT),
        u64::from(support::TIP_TIME),
    )
}

fn at(h: i64) -> String {
    fmt::when(
        h,
        Dating::Live(FmtTip {
            height: i64::from(support::TIP_HEIGHT),
            time: i64::from(support::TIP_TIME),
        }),
    )
}

/// SP-10 (T-SD-16 to T-SD-21): the body text by case; each date text names `<DATE>` and no
/// height when the date is a calendar date.
#[test]
fn scpp_fallback_texts_calendar() {
    use FallbackKind::{InsideLead, Open};
    let e = |n: u64| fmt::epoch_title(n);
    let heading = |n: u64| {
        format!(
            "No epoch of Refuge takes deposits now, so the change goes back to {}",
            e(n)
        )
    };
    let cal = "@0 any time; @1 from 2033-05-18";
    let both = format!("@0 any time; @1 from height 1,260,000 {BAND}; @1 from 2033-05-18");
    let both_ahead = both.clone();
    let h = 1_260_000;
    let days = wallet::days_to_date(h, u64::from(support::TIP_HEIGHT)).unwrap();

    // T-SD-16: open, calendar date, at a median time after it (2034-01-01).
    let after = |paths: &str| {
        fallback_text(
            "Refuge",
            0,
            &fb_label(paths),
            Open,
            u64::from(support::TIP_HEIGHT),
            2_019_686_400,
        )
    };
    let t = after(cal);
    assert_eq!(t.heading, heading(0));
    assert_eq!(
        t.lines,
        [
            FB_T_SD_10.to_owned(),
            format!(
                "{} opened to your heirs on 2033-05-18: your heirs can spend this payment's change at once.",
                e(0)
            )
        ]
    );
    assert!(t.lines.iter().all(|l| !l.contains("block")), "no height");
    assert_eq!(t.ack, Ack::Sentence);
    // T-SD-17 and the calendar tick box T-AC-38.
    let t = fb(cal, 1, InsideLead);
    assert_eq!(
        t.lines[1],
        format!(
            "{} opens to your heirs on 2033-05-18: from that date your heirs can spend this payment's change.",
            e(1)
        )
    );
    assert_eq!(
        t.ack,
        Ack::Tick("I know my heir can spend this from 2033-05-18.".to_owned())
    );
    // T-SD-19 and T-AC-42: both dates, inside the lead.
    let t = fb(&both, 1, InsideLead);
    assert_eq!(
        t.lines[1],
        format!(
            "{} opens to your heirs at {} or on 2033-05-18, whichever comes first: from then your heirs can spend this payment's change.",
            e(1),
            at(h)
        )
    );
    assert_eq!(
        t.ack,
        Ack::Tick(
            "I know my heir can spend this from block 1,260,000 or 2033-05-18, whichever comes first."
                .to_owned()
        )
    );
    // T-SD-18: both dates, open, the height date reached (the tip is above it); with none
    // reached the calendar text T-SD-16.
    let past = format!("@0 any time; @1 from height 300,000 {BAND}; @1 from 2033-05-18");
    let t = fb(&past, 0, Open);
    assert_eq!(
        t.lines[1],
        format!(
            "{} opened to your heirs at block 300,000 or on 2033-05-18, whichever came first: your heirs can spend this payment's change at once.",
            e(0)
        )
    );
    let t = after(&both_ahead);
    assert_eq!(
        t.lines[1],
        format!(
            "{} opened to your heirs on 2033-05-18: your heirs can spend this payment's change at once.",
            e(0)
        )
    );
    // T-SD-20: a calendar floor, no sentence or tick.
    let floor = "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks";
    let t = fb(floor, 1, InsideLead);
    let wait = wallet::read_label(&fb_label(floor))
        .unwrap()
        .wait_words
        .unwrap();
    assert_eq!(
        t.lines[1],
        format!(
            "{} holds this payment's change: it opens to your heirs {wait} after it confirms or on 2033-05-18, whichever comes later.",
            e(1)
        )
    );
    assert_eq!(t.ack, Ack::Nothing);
    // T-SD-21: a height floor: a deposit confirmed in the next block opens at the floor's height.
    let hfloor = format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 {BAND}"
    );
    let t = fb(&hfloor, 1, InsideLead);
    assert_eq!(
        t.lines[1],
        format!(
            "{} holds this payment's change: confirmed in the next block, it opens to your heirs at {}.",
            e(1),
            at(h)
        )
    );
    assert_eq!(t.ack, Ack::Nothing);
    // T-SD-12 and T-AC-28 for a height date.
    let hd = format!("@0 any time; @1 from height 1,260,000 {BAND}");
    let t = fb(&hd, 1, InsideLead);
    assert_eq!(
        t.lines[1],
        format!(
            "{} opens to your heirs at {}, {days} from now: from block 1,260,000 your heirs can spend this payment's change.",
            e(1),
            at(h)
        )
    );
    assert_eq!(
        t.ack,
        Ack::Tick(format!(
            "I know my heir can spend this from block 1,260,000, {days} from now."
        ))
    );
    // T-SD-11 for a height date, open.
    let t = fb(
        &format!("@0 any time; @1 from height 300,000 {BAND}"),
        0,
        Open,
    );
    assert_eq!(
        t.lines[1],
        format!(
            "{} opened to your heirs at block 300,000: your heirs can spend this payment's change at once.",
            e(0)
        )
    );
}

/// rw-open-kind-claims-anchor-only: kind Open with no date reached names no past opening; the
/// block keeps T-SD-10 and asks for the typed sentence.
#[test]
fn scpp_fallback_open_kind_claims_reached_date_only() {
    for paths in [
        "@0 any time; @1 from 2033-05-18".to_owned(),
        format!("@0 any time; @1 from height 1,260,000 {BAND}"),
        format!("@0 any time; @1 from height 1,260,000 {BAND}; @1 from 2033-05-18"),
    ] {
        let t = fb(&paths, 0, FallbackKind::Open);
        assert_eq!(t, fb(&paths, 0, FallbackKind::InsideLead), "{paths}");
        assert_eq!(t.lines.len(), 2, "{paths}");
        assert!(matches!(t.ack, Ack::Tick(_)), "{paths}");
    }
}

struct Fb {
    s: SendModel,
    b: BalanceModel,
    m: Restore,
    node: Node,
    sc: ScriptedCore,
    fake: FakeEpochs,
    /// (d, o) as the fake answers them at `min_lead` 180 and 0.
    ask: Arc<Mutex<(FirstEpoch, FirstEpoch)>>,
    from: (usize, u64),
}

/// Wallets (k, e, label paths); Send opened from `from`, Pay to and Fee rate typed, Amount 0.001
/// (or the everything choice).
fn fb_session(
    wallets: &[(usize, u64, &str)],
    from: (usize, u64),
    d: FirstEpoch,
    o: FirstEpoch,
    everything: bool,
) -> Fb {
    let descs = wallets
        .iter()
        .flat_map(|&(k, e, paths)| send_descs_paths(k, e, paths))
        .collect();
    let parent = format!("wsh(k{}e{})#aaaaaaaa", from.0, from.1);
    let out = send_support::out(1, 0, "0.00150000", 3, &[&parent]);
    let (mut s, b, m, node, sc) = send_support::watching_set(descs, &[out]);
    s.open_wallet(&b, &m, &node, from.0, from.1);
    assert!(!s.edit_pay_to(send_support::PAY));
    if everything {
        s.set_everything(true);
    } else {
        assert!(!s.edit_amount("0.001"));
    }
    assert!(!s.edit_fee("1.5"));
    let ask = Arc::new(Mutex::new((d, o)));
    let a = ask.clone();
    let mut fake = FakeEpochs::new(move |_, lead| {
        let a = a.lock().unwrap();
        if lead == 180 {
            a.0.clone()
        } else {
            a.1.clone()
        }
    });
    fake.core = Some(sc.clone());
    fake.address = Some(Ok(CHANGE.to_owned()));
    Fb {
        s,
        b,
        m,
        node,
        sc,
        fake,
        ask,
        from,
    }
}

impl Fb {
    /// A Build that stops at the epoch step (Core's replies up to `getaddressinfo` only).
    fn build_stops(&mut self) {
        script_d2_head(&self.sc);
        send_support::build(
            &mut self.s,
            &self.b,
            &self.m,
            &mut self.node,
            &self.sc,
            &self.fake,
        )
        .unwrap();
    }
    /// A Build that goes through (all of Core's replies, with change).
    fn build_through(&mut self) {
        script_d2(&self.sc, self.from, true);
        send_support::build(
            &mut self.s,
            &self.b,
            &self.m,
            &mut self.node,
            &self.sc,
            &self.fake,
        )
        .unwrap();
    }
    fn view(&self) -> refugium_view::send::SendView {
        send_support::view(&self.s, &self.b, &self.m, &self.node)
    }
}

/// SP-10 Change fallback: d none stops the first Build before any hand-out, shows the block;
/// the acknowledgement turns Build on; the next Build asks for (k, e) with accept_deadline true.
#[test]
fn scp_send_change_fallback() {
    let hd = format!("@0 any time; @1 from height 1,260,000 {BAND}");
    let e0 = fmt::epoch_title(0);
    let e1 = fmt::epoch_title(1);
    // Open: wallet (0, 0), o = 1; its height is reached.
    let hd_past = format!("@0 any time; @1 from height 300,000 {BAND}");
    let mut f = fb_session(
        &[(0, 0, &hd_past)],
        (0, 0),
        FirstEpoch::None,
        FirstEpoch::Epoch(1),
        false,
    );
    assert!(f.view().fallback.is_none(), "no block before a Build");
    f.build_stops();
    assert!(f.fake.sent().is_empty(), "no AddressRequest");
    let calls = f.sc.calls();
    assert_eq!(
        calls.last(),
        Some(&Method::GetAddressInfo),
        "stops before any hand-out"
    );
    let v = f.view();
    let block = v.fallback.expect("the block");
    assert!(
        block.heading.starts_with("No epoch of "),
        "{}",
        block.heading
    );
    assert!(
        block
            .heading
            .ends_with(&format!("so the change goes back to {e0}"))
    );
    assert_eq!(
        block.lines[1],
        format!(
            "{e0} opened to your heirs at block 300,000: your heirs can spend this payment's change at once."
        )
    );
    assert!(block.tick.is_none());
    let sentence = block.sentence.expect("the sentence field");
    assert_eq!(
        sentence.label,
        "To build with this change, type this sentence:"
    );
    assert_eq!(sentence.sentence, SENTENCE);
    assert_eq!(sentence.text, "");
    assert_eq!(
        sentence.hint,
        "Type the sentence above. Letter case and extra spaces do not matter."
    );
    assert!(!v.build.enabled);
    assert_eq!(
        v.build.reason.as_deref(),
        Some("Build turns on when the sentence matches.")
    );
    // A near miss does not match; case and spaces do not matter.
    f.s.edit_sentence("I know my heir can spend this");
    assert!(!f.view().build.enabled);
    f.s.edit_sentence("  i KNOW my   heir can spend this immediately ");
    let v = f.view();
    assert!(v.build.enabled);
    assert_eq!(
        v.fallback.unwrap().sentence.unwrap().hint,
        "The sentence matches."
    );
    // Changing Amount keeps the acknowledgement.
    assert!(!f.s.edit_amount("0.0011"));
    assert!(f.view().build.enabled, "Amount keeps the acknowledgement");
    assert!(!f.s.edit_amount("0.001"));
    // The next Build: the change of (0, 0) with accept_deadline true.
    f.build_through();
    assert_eq!(f.fake.sent(), [(0, None, true, 180, true)]);
    assert!(f.view().review.is_some());
    // Back and reopening Send drops the acknowledgement and the block.
    f.s.open_wallet(&f.b, &f.m, &f.node, 0, 0);
    assert!(f.view().fallback.is_none());

    // Inside the lead: wallet (0, 1), o = 1.
    let mut f = fb_session(
        &[(0, 0, &hd), (0, 1, &hd)],
        (0, 1),
        FirstEpoch::None,
        FirstEpoch::Epoch(1),
        false,
    );
    f.build_stops();
    let v = f.view();
    let block = v.fallback.expect("the block");
    let days = wallet::days_to_date(1_260_000, u64::from(support::TIP_HEIGHT)).unwrap();
    assert_eq!(
        block.lines[1],
        format!(
            "{e1} opens to your heirs at {}, {days} from now: from block 1,260,000 your heirs can spend this payment's change.",
            at(1_260_000)
        )
    );
    assert!(block.sentence.is_none());
    let tick = block.tick.expect("the tick box");
    assert_eq!(
        tick.label,
        format!("I know my heir can spend this from block 1,260,000, {days} from now.")
    );
    assert!(!tick.ticked);
    assert_eq!(
        v.build.reason.as_deref(),
        Some("Build turns on when the box is ticked.")
    );
    f.s.set_tick(true);
    assert!(f.view().build.enabled);
    f.build_through();
    assert_eq!(f.fake.sent(), [(1, None, true, 180, true)]);

    // A refusing o call gives the open block.
    let mut f = fb_session(
        &[(0, 1, &hd_past)],
        (0, 1),
        FirstEpoch::None,
        FirstEpoch::Refused("mr: refused".to_owned()),
        false,
    );
    f.build_stops();
    assert!(
        f.view().fallback.unwrap().sentence.is_some(),
        "the open block"
    );

    // The everything choice: no block and no change request.
    let mut f = fb_session(
        &[(0, 0, &hd)],
        (0, 0),
        FirstEpoch::None,
        FirstEpoch::Epoch(1),
        true,
    );
    script_d2(&f.sc, f.from, false);
    send_support::build(&mut f.s, &f.b, &f.m, &mut f.node, &f.sc, &f.fake).unwrap();
    assert!(f.view().fallback.is_none());
    assert!(f.fake.sent().is_empty());
    assert!(f.view().review.is_some());
}

/// SP-10: the next Build reads d and o again.
#[test]
fn scpp_fallback_next_build_cases() {
    let hd = format!("@0 any time; @1 from height 300,000 {BAND}");
    let new =
        |d: FirstEpoch, o: FirstEpoch| fb_session(&[(0, 0, &hd), (0, 2, &hd)], (0, 0), d, o, false);
    // d still none, e of the same kind: the change of (0, 0) with accept_deadline true; d and o
    // were read again by that Build (four epoch calls over two Builds).
    let mut f = new(FirstEpoch::None, FirstEpoch::Epoch(1));
    f.build_stops();
    f.s.edit_sentence(SENTENCE);
    f.build_through();
    assert_eq!(f.fake.sent(), [(0, None, true, 180, true)]);
    let asked: Vec<u32> = f.fake.requests().iter().map(|r| r.1).collect();
    assert_eq!(asked, [180, 0, 180, 0], "d and o read by each Build");

    // e of the other kind: the block is drawn again, unacknowledged, and Build stops.
    let ahead = format!("@0 any time; @1 from height 1,260,000 {BAND}");
    let mut f = fb_session(
        &[(0, 0, &ahead), (0, 2, &ahead)],
        (0, 0),
        FirstEpoch::None,
        FirstEpoch::Epoch(1),
        false,
    );
    f.build_stops();
    f.s.set_tick(true);
    *f.ask.lock().unwrap() = (FirstEpoch::None, FirstEpoch::Epoch(0));
    f.build_stops();
    assert!(f.fake.sent().is_empty(), "no change request");
    let v = f.view();
    let block = v.fallback.expect("the block, drawn again");
    assert!(
        block.sentence.is_none() && block.tick.is_some(),
        "inside the lead now"
    );
    assert!(!block.tick.unwrap().ticked, "not acknowledged");
    assert!(!v.build.enabled);

    // d now present: the block goes and the Change rule applies (epoch max(e, d), no accepted
    // deadline).
    let mut f = new(FirstEpoch::None, FirstEpoch::Epoch(1));
    f.build_stops();
    f.s.edit_sentence(SENTENCE);
    *f.ask.lock().unwrap() = (FirstEpoch::Epoch(2), FirstEpoch::Epoch(1));
    f.build_through();
    assert_eq!(f.fake.sent(), [(2, None, true, 180, false)]);
    let v = f.view();
    assert!(v.fallback.is_none(), "the block is dropped");
    assert!(v.review.is_some());
}

/// What was acknowledged is asked again when the tip has moved on within one kind of block: a tick
/// under a date ahead, or nothing under a floor ahead, is not the typed sentence an epoch asks for
/// whose date has come since.
#[test]
fn deep_read_an_acknowledgement_holds_only_for_what_it_said() {
    // The epoch stands open by its kind (o = 1 above e = 0) while its own date is ten blocks ahead.
    let near = format!("@0 any time; @1 from height 324,710 {BAND}");
    // A floor's wait holds the change after the date too, so there nothing is asked again.
    let floor = "@0 any time; @1 from 2026-10-04 and each UTXO's confirmation + 52,560 blocks";
    let day = 86_400;
    for (paths, blocks, seconds, again) in
        [(near.as_str(), 10, 6_000, true), (floor, 144, day, false)]
    {
        let mut f = fb_session(
            &[(0, 0, paths)],
            (0, 0),
            FirstEpoch::None,
            FirstEpoch::Epoch(1),
            false,
        );
        f.build_stops();
        let block = f.view().fallback.expect("the block");
        assert!(block.sentence.is_none(), "{paths}: no sentence yet");
        assert_eq!(block.tick.is_some(), again, "{paths}");
        if again {
            f.s.set_tick(true);
        }
        assert!(f.view().build.enabled, "{paths}");
        // The date comes, then Build is pressed.
        f.sc.reply(
            Method::GetBlockchainInfo,
            tip_reply(
                u64::from(support::TIP_HEIGHT) + blocks,
                u64::from(support::TIP_TIME) + seconds,
            ),
        );
        send_support::script_validate(&f.sc, send_support::PAY, true);
        send_support::script_addressinfo(&f.sc, send_support::PAY, false);
        if !again {
            script_d2_rest(&f.sc, (0, 0), true);
        }
        send_support::build(&mut f.s, &f.b, &f.m, &mut f.node, &f.sc, &f.fake).unwrap();
        let v = f.view();
        assert_eq!(f.fake.sent().is_empty(), again, "{paths}: a change request");
        assert_eq!(v.review.is_none(), again, "{paths}: a Review");
        if again {
            let block = v.fallback.expect("the block, drawn again");
            assert!(block.sentence.is_some(), "{paths}: the sentence now");
            assert!(!v.build.enabled, "{paths}");
        }
    }
}

// ---- Phase E: Refresh the wait and Move forward --------------------------------------------

use refugium_view::action::{ActionKind, ActionModel, ActionView, target_epoch};

/// The wait path of a wallet with the epoch's date `h` (a `from height` lock).
fn wait_dated() -> String {
    format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 {BAND}"
    )
}

const OPEN_WAIT: &str =
    "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 300,000";

struct ActFx {
    a: ActionModel,
    b: BalanceModel,
    m: Restore,
    node: Node,
    sc: ScriptedCore,
}

/// Wallets (k, e, label paths) with `coins` (amount text, confirmations) on `from`, read twice:
/// the second read with d and o as the fake answers them (`min_lead` 180 and 0). `ActionModel`
/// opened as `kind` on `from`.
fn act(
    wallets: &[(usize, u64, &str)],
    from: (usize, u64),
    coins: &[(&str, u64)],
    d: FirstEpoch,
    o: FirstEpoch,
    kind: ActionKind,
) -> ActFx {
    let parent = format!("wsh(k{}e{})#aaaaaaaa", from.0, from.1);
    let outs: Vec<String> = coins
        .iter()
        .enumerate()
        .map(|(n, (amount, conf))| send_support::out(n as u64 + 1, 0, amount, *conf, &[&parent]))
        .collect();
    act_outs(wallets, Vec::new(), &outs, from, d, o, kind)
}

/// The receive and change descriptors of variant member (e, s) of refuge k.
fn variant_descs(k: usize, e: u64, s: u64) -> Vec<mr_codec::api::WatchDescriptor> {
    let label = format!(
        "member ({e}, {s}) [card 0011aabb]: chain 0, change chain 1; @0 any time; shape {k} (id 0102030{k})"
    );
    vec![
        send_support::wd(&label, &format!("wsh(k{k}e{e}v{s})#aaaaaaaa"), false),
        send_support::wd("", &format!("wsh(k{k}e{e}v{s}c)#aaaaaaab"), true),
    ]
}

/// [`act`] with the Core outputs given and more descriptors (the variant members).
fn act_outs(
    wallets: &[(usize, u64, &str)],
    extra: Vec<mr_codec::api::WatchDescriptor>,
    outs: &[String],
    from: (usize, u64),
    d: FirstEpoch,
    o: FirstEpoch,
    kind: ActionKind,
) -> ActFx {
    let answer: Answer = Arc::new(move |_, lead| if lead == 180 { d.clone() } else { o.clone() });
    act_in(restore_set(), wallets, extra, outs, from, answer, kind)
}

/// The restore set of `card` alone: no plates, no seat checks.
fn restore_set_in(card: &str) -> Restore {
    crate::watch_support::model(card, &[], &[])
}

/// What `api::first_receivable_epoch` answers: by shape (`None` for 0) and `min_lead`.
type Answer = Arc<dyn Fn(Option<usize>, u32) -> FirstEpoch + Send + Sync>;

/// [`act_outs`] on the restore set `set`, with the epochs answered per refuge by `answer`.
fn act_in(
    set: Restore,
    wallets: &[(usize, u64, &str)],
    extra: Vec<mr_codec::api::WatchDescriptor>,
    outs: &[String],
    from: (usize, u64),
    answer: Answer,
    kind: ActionKind,
) -> ActFx {
    act_in_at(set, wallets, extra, outs, from, answer, kind, TIP_HEIGHT)
}

/// [`act`] of one 0.75 sBTC coin, d(0) = Epoch 0, for Move forward at the tip `tip`.
fn act_tip(wallets: &[(usize, u64, &str)], from: (usize, u64), tip: u64) -> ActFx {
    let parent = format!("wsh(k{}e{})#aaaaaaaa", from.0, from.1);
    act_in_at(
        restore_set(),
        wallets,
        Vec::new(),
        &[send_support::out(1, 0, "0.75000000", 3, &[&parent])],
        from,
        Arc::new(|_, _| FirstEpoch::Epoch(0)),
        ActionKind::Move,
        tip,
    )
}

/// [`act_in`] with the tip `tip` (blocks).
#[allow(clippy::too_many_arguments)]
fn act_in_at(
    set: Restore,
    wallets: &[(usize, u64, &str)],
    extra: Vec<mr_codec::api::WatchDescriptor>,
    outs: &[String],
    from: (usize, u64),
    answer: Answer,
    kind: ActionKind,
    tip: u64,
) -> ActFx {
    let mut descs: Vec<mr_codec::api::WatchDescriptor> = wallets
        .iter()
        .flat_map(|&(k, e, paths)| send_descs_paths(k, e, paths))
        .collect();
    descs.extend(extra);
    let outs = outs.to_vec();
    let (_, mut b, m, mut node, sc) = send_support::watching_set_in(set, descs, &outs);
    script_read(
        &sc,
        tip,
        &unspent(&outs),
        &balances("0.00000000", "0.00000000"),
    );
    let fake = FakeEpochs::new(move |shape, lead| answer(shape, lead));
    b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &fake)
        .unwrap();
    let mut a = ActionModel::new();
    a.open(kind, from.0, from.1);
    sc.clear();
    ActFx { a, b, m, node, sc }
}

impl ActFx {
    fn view(&self) -> ActionView {
        self.a.view(&self.b, &self.m, &self.node).expect("step 1")
    }
}

const T_AC_22: &str = "I know my heir can spend this immediately";
const T_AC_23: &str = "Type the sentence above. Letter case and extra spaces do not matter.";
const T_AC_25: &str = "Continue turns on when the sentence matches.";
const T_AC_29: &str = "Continue turns on when the box is ticked.";

/// G3-N19 (canvas C3b item 7, boards win; class B: the wait length is the existing `wait_words`): the Refresh lead
/// ends with the wait, `...so every coin starts its wait again: 52,560 blocks (328 to 402 days).`; a wait wallet
/// with a date that can open the coins first adds `, or until <E>'s date if that comes first`; a Variant's coins
/// are named as not part of it (H3).
#[test]
fn canvas_c3b_g3_n19_refresh_lead_names_the_wait() {
    let lead = |paths: &str| {
        let f = act(
            &[(0, 0, paths)],
            (0, 0),
            &[("0.00150000", 3)],
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            ActionKind::Refresh,
        );
        f.view().lead
    };
    let head = "All 0.00150000 sBTC of confirmed coins in this wallet go to a new address of Origin, so every coin starts its wait again:";
    assert_eq!(lead(WAIT_ONLY), format!("{head} {WAIT_52560}."));
    assert_eq!(
        lead(WAIT_CAL),
        format!("{head} {WAIT_52560}, or until Origin's date if that comes first.")
    );
    // A wallet with no wait words keeps the old sentence.
    assert_eq!(
        lead("@0 any time"),
        "All 0.00150000 sBTC of confirmed coins in this wallet go to a new address of Origin, so each coin's wait starts again."
    );
}

/// G3-N19: the `, or until <E>'s date if that comes first` clause only where a calendar date (alone or with the
/// epoch's date) can open the coins before the wait does: not for the epoch's date alone, not under a calendar floor.
#[test]
fn canvas_c3b_g3_n19_or_until_clause_cases() {
    let lead = |paths: &str| {
        act(
            &[(0, 0, paths)],
            (0, 0),
            &[("0.00150000", 3)],
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            ActionKind::Refresh,
        )
        .view()
        .lead
    };
    let head = "All 0.00150000 sBTC of confirmed coins in this wallet go to a new address of Origin, so every coin starts its wait again:";
    assert_eq!(
        lead(WAIT_FROM_H),
        format!("{head} {WAIT_52560}."),
        "the epoch's date alone: no clause"
    );
    assert_eq!(
        lead(WAIT_BOTH),
        format!("{head} {WAIT_52560}, or until Origin's date if that comes first."),
        "calendar date and epoch date: the clause"
    );
    assert_eq!(
        lead(FLOOR_CAL),
        format!("{head} {WAIT_52560}."),
        "a calendar floor is the later date: no clause"
    );
    // A calendar floor and a separate calendar date part: the floor is still the later date, no clause.
    assert_eq!(
        lead(&format!("{FLOOR_CAL}; @1 from 2034-01-01")),
        format!("{head} {WAIT_52560}."),
        "a calendar floor with a calendar date part: no clause"
    );
}

/// H3 (Brian 2026-11-24, boards win): a variant's coins are named as not part of the refresh, `Variant 1's coins are
/// not part of this.`, <n> from the variant's slot.
#[test]
fn canvas_c3b_h3_refresh_lead_names_the_variant() {
    let parent = "wsh(k0e0)#aaaaaaaa";
    let outs = [
        send_support::out(1, 0, "0.00150000", 3, &[parent]),
        send_support::out(2, 0, "0.00020000", 3, &["wsh(k0e0v1)#aaaaaaaa"]),
    ];
    let f = act_outs(
        &[(0, 0, WAIT_ONLY)],
        variant_descs(0, 0, 1),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let lead = f.view().lead;
    assert!(
        lead.ends_with(&format!(
            "{WAIT_52560}. Variant 1's coins are not part of this."
        )),
        "{lead}"
    );
}

/// SP-11 open epoch: the typed sentence matches after trimming, collapsing white space and
/// ignoring letter case; Continue stays off until it does.
#[test]
fn scp_refresh_open_needs_sentence() {
    let paths = OPEN_WAIT;
    let mut f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    let v = f.view();
    let block = v.block.expect("the open block");
    assert!(block.tick.is_none());
    let field = block.sentence.expect("the sentence field");
    assert_eq!(
        (field.label, field.sentence, field.text.as_str(), field.hint),
        (
            "To refresh anyway, type this sentence:",
            T_AC_22,
            "",
            T_AC_23
        )
    );
    assert!(!v.cont.enabled);
    assert_eq!(v.cont.reason.as_deref(), Some(T_AC_25));
    f.a.edit_sentence("I know my heir can spend this");
    assert!(!f.view().cont.enabled, "a near miss");
    f.a.edit_sentence("  \ti KNOW my\n heir   can SPEND this immediately ");
    let v = f.view();
    assert!(v.cont.enabled, "case and white space do not matter");
    assert_eq!(
        v.block.unwrap().sentence.unwrap().hint,
        "The sentence matches."
    );
}

#[test]
fn uc_regression_refresh_keeps_a_required_relative_wait() {
    let paths = "@0 any time; @1 from height 300,000 and each UTXO's confirmation + 52,560 blocks";
    let mut f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let actions = f.b.wallet_actions(&f.m, &f.node, 0, 0, "R");
    assert!(
        actions
            .controls
            .iter()
            .any(|c| c.label == "Refresh the wait" && c.enabled)
    );
    let wallet = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").unwrap();
    assert!(wallet.rows.iter().any(|row| row.contains("377,258")));
    f.a.edit_fee("1.5");
    let view = f.view();
    let picture = view.picture.expect("funded Refresh preview");
    assert_ne!(picture.before_caption, "Open to your heirs now");
    assert_ne!(picture.after_caption, "Open to your heirs now");
}

#[test]
fn uc_regression_move_forward_lead_agrees_with_source_deposit() {
    let policy = "wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(300000),older(52560)))))";
    let minted = cards::mint(
        policy,
        2,
        280_000,
        support::TIP_TIME,
        cards::Delta::Blocks(52_560),
    );
    let card = minted.card.clone();
    let epochs = support::on_stack_bytes_worker(move || {
        let tip = refugium_node::node::Tip {
            blocks: TIP_HEIGHT,
            mediantime: TIP_TIME,
        };
        let words = card
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        balance::epoch_calls(&words, 1, Network::Signet, tip, &balance::RealAddressApi)
    });
    assert_eq!(epochs.d[0], FirstEpoch::Epoch(1));
    assert_eq!(epochs.o[0], FirstEpoch::Epoch(1));
    let source = "@0 any time; @1 from height 300,000 and each UTXO's confirmation + 52,560 blocks";
    let target = "@0 any time; @1 from height 352560 and each UTXO's confirmation + 52,560 blocks";
    let out = send_support::out(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"]);
    let mut f = act_in(
        restore_set_in(&minted.card),
        &[(0, 0, source), (0, 1, target)],
        Vec::new(),
        &[out],
        (0, 0),
        Arc::new(move |_, lead| {
            if lead == 180 {
                epochs.d[0].clone()
            } else {
                epochs.o[0].clone()
            }
        }),
        ActionKind::Move,
    );
    let wallet = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").unwrap();
    assert!(wallet.rows.iter().any(|row| row.contains("377,258")));
    let actions = f.b.wallet_actions(&f.m, &f.node, 0, 0, "R");
    assert!(
        actions
            .controls
            .iter()
            .any(|c| c.label == "Move forward" && c.enabled)
    );
    f.a.edit_fee("1.5");
    let review = f.view();
    assert_eq!(review.target, Some((0, 1)));
    assert!(review.cont.enabled);
    assert!(!review.lead.contains("Your heirs can spend these coins now"));
}

/// SP-11 inside the lead: one tick box, no text field.
#[test]
fn scp_refresh_inside_lead_needs_tick() {
    let paths = wait_dated();
    let mut f = act(
        &[(0, 1, &paths)],
        (0, 1),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    let v = f.view();
    let block = v.block.expect("the inside-the-lead block");
    assert!(block.sentence.is_none(), "no text field");
    let tick = block.tick.expect("the tick box");
    assert!(!tick.ticked);
    assert_eq!(v.cont.reason.as_deref(), Some(T_AC_29));
    f.a.set_tick(true);
    assert!(f.view().cont.enabled);
}

/// SP-11 "The target".
#[test]
fn scp_move_forward_target() {
    let d = |n| FirstEpoch::Epoch(n);
    assert_eq!(target_epoch(ActionKind::Move, 0, &d(2)), Some(2));
    assert_eq!(target_epoch(ActionKind::Move, 1, &d(2)), Some(2));
    assert_eq!(
        target_epoch(ActionKind::Move, 2, &d(2)),
        Some(3),
        "e at d goes to e + 1"
    );
    assert_eq!(target_epoch(ActionKind::Move, 4, &d(2)), Some(5));
    assert_eq!(target_epoch(ActionKind::Move, 0, &FirstEpoch::None), None);
    assert_eq!(target_epoch(ActionKind::Refresh, 3, &d(2)), Some(3));
    // The view's target (the restore set has one refuge).
    let paths = OPEN_WAIT;
    let f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Move,
    );
    let v = f.view();
    assert_eq!(v.target, Some((0, 2)));
    assert!(v.block.is_none(), "Move forward never has a block");
    assert_eq!(
        v.lead,
        "All 0.00150000 sBTC of confirmed coins in this wallet go to a new address of Epoch II (epoch 2 in mr). Your heirs can spend these coins now."
    );
}

/// SP-2 (lock-kind sweep QT): a calendar floor has no refresh block, a height floor opens a coin
/// at its floor height, and the change fallback's body is T-SD-20 with no sentence.
#[test]
fn scp_label_parts_floor() {
    let floor = "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks";
    let f = act(
        &[(0, 1, floor)],
        (0, 1),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(
        f.view().block.is_none(),
        "no refresh block for a calendar floor"
    );
    let t = fb(floor, 1, FallbackKind::InsideLead);
    assert_eq!(t.ack, Ack::Nothing, "no sentence");
    assert!(t.lines[1].contains("whichever comes later"), "T-SD-20");
    // A height floor: a coin confirmed at block 1,000,000 opens at 1,260,000.
    let hfloor = format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 {BAND}"
    );
    let r = wallet::read_label(&fb_label(&hfloor)).unwrap();
    assert_eq!(r.coin_open_height(1_000_000), Some(1_260_000));
    let t = fb(&hfloor, 1, FallbackKind::InsideLead);
    assert!(
        t.lines[1].contains("confirmed in the next block"),
        "T-SD-21"
    );
    assert_eq!(t.ack, Ack::Nothing);
}

/// SP-2 (lock-kind sweep QT): both dates: the open texts T-WS-28 (wallet screen), T-SD-18 and
/// T-AC-39; inside the lead T-WS-29, T-SD-19, T-AC-40, T-AC-41 and T-AC-42.
#[test]
fn scp_label_parts_both_dates() {
    let past = format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 300,000 {BAND}; @1 from 2033-05-18"
    );
    // Both come before a wait that starts now ends.
    let ahead = format!(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,020,000 {BAND}; @1 from 2027-03-18"
    );
    let e0 = fmt::epoch_title(0);
    let e1 = fmt::epoch_title(1);
    // Open: o = 1 > e = 0, the height date reached.
    let f = act(
        &[(0, 0, &past)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let block = f.view().block.expect("the open block");
    assert_eq!(
        block.lines[0],
        format!(
            "{e0} opened to your heirs at block 300,000 or on 2033-05-18, whichever came first. A refresh keeps the coins in {e0}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms."
        )
    );
    let note =
        f.b.wallet_screen(&f.m, &f.node, 0, 0, "")
            .unwrap()
            .note
            .unwrap();
    assert_eq!(
        note.body,
        // Only Origin is listed. Its dates remain visible without advice to move.
        wallet::texts::open_both(&e0, "block 300,000", "2033-05-18", false),
        "T-WS-28"
    );
    let t = fb(&past, 0, FallbackKind::Open);
    assert!(
        t.lines[1].contains("at block 300,000 or on 2033-05-18, whichever came first"),
        "T-SD-18"
    );
    // Inside the lead: o = 1 <= e = 1.
    let f = act(
        &[(0, 1, &ahead)],
        (0, 1),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let block = f.view().block.expect("the inside-the-lead block");
    let when = at(1_020_000);
    let wait = wallet::read_label(&fb_label(&ahead))
        .unwrap()
        .wait_words
        .unwrap();
    assert_eq!(
        block.heading.as_deref(),
        Some(format!("{e1} opens to your heirs at {when} or on 2027-03-18, whichever comes first, before this new wait ends").as_str()),
        "T-AC-40"
    );
    assert_eq!(
        block.lines[0],
        format!(
            "{e1} opens to your heirs at {when} or on 2027-03-18, whichever comes first, whatever the wait. A refresh starts each coin's wait of {wait} again, but from then your heirs can spend these coins, before that wait ends."
        ),
        "T-AC-41"
    );
    assert_eq!(
        block.tick.unwrap().label,
        "I know my heir can spend this from block 1,020,000 or 2027-03-18, whichever comes first.",
        "T-AC-42"
    );
    let t = fb(&ahead, 1, FallbackKind::InsideLead);
    assert!(
        t.lines[1].contains("whichever comes first: from then your heirs"),
        "T-SD-19"
    );
}

/// SP-11: the calendar texts: an open calendar epoch shows T-AC-35, an inside-the-lead one
/// T-AC-36, T-AC-37 and T-AC-38; the sentence is the same.
#[test]
fn scpp_ack_texts_calendar() {
    let cal = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2025-05-18";
    let e0 = fmt::epoch_title(0);
    let e1 = fmt::epoch_title(1);
    let f = act(
        &[(0, 0, cal)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let block = f.view().block.expect("open");
    assert_eq!(
        block.lines[0],
        format!(
            "{e0} opened to your heirs on 2025-05-18. A refresh keeps the coins in {e0}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms."
        ),
        "T-AC-35"
    );
    assert!(
        !block.lines[0].contains("block"),
        "no height with a calendar date"
    );
    assert_eq!(block.sentence.unwrap().sentence, T_AC_22);
    let cal = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2027-03-18";
    let f = act(
        &[(0, 1, cal)],
        (0, 1),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let block = f.view().block.expect("inside the lead");
    let wait = wallet::read_label(&fb_label(cal))
        .unwrap()
        .wait_words
        .unwrap();
    assert_eq!(
        block.heading.as_deref(),
        Some(format!("{e1} opens to your heirs on 2027-03-18, before this new wait ends").as_str()),
        "T-AC-36"
    );
    assert_eq!(
        block.lines[0],
        format!(
            "{e1} opens to your heirs on 2027-03-18, whatever the wait. A refresh starts each coin's wait of {wait} again, but from that date your heirs can spend these coins, before that wait ends."
        ),
        "T-AC-37"
    );
    assert_eq!(
        block.tick.unwrap().label,
        "I know my heir can spend this from 2027-03-18.",
        "T-AC-38"
    );
}

/// SP-11 the match rules, the empty and unticked start, T-AC-23/24 and the reasons beside Continue.
#[test]
fn scpp_typed_match_rules() {
    use refugium_view::send::fallback::sentence_matches;
    assert!(sentence_matches(T_AC_22));
    assert!(sentence_matches(
        "  I   KNOW MY HEIR CAN SPEND THIS IMMEDIATELY\n"
    ));
    assert!(!sentence_matches(
        "I know my heir can spend this immediately."
    ));
    // Unicode lower case, not ASCII only: the Kelvin sign lower-cases to `k`.
    assert!(sentence_matches(
        "I \u{212A}now my heir can spend this immediately"
    ));
    assert!(!sentence_matches(""));
    let paths = OPEN_WAIT;
    let mut f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    f.a.edit_sentence(T_AC_22);
    assert_eq!(
        f.view().block.unwrap().sentence.unwrap().hint,
        "The sentence matches."
    );
    // Every open starts empty and unticked.
    f.a.open(ActionKind::Refresh, 0, 0);
    let s = f.view().block.unwrap().sentence.unwrap();
    assert_eq!((s.text.as_str(), s.hint), ("", T_AC_23));
    let paths = wait_dated();
    let mut g = act(
        &[(0, 1, &paths)],
        (0, 1),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    g.a.set_tick(true);
    g.a.open(ActionKind::Refresh, 0, 1);
    assert!(!g.view().block.unwrap().tick.unwrap().ticked);
}

/// SP-11 Continue's on/off rule: the running job's line first, then T-AC-25 or T-AC-29, then the
/// Fee rate refusal.
#[test]
fn scpp_continue_off_reasons() {
    let paths = OPEN_WAIT;
    let mut f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    // A bad fee rate and an unmatched sentence: the block's reason comes first.
    assert!(!f.a.edit_fee("0"));
    let v = f.view();
    assert!(v.fee.refusal.is_some(), "the fee is refused");
    assert_eq!(
        v.cont.reason.as_deref(),
        Some(T_AC_25),
        "the block before the fee"
    );
    f.a.edit_sentence(T_AC_22);
    let v = f.view();
    assert!(!v.cont.enabled);
    assert_eq!(
        v.cont.reason, v.fee.refusal,
        "then the Fee rate refusal text"
    );
    assert!(!f.a.edit_fee("1.5"));
    assert!(f.view().cont.enabled);
    // A running job's line comes before everything.
    f.a.edit_sentence("");
    let ticket = f.node.begin_job(JobKind::Build).unwrap();
    let v = f.view();
    assert!(!v.cont.enabled);
    assert_eq!(v.cont.reason.as_deref(), f.node.job_line());
    drop(ticket);
}

// ---- E2: Continue's Build job --------------------------------------------------------------

const TARGET: &str = "tb1qvnvlycx3rjm64kg3p9npmnhj7vv2mp0v9wxj9je9zq2wm0ynncuqgmt5dk";
const T_AC_33: &str =
    "The chain moved since you opened this screen. Check what changes and confirm again.";

/// A fake that answers d and o from `ask` and hands out [`TARGET`].
fn e2_fake(ask: &Arc<Mutex<(FirstEpoch, FirstEpoch)>>) -> FakeEpochs {
    let a = ask.clone();
    let mut fake = FakeEpochs::new(move |_, lead| {
        let a = a.lock().unwrap();
        if lead == 180 {
            a.0.clone()
        } else {
            a.1.clone()
        }
    });
    fake.address = Some(Ok(TARGET.to_owned()));
    fake
}

/// The wallets of the E2 rows: epochs 0 to 3 of the wait card.
fn e2_wallets(paths: &str) -> Vec<(usize, u64, &str)> {
    (0..4).map(|e| (0, e, paths)).collect()
}

impl ActFx {
    /// Core's replies up to the tip read; `through` adds the hand-out, `listunspent` over `outs`
    /// and the PSBT's calls over `inputs` (amounts) with one output of `sum`, in the job's order.
    fn script_continue(&self, through: Option<(&[String], &[&str], &str)>) {
        send_support::script_tip(&self.sc);
        if let Some((outs, inputs, sum)) = through {
            self.sc.reply(Method::DeriveAddresses, json!([TARGET]));
            self.sc
                .reply_text(Method::GetReceivedByAddress, "0.00000000");
            self.sc.reply_text(Method::ListUnspent, &unspent(outs));
            send_support::script_built(
                &self.sc,
                "0.00000141",
                -1,
                &[(TARGET, sum)],
                inputs,
                "0.00000141",
            );
        }
    }

    /// Press Continue and run the job on a `STACK_BYTES` thread.
    fn go(&mut self, fake: &FakeEpochs) -> Result<(), refugium_view::create::Gate> {
        let mut core = self.sc.clone();
        big(|| {
            self.a.continue_run(
                &mut self.b,
                &self.m,
                &mut self.node,
                &mut core,
                &CLOCK,
                fake,
            )
        })
    }
}

/// SP-11, SP-18 item 3: the hand-out at Continue has `accept_deadline` true for epochs 0 and 1
/// (open, inside the lead), false for epoch 2 (the deposit epoch); nothing is handed out before
/// Continue.
#[test]
fn scp_refresh_accept_deadline_only_when_acknowledged() {
    let paths = wait_dated();
    let mut wallets = e2_wallets(&paths);
    wallets[0].2 = OPEN_WAIT;
    // (wallet epoch, the acknowledgement, the request's accept_deadline)
    for (e, expect) in [(0_u64, true), (1, true), (2, false)] {
        let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
        let fake = e2_fake(&ask);
        let parent = format!("wsh(k0e{e})#aaaaaaaa");
        let outs = [send_support::out(1, 0, "0.00150000", 3, &[&parent])];
        let mut f = act_outs(
            &wallets,
            Vec::new(),
            &outs,
            (0, e),
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            ActionKind::Refresh,
        );
        assert!(!f.a.edit_fee("1.5"));
        match e {
            0 => f.a.edit_sentence(T_AC_22),
            1 => f.a.set_tick(true),
            _ => {}
        }
        assert!(fake.sent().is_empty(), "no hand-out before Continue");
        f.script_continue(Some((&outs, &["0.00150000"], "0.00149859")));
        f.go(&fake).unwrap();
        assert_eq!(
            fake.sent(),
            [(e, None, false, 180, expect)],
            "the hand-out of a refresh of epoch {e}"
        );
    }
}

#[test]
fn refresh_rechecks_the_actual_opening_even_if_the_epoch_kind_stays_open() {
    let paths = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 324,701";
    let epochs = (FirstEpoch::Epoch(2), FirstEpoch::Epoch(1));
    let fake = e2_fake(&Arc::new(Mutex::new(epochs.clone())));
    let mut f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        epochs.0,
        epochs.1,
        ActionKind::Refresh,
    );
    f.a.edit_fee("1.5");
    f.a.set_tick(true);
    assert!(f.view().block.unwrap().tick.is_some());
    f.sc.reply(
        Method::GetBlockchainInfo,
        tip_reply(TIP_HEIGHT + 1, u64::from(support::TIP_TIME)),
    );
    f.go(&fake).unwrap();
    assert!(fake.sent().is_empty());
    let view = f.view();
    assert_eq!(view.changed, Some(T_AC_33));
    assert!(view.block.unwrap().sentence.is_some());
    assert!(!view.cont.enabled);
}

/// SP-11 (I-3): Continue reads the tip, d and o again; a changed kind stops Build before any
/// hand-out, draws step 1 for the new values with the acknowledgement cleared and T-AC-33.
#[test]
fn scp_continue_rereads_kind() {
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let fake = e2_fake(&ask);
    let parent = "wsh(k0e1)#aaaaaaaa";
    let outs = [send_support::out(1, 0, "0.00150000", 3, &[parent])];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 1),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.set_tick(true);
    // o moves to 2: epoch 1 is open now.
    *ask.lock().unwrap() = (FirstEpoch::Epoch(2), FirstEpoch::Epoch(2));
    f.script_continue(None);
    f.go(&fake).unwrap();
    assert!(fake.sent().is_empty(), "no AddressRequest");
    let v = f.view();
    assert_eq!(v.changed, Some(T_AC_33));
    let block = v.block.expect("the block, drawn again");
    let tick = block.tick.expect("review the still-future height");
    assert!(!tick.ticked, "a change clears the acknowledgement");
    assert!(!v.cont.enabled);
    assert_eq!(
        f.b.epoch_values(&f.m, &f.node).unwrap().o,
        vec![FirstEpoch::Epoch(2)],
        "the new values replace the held ones"
    );
}

/// SP-11 (I-8): the `walletcreatefundedpsbt` call takes exactly the confirmed outputs of the
/// wallet (no unconfirmed, no variant's), one output of their sum, no change address, and
/// `getaddressinfo` is not run; step 1 names the unconfirmed amount; Move forward makes the same
/// call to wallet (0, 3)'s address.
#[test]
fn scp_action_psbt_call() {
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    let parent = "wsh(k0e2)#aaaaaaaa";
    let variant = "wsh(k0e2v1)#aaaaaaaa";
    let outs = [
        send_support::out(1, 0, "0.00100000", 3, &[parent]),
        send_support::out(2, 0, "0.00050000", 5, &[parent]),
        send_support::out(3, 0, "0.00020000", 0, &[parent]),
        send_support::out(4, 0, "0.00300000", 3, &[variant]),
    ];
    for kind in [ActionKind::Refresh, ActionKind::Move] {
        let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
        let fake = e2_fake(&ask);
        let mut f = act_outs(
            &wallets,
            variant_descs(0, 2, 1),
            &outs,
            (0, 2),
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            kind,
        );
        assert!(!f.a.edit_fee("1.5"));
        let v = f.view();
        assert_eq!(
            v.unconfirmed.as_deref(),
            Some(
                "0.00020000 sBTC not confirmed yet stays here. Once it confirms, do this again for it."
            ),
            "T-AC-09"
        );
        f.script_continue(Some((&outs, &["0.00100000", "0.00050000"], "0.00149859")));
        f.go(&fake).unwrap();
        let (_, p) = send_support::funded_call(&f.sc);
        let mut spent: Vec<(String, u64)> = p["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| {
                (
                    i["txid"].as_str().unwrap().to_owned(),
                    i["vout"].as_u64().unwrap(),
                )
            })
            .collect();
        spent.sort();
        assert_eq!(
            spent,
            [(send_support::txid(1), 0), (send_support::txid(2), 0)],
            "inputs are exactly A and B"
        );
        assert_eq!(p["outputs"], json!([{ TARGET: "0.00150000" }]));
        assert_eq!(p["options"]["add_inputs"], json!(false));
        assert_eq!(p["options"]["subtractFeeFromOutputs"], json!([0]));
        assert!(
            p["options"].get("changeAddress").is_none(),
            "no changeAddress"
        );
        assert!(!f.sc.calls().contains(&Method::GetAddressInfo));
        let want = if kind == ActionKind::Move { 3 } else { 2 };
        assert_eq!(fake.sent()[0].0, want, "the target's epoch");
    }
}

/// SP-7 (I-9): row R14's text names the button that started the job: Continue for an action,
/// "Receive" for T-RH-02's read, "Recheck balance" for a read a Recheck press
/// started.
#[test]
fn scp_r14_names_pressed_button() {
    let wallets = e2_wallets(OPEN_WAIT);
    let syncing = |sc: &ScriptedCore| {
        sc.reply(Method::GetBlockchainInfo, tip_reply_syncing());
    };
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let fake = e2_fake(&ask);
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &["wsh(k0e0)#aaaaaaaa"],
    )];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.edit_sentence(T_AC_22);
    syncing(&f.sc);
    f.go(&fake).unwrap();
    let v = f.view();
    assert_eq!(
        v.result,
        ["Your node is still syncing (block 10 of 20). Press Continue when it has caught up."]
    );
    // T-RH-02's read, and a read a Recheck press started.
    use refugium_view::balance::ReceiveStart::{Recheck, ShowNext};
    for (start, button) in [(ShowNext, "Receive"), (Recheck, "Recheck balance")] {
        let sc = f.sc.clone();
        sc.clear();
        syncing(&sc);
        receive_read_wallet(&mut f.b, &f.m, &mut f.node, &sc, &REAL, (0, 0), start).unwrap();
        let r = receive_view(&f.b, &f.m, &f.node);
        assert_eq!(
            r.lines,
            [format!(
                "Your node is still syncing (block 10 of 20). Press {button} when it has caught up."
            )],
            "{button}"
        );
    }
}

fn tip_reply_syncing() -> serde_json::Value {
    let mut v = tip_reply(TIP_HEIGHT, u64::from(support::TIP_TIME));
    v["blocks"] = json!(10);
    v["headers"] = json!(20);
    v
}

/// SP-11: on a card of two refuges (d(0) = 2, d(1) = 3), Move forward from (0, 0) hands out for
/// epoch 2, from (0, 2) for epoch 3, from (1, 2) for epoch 3 and from (1, 3) for epoch 4; a
/// refresh of the deposit epoch (0, 2) or (1, 3) for its own epoch (a refresh below d is inside the
/// lead and asks the tick, SP-11: the legs here ask no acknowledgement); every request has slot 0,
/// shape k (`None` for 0, `Some(1)` for refuge 1), `change` false at `min_lead` 180 and no deadline accepted.
#[test]
fn scpp_continue_target_hand_out() {
    let paths = wait_dated();
    let wallets: Vec<(usize, u64, &str)> = (0..2)
        .flat_map(|k| (0..5).map(move |e| (k, e, "")))
        .map(|(k, e, _)| (k, e, paths.as_str()))
        .collect();
    // (kind, refuge, from epoch, target epoch)
    for (kind, k, e, t) in [
        (ActionKind::Move, 0_usize, 0_u64, 2_u64),
        (ActionKind::Move, 0, 2, 3),
        (ActionKind::Refresh, 0, 2, 2),
        (ActionKind::Move, 1, 2, 3),
        (ActionKind::Move, 1, 3, 4),
        (ActionKind::Refresh, 1, 3, 3),
    ] {
        // d answered per refuge: a read of the wrong refuge's d changes the target.
        let answer: Answer = Arc::new(|shape, lead| match (shape, lead) {
            (None, 180) => FirstEpoch::Epoch(2),
            (Some(1), 180) => FirstEpoch::Epoch(3),
            _ => FirstEpoch::Epoch(1),
        });
        let mut fake = FakeEpochs::new({
            let a = answer.clone();
            move |shape, lead| a(shape, lead)
        });
        fake.address = Some(Ok(TARGET.to_owned()));
        let parent = format!("wsh(k{k}e{e})#aaaaaaaa");
        let outs = [send_support::out(1, 0, "0.00150000", 3, &[&parent])];
        let mut f = act_in(
            restore_set_in(send_support::TWO_CARD),
            &wallets,
            Vec::new(),
            &outs,
            (k, e),
            answer,
            kind,
        );
        assert!(!f.a.edit_fee("1.5"));
        f.script_continue(Some((&outs, &["0.00150000"], "0.00149859")));
        f.go(&fake).unwrap();
        let sent = fake.sent();
        assert_eq!(sent.len(), 1);
        let shape = if k == 0 { None } else { Some(k) };
        assert_eq!(
            (sent[0].0, sent[0].1, sent[0].2, sent[0].3, sent[0].4),
            (t, shape, false, 180, false),
            "{kind:?} from wallet ({k}, {e}): epoch, shape, change, min_lead, no deadline"
        );
        assert_eq!(*fake.slots.lock().unwrap(), [0], "slot 0");
    }
}

/// Bug hunt 2026-11-25 wallet#3: Refresh the wait and Move forward check the decoded PSBT as the
/// move-in does: a PSBT that pays an address other than the one mr and Core agreed on, adds an
/// output, or spends other outputs than the swept ones is not kept (no step 2, T-VM's check
/// text); the honest PSBT still reaches step 2.
#[test]
fn scpp_continue_psbt_checked() {
    const FOREIGN: &str = "tb1qcx9zanxhty5avfx29364025ljm3kxtvs925s5v38ks03ut5x6g2qat8hrp";
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    // (kind, from epoch) as in scp_refresh_accept_deadline_only_when_acknowledged and
    // scpp_continue_target_hand_out.
    for (kind, e) in [(ActionKind::Refresh, 2_u64), (ActionKind::Move, 0)] {
        // (what the decoded PSBT pays, its inputs' amounts, whether step 2 shows)
        #[allow(clippy::type_complexity)]
        let cases: [(&[(&str, &str)], &[&str], bool); 6] = [
            (&[(TARGET, "0.00149859")], &["0.00150000"], true),
            (&[(FOREIGN, "0.00149859")], &["0.00150000"], false),
            (
                &[(TARGET, "0.00100000"), (FOREIGN, "0.00049859")],
                &["0.00150000"],
                false,
            ),
            (
                &[(TARGET, "0.00149859")],
                &["0.00150000", "0.00000000"],
                false,
            ),
            // r2 F1: the output short of the inputs less Core's fee.
            (&[(TARGET, "0.00100000")], &["0.00150000"], false),
            // r2 F1: the input's amount is not listunspent's (the sum balances).
            (&[(TARGET, "0.00159859")], &["0.00160000"], false),
        ];
        for (decoded, inputs, step2) in cases {
            let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
            let fake = e2_fake(&ask);
            let parent = format!("wsh(k0e{e})#aaaaaaaa");
            let outs = [send_support::out(1, 0, "0.00150000", 3, &[&parent])];
            let mut f = act_outs(
                &wallets,
                Vec::new(),
                &outs,
                (0, e),
                FirstEpoch::Epoch(2),
                FirstEpoch::Epoch(1),
                kind,
            );
            assert!(!f.a.edit_fee("1.5"));
            send_support::script_tip(&f.sc);
            f.sc.reply(Method::DeriveAddresses, json!([TARGET]));
            f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
            f.sc.reply_text(Method::ListUnspent, &unspent(&outs));
            send_support::script_built(&f.sc, "0.00000141", -1, decoded, inputs, "0.00000141");
            f.go(&fake).unwrap();
            let v = f.view();
            assert_eq!(
                f.a.at_step2(),
                step2,
                "{kind:?} from epoch {e}, decoded {decoded:?} over {inputs:?}: {:?}",
                v.result
            );
            if !step2 {
                assert_eq!(
                    v.result,
                    [refugium_view::variants::PSBT_CHECK_FAILED],
                    "{kind:?}: the check's text"
                );
                assert!(f.a.psbt().is_none(), "no PSBT is held");
            }
        }
    }
}

/// Bug hunt 2026-11-25 fix review r3 F1: Refresh the wait and Move forward check the PSBT bytes
/// they hold, not only `decodepsbt`'s account of them, which here always describes the honest
/// sweep to the target.
#[test]
fn scpp_continue_psbt_bytes_checked() {
    use bitcoin::{Amount, Transaction, TxOut};
    const FOREIGN: &str = "tb1qcx9zanxhty5avfx29364025ljm3kxtvs925s5v38ks03ut5x6g2qat8hrp";
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    let vin = send_support::fixture_vin(1);
    let other = Transaction {
        version: bitcoin::transaction::Version::TWO,
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![],
        output: vec![TxOut {
            value: Amount::from_sat(150_000),
            script_pubkey: send_support::coin_script(),
        }],
    };
    for (kind, e) in [(ActionKind::Refresh, 2_u64), (ActionKind::Move, 0)] {
        // (case, the PSBT bytes, whether step 2 shows)
        let cases: [(&str, Vec<u8>, bool); 4] = [
            (
                "honest",
                send_support::psbt_bytes(&vin, &[150_000], &[(TARGET, 149_859)], &[]),
                true,
            ),
            (
                "bytes pay another address",
                send_support::psbt_bytes(&vin, &[150_000], &[(FOREIGN, 149_859)], &[]),
                false,
            ),
            (
                "bytes hide a fee",
                send_support::psbt_bytes(&vin, &[150_000], &[(TARGET, 139_859)], &[]),
                false,
            ),
            (
                "non_witness_utxo of another transaction",
                send_support::psbt_bytes(
                    &vin,
                    &[150_000],
                    &[(TARGET, 149_859)],
                    &[Some(other.clone())],
                ),
                false,
            ),
        ];
        for (case, bytes, step2) in cases {
            let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
            let fake = e2_fake(&ask);
            let parent = format!("wsh(k0e{e})#aaaaaaaa");
            let outs = [send_support::out(1, 0, "0.00150000", 3, &[&parent])];
            let mut f = act_outs(
                &wallets,
                Vec::new(),
                &outs,
                (0, e),
                FirstEpoch::Epoch(2),
                FirstEpoch::Epoch(1),
                kind,
            );
            assert!(!f.a.edit_fee("1.5"));
            send_support::script_tip(&f.sc);
            f.sc.reply(Method::DeriveAddresses, json!([TARGET]));
            f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
            f.sc.reply_text(Method::ListUnspent, &unspent(&outs));
            send_support::script_funded_psbt(&f.sc, "0.00000141", -1, &bytes);
            send_support::script_decode(
                &f.sc,
                &[(TARGET, "0.00149859")],
                &["0.00150000"],
                "0.00000141",
            );
            f.go(&fake).unwrap();
            let v = f.view();
            assert_eq!(f.a.at_step2(), step2, "{kind:?}, {case}: {:?}", v.result);
            if !step2 {
                assert_eq!(
                    v.result,
                    [refugium_view::variants::PSBT_CHECK_FAILED],
                    "{kind:?}, {case}"
                );
                assert!(f.a.psbt().is_none(), "{case}: no PSBT is held");
            }
        }
    }
}

/// SP-11: an mr refusal leaves step 1 with that state's text, its fields and the acknowledgement
/// kept.
#[test]
fn scpp_continue_refusal_keeps_step1() {
    let wallets = e2_wallets(OPEN_WAIT);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let mut fake = e2_fake(&ask);
    fake.address = Some(Err("mr: epoch 0 is not handed out".to_owned()));
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &["wsh(k0e0)#aaaaaaaa"],
    )];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.edit_sentence(T_AC_22);
    send_support::script_tip(&f.sc);
    f.sc.reply(Method::DeriveAddresses, json!([TARGET]));
    f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    f.go(&fake).unwrap();
    let v = f.view();
    assert!(v.shown.is_some(), "mr's refusal under the buttons");
    assert_eq!(v.fee.text, "1.5", "the fee is kept");
    let field = v.block.unwrap().sentence.unwrap();
    assert_eq!(field.text, T_AC_22, "the acknowledgement is kept");
    assert!(v.cont.enabled, "Continue stays on");
    assert!(v.changed.is_none());
}

/// SP-11 (ruling R3): when Continue's reads leave the action off, nothing is handed out, step 1
/// is left, the held values are replaced, and T-AC-33 is not shown.
#[test]
fn scpp_continue_action_off_to_wallet() {
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &["wsh(k0e1)#aaaaaaaa"],
    )];
    let start = |kind: ActionKind| {
        let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
        let fake = e2_fake(&ask);
        let mut f = act_outs(
            &wallets,
            Vec::new(),
            &outs,
            (0, 1),
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            kind,
        );
        assert!(!f.a.edit_fee("1.5"));
        (ask, fake, f)
    };
    // Move forward, d none at Continue: Move forward is off with T-SD-10 afterwards.
    let (ask, fake, mut f) = start(ActionKind::Move);
    *ask.lock().unwrap() = (FirstEpoch::None, FirstEpoch::Epoch(1));
    f.script_continue(None);
    f.go(&fake).unwrap();
    assert!(fake.sent().is_empty());
    assert!(f.a.left(), "step 1 is left");
    assert!(f.view().changed.is_none(), "no T-AC-33");
    let actions = f.b.wallet_actions(&f.m, &f.node, 0, 1, "R");
    let mv = &actions.controls[3];
    assert!(!mv.enabled);
    assert_eq!(
        mv.line,
        "Every epoch of R has opened to your heirs or opens within 180 days, so mr names none of them for deposits."
    );
    // Refresh, d refused at Continue: off with T-WS-19.
    let (ask, fake, mut f) = start(ActionKind::Refresh);
    *ask.lock().unwrap() = (
        FirstEpoch::Refused("mr: x".to_owned()),
        FirstEpoch::Epoch(1),
    );
    f.a.set_tick(true);
    f.script_continue(None);
    f.go(&fake).unwrap();
    assert!(fake.sent().is_empty() && f.a.left());
    let actions = f.b.wallet_actions(&f.m, &f.node, 0, 1, "R");
    assert!(!actions.controls[2].enabled);
    assert!(
        actions.controls[2]
            .line
            .starts_with("Refugium Wallet cannot tell which epoch of R")
    );
    // Refresh of an inside-the-lead epoch with d none at Continue stays on: kind unchanged, the
    // request goes out with accept_deadline true, no T-AC-33.
    let (ask, fake, mut f) = start(ActionKind::Refresh);
    *ask.lock().unwrap() = (FirstEpoch::None, FirstEpoch::Epoch(1));
    f.a.set_tick(true);
    f.script_continue(Some((&outs, &["0.00150000"], "0.00149859")));
    f.go(&fake).unwrap();
    assert_eq!(fake.sent(), [(1, None, false, 180, true)]);
    assert!(!f.a.left());
    assert!(f.view().changed.is_none());
}

/// SP-11: a changed kind replaces refuge k's held values; step 1 opened again is drawn for them,
/// and its Continue (the sentence typed, o = 2 still) sends the request with no T-AC-33.
#[test]
fn scpp_continue_kind_changed_replaces_held() {
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let fake = e2_fake(&ask);
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &["wsh(k0e1)#aaaaaaaa"],
    )];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 1),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.set_tick(true);
    *ask.lock().unwrap() = (FirstEpoch::Epoch(2), FirstEpoch::Epoch(2));
    f.script_continue(None);
    f.go(&fake).unwrap();
    assert_eq!(f.view().changed, Some(T_AC_33));
    // Step 1 left for wallet (0, 1) and Refresh the wait pressed again: the open block, for o = 2.
    f.a.open(ActionKind::Refresh, 0, 1);
    assert!(!f.a.edit_fee("1.5"));
    let v = f.view();
    assert!(
        v.block
            .as_ref()
            .unwrap()
            .tick
            .as_ref()
            .is_some_and(|t| !t.ticked),
        "review the still-future height"
    );
    f.a.set_tick(true);
    f.script_continue(Some((&outs, &["0.00150000"], "0.00149859")));
    f.go(&fake).unwrap();
    assert_eq!(fake.sent(), [(1, None, false, 180, true)]);
    assert!(
        f.view().changed.is_none(),
        "no T-AC-33 on the second Continue"
    );
}

// ---- E3: step 2, "Save for signing" --------------------------------------------------------

const T_AC_31_LEAD: &str = "Back to ";
const T_AC_32: &str = "Back to What changes";
const M_WARNING: &str = "the deadline is near";

/// A refresh of wallet (0, 0) (open: the sentence typed), Continue run with a hand-out that
/// prints [`M_WARNING`]; step 2 holds the PSBT.
fn step2_fixture() -> (ActFx, FakeEpochs) {
    let wallets = e2_wallets(OPEN_WAIT);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let mut fake = e2_fake(&ask);
    fake.warnings = vec![M_WARNING.to_owned()];
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &["wsh(k0e0)#aaaaaaaa"],
    )];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.edit_sentence(T_AC_22);
    f.script_continue(Some((&outs, &["0.00150000"], "0.00149859")));
    f.go(&fake).unwrap();
    (f, fake)
}

/// SP-11 step 2: the Review shows the output, the fee, the inputs and "Not signed"; the one
/// output carries T-AC-30 (the target wallet's name), not the change mark; mr's panel holds the
/// lines the hand-out printed.
#[test]
fn scpp_action_step2_review() {
    let (f, _) = step2_fixture();
    let v = f.view();
    let s = v.step2.expect("step 2");
    assert_eq!(s.lines[0], "Inputs: 1, 0.00150000 sBTC");
    assert_eq!(
        s.lines[1],
        format!("{TARGET}: 0.00149859 sBTC (Owner and heir or emergency key, Origin)")
    );
    assert!(!s.lines[1].contains("change"), "not the change mark");
    assert_eq!(s.lines[2], "Fee: 0.00000141 sBTC");
    assert!(
        s.lines.last().unwrap().starts_with("Not signed."),
        "{:?}",
        s.lines
    );
    assert!(
        s.panel
            .panel()
            .lines()
            .iter()
            .any(|l| l.text.contains(M_WARNING)),
        "mr's lines"
    );
    assert_eq!(s.save_label, "Save unsigned PSBT…");
    assert!(s.saved.is_empty());
    assert_eq!(s.back, T_AC_32);
}

/// Canvas Q11 (board D6): step 2 has its own lead, the footer line, a Cancel; step 1's box
/// gains the line "Nothing moves until the signed transaction is sent and confirms." before
/// T-AC-16.
#[test]
fn c1_q11_step2_lead_footer_cancel_and_box_line() {
    let (f, _) = step2_fixture();
    let v = f.view();
    let s = v.step2.expect("step 2");
    assert_eq!(
        s.lead,
        "Save this transaction as an unsigned PSBT file, then sign it on your signer and send it with your own tools."
    );
    assert_eq!(
        s.footer,
        "Nothing moves until the signed transaction is sent and confirms."
    );
    assert_eq!(s.cancel_label, "Cancel");
    let paths = wait_dated();
    let f = act(
        &[(0, 1, &paths)],
        (0, 1),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let b = f.view().box_lines;
    assert_eq!(
        &b[b.len() - 2..],
        [
            "Nothing moves until the signed transaction is sent and confirms.".to_owned(),
            "Nothing changes until the transaction is signed and sent.".to_owned()
        ]
    );
}

/// Canvas Q11 (board D5): a Move forward from an open wallet says the heirs can spend these coins
/// now. The destination has its own spending conditions.
#[test]
fn c1_q11_move_lead_heirs_sentence() {
    // An open wallet (this fixture's label reads Open): the sentence closes the lead.
    let paths = OPEN_WAIT;
    let f = act(
        &[(0, 0, paths)],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Move,
    );
    assert!(
        f.view()
            .lead
            .ends_with(" Your heirs can spend these coins now."),
        "{}",
        f.view().lead
    );
    let mixed = act(
        &[(0, 0, "@0 any time; @1 each UTXO's confirmation + 10 blocks")],
        (0, 0),
        &[("0.00040000", 30), ("0.00110000", 2)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Move,
    );
    assert!(
        mixed
            .view()
            .lead
            .contains("can already spend 0.00040000 sBTC")
    );
    // A wallet still waiting: no sentence.
    let f = act(
        &[(
            0,
            0,
            "@0 any time; @1 each UTXO's confirmation + 52,560 blocks",
        )],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(0),
        ActionKind::Move,
    );
    assert!(!f.view().lead.contains("Your heirs"), "{}", f.view().lead);
}

/// SP-11 step 2 (send-actual-fee-rate R4): Move forward's Review shows the paid rate beside the
/// fee, from the same function as Send's (the desc, `decodepsbt`'s `tx.weight`).
#[test]
fn scpp_action_step2_fee_rate() {
    let paths = wait_dated();
    let wallets = e2_wallets(&paths);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let fake = e2_fake(&ask);
    let desc = "wsh(or_d(pk([9a6a2580/270028h/1h/0h/1/0]033919738faf405d3dd9906ede0a0b13942aa5e6ba1ce9906a5dd4b4cc08b24d98),and_v(v:pkh([5d388376/270028h/1h/1h/1/0]037aaef61941a909ec503895dcfd334918ae62138361f3224d328348c0bc06de18),after(1260000))))#shklljz2";
    // Bind the descriptor to the same fixture coin in both replies.
    let script = desc
        .parse::<miniscript::Descriptor<miniscript::DefiniteDescriptorKey>>()
        .unwrap()
        .script_pubkey();
    let outs = [
        send_support::out_desc(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"], Some(desc)).replace(
            &send_support::coin_script().to_hex_string(),
            &script.to_hex_string(),
        ),
    ];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.set_tick(true);
    send_support::script_tip(&f.sc);
    f.sc.reply(Method::DeriveAddresses, json!([TARGET]));
    f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    f.sc.reply_text(Method::ListUnspent, &unspent(&outs));
    let outputs = [(TARGET, "0.00149791")];
    let inputs = ["0.00150000"];
    let mut p =
        miniscript::bitcoin::Psbt::deserialize(&send_support::fixture_psbt(&outputs, &inputs))
            .unwrap();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script;
    send_support::script_funded_psbt(&f.sc, "0.00000209", -1, &p.serialize());
    send_support::script_decode_weight(&f.sc, &outputs, &inputs, "0.00000209", Some(376));
    f.go(&fake).unwrap();
    let s = f.view().step2.expect("step 2");
    assert_eq!(s.lines[2], "Fee: 0.00000209 sBTC (1.595 sat/vB)");
}

#[test]
fn scpp_action_step2_no_rate_without_any_time_part() {
    let paths = wait_dated().replace("@0 any time; ", "");
    assert!(!paths.contains("any time"));
    let wallets = e2_wallets(&paths);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let fake = e2_fake(&ask);
    let desc = "wsh(or_d(pk([9a6a2580/270028h/1h/0h/1/0]033919738faf405d3dd9906ede0a0b13942aa5e6ba1ce9906a5dd4b4cc08b24d98),and_v(v:pkh([5d388376/270028h/1h/1h/1/0]037aaef61941a909ec503895dcfd334918ae62138361f3224d328348c0bc06de18),after(1260000))))#shklljz2";
    let script = desc
        .parse::<miniscript::Descriptor<miniscript::DefiniteDescriptorKey>>()
        .unwrap()
        .script_pubkey();
    let outs = [
        send_support::out_desc(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"], Some(desc)).replace(
            &send_support::coin_script().to_hex_string(),
            &script.to_hex_string(),
        ),
    ];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.set_tick(true);
    send_support::script_tip(&f.sc);
    f.sc.reply(Method::DeriveAddresses, json!([TARGET]));
    f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    f.sc.reply_text(Method::ListUnspent, &unspent(&outs));
    let outputs = [(TARGET, "0.00149791")];
    let inputs = ["0.00150000"];
    let mut p =
        miniscript::bitcoin::Psbt::deserialize(&send_support::fixture_psbt(&outputs, &inputs))
            .unwrap();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script;
    send_support::script_funded_psbt(&f.sc, "0.00000209", -1, &p.serialize());
    send_support::script_decode_weight(&f.sc, &outputs, &inputs, "0.00000209", Some(376));
    f.go(&fake).unwrap();
    let s = f.view().step2.expect("step 2");
    assert_eq!(s.lines[2], "Fee: 0.00000209 sBTC");
}

/// SP-11 step 2: after a save, "Saved to <path>.", T-SD-07 and T-AC-31; before a save T-AC-32
/// and Esc return to step 1 with the fields and acknowledgement kept and the PSBT dropped; after
/// a save the way back opens wallet (k, e).
#[test]
fn scpp_action_save_lines() {
    use refugium_view::action::Back;
    use refugium_view::create::SaveResult;
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("refugium-view-e3-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    // Before a save: back drops the PSBT, keeps the rest.
    let (mut f, _) = step2_fixture();
    assert!(f.a.at_step2() && f.a.psbt().is_some());
    assert_eq!(f.a.back(), Back::Step1);
    assert!(
        !f.a.at_step2() && f.a.psbt().is_none(),
        "the PSBT is dropped"
    );
    let v = f.view();
    assert!(v.step2.is_none());
    assert_eq!(v.fee.text, "1.5", "the fee is kept");
    assert_eq!(
        v.block.unwrap().sentence.unwrap().text,
        T_AC_22,
        "the acknowledgement is kept"
    );
    assert_eq!(
        f.a.save(&home.join("none.psbt"), false),
        SaveResult::NothingToSave
    );
    // After a save.
    let (mut f, _) = step2_fixture();
    let path = f.a.save_dialog_path(&home);
    assert_eq!(path, home.join("unsigned.psbt"));
    let _ = std::fs::remove_file(&path);
    assert_eq!(f.a.save(&path, false), SaveResult::Saved);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        f.a.psbt().unwrap(),
        "the PSBT's bytes"
    );
    let s = f.view().step2.unwrap();
    assert_eq!(s.saved[0], format!("Saved to {}.", path.display()));
    assert_eq!(
        s.saved[1],
        "A PSBT you build before this one confirms spends the same coins: only one of them can confirm."
    );
    assert_eq!(s.back, format!("{T_AC_31_LEAD}Origin"), "T-AC-31");
    assert_eq!(f.a.save(&path, false), SaveResult::AskReplace);
    assert_eq!(f.a.back(), Back::Wallet);
    assert!(!f.a.at_step2());
}

/// rw#143 review s1 I1: a Continue on wallet (0, 0) whose result arrives after the
/// holder left (Esc) and opened Refresh the wait on wallet (0, 2) must not show (0, 0)'s PSBT as
/// step 2 of (0, 2)'s action.
#[test]
fn scpp_continue_result_after_reopen() {
    let wallets = e2_wallets(OPEN_WAIT);
    let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
    let fake = e2_fake(&ask);
    let outs = [
        send_support::out(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"]),
        send_support::out(2, 0, "0.00070000", 3, &["wsh(k0e2)#aaaaaaaa"]),
    ];
    let mut f = act_outs(
        &wallets,
        Vec::new(),
        &outs,
        (0, 0),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    f.a.edit_sentence(T_AC_22);
    f.script_continue(Some((&outs[..1], &["0.00150000"], "0.00149859")));
    let call = f.a.begin_continue(&f.b, &f.m, &mut f.node).unwrap();
    // The holder pressed Esc (the job keeps running) and opened Refresh the wait on (0, 2).
    f.a.open(ActionKind::Refresh, 0, 2);
    // ... and then again on (0, 0), whose step 1 has the typed sentence: the result is the
    // earlier opening's, though the wallet is the same.
    f.a.open(ActionKind::Refresh, 0, 0);
    f.a.edit_sentence(T_AC_22);
    let mut core = f.sc.clone();
    let done = big(|| refugium_view::action::run_continue(call, &mut core, &CLOCK, &fake));
    f.a.finish_continue(&mut f.b, &f.m, &mut f.node, done);
    assert!(
        !f.a.at_step2(),
        "a late PSBT shows as step 2 of the action opened after it"
    );
    assert!(
        !f.a.left(),
        "a late result closed the action opened after it"
    );
    let kept =
        f.a.view(&f.b, &f.m, &f.node)
            .and_then(|v| v.block)
            .and_then(|b| b.sentence)
            .map(|s| s.text);
    assert_eq!(
        kept.as_deref(),
        Some(T_AC_22),
        "a late result cleared the new step 1's sentence"
    );
}

/// Another wallet is opened while a Continue runs: its end shows no PSBT and closes nothing there,
/// and the node is free. The same end counts while the wallet stays open.
#[test]
fn left_wallet_continue() {
    for left in [false, true] {
        let wallets = e2_wallets(OPEN_WAIT);
        let ask = Arc::new(Mutex::new((FirstEpoch::Epoch(2), FirstEpoch::Epoch(1))));
        let fake = e2_fake(&ask);
        let outs = [
            send_support::out(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"]),
            send_support::out(2, 0, "0.00070000", 3, &["wsh(k0e2)#aaaaaaaa"]),
        ];
        let mut f = act_outs(
            &wallets,
            Vec::new(),
            &outs,
            (0, 0),
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            ActionKind::Refresh,
        );
        assert!(!f.a.edit_fee("1.5"));
        f.a.edit_sentence(T_AC_22);
        f.script_continue(Some((&outs[..1], &["0.00150000"], "0.00149859")));
        let call = f.a.begin_continue(&f.b, &f.m, &mut f.node).unwrap();
        if left {
            assert!(f.m.from_draft(&watch_support::restore_set_untied().to_draft()));
        }
        let mut core = f.sc.clone();
        let done = big(|| refugium_view::action::run_continue(call, &mut core, &CLOCK, &fake));
        f.a.finish_continue(&mut f.b, &f.m, &mut f.node, done);
        assert_eq!(f.a.at_step2(), !left, "a PSBT of the wallet that was left");
        assert!(!f.a.left(), "it closed the open wallet's action");
        assert_eq!(f.node.running(), None);
    }
}

/// rw#143 review s1 I2: a Send Build from wallet (0, 0) whose result arrives
/// after the holder went Back and opened Send on wallet (0, 2) must not show (0, 0)'s PSBT as
/// (0, 2)'s Review.
#[test]
fn scpp_send_result_after_reopen() {
    let descs = [(0, 0), (0, 2)]
        .iter()
        .flat_map(|&(k, e)| send_descs(k, e))
        .collect();
    let outs = [
        send_support::out(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"]),
        send_support::out(2, 0, "0.00070000", 3, &["wsh(k0e2)#aaaaaaaa"]),
    ];
    let (mut s, b, m, mut node, sc) = send_support::watching_set(descs, &outs);
    s.open_wallet(&b, &m, &node, 0, 0);
    assert!(!s.edit_pay_to(send_support::PAY));
    assert!(!s.edit_amount("0.001"));
    assert!(!s.edit_fee("1.5"));
    script_d2(&sc, (0, 0), true);
    let mut fake = FakeEpochs::new(|_, lead| {
        if lead == 180 {
            FirstEpoch::Epoch(2)
        } else {
            FirstEpoch::Epoch(1)
        }
    });
    fake.core = Some(sc.clone());
    fake.address = Some(Ok(CHANGE.to_owned()));
    let call = s.begin_build(&b, &m, &mut node).unwrap();
    s.drop_result();
    s.open_wallet(&b, &m, &node, 0, 2);
    let mut core = sc.clone();
    let done = big(|| refugium_view::send::run_build(call, &mut core, &CLOCK, &fake));
    s.finish_build(&mut node, done);
    let v = send_support::view(&s, &b, &m, &node);
    assert!(v.review.is_none(), "(0, 0)'s PSBT shows on Send of (0, 2)");
    assert!(
        v.fallback.is_none(),
        "(0, 0)'s fallback block shows on Send of (0, 2)"
    );
}

/// W-I6 (walk I): leaving Send by Esc, Back or the crumb drops what it built and what was typed
/// (SP-5). Unasserted: `fallback` (needs a Build with no deposit epoch), `ismine`, `sum_short`,
/// `pay_to_invalid`.
#[test]
fn walk_i6_leaving_send_drops_what_was_typed() {
    let descs = send_descs(0, 0);
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &["wsh(k0e0)#aaaaaaaa"],
    )];
    let (mut s, b, m, node, _sc) = send_support::watching_set(descs, &outs);
    s.open_wallet(&b, &m, &node, 0, 0);
    assert!(!s.edit_pay_to(send_support::PAY));
    assert!(!s.edit_amount("0.001"));
    assert!(!s.edit_fee("1.5"));
    s.set_everything(true);
    s.drop_result();
    let v = send_support::view(&s, &b, &m, &node);
    assert_eq!(v.pay_to.text, "", "Pay to");
    assert_eq!(v.amount.text, "", "Amount");
    assert_eq!(v.fee.text, "", "Fee rate");
    assert!(!v.everything, "Send everything");
}

#[test]
fn rr_two_floors_only_the_earliest_date_is_reached() {
    let two = "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks; @1 from 2040-01-01 and each UTXO's confirmation + 100 blocks";
    let w = Wal::new(two)
        .coins(&[(150_000u64, 10u64)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    assert!(
        w.screen()
            .card
            .iter()
            .all(|l| !l.contains("open to your heirs at")),
        "canvas S-9: an open epoch names no future heir block in its card: {:?}",
        w.screen().card
    );
}

/// SP-2 Unordered locks, "the reached one for separate parts" (architect c3a-item7-1124; reverses the rw#143 I-A pin of h + N).
#[test]
fn rr_date_only_part_beside_a_wait_opens_now_when_reached() {
    let w = Wal::new(WAIT_CAL)
        .coins(&[(150_000u64, 10u64)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    let s = w.screen();
    assert!(
        s.card.iter().all(|l| !l.contains("open to your heirs at")),
        "canvas S-9: an open epoch names no future heir block in its card: {:?}",
        s.card
    );
    assert_eq!(s.rows, vec![sbtc(150_000)], "T-WS-13 with no block");
}

/// Confirm picture, rows 1 and 3 (Brian 2026-11-21: the fee is an ESTIMATE): step 1 of Refresh
/// draws Before / Same wallet / After and the Details table; with no valid rate the fee rows say
/// where the exact amount is shown.
#[test]
fn confirm_picture_refresh_step1() {
    let paths = wait_dated();
    let mut f = act(
        &[(0, 1, &paths), (0, 2, &paths)],
        (0, 1),
        &[("0.00100000", 3), ("0.00050000", 5)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let v = f.view();
    let p = v.picture.expect("the picture");
    assert_eq!(p.before_head, "Before, oldest coins");
    assert_eq!(p.into_head, "Same wallet");
    assert_eq!(p.into_epoch, "Epoch I");
    assert_eq!(p.into_amount, "0.00150000 sBTC");
    assert_eq!(p.after_head, "After, every coin");
    assert!(p.after.ring && p.after.arc == Some(1000));
    assert_eq!(p.after.small, "of 12 months left");
    let labels: Vec<&str> = v.details.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Coins refreshed, 2 deposits",
            "Network fee, paid from these coins",
            "Stays in this wallet",
            "Opens to your heirs",
            "Deposits"
        ]
    );
    assert_eq!(v.details[0].value, "0.00150000 sBTC");
    assert_eq!(v.details[1].value, "Shown at the next step");
    assert_eq!(v.details[2].value, "0.00150000 sBTC minus the network fee");
    assert_eq!(
        v.details[4].value,
        "Your 2 deposits become 1, with one wait"
    );
    // A typed rate does not change the picture; the fake descriptor gives no size, so the
    // estimate stays unknown.
    assert!(!f.a.edit_fee("1.5"));
    assert_eq!(f.view().details[1].value, "Shown at the next step");
}

/// Confirm picture, row 2: Move forward draws Before / New wallet / After with the epoch tiles
/// and the moved amount.
#[test]
fn confirm_picture_move_step1() {
    let paths = wait_dated();
    let f = act(
        &[(0, 1, &paths), (0, 2, &paths)],
        (0, 1),
        &[("0.00100000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Move,
    );
    let v = f.view();
    let p = v.picture.expect("the picture");
    assert_eq!(p.before_head, "Before, in Epoch I");
    assert_eq!(p.into_head, "Into");
    assert_eq!(p.into_epoch, "Epoch II");
    assert_eq!(p.into_amount, "0.00100000 sBTC");
    assert_eq!(p.after_head, "After, in Epoch II");
    let labels: Vec<&str> = v.details.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels[0], "Coins moved, from Epoch I");
    assert_eq!(labels[2], "Arrives in Epoch II");
    assert_eq!(*labels.last().unwrap(), "After this, the Epoch I cell");
}

// ---- wallet visuals: total, deposit lanes, Activity, who-can-spend (boards D3, D4) -------

/// D3 "This wallet": the wallet's own coins, confirmed and unconfirmed, with the unit.
#[test]
fn wv_total_is_the_wallets_coins() {
    let s = Wal::new(WAIT_ONLY)
        .coins(&[(20_000_000, 10), (15_000_000, 5), (1_000, 0)])
        .screen();
    assert_eq!(s.total, sbtc(35_001_000));
}

/// D3 "Each deposit's wait": one lane per coin, the oldest first and marked, the bar from its
/// arrival to its opening on an axis a year of blocks wide either side of today (0.5).
#[test]
fn wv_lanes_one_per_coin_oldest_first() {
    let s = Wal::new(WAIT_ONLY)
        .coins(&[(15_000_000, 5), (20_000_000, 10), (1_000, 0)])
        .screen();
    assert_eq!(s.lanes.len(), 3);
    assert_eq!(s.lanes[0].amount, sbtc(20_000_000));
    assert!(s.lanes[0].oldest && !s.lanes[1].oldest && !s.lanes[2].oldest);
    assert_eq!(s.lanes[2].amount, sbtc(1_000), "unconfirmed last");
    assert!(s.lanes[0].bar && s.lanes[1].bar && !s.lanes[2].bar);
    assert!(
        s.lanes[0].x0 < 0.5 && s.lanes[0].x0 > 0.49,
        "{}",
        s.lanes[0].x0
    );
    assert!(
        s.lanes[0].x1 > 0.99 && s.lanes[0].x1 <= 1.0,
        "{}",
        s.lanes[0].x1
    );
    assert!(s.lanes[0].x0 < s.lanes[1].x0, "older arrived earlier");
    assert_eq!(
        s.lanes[0].note, s.rows[2],
        "a lane's note is the coin's own row text"
    );
}

/// Board D3 (B6): a lane warns only while its own coin's opening is ahead and inside the lead.
#[test]
fn wv_lane_near_opening() {
    // Opens after 52,560 blocks; the lead is 25,920.
    let s = Wal::new(WAIT_ONLY)
        .coins(&[(1_000, 60_000), (2_000, 40_000), (3_000, 10)])
        .screen();
    let near: Vec<bool> = s.lanes.iter().map(|l| l.near).collect();
    assert_eq!(near, [false, true, false], "due, near, far");
}

/// A date wallet draws no deposit lanes.
#[test]
fn wv_date_wallet_has_no_lanes() {
    let s = Wal::new(DATE_H).coins(&[(5_000_000, 3)]).screen();
    assert!(s.lanes.is_empty());
}

/// D3/D4 Activity: newest first; WHEN, WHAT (block), AMOUNT and OPENS.
#[test]
fn wv_activity_rows_with_opens() {
    let w = Wal::new(WAIT_ONLY);
    let s = Wal::new(WAIT_ONLY)
        .coins(&[(20_000_000, 10), (15_000_000, 5), (1_000, 0)])
        .screen();
    assert_eq!(s.activity.len(), 3);
    assert_eq!(s.activity[0].amount, sbtc(1_000), "unconfirmed first");
    assert_eq!(s.activity[0].block, "");
    assert_eq!(s.activity[0].opens, "");
    assert_eq!(s.activity[1].amount, sbtc(15_000_000));
    assert_eq!(s.activity[1].block, "block 999,996");
    // H1 (Brian 2026-11-24): the short cell reads "block H, about Mon YYYY"; its hover text is mr's full form.
    assert_eq!(s.activity[1].opens, w.about(999_996 + 52_560));
    assert_eq!(s.activity[1].opens_hover, w.when(999_996 + 52_560));
    assert!(
        s.activity[1].opens.contains(", about "),
        "{:?}",
        s.activity[1].opens
    );
    assert_eq!(s.activity[0].opens_hover, "", "no hover without an opening");
    assert_eq!(s.activity[2].block, "block 999,991");
    assert_eq!(s.activity[2].when, "10 confirmations");
    assert_eq!(s.activity[1].when, "5 confirmations");
}

/// W-A2-2: the list names coins, not receipts: a payment's change or a moved coin is not "Received".
#[test]
fn w_a2_2_activity_rows_are_coins_not_receipts() {
    let s = Wal::new(WAIT_ONLY)
        .coins(&[(15_000_000, 5), (1_000, 0)])
        .screen();
    assert_eq!(s.activity[0].what, "Coin, unconfirmed");
    assert_eq!(s.activity[1].what, "Coin");
    assert_eq!(s.activity_heading, "Activity");
    assert_eq!(
        s.activity_note,
        "Each row is a coin you hold now. Payments and moves out of this wallet are not listed."
    );
}

/// D4 Activity on a date wallet: Opens is the epoch date, or "open" when the epoch is open.
#[test]
fn wv_activity_opens_on_a_date_wallet() {
    let w = Wal::new(DATE_H);
    let s = Wal::new(DATE_H).coins(&[(5_000_000, 3)]).screen();
    assert_eq!(s.activity[0].opens, w.about(1_260_000));
    assert_eq!(
        s.activity[0].opens_hover,
        w.when(1_260_000),
        "H1: the range on hover"
    );
    let s = Wal::new(DATE_H)
        .at(1_300_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .coins(&[(5_000_000, 3)])
        .screen();
    assert_eq!(s.activity[0].opens, "open");
}

/// D4 "Who can spend, and from when": the plain line's pairs, on a date wallet only.
#[test]
fn wv_who_can_spend_table() {
    let s = Wal::new(DATE_H).screen();
    assert_eq!(s.who.len(), 2, "{:?}", s.who);
    assert_eq!(s.who[0].1, "any time");
    assert!(Wal::new(WAIT_ONLY).screen().who.is_empty());
}

/// C3f G2-W8 (board D4): the date card's tile caption, the who-can-spend lead and its rows by the board's words.
#[test]
fn c3f_g2_w8_date_card_caption_lead_rows() {
    // Epoch 0, takes deposits, date ahead (board D4 Epoch II's shape).
    let w = Wal::new(DATE_H);
    let s = w.screen();
    assert_eq!(s.tile_caption, w.about(1_260_000), "tile caption");
    assert_eq!(s.tile_state, "opens to your heirs");
    assert_eq!(
        s.who_lead,
        "Every coin in this wallet shares one date, and so does every coin you send here."
    );
    assert_eq!(s.who.len(), 2, "{:?}", s.who);
    assert_eq!(
        s.who[0],
        ("You, with your keys".to_owned(), "any time".to_owned())
    );
    assert_eq!(
        s.who[1],
        (
            "Your heirs".to_owned(),
            format!("from {}", w.about(1_260_000))
        )
    );
    // An epoch that does not take deposits: the lead is the shared date alone (board D4 Epoch I).
    let s = Wal::new(DATE_H)
        .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2))
        .screen();
    assert_eq!(s.who_lead, "Every coin in this wallet shares one date.");
    // Open (board D4 Origin): "opened", "since", and the third row.
    let s = Wal::new(DATE_H)
        .at(1_300_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    assert_eq!(s.tile_state, "opened to your heirs");
    assert_eq!(s.who_lead, "Every coin in this wallet shares one date.");
    assert_eq!(s.who.len(), 3, "{:?}", s.who);
    assert!(
        s.who[1].1.starts_with("since block 1,260,000, about "),
        "{:?}",
        s.who
    );
    assert_eq!(
        s.who[2],
        (
            "Coins sent here later".to_owned(),
            "open to your heirs at once".to_owned()
        )
    );
    // A wait wallet has none of these.
    let s = Wal::new(WAIT_ONLY).screen();
    assert!(s.tile_caption.is_empty() && s.who_lead.is_empty());
}

/// C3f G2-W10 (board D3): the wait card's lanes say the ring follows the oldest coins.
#[test]
fn c3f_g2_w10_lanes_caption() {
    let s = Wal::new(WAIT_ONLY).coins(&[(5_000_000, 3)]).screen();
    assert_eq!(s.lanes_caption, "The ring follows the oldest coins here.");
    assert!(
        Wal::new(WAIT_ONLY).screen().lanes_caption.is_empty(),
        "no coins, no lanes"
    );
    assert!(Wal::new(DATE_H).screen().lanes_caption.is_empty());
}

/// C3f G3-N18 (board R5): the open epoch whose own opening is a calendar date (no height) also gets the second
/// sentence, in the date's own form.
#[test]
fn c3f_g3_n18_open_epoch_wait_card_calendar_date() {
    let s = Wal::new(WAIT_CAL)
        .at(1_300_000)
        .coins(&[(150_000u64, 48_181)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    assert_eq!(
        s.card,
        vec![
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait. Origin itself opened to Heir 2 on 2033-05-18, so the wait no longer holds Heir 2 back."
                .to_owned()
        ]
    );
}

/// A wait wallet whose coins a date inside the lead can open (a calendar date not reached, or a
/// calendar floor) says Move soon, with no arc and no blocks left; a plain wait in the same
/// epoch still says Plenty of time (architect rw169 Q1).
#[test]
fn wv_state_word_move_soon_when_a_date_inside_the_lead_opens_the_coins() {
    use refugium_view::dashboard::grid::Tag;
    let at = |paths: &str, conf: u64| {
        let f = act(
            &e2_wallets(paths),
            (0, 0),
            &[("0.00150000", conf)],
            FirstEpoch::Epoch(1),
            FirstEpoch::Epoch(0),
            ActionKind::Refresh,
        );
        let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
        let v = s.visual.expect("a picture");
        (v.state(), v.tag, v.left, v.arc)
    };
    // The oldest coin's wait has ended; the floor 2026-10-05 is two days after the tip.
    let floor = "@0 any time; @1 from 2026-10-05 and each UTXO's confirmation + 52,560 blocks";
    assert_eq!(
        at(floor, 60_000),
        ("Move soon", Some(Tag::MoveSoon), String::new(), None),
        "floor two days away"
    );
    // The wallet's calendar date 2026-10-05 comes before the coin's wait ends (inside the lead).
    let cal = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2026-10-05";
    assert_eq!(
        at(cal, 3),
        ("Move soon", Some(Tag::MoveSoon), String::new(), None),
        "calendar date two days away"
    );
    // A plain wait in the same epoch: nothing opens the coins inside the lead.
    let (state, tag, left, _) = at(
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks",
        3,
    );
    assert_eq!(
        (state, tag, left.as_str()),
        ("Plenty of time", Some(Tag::Funded), "52,558")
    );
}

/// Activity's Opens names a calendar date that may open the coin first (SP-2 Unordered locks:
/// until one is reached the texts name both; the card's T-WS-24 / T-WS-30), not only the height.
#[test]
fn wv_activity_opens_names_a_calendar_date_that_comes_first() {
    let both = "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2027-01-01";
    let s = Wal::new(both).coins(&[(5_000_000, 3)]).screen();
    assert!(s.card[0].contains("2027-01-01"), "{:?}", s.card);
    let o = &s.activity[0].opens;
    assert!(
        o.starts_with("block 1,260,000, about ")
            && o.ends_with(" or on 2027-01-01, whichever comes first"),
        "date wallet: {o:?}"
    );
    assert!(
        s.activity[0]
            .opens_hover
            .starts_with("block 1,260,000, estimated between "),
        "{:?}",
        s.activity[0].opens_hover
    );
    let s =
        Wal::new("@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2026-10-05")
            .coins(&[(5_000_000, 3)])
            .screen();
    assert!(
        s.card.iter().any(|c| c.contains("2026-10-05")),
        "{:?}",
        s.card
    );
    let o = &s.activity[0].opens;
    assert!(
        o.starts_with("block ") && o.ends_with(" or on 2026-10-05, if that comes first"),
        "wait wallet: {o:?}"
    );
}

/// The picture follows the cell's first coins, a hidden variant's included (GR-17.2); then no
/// lane of this wallet is captioned as the ring's (architect rw169 Q2).
#[test]
fn wv_ring_and_lanes_agree_when_a_variant_holds_the_first_coins() {
    let paths = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks";
    let vlabel = format!(
        "member (0, 1) [card 0011aabb]: chain 0, change chain 1; {paths}; shape 0 (id 01020300)"
    );
    let extra = vec![
        send_support::wd(&vlabel, "wsh(k0e0v1)#aaaaaaaa", false),
        send_support::wd("", "wsh(k0e0v1c)#aaaaaaab", true),
    ];
    let outs = [
        send_support::out(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"]),
        send_support::out(2, 0, "0.00070000", 40_000, &["wsh(k0e0v1)#aaaaaaaa"]),
    ];
    let f = act_outs(
        &e2_wallets(paths),
        extra,
        &outs,
        (0, 0),
        FirstEpoch::Epoch(0),
        FirstEpoch::Epoch(0),
        ActionKind::Refresh,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
    assert_eq!(s.total, sbtc(150_000), "the wallet's own coins");
    let v = s.visual.expect("a picture");
    assert_eq!(
        (v.state(), v.left.as_str()),
        ("Refresh soon", "12,561"),
        "the variant's first coins"
    );
    assert!(
        s.lanes.iter().all(|l| !l.oldest),
        "no lane is the ring's: {:?}",
        s.lanes
    );
}

/// The picture's state word: a wait wallet's Funded is "Plenty of time" only when nothing opens
/// its coins inside the lead (`plenty`), else "Funded"; a date wallet's is the grid's own word;
/// Refresh soon, Move soon, Open to heir pass through; Empty shows nothing.
#[test]
fn wv_state_words() {
    use refugium_view::dashboard::grid::Tag;
    use refugium_view::wallet::Visual;
    let v = |is_wait, tag, plenty| Visual {
        is_wait,
        arc: None,
        amber: false,
        tag,
        left: String::new(),
        ring_n: String::new(),
        ring_of: String::new(),
        plenty,
    };
    assert_eq!(v(true, Some(Tag::Funded), true).state(), "Plenty of time");
    assert_eq!(v(true, Some(Tag::Funded), false).state(), "Funded");
    assert_eq!(v(false, Some(Tag::Funded), false).state(), "Funded");
    assert_eq!(
        v(true, Some(Tag::RefreshSoon), false).state(),
        "Refresh soon"
    );
    assert_eq!(v(true, Some(Tag::MoveSoon), false).state(), "Move soon");
    assert_eq!(v(false, Some(Tag::MoveSoon), false).state(), "Move soon");
    assert_eq!(
        v(true, Some(Tag::OpenToHeir), false).state(),
        "Open to heir"
    );
    assert_eq!(
        v(false, Some(Tag::OpenToHeir), false).state(),
        "Open to heir"
    );
    assert_eq!(v(true, Some(Tag::Empty), false).state(), "");
    assert_eq!(v(true, None, false).state(), "");
}

/// The wallet picture of a plain 52,560-block wait wallet whose oldest coin has `conf`
/// confirmations (the tip is the fixture's).
fn c1_visual(conf: u64) -> refugium_view::wallet::Visual {
    let f = act(
        &e2_wallets("@0 any time; @1 each UTXO's confirmation + 52,560 blocks"),
        (0, 0),
        &[("0.00150000", conf)],
        FirstEpoch::Epoch(1),
        FirstEpoch::Epoch(0),
        ActionKind::Refresh,
    );
    f.b.wallet_screen(&f.m, &f.node, 0, 0, "R")
        .expect("screen")
        .visual
        .expect("a picture")
}

/// B1 (Brian 2026-12-23): the wallet picture's warning colour follows its state tag, every state.
#[test]
fn wv_visual_colour_follows_tag() {
    use refugium_view::dashboard::grid::Tag;
    for (conf, tag) in [
        (10, Tag::Funded),
        (40_000, Tag::RefreshSoon),
        (60_000, Tag::OpenToHeir),
    ] {
        let v = c1_visual(conf);
        assert_eq!(v.tag, Some(tag), "{conf} confirmations");
        assert_eq!(v.amber, tag != Tag::Funded, "{tag:?}");
    }
    // A date inside the lead: Move soon, with no arc.
    let f = act(
        &e2_wallets("@0 any time; @1 from 2026-10-05 and each UTXO's confirmation + 52,560 blocks"),
        (0, 0),
        &[("0.00150000", 60_000)],
        FirstEpoch::Epoch(1),
        FirstEpoch::Epoch(0),
        ActionKind::Refresh,
    );
    let v =
        f.b.wallet_screen(&f.m, &f.node, 0, 0, "R")
            .expect("screen")
            .visual
            .expect("a picture");
    assert_eq!((v.tag, v.amber), (Some(Tag::MoveSoon), true));
}

/// Canvas Q12: the ring's centre is "<n>" over "of <M> months left" (n = months left rounded up,
/// 1 to M); the blocks stay in `left`, which the sentence under the ring uses.
#[test]
fn c1_q12_wallet_ring_centre_months() {
    let v = c1_visual(3);
    assert_eq!(v.left, "52,558");
    assert_eq!(
        (v.ring_n.as_str(), v.ring_of.as_str()),
        ("12", "of 12 months left")
    );
    let v = c1_visual(26_281);
    assert_eq!(
        (v.ring_n.as_str(), v.ring_of.as_str()),
        ("6", "of 12 months left")
    );
}

/// Canvas Q14: an open wallet's picture is an amber ring with a solid centre dot (`dot()`), no
/// arc and no figure; a wait still running has no dot.
#[test]
fn c1_q14_open_to_heir_glyph_dot() {
    let v = c1_visual(60_000);
    assert!(
        v.dot() && v.arc.is_none() && v.ring_n.is_empty() && v.ring_of.is_empty(),
        "{v:?}"
    );
    assert!(!c1_visual(3).dot());
}

/// D4 Activity Opens on a calendar-dated date wallet is its date.
#[test]
fn wv_activity_opens_on_a_calendar_wallet() {
    let s = Wal::new(DATE_CAL).coins(&[(5_000_000, 3)]).screen();
    assert_eq!(s.activity[0].opens, "2033-05-18");
}

/// W-A1 (architect ruling): an epoch-axis card whose kept export holds epoch 0 only (d = o = 0):
/// Move forward off with T-AC-43, not T-AC-08; Refresh's T-AC-05 without its last sentence (W-A2).
#[test]
fn scp_move_forward_off_target_beyond_export() {
    let wallets = [(0usize, 0u64, DATE_H)];
    let f = act(
        &wallets,
        (0, 0),
        &[("0.75000000", 3)],
        FirstEpoch::Epoch(0),
        FirstEpoch::Epoch(0),
        ActionKind::Move,
    );
    let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, 0, "R"));
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (
            false,
            "Epoch I (epoch 1 in mr) lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet."
        ),
        "T-AC-43"
    );
    assert_eq!(
        (v[2].1, v[2].2.as_str()),
        (
            false,
            "R opens by date, so there is no wait to start again."
        ),
        "T-AC-05 without its last sentence while Move forward is off"
    );
}

/// W-A1 (architect ruling): Move forward is on only when the kept export lists wallet (k, t):
/// from (0, 1) with d = 0 the target is 2, which the export (epochs 0 and 1) does not list.
#[test]
fn scp_move_forward_target_must_be_listed() {
    let wallets = [(0usize, 0u64, DATE_H), (0, 1, DATE_H)];
    // Tip 700,000: mr hands out epoch 1 at most, so epoch 2 is beyond whatever the export lists.
    let f = act_tip(&wallets, (0, 1), 700_000);
    let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, 1, "R"));
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (
            false,
            "Epoch II (epoch 2 in mr) lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet."
        ),
        "T-AC-43"
    );
    // From (0, 0) the target 1 is listed: on with T-AC-07, and T-AC-05 keeps its last sentence.
    let f = act_tip(&wallets, (0, 0), 700_000);
    let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, 0, "R"));
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (
            true,
            "Your coins go to Epoch I (epoch 1 in mr), the next epoch, with a later date."
        ),
        "T-AC-07"
    );
    assert_eq!(
        (v[2].1, v[2].2.as_str()),
        (
            false,
            "R opens by date, so there is no wait to start again. Move forward moves these coins to a later date."
        ),
        "T-AC-05 whole while Move forward is on"
    );
}

/// W-A1 (architect ruling): the due note names the move only when Move forward has a target
/// (the kept export lists wallet (k, t)): from (0, 1) with d = 0, target 2 unlisted: T-WS-27.
#[test]
fn scp_due_note_target_must_be_listed() {
    let paths = wait_dated();
    let wallets = [(0usize, 0u64, paths.as_str()), (0, 1, paths.as_str())];
    let f = act(
        &wallets,
        (0, 1),
        &[("0.75000000", 60_000)],
        FirstEpoch::Epoch(0),
        FirstEpoch::Epoch(0),
        ActionKind::Move,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 1, "R").expect("screen");
    assert_eq!(
        s.note.map(|n| n.body).as_deref(),
        Some(
            "Your heirs can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again."
        ),
        "T-WS-27"
    );
}

/// W-A1 (architect ruling): Send's reasons come before the target check: a `tr(` wallet with
/// a `from ` lock and an unlisted target shows the no-any-time text, not T-AC-43.
#[test]
fn scp_move_forward_send_reason_before_target() {
    let mut a = Act::on("@1 from height 1,300,000");
    a.target_listed = false;
    a.descriptor = "tr(A)#aaaaaaaa";
    let v = lines(&a.card());
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (false, NO_ANYTIME_TEXT),
        "Send's reason first"
    );
}

/// Every `from ` lock kind (height, date, never) is an epoch axis for T-AC-43.
#[test]
fn scp_move_forward_off_target_every_from_kind() {
    for paths in [DATE_H, DATE_CAL, "@0 any time; @1 from after the year 9999"] {
        let mut a = Act::on(paths);
        a.target_listed = false;
        let v = lines(&a.card());
        assert_eq!(
            (v[3].1, v[3].2.as_str()),
            (
                false,
                "Epoch I (epoch 1 in mr) lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet."
            ),
            "{paths}"
        );
    }
}

/// S2 plant e, at the model: with an unconfirmed coin still on the wallet, Move forward's
/// Details does not say the cell empties.
#[test]
fn confirm_picture_move_unconfirmed_keeps_cell_row_off() {
    let paths = wait_dated();
    let f = act(
        &[(0, 1, &paths), (0, 2, &paths)],
        (0, 1),
        &[("0.00100000", 3), ("0.00050000", 0)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Move,
    );
    let v = f.view();
    assert!(
        v.details.iter().all(|r| r.value != "Empty"),
        "{:?}",
        v.details
    );
}

/// S2 plants a (model wiring): with a real descriptor the typed rate gives a fee estimate that
/// counts exactly the confirmed deposits (2 here, the unconfirmed coin not counted).
#[test]
fn confirm_picture_fee_estimate_counts_confirmed_deposits() {
    const G: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
    const G2: &str = "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5";
    let label = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 01020300)";
    let real = format!("wsh(or_d(pk({G}),and_v(v:pk({G2}),older(1))))");
    let target = send_descs_paths(0, 2, &wait_dated());
    let mut extra = vec![send_support::wd(label, &real, false)];
    extra.extend(target);
    let parent = real.as_str();
    let outs: Vec<String> = [("0.00100000", 3), ("0.00050000", 5), ("0.00020000", 0)]
        .iter()
        .enumerate()
        .map(|(n, (a, c))| send_support::out(n as u64 + 1, 0, a, *c, &[parent]))
        .collect();
    let answer: Answer = Arc::new(|_, lead| {
        if lead == 180 {
            FirstEpoch::Epoch(2)
        } else {
            FirstEpoch::Epoch(1)
        }
    });
    let mut f = act_in(
        restore_set(),
        &[],
        extra,
        &outs,
        (0, 1),
        answer,
        ActionKind::Refresh,
    );
    assert!(!f.a.edit_fee("1.5"));
    let v = f.view();
    // 211 vB for two inputs (confirm_fee_estimate_vsize_exact), x 1.5 sat/vB, rounded up: 317 sats.
    assert_eq!(
        v.details[1].value, "about 0.00000317 sBTC",
        "{:?}",
        v.details
    );
    assert_eq!(
        v.details[2].value,
        "0.00150000 sBTC minus about 0.00000317 sBTC"
    );
}

/// canvas-cmp-1122 S-9: a wait wallet whose epoch is open ("Your heirs can spend these coins now") names no future
/// heir block in its wait card; a wallet not open keeps T-WS-07.
#[test]
fn canvas_s9_open_epoch_wait_card() {
    let coins = [(150_000u64, 10u64)];
    let open = Wal::new(WAIT_FROM_H)
        .at(1_300_000)
        .coins(&coins)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    assert!(open.note.is_some(), "the open note shows");
    // G3-N18: the card now says what is left of the coin's own wait and when the epoch opened; none of it
    // names a future heir block (T-WS-07's `open to your heirs at`).
    assert!(
        open.card
            .iter()
            .all(|l| !l.contains("open to your heirs at")),
        "no future heir block: {:?}",
        open.card
    );
    let later = Wal::new(WAIT_FROM_H)
        .at(1_200_000)
        .coins(&coins)
        .kind(Some(Kind::Later), FirstEpoch::Epoch(2))
        .screen();
    assert!(
        later
            .card
            .iter()
            .any(|l| l.starts_with("The oldest coins here open to your heirs at")),
        "a wallet not open keeps T-WS-07: {:?}",
        later.card
    );
}

/// G3-N18 (canvas C3b item 8, boards win; class B: a block count): the wait card of an open epoch says what is left of
/// the oldest coin's own wait and when the epoch itself opened; a coin whose own wait has ended gets the second
/// sentence only; no line names a future heir block.
#[test]
fn canvas_c3b_g3_n18_open_epoch_wait_card() {
    // WAIT_FROM_H: wait 52,560 blocks, the epoch opens at block 1,260,000; tip 1,300,000. A coin with 48,181
    // confirmations was confirmed at 1,251,820 and has 4,380 blocks of its own wait left.
    let opened_at = format!(
        "block 1,260,000, {}",
        fmt::about_when(
            1_260_000,
            Dating::Live(fmt::Tip {
                height: 1_300_000,
                time: i64::from(support::TIP_TIME),
            })
        )
        .expect("a date")
    );
    let open = |conf: u64| {
        Wal::new(WAIT_FROM_H)
            .at(1_300_000)
            .coins(&[(150_000u64, conf)])
            .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
            .screen()
    };
    assert_eq!(
        open(48_181).card,
        vec![format!(
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait. Origin itself opened to Heir 2 at {opened_at}, so the wait no longer holds Heir 2 back."
        )]
    );
    assert_eq!(
        open(52_561).card,
        vec![format!(
            "Origin itself opened to your heirs at {opened_at}, so the wait no longer holds them back."
        )],
        "the coin's own wait has ended: no `still have` clause"
    );
    for conf in [48_181, 52_561, 10] {
        assert!(
            open(conf)
                .card
                .iter()
                .all(|l| !l.contains("open to your heirs at")),
            "no line names a future heir block: {:?}",
            open(conf).card
        );
    }
}

#[test]
fn canvas_c3b_g3_n18_open_by_date_names_no_unreached_block() {
    let s = Wal::new(WAIT_BOTH)
        .at(1_000_000)
        .coins(&[(150_000u64, 10u64)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    assert!(
        s.card.iter().all(|l| !l.contains("block 1,260,000")),
        "{:?}",
        s.card
    );
}

#[test]
fn canvas_c3b_g3_n18_two_floors_wait_left_is_the_open_paths() {
    let two = "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks; @1 from 2040-01-01 and each UTXO's confirmation + 100 blocks";
    let s = Wal::new(two)
        .coins(&[(150_000u64, 10u64)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    assert_eq!(
        s.card,
        vec!["The oldest coins here still have 52,551 blocks (328 to 402 days) left on their own wait.".to_owned()]
    );
}

/// W-E5 (walk E): a wallet whose coins are all unconfirmed shows its wait counted from confirmation,
/// not the epoch's date: no "blocks left" count, and the card names the wait, not a block.
#[test]
fn scp_walke_we5_unconfirmed_wait() {
    let paths = wait_dated();
    let f = act(
        &[(0, 0, &paths)],
        (0, 0),
        &[("0.00150000", 0)],
        FirstEpoch::Epoch(0),
        FirstEpoch::Epoch(0),
        ActionKind::Refresh,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
    assert_eq!(
        s.card,
        vec![format!(
            "The oldest coins here open to your heirs {WAIT_52560} after they confirm."
        )],
        "T-WS-35"
    );
    let v = s.visual.expect("a picture");
    assert_eq!(v.left, "", "no count to the epoch's date");
}

/// W-E6 and W-A2-3 (walk E, walk A2): Move forward is on only where mr hands the target out: at the
/// tip 660,000 mr's e_hi is 1 but 0 at the tip less 180 days, so epoch 1 is refused (T-AC-43) though
/// the export lists it; at tip 750,000 mr hands epoch 1 out.
#[test]
fn scp_walke_we6_move_target_range() {
    let wallets = [(0usize, 0u64, DATE_H), (0, 1, DATE_H)];
    let answer: Answer = Arc::new(|_, _| FirstEpoch::Epoch(0));
    let f = act_in_at(
        restore_set(),
        &wallets,
        Vec::new(),
        &[send_support::out(
            1,
            0,
            "0.75000000",
            3,
            &["wsh(k0e0)#aaaaaaaa"],
        )],
        (0, 0),
        answer.clone(),
        ActionKind::Move,
        660_000,
    );
    let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, 0, "R"));
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (
            false,
            "Epoch I (epoch 1 in mr) lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet."
        ),
        "T-AC-43"
    );
    let f = act_in_at(
        restore_set(),
        &wallets,
        Vec::new(),
        &[send_support::out(
            1,
            0,
            "0.75000000",
            3,
            &["wsh(k0e0)#aaaaaaaa"],
        )],
        (0, 0),
        answer,
        ActionKind::Move,
        750_000,
    );
    let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, 0, "R"));
    assert!(v[3].1, "on where mr hands epoch 1 out");
    // W-A2-3: the export kept earlier lists epoch 0 only: off, with a reason that is true.
    let f = act_in_at(
        restore_set(),
        &wallets[..1],
        Vec::new(),
        &[send_support::out(
            1,
            0,
            "0.75000000",
            3,
            &["wsh(k0e0)#aaaaaaaa"],
        )],
        (0, 0),
        Arc::new(|_, _| FirstEpoch::Epoch(0)),
        ActionKind::Move,
        750_000,
    );
    let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, 0, "R"));
    assert_eq!(
        (v[3].1, v[3].2.as_str()),
        (
            false,
            "Epoch I (epoch 1 in mr) is within an heir's default recovery scan now, but the watch list kept so far does not hold it. Run Check again, then Watch this Refugium, and Move forward turns on."
        ),
        "T-AC-44"
    );
}

/// W-E6 (review s2 I2a): on a card whose epoch axis is time, mr's e_hi uses the median time less
/// 180 days (MARGIN_SECONDS), not the raw median time. The card has `after(T + 4,000,000 s)` and
/// epochs one year apart: at the tip time e_hi is 11, at the tip time less 180 days it is 10. So
/// epoch 10 is handed out and epoch 11 is refused with T-AC-43.
#[test]
fn scp_walke_we6_move_target_time_margin() {
    let anchor = support::TIP_TIME + 4_000_000;
    let minted = cards::mint(
        &format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),after({anchor}))))"),
        2,
        324_700,
        support::TIP_TIME,
        cards::Delta::Seconds(31_536_000),
    );
    let go = |src: u64| {
        let wallets = [(0usize, src, DATE_CAL), (0, src + 1, DATE_CAL)];
        let f = act_in_at(
            restore_set_in(&minted.card),
            &wallets,
            Vec::new(),
            &[send_support::out(
                1,
                0,
                "0.75000000",
                3,
                &[format!("wsh(k0e{src})#aaaaaaaa").as_str()],
            )],
            (0, src),
            Arc::new(|_, _| FirstEpoch::Epoch(0)),
            ActionKind::Move,
            TIP_HEIGHT,
        );
        let v = lines(&f.b.wallet_actions(&f.m, &f.node, 0, src, "R"));
        (v[3].1, v[3].2.clone())
    };
    let (on10, why10) = go(9);
    assert!(
        on10,
        "target 10 is within e_hi at the tip time less 180 days: {why10}"
    );
    let (on, why) = go(10);
    assert!(
        !on,
        "target 11 is beyond e_hi at the tip time less 180 days: {why}"
    );
    assert!(
        why.contains("beyond what an heir's default recovery scan finds today"),
        "T-AC-43: {why}"
    );
}

/// G3-F1 (canvas C3a item 7; SP-2 Unordered locks, "the reached one for separate parts"): a wait
/// epoch opened by a separate calendar-date part is open now: rows and lanes name no block and
/// Activity's Opens reads "open", in either part order and beside a `from height` not reached.
/// Guards: a reached calendar floor opens at h + N; an epoch opened by its height keeps it.
#[test]
fn canvas_c3a_date_opened_wait_names_no_future_block() {
    let coins = [(50_000, 10)];
    let amount = sbtc(50_000);
    let date_first = "@0 any time; @1 from 2033-05-18; @1 each UTXO's confirmation + 52,560 blocks";
    for paths in [WAIT_CAL, date_first, WAIT_BOTH] {
        let s = Wal::new(paths)
            .at(1_000_000)
            .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
            .coins(&coins)
            .screen();
        assert_eq!(s.rows, vec![amount.clone()], "{paths}");
        let lanes: Vec<(&str, bool)> = s.lanes.iter().map(|l| (l.note.as_str(), l.bar)).collect();
        assert_eq!(lanes, vec![(amount.as_str(), false)], "{paths}");
        let opens: Vec<&str> = s.activity.iter().map(|a| a.opens.as_str()).collect();
        assert_eq!(opens, vec!["open"], "{paths}");
    }
    let floor = Wal::new(FLOOR_CAL)
        .at(1_000_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .coins(&coins);
    let s = floor.screen();
    assert_eq!(
        s.rows,
        vec![format!(
            "{amount} · opens to your heirs at {}",
            floor.when(1_052_551)
        )],
        "a reached calendar floor opens at h + N"
    );
    assert_eq!(s.activity[0].opens, floor.about(1_052_551));
    assert_eq!(s.activity[0].opens_hover, floor.when(1_052_551));
    let by_height = Wal::new(WAIT_BOTH)
        .at(1_300_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .date_ahead()
        .coins(&coins);
    assert_eq!(
        by_height.screen().rows,
        vec![format!(
            "{amount} · opens to your heirs at {}",
            by_height.when(1_260_000)
        )],
        "an epoch opened by its height keeps the height"
    );
}

/// rw207 I-1: an epoch that is open before its calendar date (an anchor-only axis) opens no coin.
#[test]
fn rw207_open_epoch_before_its_date_opens_no_coin() {
    let w = Wal::new(WAIT_CAL)
        .at(1_000_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .date_ahead()
        .coins(&[(50_000, 10)]);
    let s = w.screen();
    let open = w.when(1_052_551);
    let row = format!("{} · opens to your heirs at {open}", sbtc(50_000));
    assert_eq!(s.rows, vec![row.clone()]);
    let lanes: Vec<(&str, bool)> = s.lanes.iter().map(|l| (l.note.as_str(), l.bar)).collect();
    assert_eq!(lanes, vec![(row.as_str(), true)]);
    assert_eq!(
        s.activity[0].opens,
        format!(
            "{} or on 2033-05-18, if that comes first",
            w.about(1_052_551)
        )
    );
    assert_eq!(
        s.activity[0].opens_hover,
        format!("{open} or on 2033-05-18, if that comes first")
    );
}

/// rw207 M-2: an unconfirmed coin in an epoch a reached separate date opened reads its amount alone.
#[test]
fn rw207_unconfirmed_coin_in_a_date_opened_epoch_reads_its_amount() {
    let (a, b) = (sbtc(40_000), sbtc(50_000));
    let s = Wal::new(WAIT_CAL)
        .at(1_000_000)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .coins(&[(40_000, 0), (50_000, 10)])
        .screen();
    assert_eq!(s.rows, vec![a.clone(), b.clone()]);
    let lanes: Vec<(String, bool)> = s.lanes.iter().map(|l| (l.note.clone(), l.bar)).collect();
    assert_eq!(lanes, vec![(b, false), (a, false)]);
}

/// rw207 I-1: a real anchor-only card (epochs, a date `after`, no height `after`) reads Open
/// before its date, and rw reads its time axis from the card.
#[test]
fn rw207_anchor_only_card_opens_before_its_date() {
    let strings = support::on_stack_bytes_worker(|| {
        let mut io = mr_codec::api::ScriptedIo::new("");
        let mut req = support::create_spec_example();
        req.template_preset = None;
        req.template = Some("wsh(or_d(pk(@0),and_v(v:pkh(@1),after(2000000000))))".into());
        req.epochs = true;
        req.delta_blocks = Some(52_560);
        req.anchor_height = Some(340_000);
        req.delta_seconds = Some(31_536_000);
        req.accept_set_end = true;
        let o = mr_codec::api::create(req, Network::Signet, &mut io);
        o.result
            .ok()
            .and_then(|(_, c)| c)
            .expect("the anchor-only card")
            .strings
    });
    let t = refugium_node::node::Tip {
        blocks: 400_000,
        mediantime: u64::from(support::TIP_TIME),
    };
    let v = support::on_stack_bytes_worker(move || {
        balance::epoch_calls(&strings, 1, Network::Signet, t, &balance::RealAddressApi)
    });
    assert_eq!(v.kind(0, 0), Some(Kind::Open));
    assert_eq!(v.time_axis, vec![Some((2_000_000_000, 31_536_000))]);
    assert!(!v.date_passed(0, 0));
}

/// P4: the model's own wiring (balance/mod.rs wallet_screen) on a real card.
#[test]
fn rw207_model_wiring_date_ahead_on_a_real_card() {
    let anchor = support::TIP_TIME + 4_000_000;
    let minted = cards::mint(
        &format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),after({anchor}))))"),
        2,
        324_700,
        support::TIP_TIME,
        cards::Delta::Seconds(31_536_000),
    );
    let f = act_in_at(
        restore_set_in(&minted.card),
        &[(0usize, 0, WAIT_CAL)],
        Vec::new(),
        &[send_support::out(
            1,
            0,
            "0.00050000",
            10,
            &["wsh(k0e0)#aaaaaaaa"],
        )],
        (0, 0),
        Arc::new(|_, _| FirstEpoch::Epoch(2)),
        ActionKind::Refresh,
        TIP_HEIGHT,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
    assert!(s.rows[0].contains("opens to your heirs at"), "{:?}", s.rows);
}

/// G3-N17 (canvas C3a item 1; Q12, Q14, Q15): the confirm's open ring is an empty amber ring with
/// the wallet's centre dot: no figure and no "of N months left" without an arc.
#[test]
fn canvas_c3a_open_ring_empty_amber() {
    use refugium_view::action::picture::{Facts, picture};
    let label = "member (1, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 900,000; shape 0 (id 00000000)";
    let f = Facts {
        kind: ActionKind::Refresh,
        e: 1,
        t: 1,
        refuge: "Rainy-day refuge",
        src_label: label,
        tgt_label: None,
        src_kind: Some(Kind::Open),
        blocks: 1_000_000,
        mediantime: 1_700_000_000,
        confirmed: 15_000_000,
        deposits: 3,
        unconfirmed: 0,
        oldest: Some(100),
        target_existing: 0,
        fee: None,
    };
    let p = picture(&f).expect("the picture");
    for (name, t) in [("before", &p.before), ("after", &p.after)] {
        assert!(t.ring && t.amber && t.arc.is_none(), "{name}: {t:?}");
        assert_eq!(
            (t.big.as_str(), t.small.as_str()),
            ("", ""),
            "{name}: {t:?}"
        );
        assert!(t.dot, "{name}: the wallet's centre dot");
    }
}

/// RED row (rv-rw218 I-1): with a variant holding the first coins, the ring does not follow this wallet's coins, so the
/// lanes' caption "The ring follows the oldest coins here." must not show (architect rw169 Q2's own condition).
#[test]
fn rv218_probe_w10_caption_when_variant_holds_first_coins() {
    let paths = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks";
    let vlabel = format!(
        "member (0, 1) [card 0011aabb]: chain 0, change chain 1; {paths}; shape 0 (id 01020300)"
    );
    let extra = vec![
        send_support::wd(&vlabel, "wsh(k0e0v1)#aaaaaaaa", false),
        send_support::wd("", "wsh(k0e0v1c)#aaaaaaab", true),
    ];
    let outs = [
        send_support::out(1, 0, "0.00150000", 3, &["wsh(k0e0)#aaaaaaaa"]),
        send_support::out(2, 0, "0.00070000", 40_000, &["wsh(k0e0v1)#aaaaaaaa"]),
    ];
    let f = act_outs(
        &e2_wallets(paths),
        extra,
        &outs,
        (0, 0),
        FirstEpoch::Epoch(0),
        FirstEpoch::Epoch(0),
        ActionKind::Refresh,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
    assert!(
        s.lanes_caption.is_empty(),
        "caption claims the ring follows this wallet's coins: {:?}",
        s.lanes_caption
    );
}

// ---- architect rw218 (arc218): date cards and who rows for Calendar and Both ----

/// `block H, about Mon YYYY` at the wallet's tip: the tile's caption form (screen.rs about_text).
fn arc218_at(w: &Wal<'_>, h: i64) -> String {
    let tip = fmt::Tip {
        height: i64::try_from(w.blocks).unwrap(),
        time: i64::from(support::TIP_TIME),
    };
    format!(
        "{}, {}",
        fmt::block(h),
        fmt::about_when(h, Dating::Live(tip)).unwrap()
    )
}

/// RULING 1 (T-WS-23): the calendar date card in the board's D4 sentence form, "Since" once the date is reached
/// (Kind::Open and EpochValues::date_passed), "On" ahead, plus the lead-time sentence inside the lead.
#[test]
fn arc218_t_ws_23_calendar_card_forms() {
    let c = [(150_000u64, 48_181u64)];
    let cases = [
        (
            "open, reached",
            Wal::new(DATE_CAL)
                .at(1_300_000)
                .coins(&c)
                .kind(Some(Kind::Open), FirstEpoch::Epoch(2)),
            "Since 2033-05-18, your heirs can spend every coin in this wallet.",
        ),
        (
            "open, date ahead",
            Wal::new(DATE_CAL)
                .at(1_300_000)
                .coins(&c)
                .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
                .date_ahead(),
            "On 2033-05-18, your heirs can spend every coin in this wallet.",
        ),
        (
            "inside the lead",
            Wal::new(DATE_CAL)
                .coins(&c)
                .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2))
                .date_ahead(),
            "On 2033-05-18, your heirs can spend every coin in this wallet. That date is inside your lead time.",
        ),
        (
            "takes deposits",
            Wal::new(DATE_CAL).coins(&c).date_ahead(),
            "On 2033-05-18, your heirs can spend every coin in this wallet.",
        ),
        (
            "later",
            Wal::new(DATE_CAL)
                .coins(&c)
                .kind(Some(Kind::Later), FirstEpoch::Epoch(0))
                .date_ahead(),
            "On 2033-05-18, your heirs can spend every coin in this wallet.",
        ),
    ];
    for (name, w, want) in cases {
        assert_eq!(w.screen().card, vec![want.to_owned()], "{name}");
    }
}

/// RULING 1 (T-WS-30): both dates, whichever first: "Since <AT>, or since <DATE>, whichever came first" once the
/// height is reached, the calendar form once the date is, "At <AT>, or on <DATE>, whichever comes first" ahead.
#[test]
fn arc218_t_ws_30_both_card_forms() {
    let c = [(150_000u64, 48_181u64)];
    let w = Wal::new(BOTH_DATES)
        .at(1_300_000)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    assert_eq!(
        w.screen().card,
        vec![format!(
            "Since {}, or since 2033-05-18, whichever came first, your heirs can spend every coin in this wallet.",
            arc218_at(&w, 1_260_000)
        )],
        "height reached"
    );
    let w = Wal::new(BOTH_DATES)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    assert_eq!(
        w.screen().card,
        vec!["Since 2033-05-18, your heirs can spend every coin in this wallet.".to_owned()],
        "date reached"
    );
    let ahead = |w: &Wal<'_>| {
        format!(
            "At {}, or on 2033-05-18, whichever comes first, your heirs can spend every coin in this wallet.",
            arc218_at(w, 1_260_000)
        )
    };
    let w = Wal::new(BOTH_DATES)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .date_ahead();
    assert_eq!(w.screen().card, vec![ahead(&w)], "open, neither reached");
    let w = Wal::new(BOTH_DATES)
        .coins(&c)
        .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2))
        .date_ahead();
    assert_eq!(
        w.screen().card,
        vec![format!("{} That date is inside your lead time.", ahead(&w))],
        "inside the lead"
    );
    let w = Wal::new(BOTH_DATES).coins(&c).date_ahead();
    assert_eq!(w.screen().card, vec![ahead(&w)], "takes deposits");
    let w = Wal::new(BOTH_DATES)
        .coins(&c)
        .kind(Some(Kind::Later), FirstEpoch::Epoch(0))
        .date_ahead();
    assert_eq!(w.screen().card, vec![ahead(&w)], "later");
}

/// RED row (rv-rw218 I-2, board D4): the open date wallet's card says "Since", not "opens ... reached".
#[test]
fn rv218_t_ws_09_board_d4_open_card() {
    let c = [(150_000u64, 48_181u64)];
    let w = Wal::new(DATE_H)
        .at(1_300_000)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    let card = w.screen().card;
    assert!(
        card.len() == 1
            && card[0].starts_with("Since block 1,260,000, about ")
            && card[0].ends_with(", your heirs can spend every coin in this wallet."),
        "{card:?}"
    );
    let w = Wal::new(DATE_H)
        .coins(&c)
        .kind(Some(Kind::InsideLead), FirstEpoch::Epoch(2));
    assert_eq!(
        w.screen().card,
        vec![format!(
            "At {}, your heirs can spend every coin in this wallet. That date is inside your lead time.",
            w.about(1_260_000)
        )]
    );
}

fn arc218_rows(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

/// RULING 2 (M-3): under the date tile of a Both or Calendar wallet, the lead names two dates for Both, each heir
/// row reads its own part ("from"/"since block H, about D" for the height part, "from"/"since <DATE>" for the date
/// part), the tile and the "Coins sent here later" row follow the same reach tests as the card.
#[test]
fn arc218_m3_both_calendar_tile_lead_rows() {
    let c = [(150_000u64, 48_181u64)];
    // Both, height reached, the date ahead.
    let w = Wal::new(BOTH_DATES)
        .at(1_300_000)
        .date_ahead()
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    let s = w.screen();
    let since = format!("since {}", arc218_at(&w, 1_260_000));
    assert_eq!(s.tile_state, "opened to your heirs", "both, height reached");
    assert_eq!(
        s.who_lead,
        "Every coin in this wallet shares these two dates."
    );
    assert_eq!(
        s.who,
        arc218_rows(&[
            ("You, with your keys", "any time"),
            ("Heir 1", &since),
            ("Heir 2", "from 2033-05-18"),
            ("Coins sent here later", "open to your heirs at once"),
        ]),
        "both, height reached"
    );
    // Both, date reached, height ahead.
    let w = Wal::new(BOTH_DATES)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    let s = w.screen();
    let from = format!("from {}", arc218_at(&w, 1_260_000));
    assert_eq!(s.tile_state, "opened to your heirs", "both, date reached");
    assert_eq!(
        s.who,
        arc218_rows(&[
            ("You, with your keys", "any time"),
            ("Heir 1", &from),
            ("Heir 2", "since 2033-05-18"),
            ("Coins sent here later", "open to your heirs at once"),
        ]),
        "both, date reached"
    );
    // Both, Kind::Open with neither reached (an anchor-only height axis): nothing claims open.
    let s = Wal::new(BOTH_DATES)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .date_ahead()
        .screen();
    assert_eq!(s.tile_state, "opens to your heirs", "both, neither reached");
    assert_eq!(
        s.who,
        arc218_rows(&[
            ("You, with your keys", "any time"),
            ("Heir 1", &from),
            ("Heir 2", "from 2033-05-18")
        ]),
        "both, neither reached"
    );
    // Both, the epoch that takes deposits.
    let s = Wal::new(BOTH_DATES).coins(&c).date_ahead().screen();
    assert_eq!(
        s.who_lead,
        "Every coin in this wallet shares these two dates, and so does every coin you send here."
    );
    assert_eq!(s.tile_state, "opens to your heirs");
    // Calendar, reached.
    let s = Wal::new(DATE_CAL)
        .at(1_300_000)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen();
    assert_eq!(s.tile_state, "opened to your heirs", "calendar, reached");
    assert_eq!(s.who_lead, "Every coin in this wallet shares one date.");
    assert_eq!(
        s.who,
        arc218_rows(&[
            ("You, with your keys", "any time"),
            ("Your heirs", "since 2033-05-18"),
            ("Coins sent here later", "open to your heirs at once"),
        ]),
        "calendar, reached"
    );
    // Calendar, Kind::Open with the date ahead.
    let s = Wal::new(DATE_CAL)
        .at(1_300_000)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .date_ahead()
        .screen();
    assert_eq!(s.tile_state, "opens to your heirs", "calendar, date ahead");
    assert_eq!(
        s.who,
        arc218_rows(&[
            ("You, with your keys", "any time"),
            ("Your heirs", "from 2033-05-18")
        ]),
        "calendar, date ahead"
    );
}

/// RULING 2 (M-3, Epoch arm): each heir row names its own part's height, not the epoch date of another part.
#[test]
fn arc218_m3_epoch_two_heights_rows() {
    let c = [(150_000u64, 48_181u64)];
    let p = "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @2 from height 1,400,000 (estimated between 2037-01-01 and 2037-06-30)";
    let w = Wal::new(p).coins(&c);
    let (a, b) = (
        format!("from {}", arc218_at(&w, 1_260_000)),
        format!("from {}", arc218_at(&w, 1_400_000)),
    );
    assert_eq!(
        w.screen().who,
        arc218_rows(&[
            ("You, with your keys", "any time"),
            ("Heir 1", &a),
            ("Heir 2", &b)
        ])
    );
    let w = Wal::new(p)
        .at(1_300_000)
        .coins(&c)
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
    let (a, b) = (
        format!("since {}", arc218_at(&w, 1_260_000)),
        format!("from {}", arc218_at(&w, 1_400_000)),
    );
    assert_eq!(
        w.screen().who[1..3].to_vec(),
        arc218_rows(&[("Heir 1", &a), ("Heir 2", &b)])
    );
}

/// Brian 2026-11-25 ("Name the heirs"): when only some heirs' paths have opened, G3-N18's second sentence names
/// exactly whose path opened (the same "Heir N" the who-rows use); "them" only when every heir's path has opened.
#[test]
fn c3f_g3_n18_names_the_heirs_whose_path_opened() {
    let open = |label: &str, conf: u64| {
        Wal::new(label)
            .at(1_300_000)
            .coins(&[(150_000u64, conf)])
            .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
            .screen()
            .card
    };
    // One heir's date path opened, the other's wait still runs.
    assert_eq!(
        open(WAIT_CAL, 48_181),
        vec![
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait. Origin itself opened to Heir 2 on 2033-05-18, so the wait no longer holds Heir 2 back."
                .to_owned()
        ]
    );
    // Two heirs' date paths opened.
    let two = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18; @1 from 2033-05-18";
    assert_eq!(
        open(two, 48_181),
        vec![
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait. Origin itself opened to Heir 2 and Heir 3 on 2033-05-18, so the wait no longer holds Heir 2 and Heir 3 back."
                .to_owned()
        ]
    );
    // Every heir's path has opened (the coin's own wait has ended): the sentence stands unchanged.
    assert_eq!(
        open(WAIT_CAL, 52_561),
        vec![
            "Origin itself opened to your heirs on 2033-05-18, so the wait no longer holds them back."
                .to_owned()
        ]
    );
}

/// Fold 8 (coordinator ruling Q1, 2026-11-25): three or more opened heirs while another still waits use a list
/// ("Heir 2, Heir 3 and Heir 4"), in the date form; the old "your heirs ... them" sentence never appears here.
#[test]
fn c3f_g3_n18_three_opened_heirs_list_date_form() {
    let three = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18; @1 from 2033-05-18; @1 from 2033-05-18";
    let card = Wal::new(three)
        .at(1_300_000)
        .coins(&[(150_000u64, 48_181)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen()
        .card;
    assert_eq!(
        card,
        vec![
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait. Origin itself opened to Heir 2, Heir 3 and Heir 4 on 2033-05-18, so the wait no longer holds Heir 2, Heir 3 and Heir 4 back."
                .to_owned()
        ]
    );
}

/// Fold 8 (Q1), the height form of the same list.
#[test]
fn c3f_g3_n18_three_opened_heirs_list_height_form() {
    let three = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";
    let opened_at = format!(
        "block 1,260,000, {}",
        fmt::about_when(
            1_260_000,
            Dating::Live(fmt::Tip {
                height: 1_300_000,
                time: i64::from(support::TIP_TIME),
            })
        )
        .expect("a date")
    );
    let card = Wal::new(three)
        .at(1_300_000)
        .coins(&[(150_000u64, 48_181)])
        .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
        .screen()
        .card;
    assert_eq!(
        card,
        vec![format!(
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait. Origin itself opened to Heir 2, Heir 3 and Heir 4 at {opened_at}, so the wait no longer holds Heir 2, Heir 3 and Heir 4 back."
        )]
    );
}

/// Re-review rows (rereview-rw218-fold-1125): the named sentence is per path. Append to refugium-view/tests/screens_plan.rs.
#[test]
fn rvf_g3_n18_each_path_its_own_wait_and_floor_date() {
    let hb = "from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";
    let w = "each UTXO's confirmation + 52,560 blocks";
    let card = |p: &str, blocks: u64, conf: u64, passed: bool| {
        let cc = [(150_000u64, conf)];
        let mut wal = Wal::new(p)
            .at(blocks)
            .coins(&cc)
            .kind(Some(Kind::Open), FirstEpoch::Epoch(2));
        if !passed {
            wal = wal.date_ahead();
        }
        wal.screen().card
    };
    assert_eq!(
        card(&format!("@0 any time; @1 {w}; @1 each UTXO's confirmation + 100 blocks; @1 from 2033-05-18"), 1_000_000, 48_181, true),
        vec!["Origin itself opened to Heir 2 and Heir 3 on 2033-05-18, so the wait no longer holds Heir 2 and Heir 3 back.".to_owned()]
    );
    assert_eq!(
        card(&format!("@0 any time; @1 from 2040-01-01 and {w}; @1 from 2033-05-18"), 1_000_000, 52_561, true),
        vec!["Origin itself opened to Heir 2 on 2033-05-18, so the wait no longer holds Heir 2 back.".to_owned()]
    );
    assert_eq!(
        card(
            &format!("@0 any time; @1 {w}; @1 {hb} and from 2033-05-18"),
            1_300_000,
            48_181,
            false
        ),
        vec![
            "The oldest coins here still have 4,380 blocks (27 to 34 days) left on their own wait."
                .to_owned()
        ]
    );
}

/// rw#238 s2 I-2 item 4: the Refresh line's "stays open to your heirs." is fed by the balance
/// model's own `independent_path_open` (balance/mod.rs `wallet_actions`), not by a hand-built input.
#[test]
fn scp_refresh_line_stays_open_follows_the_balance_models_heir_path() {
    let line = |paths: &str| {
        let f = act(
            &[(0, 0, paths)],
            (0, 0),
            &[("0.00150000", 3)],
            FirstEpoch::Epoch(2),
            FirstEpoch::Epoch(1),
            ActionKind::Refresh,
        );
        f.b.wallet_actions(&f.m, &f.node, 0, 0, "R")
            .controls
            .into_iter()
            .find(|c| c.label == "Refresh the wait")
            .expect("the Refresh card")
            .line
    };
    // A past-height heir path with no wait: independent of the wait, so it stays open.
    let open = line(OPEN_WAIT);
    assert!(
        open.ends_with(" Origin stays open to your heirs."),
        "{open}"
    );
    // A wait-only wallet has no independent heir path.
    let wait_only = line(WAIT_ONLY);
    assert!(
        !wait_only.contains("stays open to your heirs."),
        "{wait_only}"
    );
}

/// `rw-wait-page-hides-open-key`: 2 of 2 now, or key @2 alone now, or key @3 after a wait.
const OPEN_KEY_WAIT: &str =
    "@0, @1 any time; @2 any time; @3 each UTXO's confirmation + 26,280 blocks (164 to 201 days)";

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

/// The page of a wallet with a wait and another path open now names who can spend, and speaks of
/// the wait only for the path that has one.
#[test]
fn wait_page_names_who_can_spend_now() {
    let w = Wal::new(OPEN_KEY_WAIT).coins(&[(150_000, 10)]);
    let s = w.screen();
    let at = w.when(1_026_271);
    let wait = "26,280 blocks (164 to 201 days)";
    assert_eq!(
        s.who,
        pairs(&[
            ("2-of-2", "any time"),
            ("Heir 1", "any time"),
            ("Heir 2", &format!("{wait} after each deposit")),
        ])
    );
    assert_eq!(s.who_lead, "");
    assert_eq!(
        s.card,
        [format!("The oldest coins here open to Heir 2 at {at}.")]
    );
    assert_eq!(
        s.deposits,
        [format!(
            "Every deposit into this wallet opens to Heir 2, {wait} after it confirms."
        )]
    );
    let row = format!("{} · opens to Heir 2 at {at}", sbtc(150_000));
    assert_eq!(s.rows.join("\n"), row);
    assert_eq!(s.lanes[0].note, row);
    assert_eq!(s.note, None);
    // Not confirmed yet.
    let s = Wal::new(OPEN_KEY_WAIT).coins(&[(150_000, 0)]).screen();
    assert_eq!(
        s.card,
        [format!(
            "The oldest coins here open to Heir 2, {wait} after they confirm."
        )]
    );
    // A label the plain rule cannot read: the list has mr's own key names.
    let s = Wal::new("@0 any time; @1 + 1 of @2, @3 any time; @4 each UTXO's confirmation + 26,280 blocks (164 to 201 days)")
        .coins(&[(150_000, 10)])
        .screen();
    assert_eq!(s.plain, None);
    assert_eq!(
        s.who,
        pairs(&[
            ("@0", "any time"),
            ("@1 + 1 of @2, @3", "any time"),
            ("@4", &format!("{wait} after each deposit")),
        ])
    );
    assert_eq!(
        s.card,
        [format!("The oldest coins here open to @4 at {at}.")]
    );
}

/// The wait is over as well: the note is about the path that waited, the list about everyone.
#[test]
fn wait_page_names_who_can_spend_now_when_the_wait_is_past() {
    let s = Wal::new(OPEN_KEY_WAIT).coins(&[(150_000, 30_000)]).screen();
    assert_eq!(
        s.note.expect("a note").body,
        "Heir 2 can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again."
    );
    assert_eq!(s.who[1], ("Heir 1".to_owned(), "any time".to_owned()));
}

/// With an epoch date beside the wait, each sentence names the path it speaks of.
#[test]
fn wait_page_names_the_path_of_each_date() {
    let wait = "@2 each UTXO's confirmation + 52,560 blocks";
    let w = Wal::new("@0 any time; @1 any time; @2 each UTXO's confirmation + 52,560 blocks; @3 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)")
        .coins(&[(150_000, 10)]);
    let s = w.screen();
    let open = |h| w.when(h);
    assert_eq!(
        s.card,
        [format!(
            "The oldest coins here open to Heir 2 at {}.",
            open(1_052_551)
        )]
    );
    assert_eq!(
        s.deposits,
        [format!(
            "A deposit confirmed in the next block opens to Heir 2 at {}.",
            open(1_052_561)
        )]
    );
    assert_eq!(s.who[0].0, "You, with your keys");
    assert_eq!(s.who[2].1, format!("{WAIT_52560} after each deposit"));
    assert!(
        s.who[3].1.starts_with("from block 1,260,000, about "),
        "{:?}",
        s.who
    );
    // A calendar date.
    let s = Wal::new(&format!(
        "@0 any time; @1 any time; {wait}; @3 from 2033-05-18"
    ))
    .coins(&[(150_000, 10)])
    .screen();
    assert_eq!(
        s.card,
        [
            format!(
                "The oldest coins here open to Heir 2 at {}.",
                open(1_052_551)
            ),
            "Origin itself opens to Heir 3 on 2033-05-18, if that comes first.".to_owned(),
        ]
    );
    assert_eq!(
        s.deposits,
        [
            format!(
                "Every deposit into this wallet opens to Heir 2, {WAIT_52560} after it confirms."
            ),
            "Every deposit in this epoch is also open to Heir 3 from 2033-05-18.".to_owned(),
        ]
    );
}

/// One path open now and one wait: nothing changes. No wait: the list is as before.
#[test]
fn wait_page_with_one_open_path_is_unchanged() {
    for paths in [
        WAIT_ONLY,
        "@0 each UTXO's confirmation + 52,560 blocks; @0, @1 any time",
    ] {
        let w = Wal::new(paths).coins(&[(150_000, 10)]);
        let s = w.screen();
        assert_eq!(s.who, vec![], "{paths}");
        assert_eq!(
            s.card,
            [format!(
                "The oldest coins here open to your heirs at {}.",
                w.when(1_052_551)
            )]
        );
    }
    assert_eq!(c1_visual(10).state(), "Plenty of time");
    let s = Wal::new("@0, @1 any time; @2 any time; @3 from 2033-05-18")
        .coins(&[(150_000, 10)])
        .screen();
    assert_eq!(
        s.who,
        pairs(&[
            ("2-of-2", "any time"),
            ("Heir 1", "any time"),
            ("Heir 2", "from 2033-05-18"),
        ])
    );
    assert_eq!(
        s.card,
        ["On 2033-05-18, your heirs can spend every coin in this wallet."]
    );
}

fn open_key_act(conf: u64) -> ActFx {
    act(
        &e2_wallets(OPEN_KEY_WAIT),
        (0, 0),
        &[("0.00150000", conf)],
        FirstEpoch::Epoch(0),
        FirstEpoch::Epoch(0),
        ActionKind::Refresh,
    )
}

/// The ring's state word never says there is plenty of time while another path is open now.
#[test]
fn wait_picture_is_not_plenty_of_time_when_another_path_is_open() {
    let state = |conf| {
        let f = open_key_act(conf);
        let v = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").unwrap().visual;
        v.unwrap().state()
    };
    assert_eq!(state(10), "Funded");
    assert_eq!(state(20_000), "Refresh soon");
    assert_eq!(state(30_000), "Open to heir");
}

/// Refresh the wait: what starts again is the wait of the path that has one.
#[test]
fn wait_refresh_names_the_path_that_waits() {
    let f = open_key_act(10);
    let v = f.a.view(&f.b, &f.m, &f.node).expect("step 1");
    let after = v.picture.expect("a picture").after_caption;
    let known = f.m.kept(&f.node).unwrap().roles_known;
    let who = if known {
        "Heir 2"
    } else {
        "Heir or emergency key 2"
    };
    assert!(
        after.starts_with(&format!("Opens to {who} at block ")),
        "{after}"
    );
    let label = format!("Opens to {who}");
    assert!(
        v.details.iter().any(|r| r.label == label),
        "{:?}",
        v.details
    );
}

/// The Receive picker's sentence names the path that waits.
#[test]
fn wait_picker_names_the_path_that_waits() {
    assert_eq!(
        pick(OPEN_KEY_WAIT, FirstEpoch::Epoch(0), 1_000_000).text,
        "Deposits go to Origin. Each deposit opens to Heir 2, 26,280 blocks (164 to 201 days) after it arrives."
    );
}

/// Send's change block: the sentence on the change's own wait names the path that waits; what
/// the holder acknowledges stays as it is.
#[test]
fn wait_send_change_names_the_path_that_waits() {
    use refugium_view::send::fallback::name_the_wait;
    let floor = "@0, @1 any time; @2 any time; @3 from 2033-05-18 and each UTXO's confirmation + 26,280 blocks";
    let mut t = fb(floor, 0, FallbackKind::InsideLead);
    let before = t.clone();
    name_the_wait(&mut t, &fb_label(floor), true);
    assert_eq!(
        t.lines[1],
        "Origin holds this payment's change: it opens to Heir 2, 26,280 blocks (164 to 201 days) after it confirms or on 2033-05-18, whichever comes later."
    );
    assert_eq!((&t.lines[0], &t.ack), (&before.lines[0], &before.ack));
    let one = "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 26,280 blocks";
    let mut t = fb(one, 0, FallbackKind::InsideLead);
    let before = t.clone();
    name_the_wait(&mut t, &fb_label(one), true);
    assert_eq!(t, before);
}

/// The label mr writes for `template`'s wallet at a tip of 1,000,000.
fn label_paths_of(template: &str) -> String {
    use mr_codec::eval::{EpochAxis, Evaluator, Tip};
    use mr_codec::template::{Keys, parse_template};
    let template = template.to_owned();
    support::on_stack_bytes_worker(move || {
        let t = parse_template(&template, Keys::Synthetic, mr_codec::Network::Signet).unwrap();
        let axis = EpochAxis {
            delta_height: None,
            delta_time: None,
            anchor_height: None,
            anchor_time: None,
        };
        let ev = Evaluator::new(&t.descriptor, axis, vec![]).unwrap();
        let tip = Tip {
            height: 1_000_000,
            time: i64::from(support::TIP_TIME),
        };
        let seats = mr_codec::paths::CardSeatMap::new((0..32).collect());
        mr_codec::export::member_unlocks(&ev, 0, 0, Some(tip), &seats).unwrap()
    })
}

/// Who can spend now and who later, for a fixed set of policies: worked out from each policy by
/// hand, with a coin of 10 confirmations. A wallet nobody else can spend from has no list and keeps
/// "Plenty of time"; any other lists every path and says "Funded".
#[test]
fn wait_page_who_can_spend_of_fixed_policies() {
    const NOW: &str = "any time";
    const EACH: &str = "any time, each key alone";
    const WAIT: &str = "26,280 blocks (164 to 201 days) after each deposit";
    // (policy, whose the wait is in the sentences, the list)
    type Row = (
        &'static str,
        &'static str,
        &'static [(&'static str, &'static str)],
    );
    let rows: &[Row] = &[
        // Ordinary wallets: one path open now, for one key or for a quorum of two or more.
        (
            "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(26280))))",
            "your heirs",
            &[],
        ),
        ("tr(@0,and_v(v:pk(@1),older(26280)))", "your heirs", &[]),
        ("wsh(andor(pk(@0),older(26280),pk(@1)))", "your heirs", &[]),
        (
            "wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(26280))))",
            "your heirs",
            &[],
        ),
        (
            "wsh(thresh(2,pk(@0),s:pk(@1),sln:older(26280)))",
            "your heirs",
            &[],
        ),
        // One path that each of several keys can use alone.
        (
            "wsh(or_d(multi(1,@0,@1,@2),and_v(v:pkh(@3),older(26280))))",
            "your heirs",
            &[("1-of-3", EACH), ("Your heirs", WAIT)],
        ),
        (
            "wsh(or_i(thresh(1,pk(@0),a:multi(2,@1,@2)),and_v(v:pkh(@3),older(26280))))",
            "@3",
            &[("one of @0 or @1 + @2", NOW), ("@3", WAIT)],
        ),
        // Two paths open now.
        (
            "tr(@0,{pk(@1),and_v(v:pk(@2),older(26280))})",
            "Heir 2",
            &[
                ("You, with your keys", NOW),
                ("Heir 1", NOW),
                ("Heir 2", WAIT),
            ],
        ),
        (
            "wsh(or_i(pk(@0),or_i(multi(2,@1,@2),and_v(v:pkh(@3),older(26280)))))",
            "your heirs",
            &[
                ("You, with your keys", NOW),
                ("2-of-2", NOW),
                ("Your heirs", WAIT),
            ],
        ),
        (
            "wsh(or_i(pk(@0),or_i(and_v(v:pk(@1),multi(1,@2,@3)),and_v(v:pkh(@4),older(26280)))))",
            "@4",
            &[("@0", NOW), ("@1 + 1 of @2, @3", NOW), ("@4", WAIT)],
        ),
        // The wait is written first: it is not given to "you".
        (
            "wsh(or_i(and_v(v:pkh(@0),older(26280)),or_i(pk(@1),pk(@2))))",
            "@0",
            &[("@0", WAIT), ("@1", NOW), ("@2", NOW)],
        ),
        // Two paths wait alike.
        (
            "wsh(or_i(or_i(pk(@0),multi(2,@1,@2)),or_i(and_v(v:pkh(@3),older(26280)),and_v(v:multi(3,@4,@5,@6),older(26280)))))",
            "your heirs and 3-of-3",
            &[
                ("You, with your keys", NOW),
                ("2-of-2", NOW),
                ("Your heirs", WAIT),
                ("3-of-3", WAIT),
            ],
        ),
    ];
    for (policy, waits, who) in rows {
        let paths = label_paths_of(policy);
        let w = Wal::new(&paths).coins(&[(150_000, 10)]);
        let s = w.screen();
        assert_eq!(s.who, pairs(who), "{policy}\n{paths}");
        assert_eq!(
            s.card,
            [format!(
                "The oldest coins here open to {waits} at {}.",
                w.when(1_026_271)
            )],
            "{policy}"
        );
        let f = act(
            &e2_wallets(&paths),
            (0, 0),
            &[("0.00150000", 10)],
            FirstEpoch::Epoch(0),
            FirstEpoch::Epoch(0),
            ActionKind::Refresh,
        );
        let v = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").unwrap().visual;
        let ring = if who.is_empty() {
            "Plenty of time"
        } else {
            "Funded"
        };
        assert_eq!(v.unwrap().state(), ring, "{policy}");
    }
}

/// Two paths whose wait is over, one of them the lone heir's: the note starts with their names.
#[test]
fn wait_page_note_names_two_paths_whose_wait_is_past() {
    let wait = "each UTXO's confirmation + 26,280 blocks (164 to 201 days)";
    let note = |paths: &str| {
        let s = Wal::new(paths).coins(&[(150_000, 30_000)]).screen();
        s.note.expect("a note").body
    };
    let rest = " can spend the oldest coins here now: their wait has ended. Refresh the wait to start their wait again.";
    assert_eq!(
        note(&format!(
            "@0 any time; @1, @2 any time; @3 {wait}; @4, @5, @6 {wait}"
        )),
        format!("Your heirs and 3-of-3{rest}")
    );
    assert_eq!(
        note(&format!(
            "@0 any time; @1, @2 any time; @3, @4, @5 {wait}; @6 {wait}"
        )),
        format!("3-of-3 and your heirs{rest}")
    );
}

/// A wallet with dates and no wait lists every path as well when the plain rule cannot read its label.
#[test]
fn date_page_lists_the_paths_of_a_label_the_plain_rule_cannot_read() {
    let w = Wal::new("@0 any time; @1 + 1 of @2, @3 any time; @4 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)")
        .coins(&[(150_000, 10)]);
    let s = w.screen();
    assert_eq!(s.plain, None);
    assert_eq!(
        s.who[..2],
        pairs(&[("@0", "any time"), ("@1 + 1 of @2, @3", "any time")])
    );
    assert_eq!(s.who[2].0, "@4");
    assert!(
        s.who[2].1.starts_with("from block 1,260,000, about "),
        "{:?}",
        s.who
    );
}

/// An open epoch, where one path's date has passed and another's wait has not: the sentence on the
/// date names its path in the list's words, also when the list has mr's key names.
#[test]
fn wait_page_names_the_opened_path_in_the_lists_words() {
    let wait = "each UTXO's confirmation + 26,280 blocks (164 to 201 days)";
    let card = |paths: &str| {
        Wal::new(paths)
            .coins(&[(150_000, 10)])
            .kind(Some(Kind::Open), FirstEpoch::Epoch(1))
            .screen()
            .card
            .join(" ")
    };
    let from = "from height 900,000 (reached)";
    let c = card(&format!(
        "@0 any time; @1 + 1 of @2, @3 any time; @4, @5 {from}; @6 {wait}"
    ));
    assert!(c.contains("Origin itself opened to @4, @5 at "), "{c}");
    let c = card(&format!(
        "@0 any time; @1, @2 any time; @3 {from}; @4, @5, @6 {wait}"
    ));
    assert!(c.contains("Origin itself opened to your heirs at "), "{c}");
}

/// A group mr does not list, and a path without a key: nobody can say that only the heirs' wait
/// counts.
#[test]
fn wait_picture_is_not_plenty_of_time_for_a_path_mr_does_not_list() {
    for open in [
        "a quorum over @0, @1, @2, @3 (too many signing sets to list)",
        "no key",
    ] {
        let paths = format!(
            "{open} any time; @4 each UTXO's confirmation + 26,280 blocks (164 to 201 days)"
        );
        let f = act(
            &e2_wallets(&paths),
            (0, 0),
            &[("0.00150000", 10)],
            FirstEpoch::Epoch(0),
            FirstEpoch::Epoch(0),
            ActionKind::Refresh,
        );
        let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").unwrap();
        assert_eq!(s.visual.unwrap().state(), "Funded", "{open}");
        assert_eq!(s.who.len(), 2, "{open}: {:?}", s.who);
    }
}

#[test]
fn open_date_note_counts_unconfirmed_coins_but_does_not_recommend_moving_them() {
    for inputs in [&[][..], &[(100_000, 0)]] {
        let note = Wal::new(DATE_H)
            .coins(inputs)
            .target()
            .at(1_300_000)
            .kind(Some(Kind::Open), FirstEpoch::Epoch(2))
            .screen()
            .note
            .unwrap();
        assert_eq!(note.solid, !inputs.is_empty());
        assert!(note.heading.is_none(), "no claim of immediate spendability");
        assert!(note.body.contains("opened to your heirs"));
        assert!(!note.body.contains("Move them forward"));
    }
}

#[test]
fn move_warns_about_seconds_without_claiming_an_exact_height() {
    let f = act(
        &[(
            0,
            0,
            "@0 any time; @1 each UTXO's confirmation + 172,800 seconds",
        )],
        (0, 0),
        &[("0.00150000", 3)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Move,
    );
    let lead = f.view().lead;
    assert!(lead.contains("Your heirs may already"), "{lead}");
    assert!(!lead.contains("can spend these coins now"));
}

#[test]
fn refresh_wait_only_explains_the_confirmation_window() {
    let f = act(
        &[(0, 0, "@0 any time; @1 each UTXO's confirmation + 10 blocks")],
        (0, 0),
        &[("0.00150000", 30)],
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(1),
        ActionKind::Refresh,
    );
    let lines = f.view().block.unwrap().lines;
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Until this refresh confirms")),
        "{lines:?}"
    );
}

/// deep-read rw-action I-1: the epoch reads Open by its height anchor while its calendar date is
/// 46 days ahead. The wallet page says Move soon, as it did a block before the anchor passed; it
/// never says Plenty of time.
#[test]
fn wv_state_word_move_soon_when_the_epoch_is_open_and_its_date_is_ahead() {
    use refugium_view::dashboard::grid::Tag;
    let anchor = support::TIP_TIME + 4_000_000;
    let minted = cards::mint(
        &format!("wsh(or_d(pk(@0),and_v(v:pkh(@1),after({anchor}))))"),
        2,
        324_700,
        support::TIP_TIME,
        cards::Delta::Seconds(31_536_000),
    );
    let paths = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2026-11-18";
    let f = act_in_at(
        restore_set_in(&minted.card),
        &[(0usize, 0, paths)],
        Vec::new(),
        &[send_support::out(
            1,
            0,
            "0.00050000",
            10,
            &["wsh(k0e0)#aaaaaaaa"],
        )],
        (0, 0),
        Arc::new(|_, _| FirstEpoch::Epoch(2)),
        ActionKind::Refresh,
        TIP_HEIGHT,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
    let v = s.visual.expect("a picture");
    assert_eq!(
        (v.state(), v.tag, v.left, v.arc),
        ("Move soon", Some(Tag::MoveSoon), String::new(), None)
    );
}

/// deep-read rw-action C-1, on a real card: Heir 1 waits 90 days counted in time, Heir 2 a year in
/// blocks (both forms Create offers, one per path). The coin is 20,000 blocks old, about 139 days:
/// Heir 1 can spend it. The page must not say Plenty of time.
#[test]
fn wv_state_word_never_plenty_of_time_beside_a_wait_counted_in_time() {
    use refugium_view::dashboard::grid::Tag;
    let minted = cards::mint(
        "wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(4209492)),and_v(v:pkh(@2),older(52560)))))",
        3,
        324_700,
        support::TIP_TIME,
        cards::Delta::None,
    );
    let (card, plates) = (minted.card.clone(), minted.plates.clone());
    let descs = support::on_stack_bytes_worker(move || {
        let req = mr_codec::api::ExportRequest {
            card: vec![card],
            keys: mr_codec::api::KeyRequest {
                keys: plates,
                ..Default::default()
            },
            height: Some(324_700),
            time: Some(support::TIP_TIME),
            ..Default::default()
        };
        let o = mr_codec::api::export(
            req,
            Network::Signet,
            &mut mr_codec::api::ScriptedIo::new(""),
        );
        let err = o.stderr().as_str().to_owned();
        o.result.unwrap_or_else(|e| panic!("export: {e:?} {err}")).1
    });
    let label = &descs[0].label;
    let paths = label
        .split_once("; ")
        .and_then(|(_, r)| r.rsplit_once("; shape"))
        .map(|(p, _)| p.to_owned())
        .expect("paths");
    assert_eq!(
        paths,
        "@0 any time; @1 each UTXO's confirmation + 7,776,256 seconds; @2 each UTXO's confirmation + 52,560 blocks (328 to 402 days)"
    );
    let f = act_in_at(
        restore_set_in(&minted.card),
        &[(0usize, 0, paths.as_str())],
        Vec::new(),
        &[send_support::out(
            1,
            0,
            "0.00150000",
            20_000,
            &["wsh(k0e0)#aaaaaaaa"],
        )],
        (0, 0),
        Arc::new(|_, _| FirstEpoch::Epoch(0)),
        ActionKind::Refresh,
        TIP_HEIGHT,
    );
    let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
    let v = s.visual.expect("a picture");
    assert_ne!(v.state(), "Plenty of time", "{:?}", s.deposits);
    assert_ne!(v.state(), "Funded", "{:?}", s.deposits);

    // With the time of the coin's block from Core the wait in days is counted.
    let mut f = f;
    for (age, tag) in [(139, Tag::OpenToHeir), (20, Tag::MoveSoon)] {
        let out = send_support::out(1, 0, "0.00150000", 20_000, &["wsh(k0e0)#aaaaaaaa"]);
        script_read(
            &f.sc,
            TIP_HEIGHT,
            &unspent(&[out]),
            &balances("0.00000000", "0.00000000"),
        );
        f.sc.reply(
            Method::GetTransaction,
            json!({ "blocktime": support::TIP_TIME - age * 86_400 }),
        );
        let ask = FakeEpochs::new(|_, _| FirstEpoch::Epoch(0));
        f.b.read(&f.m, &mut f.node, &mut f.sc.clone(), &CLOCK, AT, &ask)
            .unwrap();
        f.sc.clear();
        let s = f.b.wallet_screen(&f.m, &f.node, 0, 0, "R").expect("screen");
        let v = s.visual.expect("a picture");
        assert_eq!(v.tag, Some(tag), "{age} days: {}", v.state());
        assert!(v.amber && v.arc.is_none(), "{age} days");
        assert_ne!(v.state(), "Plenty of time", "{age} days");
    }
}

#[test]
fn ts_actions_taproot_on() {
    for paths in [WAIT_ONLY, DATE_H] {
        let mut a = Act::on(paths);
        let expected = lines(&a.card());
        a.descriptor = "tr(A)#aaaaaaaa";
        assert_eq!(lines(&a.card()), expected);
    }
}

#[test]
fn ts_no_weight_refresh() {
    for (missing, reason, suffix) in [
        (false, None, ""),
        (false, Some("boom"), " mr says: boom"),
        (true, Some("boom"), ""),
    ] {
        let mut descs = send_descs_paths(0, 0, &wait_dated());
        descs[0].descriptor = "tr(k0e0)#aaaaaaaa".into();
        descs[1].descriptor = "tr(k0e0c)#aaaaaaab".into();
        if missing {
            let at = descs[0].label.find("; shape").unwrap();
            descs[0].label.truncate(at);
        }
        let outs = [send_support::out(
            1,
            0,
            "0.00150000",
            3,
            &[&descs[0].descriptor],
        )];
        let mut f = act_outs(
            &[],
            descs,
            &outs,
            (0, 0),
            FirstEpoch::Epoch(0),
            FirstEpoch::Epoch(0),
            ActionKind::Refresh,
        );
        f.a.edit_fee("2");
        f.script_continue(None);
        let before = f.sc.calls().len();
        let mut fake = FakeEpochs::new(|_, _| FirstEpoch::Epoch(0));
        fake.weight_refusal = reason.map(str::to_owned);
        if missing {
            for kind in [
                ActionKind::Refresh,
                ActionKind::Move,
                ActionKind::MoveIn { slot: 1 },
            ] {
                f.a.open(kind, 0, 0);
                f.a.edit_fee("2");
                assert!(f.go(&fake).is_err());
            }
            assert_eq!(f.sc.calls().len(), before);
            assert!(fake.sent().is_empty());
            assert!(fake.weighted.lock().unwrap().is_empty());
            continue;
        }
        f.go(&fake).unwrap();
        assert_eq!(
            f.view().result,
            [format!(
                "The size of a payment from this wallet could not be worked out, so no PSBT was built.{suffix}"
            )]
        );
        assert!(fake.sent().is_empty());
        assert_eq!(fake.weighted.lock().unwrap().len(), usize::from(!missing));
        assert_eq!(f.sc.calls()[before..], [Method::GetBlockchainInfo]);
    }
}

#[test]
fn ts_variant_slot() {
    let mut extra = variant_descs(0, 2, 1);
    for d in &mut extra {
        d.descriptor = d.descriptor.replace("wsh(", "tr(");
    }
    let outs = [send_support::out(
        1,
        0,
        "0.00150000",
        3,
        &[&extra[0].descriptor],
    )];
    let mut f = act_outs(
        &[(0, 2, &wait_dated())],
        extra,
        &outs,
        (0, 2),
        FirstEpoch::Epoch(2),
        FirstEpoch::Epoch(2),
        ActionKind::MoveIn { slot: 1 },
    );
    f.a.edit_fee("2");
    if let Some(block) = f.view().block {
        if block.tick.is_some() {
            f.a.set_tick(true);
        }
        if let Some(sentence) = block.sentence {
            f.a.edit_sentence(sentence.sentence);
        }
    }
    f.script_continue(None);
    send_support::script_unspent(&f.sc, &outs);
    let fake = FakeEpochs::new(|_, _| FirstEpoch::Epoch(2));
    f.go(&fake).unwrap();
    assert_eq!(*fake.weighted.lock().unwrap(), [(0, 2, 1)]);
    assert!(fake.sent().is_empty());
}
