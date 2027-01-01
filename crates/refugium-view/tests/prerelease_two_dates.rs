//! Pre-release review of 8979d649, half A: a refuge whose heirs have a date each. Every date is
//! judged by itself: a passed one opens its heir's path, one still ahead never reads as opened, and a
//! date with a wait never hides another heir's date without one.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::format::{Dating, Tip};
use refugium_view::dashboard::grid::{Grid, GridCoin, GridRead, GridWallet, Tag, date_unix};
use refugium_view::epoch::{EpochValues, Kind};
use refugium_view::send::fallback::{Ack, FallbackKind, fallback_text};
use refugium_view::wallet::picker::{ChoiceInput, picker_row};
use refugium_view::wallet::{Coin, WalletInput, WalletScreen, wallet_screen};

const TIP: u64 = 1_000_000;

fn time(date: &str) -> u64 {
    u64::try_from(date_unix(date).unwrap()).unwrap()
}

fn label(paths: &str) -> String {
    format!(
        "member (0, 0) [card 0af3092e]: chain 0, change chain 1; {paths}; shape 0 (id 41a87051)"
    )
}

/// A main wallet of epoch 0 at noon of `today`; `first` is the earliest date of its label.
struct Case {
    label: String,
    now: u64,
    first: u64,
    kind: Kind,
}

fn case(paths: &str, today: &str, first: &str, kind: Kind) -> Case {
    Case {
        label: label(paths),
        now: time(today) + 43_200,
        first: time(first),
        kind,
    }
}

impl Case {
    /// Every text of the cell, its first opening and its tag.
    fn cell(&self, confirmations: u64) -> (String, Option<u64>, Option<Tag>) {
        let (d, o) = match self.kind {
            Kind::Open => (2, 1),
            Kind::InsideLead => (1, 0),
            _ => (0, 0),
        };
        let coin = GridCoin {
            before: None,
            sats: 100_000,
            confirmations,
            txid: "ab".repeat(32),
            vout: 0,
            time: Some(self.now - 600 * confirmations),
        };
        let read = GridRead {
            refuges: vec!["Savings".into()],
            wallets: vec![GridWallet {
                descriptor: String::new(),
                k: 0,
                e: 0,
                s: 0,
                label: self.label.clone(),
                coins: vec![coin],
            }],
            epochs: EpochValues {
                blocks: TIP,
                mediantime: self.now,
                d: vec![FirstEpoch::Epoch(d)],
                o: vec![FirstEpoch::Epoch(o)],
                limit: vec![None],
                time_axis: vec![Some((i64::try_from(self.first).unwrap(), 31_536_000))],
            },
            set_id: String::new(),
            complete: true,
            roles_known: true,
        };
        assert_eq!(read.epochs.kind(0, 0), Some(self.kind));
        let grid = Grid::build(&read);
        let cell = grid.cell(0, 0).unwrap();
        let tip = Tip {
            height: i64::try_from(TIP).unwrap(),
            time: i64::try_from(self.now).unwrap(),
        };
        let text = grid.cell_text(0, 0, Dating::Live(tip)).unwrap();
        (format!("{text:#?}"), cell.first.map(|f| f.f), cell.tag)
    }

    fn page(&self, confirmations: u64) -> WalletScreen {
        let coin = Coin {
            before: None,
            sats: 100_000,
            confirmations,
            block_time: Some(self.now - 600 * confirmations),
            change: false,
            from_me: None,
        };
        wallet_screen(&WalletInput {
            descriptor: "",
            refuge: "Savings",
            e: 0,
            label: &self.label,
            roles_known: true,
            coins: &[coin],
            blocks: TIP,
            mediantime: self.now,
            kind: Some(self.kind),
            d: &FirstEpoch::Epoch(0),
            move_target: false,
            date_passed: self.first < self.now,
        })
    }
}

