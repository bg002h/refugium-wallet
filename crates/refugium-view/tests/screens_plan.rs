//! Screens plan, model rows (the screens plan and its spec).
//! Each row's test is named exactly as the row.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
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
        v.total_line, "Total in this Refugium: not read yet",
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
    assert_eq!(v.total_line, "Total in this Refugium: not read yet");
    assert_eq!(
        v.enter_button.as_deref(),
        Some("Open Restore, step 5"),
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

/// A stand-in for `api::first_receivable_epoch` that records each request and answers from a script.
#[derive(Clone)]
struct FakeEpochs {
    log: EpochLog,
    answer: Arc<dyn Fn(Option<usize>, u32) -> FirstEpoch + Send + Sync>,
    core: Option<refugium_node::fake::ScriptedCore>,
}

impl FakeEpochs {
    fn new(answer: impl Fn(Option<usize>, u32) -> FirstEpoch + Send + Sync + 'static) -> Self {
        FakeEpochs {
            log: Arc::default(),
            answer: Arc::new(answer),
            core: None,
        }
    }
    fn requests(&self) -> Vec<(Option<usize>, u32, u32, u32, usize)> {
        self.log.lock().unwrap().clone()
    }
}

impl AddressApi for FakeEpochs {
    fn address(
        &self,
        _: mr_codec::api::AddressRequest,
        _: Network,
        _: &mut dyn Io,
    ) -> MrOutcome<Option<String>> {
        MrOutcome {
            report: Default::default(),
            result: Err(mr_codec::api::Failure::fail("no address in this fake")),
        }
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
    // A Receive read refreshes neither.
    sc.clear();
    script_receive_at(&sc, 0);
    receive_read(&mut b, &m, &mut node, &sc, &REAL).unwrap();
    assert_eq!(b.epoch_values(&m, &node), Some(&before));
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