/// Heir 1's date and wait, heir 2's date with a wait that has ended: heir 2 can spend now.
#[test]
fn a_later_date_that_is_passed_counts() {
    let c = case(
        "@0 any time; @1 from 2026-06-01 and each UTXO's confirmation + 5,000 blocks; @2 from 2026-09-01 and each UTXO's confirmation + 20 blocks",
        "2026-12-25",
        "2026-06-01",
        Kind::Open,
    );
    let (text, first, tag) = c.cell(30);
    assert_eq!(first, Some(TIP - 29 + 20), "{text}");
    assert_eq!(tag, Some(Tag::OpenToHeir), "{text}");
    let page = c.page(30);
    let far = (TIP - 29 + 5_000).to_string();
    let all = format!("{page:?}").replace(',', "");
    assert!(!all.contains(&far), "{all}");
}

/// Heir 1's date is passed and heir 2's is a year and a half ahead: nothing says heir 2's opened.
#[test]
fn a_later_date_still_ahead_never_reads_as_opened() {
    let c = case(
        "@0 any time; @1 from 2026-06-01 and each UTXO's confirmation + 5,000 blocks; @2 from 2028-06-01",
        "2026-12-25",
        "2026-06-01",
        Kind::Open,
    );
    let (text, first, _) = c.cell(30);
    assert_eq!(first, Some(TIP - 29 + 5_000), "{text}");
    let page = format!("{:#?}", c.page(30));
    for t in [&text, &page] {
        for line in t.lines().filter(|l| l.contains("2028-06-01")) {
            assert!(
                !line.contains("opened") && !line.contains("since") && !line.contains("Since"),
                "{line}\nin {t}"
            );
        }
    }
}

/// A date with a wait beside another heir's date without one: every text that names the first names
/// the second too, which can open the coins before the wait of the first has ended.
#[test]
fn a_date_without_a_wait_stands_beside_the_floor() {
    let c = case(
        "@0 any time; @1 from 2030-01-01 and each UTXO's confirmation + 52,560 blocks; @2 from 2030-02-01",
        "2029-11-25",
        "2030-01-01",
        Kind::InsideLead,
    );
    let page = c.page(30);
    assert!(
        format!("{:?}", page.card).contains("2030-02-01"),
        "{:?}",
        page.card
    );
    let deposits = format!("{:?}", page.deposits);
    assert!(deposits.contains("2030-02-01"), "{deposits}");
    let (text, _, _) = c.cell(30);
    let own = text
        .lines()
        .any(|l| l.contains("itself opens") && l.contains("2030-02-01"));
    assert!(own, "{text}");
    let input = ChoiceInput {
        descriptor: "",
        k: 0,
        refuge: "Savings",
        e: 0,
        kind: refugium_view::epoch::Kind::TakesDeposits,
        suggested: true,
        date_passed: false,
        label: &c.label,
        roles_known: true,
        blocks: TIP,
        mediantime: c.now,
    };
    let row = picker_row(&input);
    assert!(row.text.contains("2030-02-01"), "{}", row.text);
    let near = picker_row(&ChoiceInput {
        kind: Kind::InsideLead,
        suggested: false,
        ..input
    });
    assert!(near.text.contains("2030-02-01"), "{}", near.text);
    let change = fallback_text("Savings", 0, &c.label, FallbackKind::InsideLead, TIP, c.now);
    assert!(
        change.lines.iter().any(|l| l.contains("2030-02-01")),
        "{change:?}"
    );
    assert!(matches!(change.ack, Ack::Tick(_)), "{change:?}");
}

/// Heir 2's height without a wait is reached while heir 1's date is still ahead: the coins are open.
#[test]
fn a_reached_height_is_not_held_by_the_floor() {
    let c = case(
        "@0 any time; @1 from 2030-01-01 and each UTXO's confirmation + 52,560 blocks; @2 from height 990,000",
        "2029-11-25",
        "2030-01-01",
        Kind::Open,
    );
    let (text, first, tag) = c.cell(30);
    assert_eq!(
        (first, tag),
        (Some(990_000), Some(Tag::OpenToHeir)),
        "{text}"
    );
    let page = c.page(30);
    let card = format!("{:?}", page.card);
    assert!(!card.contains("whichever comes later"), "{card}");
}
