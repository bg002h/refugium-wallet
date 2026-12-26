//! The grid model (design/SPEC_grid.md, plan design/PLAN_grid.md): rows of the model phases.
//! Each test carries its TRACE row's name.

mod grid_support;

use grid_support::*;
use refugium_view::balance::FirstEpoch::{self, Epoch, Refused};
use refugium_view::dashboard::grid::{Axis, Path, Tag, lead_blocks};

fn first_f(g: &refugium_view::dashboard::grid::Grid, k: usize, e: u64) -> Option<u64> {
    g.cell(k, e).and_then(|c| c.first).map(|f| f.f)
}

fn tag(g: &refugium_view::dashboard::grid::Grid, k: usize, e: u64) -> Option<Tag> {
    g.cell(k, e).and_then(|c| c.tag)
}

// ---- step 1.1: the cell model ---------------------------------------------------------------

#[test]
fn grid_coin_opening_oldest() {
    let mut fx = Fx::at(1_250_000);
    fx.paths(0, 0, 0, &paths_of("two_path_oldest"));
    fx.coin(0, 0, 0, 1_200_000, 100)
        .coin(0, 0, 0, 1_240_000, 200);
    assert_eq!(
        first_f(&fx.grid(), 0, 0),
        Some(1_252_560),
        "the oldest coin's wait, not the newest coin's and not the earliest lock of a part"
    );
    let mut fx = Fx::at(1_250_010);
    fx.paths(0, 0, 0, &paths_of("two_path_oldest"));
    fx.coin(0, 0, 0, 1_240_000, 200)
        .coin(0, 0, 0, 1_250_010, 100);
    assert_eq!(
        first_f(&fx.grid(), 0, 0),
        Some(1_260_000),
        "after the oldest coin is refreshed and confirmed at 1,250,010, F is the height lock"
    );
}

#[test]
fn grp_cell_amount_and_state() {
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 10, 100)
        .unconfirmed(0, 0, 0, 20)
        .coin(0, 0, 1, TIP - 5, 7)
        .unconfirmed(0, 0, 1, 3)
        .coin(0, 3, 0, TIP - 5, 9_007_199_254_740_993);
    let g = fx.grid();
    let c = g.cell(0, 0);
    assert_eq!(
        c.map(|c| c.amount),
        Some(130),
        "every counted output of every wallet of the cell"
    );
    assert_eq!(
        c.map(|c| c.unconfirmed),
        Some(23),
        "the 0-confirmation outputs of every wallet"
    );
    assert_eq!(c.map(|c| c.variant_amount), Some(10), "slots above 0");
    assert_eq!(c.map(|c| c.variant_count), Some(1));
    assert_eq!(c.map(|c| c.funded), Some(true));
    assert_eq!(
        g.cell(0, 1).map(|c| c.funded),
        Some(false),
        "empty exactly when the amount is 0"
    );
    assert_eq!(g.cell(0, 1).map(|c| c.amount), Some(0));
    assert_eq!(
        g.row(0).map(|r| r.total),
        Some(130 + 9_007_199_254_740_993),
        "ROW TOTAL: the sum over every epoch, in u64 sats"
    );
}

#[test]
fn grp_first_coins_left_soon_due() {
    // S is the library's own conversion of 180 days.
    assert_eq!(lead_blocks(), mr_codec::eval::Lead::from_days(180).blocks);
    let tip = TIP as i64;
    // date wallet: F is the epoch date, confirmed or not.
    let mut fx = Fx::new();
    fx.coin(0, 1, 0, TIP - 5, 10);
    let g = fx.grid();
    let f = g.cell(0, 1).and_then(|c| c.first);
    assert_eq!(
        f.map(|f| (f.f, f.l, f.path)),
        Some((TIP + 32_560, 32_560, Path::Date))
    );
    let mut fx = Fx::new();
    fx.unconfirmed(0, 1, 0, 10);
    assert_eq!(
        first_f(&fx.grid(), 0, 1),
        Some(TIP + 32_560),
        "an unconfirmed coin of a date wallet opens at H"
    );
    // soon and due at the edges of S.
    for (l, soon, due) in [
        (lead_blocks() + 1, false, false),
        (lead_blocks(), false, false),
        (lead_blocks() - 1, true, false),
        (1, true, false),
        (0, false, true),
        (-5, false, true),
    ] {
        let mut fx = Fx::new();
        fx.paths(0, 0, 0, &date_paths(tip + l));
        fx.coin(0, 0, 0, TIP - 5, 10);
        let g = fx.grid();
        let c = g.cell(0, 0);
        assert_eq!(c.map(|c| c.soon()), Some(soon), "soon at L = {l}");
        assert_eq!(c.map(|c| c.due()), Some(due), "due at L = {l}");
    }
    // wait wallet: F = h + N on the wait path; unconfirmed-only wait coins have none.
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.coin(2, 0, 0, TIP - 100, 10);
    let f = fx.grid().cell(2, 0).and_then(|c| c.first);
    assert_eq!(
        f.map(|f| (f.f, f.l, f.path)),
        Some((TIP - 100 + 52_560, 52_460, Path::Wait))
    );
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.unconfirmed(2, 0, 0, 10);
    let g = fx.grid();
    assert_eq!(
        g.cell(2, 0).map(|c| c.first),
        Some(None),
        "an unconfirmed wait coin with no epoch date has no opening"
    );
    assert_eq!(g.cell(2, 0).map(|c| c.funded), Some(true));
    // a tie reads as date.
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, &format!("@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height {} (estimated between 2034-11-27 and 2035-05-26)", n(tip + 100)));
    fx.coin(2, 0, 0, TIP + 100 - 52_560, 10);
    let f = fx.grid().cell(2, 0).and_then(|c| c.first);
    assert_eq!(
        f.map(|f| (f.f, f.path)),
        Some((TIP + 100, Path::Date)),
        "a tie is date"
    );
    // with no confirmed output, a coin confirmed in the next block.
    let mut fx = Fx::new();
    assert_eq!(
        fx.grid().cell(2, 0).map(|c| c.new_opening),
        Some(Some(TIP + 10_000)),
        "min of h + N (blocks + 1 + 52,560) and the epoch date"
    );
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    assert_eq!(
        fx.grid().cell(2, 0).map(|c| c.new_opening),
        Some(Some(TIP + 1 + 52_560))
    );
    // a variant's earlier coin leads the cell.
    let mut fx = Fx::new();
    fx.coin(0, 1, 0, TIP - 5, 10);
    fx.paths(0, 1, 1, &date_paths(tip + 500));
    fx.coin(0, 1, 1, TIP - 5, 4);
    let f = fx.grid().cell(0, 1).and_then(|c| c.first);
    assert_eq!(
        f.map(|f| (f.f, f.slot)),
        Some((TIP + 500, 1)),
        "hidden variants included"
    );
}

#[test]
fn grp_time_lock_and_no_lock_detection() {
    let axis = |paths: &str| {
        let mut fx = Fx::new();
        fx.paths(0, 0, 0, paths);
        let g = fx.grid();
        let cal = g
            .cell(0, 0)
            .and_then(|c| c.calendar.clone())
            .map(|c| c.date);
        (g.row(0).map(|r| r.axis), cal)
    };
    assert_eq!(
        axis("@0 any time; @1 from 2033-01-01; @1 from 2031-01-01"),
        (Some(Axis::TimeLock), Some("2031-01-01".to_owned())),
        "the earliest of several parts"
    );
    assert_eq!(
        axis(
            "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2031-01-01"
        ),
        (Some(Axis::Blocks), None),
        "a from height part never makes a calendar cell"
    );
    assert_eq!(
        axis("@0 any time; @1 from after the year 9999"),
        (Some(Axis::Blocks), None),
        "from after the year 9999 is none"
    );
    assert_eq!(
        axis(&paths_of("no_lock")),
        (Some(Axis::NoLock), None),
        "every part ends any time"
    );
    assert_eq!(
        axis("@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)"),
        (Some(Axis::Blocks), None),
        "one part ending any time decides nothing"
    );
}

#[test]
fn grp_calendar_cell_hp() {
    let hp = |paths: &str, mediantime: u64| {
        let mut fx = Fx::new();
        fx.read.epochs.mediantime = mediantime;
        fx.paths(0, 0, 0, paths);
        fx.coin(0, 0, 0, TIP - 5, 10);
        let g = fx.grid();
        let c = g.cell(0, 0).cloned();
        let first = c.as_ref().map(|c| c.first.is_none());
        (c.and_then(|c| c.calendar).map(|c| c.hp), first)
    };
    let tip = TIP as i64;
    let cal = |d: &str| format!("@0 any time; @1 from {d}");
    assert_eq!(
        hp(&cal("2031-01-01"), MEDIANTIME),
        (Some(tip + 52_560), Some(true)),
        "no F from Hp"
    );
    assert_eq!(hp(&cal("2033-01-01"), MEDIANTIME).0, Some(tip + 157_824));
    assert_eq!(
        hp(&cal("2030-03-01"), MEDIANTIME).0,
        Some(tip + 8_496),
        "plain division"
    );
    assert_eq!(hp(&cal("2029-12-22"), MEDIANTIME).0, Some(tip - 1_440));
    assert_eq!(
        hp(&cal("2031-01-01"), MEDIANTIME + 300).0,
        Some(tip + 52_559),
        "31,535,700 / 600 = 52,559.5, not rounded"
    );
}

#[test]
fn grp_tag_table() {
    let cal = "@0 any time; @1 from 2031-01-01";
    // date refuge: Empty, Open to heir, Move soon, Funded.
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    fx.coin(0, 0, 0, TIP - 5, 10)
        .coin(0, 1, 0, TIP - 5, 10)
        .coin(0, 2, 0, TIP - 5, 10);
    let g = fx.grid();
    assert_eq!(tag(&g, 0, 0), Some(Tag::OpenToHeir), "epoch 0 is open");
    assert_eq!(
        tag(&g, 0, 1),
        Some(Tag::MoveSoon),
        "date path, inside the lead"
    );
    assert_eq!(tag(&g, 0, 2), Some(Tag::Funded), "takes deposits");
    assert_eq!(tag(&g, 0, 3), Some(Tag::Empty));
    // wait refuge: Refresh soon, Funded, Open to heir by due coins.
    let l = |l: i64| {
        let mut fx = Fx::new();
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
        fx.paths(2, 0, 0, &paths_of("wait_plain"));
        fx.coin(2, 0, 0, (TIP as i64 + l - 52_560) as u64, 10);
        tag(&fx.grid(), 2, 0)
    };
    assert_eq!(l(8_760), Some(Tag::RefreshSoon));
    assert_eq!(l(30_000), Some(Tag::Funded));
    assert_eq!(l(0), Some(Tag::OpenToHeir), "first coins due");
    // a calendar cell takes its kind's tag whatever the lock format.
    let calendar = |o: FirstEpoch, d: FirstEpoch, coin: bool| {
        let mut fx = Fx::new();
        fx.set_o(0, o).set_d(0, d);
        fx.paths(0, 1, 0, cal);
        if coin {
            fx.coin(0, 1, 0, TIP - 5, 10);
        }
        tag(&fx.grid(), 0, 1)
    };
    assert_eq!(
        calendar(Epoch(2), Epoch(3), true),
        Some(Tag::OpenToHeir),
        "epoch 1 open"
    );
    assert_eq!(
        calendar(Epoch(1), Epoch(2), true),
        Some(Tag::MoveSoon),
        "inside the lead"
    );
    assert_eq!(calendar(Epoch(1), Epoch(1), true), Some(Tag::Funded));
    assert_eq!(calendar(Epoch(1), Epoch(2), false), Some(Tag::Empty));
    // d(k) refused: no tag, funded or empty.
    let mut fx = Fx::new();
    fx.set_d(0, Refused("mr: no".to_owned()));
    fx.coin(0, 1, 0, TIP - 5, 10);
    let g = fx.grid();
    assert_eq!(
        (tag(&g, 0, 1), tag(&g, 0, 2)),
        (None, None),
        "a refused row is not tagged"
    );
    // no opening: no tag.
    let mut fx = Fx::new();
    fx.paths(0, 0, 0, &paths_of("no_lock"));
    fx.coin(0, 0, 0, TIP - 5, 10);
    let g = fx.grid();
    assert_eq!(
        (tag(&g, 0, 0), g.cell(0, 0).map(|c| c.no_opening)),
        (None, Some(true))
    );
    // d(k) none follows SP-2: not open means inside the lead.
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, FirstEpoch::None);
    fx.coin(0, 1, 0, TIP - 5, 10);
    assert_eq!(tag(&fx.grid(), 0, 1), Some(Tag::MoveSoon));
}

// ---- step 1.2: cell texts -------------------------------------------------------------------

use refugium_view::balance::sbtc;
use refugium_view::dashboard::format::{self, Dating, Tip, wait_text, when};
use refugium_view::dashboard::grid::texts::{self, CellText, MarkerLook};

const GLOSS0: &str = "Origin (epoch 0 in mr)";
const CLICK: &str = "Click or press Enter to open this wallet.";

fn amt_line(amount: u64, r: &str) -> String {
    format!("{} in this epoch of {r}", sbtc(amount))
}

fn text_or_empty(fx: &Fx, k: usize, e: u64) -> CellText {
    fx.grid().cell_text(k, e, fx.dating()).unwrap_or_default()
}

#[test]
fn grid_wait_cell_floor() {
    let tip = 1_000_000;
    let mut fx = Fx::at(tip);
    fx.paths(2, 0, 0, &paths_of("ordered_floor"));
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    let d = fx.dating();
    // empty: T-GR-116 at block 1,260,000.
    let t = text_or_empty(&fx, 2, 0);
    assert_eq!(
        t.hover,
        vec![
            GLOSS0.to_owned(),
            amt_line(0, "Rainy-day refuge"),
            format!(
                "This wallet holds no coins. A deposit confirmed in the next block opens to your heirs at {}.",
                when(1_260_000, d)
            ),
            CLICK.to_owned(),
        ],
        "T-GR-116 in place of T-GR-34 and T-GR-35"
    );
    // funded: the later of h + N and the floor, no second line.
    fx.coin(2, 0, 0, 1_000_000, 50);
    let g = fx.grid();
    assert_eq!(
        g.cell(2, 0).and_then(|c| c.first).map(|f| f.f),
        Some(1_260_000)
    );
    let t = text_or_empty(&fx, 2, 0);
    assert_eq!(
        t.reading,
        vec![format!("{} left", wait_text(260_000))],
        "no second line"
    );
    // a calendar floor ahead (probe B2): T-GR-113, T-GR-115, not due.
    let mut fx = Fx::at(1_060_000);
    fx.paths(2, 0, 0, &paths_of("calendar_floor"));
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    let d = fx.dating();
    let empty = text_or_empty(&fx, 2, 0);
    assert_eq!(
        empty.hover[2],
        format!(
            "This wallet holds no coins. Each deposit opens to your heirs {} after it confirms, or on 2033-05-18, whichever comes later",
            wait_text(52_560)
        ),
        "T-GR-34 then T-GR-114"
    );
    fx.coin(2, 0, 0, 1_000_000, 50);
    let t = text_or_empty(&fx, 2, 0);
    assert_eq!(
        t.reading.get(1).map(String::as_str),
        Some("opens 2033-05-18 at the earliest"),
        "T-GR-113"
    );
    assert_eq!(
        t.hover.get(2).cloned(),
        Some(format!(
            "The oldest coins here open to your heirs at {} or on 2033-05-18, whichever comes later.",
            when(1_052_560, d)
        )),
        "T-GR-115 in place of T-WS-07"
    );
    assert_eq!(
        fx.grid().cell(2, 0).map(|c| c.due()),
        Some(false),
        "not due at tip 1,060,000"
    );
}

#[test]
fn grid_cell_both_dates() {
    let mut fx = Fx::at(1_250_000);
    fx.paths(0, 0, 0, &paths_of("both_dates"));
    fx.set_o(0, Epoch(0)).set_d(0, Epoch(0));
    fx.coin(0, 0, 0, 1_249_000, 50);
    let d = fx.dating();
    let t = text_or_empty(&fx, 0, 0);
    assert_eq!(
        t.reading,
        vec![
            format!(
                "opens {}",
                format::about_when(1_260_000, d).unwrap_or_default()
            ),
            "opens 2033-05-18 at the latest".to_owned(),
        ],
        "a date cell by H with T-GR-105"
    );
    assert_eq!(
        t.hover,
        vec![
            GLOSS0.to_owned(),
            amt_line(50, "Family vault"),
            format!(
                "Every coin in this wallet opens to your heirs at {}.",
                when(1_260_000, d)
            ),
            "Origin itself opens to your heirs on 2033-05-18, if that comes first.".to_owned(),
            CLICK.to_owned(),
        ],
        "T-GR-106 in its funded hover"
    );
}

#[test]
fn grid_seconds_wait_cell_has_no_state() {
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, &paths_of("wait_seconds"));
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.coin(2, 0, 0, TIP - 10, 50);
    let t = text_or_empty(&fx, 2, 0);
    assert_eq!(t.reading, vec!["not known".to_owned()], "T-GR-26");
    assert_eq!(
        t.hover,
        vec![
            GLOSS0.to_owned(),
            amt_line(50, "Rainy-day refuge"),
            "Each deposit opens to your heirs 180 days after it confirms. This wait counts time, not blocks, so no date is shown for each coin. Open this wallet to see.".to_owned(),
            CLICK.to_owned(),
        ]
    );
    assert_eq!(tag(&fx.grid(), 2, 0), None, "no tag");
}

#[test]
fn grid_refused_row() {
    let mut fx = Fx::new();
    fx.set_d(0, Refused("mr: no".to_owned()));
    fx.coin(0, 1, 0, TIP - 5, 50);
    let t = text_or_empty(&fx, 0, 1);
    assert_eq!(t.reading, vec!["not known".to_owned()], "T-GR-26");
    assert_eq!(
        t.hover,
        vec![
            "Epoch I (epoch 1 in mr)".to_owned(),
            amt_line(50, "Family vault"),
            "Refugium Wallet cannot tell when this wallet opens. Its screen shows mr's reply."
                .to_owned(),
            CLICK.to_owned(),
        ],
        "T-GR-42"
    );
    assert_eq!(
        fx.grid().rule_line(0),
        "Refugium Wallet cannot tell when these wallets open. Open one to see mr's reply.",
        "T-GR-13"
    );
}

#[test]
fn grid_rule_line_texts() {
    let mut fx = Fx::new();
    let g = fx.grid();
    assert_eq!(
        g.rule_line(0),
        "Opens on a date, one epoch every 52,560 blocks (328 to 402 days)"
    );
    assert_eq!(
        g.rule_line(1),
        "Opens on a date, one epoch every 105,120 blocks (657 to 803 days)"
    );
    assert_eq!(
        g.rule_line(2),
        "Opens 52,560 blocks (328 to 402 days) after each deposit, or on a date",
        "T-DB-05"
    );
    fx.paths(2, 1, 0, &paths_of("wait_plain"));
    assert_eq!(
        fx.grid().rule_line(2),
        "Opens 52,560 blocks (328 to 402 days) after each deposit",
        "T-DB-06 without an epoch date"
    );
    fx.paths(0, 0, 0, &paths_of("no_lock"));
    assert_eq!(
        fx.grid().rule_line(0),
        "No path waits for a time",
        "T-GR-12"
    );
    fx.paths(1, 0, 0, "@0 any time; @1 from 2031-01-01");
    assert_eq!(
        fx.grid().rule_line(1),
        "Opens on dates mr counts in time, not blocks.",
        "T-GR-99"
    );
    fx.set_d(2, Refused("x".to_owned()));
    assert_eq!(
        fx.grid().rule_line(2),
        "Refugium Wallet cannot tell when these wallets open. Open one to see mr's reply.",
        "a refused d(k): T-GR-13"
    );
}

#[test]
fn grid_cell_short_reading_lines() {
    let mut fx = Fx::at(1_250_000);
    fx.set_o(0, Epoch(0)).set_d(0, Epoch(0));
    // a date cell: "opens about <Mon> <YYYY>" from the early edge of mr's band.
    fx.paths(0, 3, 0, &date_paths(1_312_560));
    let d = fx.dating();
    let about = format::about_when(1_312_560, d).unwrap_or_default();
    assert!(about.starts_with("about "), "{about}");
    assert_eq!(
        text_or_empty(&fx, 0, 3).reading,
        vec![format!("opens {about}")]
    );
    // past the year 9999.
    fx.paths(0, 4, 0, &date_paths(300_000_000_000));
    assert_eq!(
        text_or_empty(&fx, 0, 4).reading,
        vec!["opens after the year 9999".to_owned()]
    );
    // due: T-GR-16.
    fx.paths(0, 5, 0, &date_paths(1_249_000));
    fx.coin(0, 5, 0, 1_240_000, 10);
    assert_eq!(
        text_or_empty(&fx, 0, 5).reading,
        vec!["open to your heirs now".to_owned()]
    );
    // no tip: the height alone.
    let g = fx.grid();
    let t = g.cell_text(0, 3, Dating::Unknown).unwrap_or_default();
    assert_eq!(
        t.reading,
        vec!["opens at block 1,312,560".to_owned()],
        "T-GR-96"
    );
    // wait cell: blocks and a day range, then " left"; the epoch date adds T-GR-95.
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.coin(2, 0, 0, TIP - 43_800, 10);
    assert_eq!(
        text_or_empty(&fx, 2, 0).reading,
        vec!["8,760 blocks (54 to 67 days) left".to_owned()]
    );
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
    fx.coin(2, 0, 0, TIP - 50_000, 10);
    let d = fx.dating();
    let t = text_or_empty(&fx, 2, 0);
    let h = TIP as i64 + 10_000;
    assert_eq!(
        t.reading,
        vec![
            format!("{} left", wait_text(2_560)),
            format!(
                "opens {} at the latest",
                format::about_when(h, d).unwrap_or_default()
            ),
        ]
    );
    assert!(
        t.hover
            .contains(&format!("opens {} at the latest", when(h, d))),
        "the card carries T-DB-04 whole: {:?}",
        t.hover
    );
}

#[test]
fn grid_calendar_cell_reading_line() {
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(0)).set_d(0, Epoch(0));
    fx.paths(0, 0, 0, "@0 any time; @1 from 2031-01-01");
    fx.paths(0, 1, 0, "@0 any time; @1 from 2033-01-01");
    fx.coin(0, 0, 0, TIP - 5, 50);
    let t = text_or_empty(&fx, 0, 0);
    assert_eq!(t.reading, vec!["opens 2031-01-01".to_owned()], "T-GR-100");
    assert_eq!(
        t.hover,
        vec![
            GLOSS0.to_owned(),
            amt_line(50, "Family vault"),
            "Every coin in this wallet opens to your heirs on 2031-01-01.".to_owned(),
            CLICK.to_owned(),
        ],
        "T-GR-101"
    );
    let t = text_or_empty(&fx, 0, 1);
    assert_eq!(t.reading, vec!["opens 2033-01-01".to_owned()]);
    assert_eq!(
        t.hover[2], "This wallet holds no coins. Coins sent here open to your heirs on 2033-01-01.",
        "T-GR-102"
    );
    // a from height part makes a date cell with that H; from after the year 9999 is no calendar.
    fx.paths(0, 2, 0, "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26); @1 from 2031-01-01");
    assert!(fx.grid().cell(0, 2).is_some_and(|c| c.calendar.is_none()));
    assert!(
        text_or_empty(&fx, 0, 2).reading[0].starts_with("open"),
        "T-GR-15 or T-GR-16"
    );
    fx.paths(0, 3, 0, "@0 any time; @1 from after the year 9999");
    assert!(fx.grid().cell(0, 3).is_some_and(|c| c.calendar.is_none()));
}

#[test]
fn grid_calendar_cell_past_date() {
    let mut fx = Fx::new();
    fx.paths(0, 0, 0, "@0 any time; @1 from 2025-01-01");
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    fx.coin(0, 0, 0, TIP - 5, 50);
    assert_eq!(
        text_or_empty(&fx, 0, 0).reading,
        vec!["opened 2025-01-01".to_owned()],
        "T-GR-104"
    );
    assert_eq!(tag(&fx.grid(), 0, 0), Some(Tag::OpenToHeir));
    fx.set_o(0, Refused("x".to_owned()));
    assert_eq!(
        text_or_empty(&fx, 0, 0).reading,
        vec!["opens 2025-01-01".to_owned()],
        "o(k) refused: T-GR-100"
    );
}

#[test]
fn grid_wait_cell_calendar_line() {
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, &paths_of("wait_calendar"));
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    let d = fx.dating();
    let wait = wait_text(52_560);
    let empty = text_or_empty(&fx, 2, 0);
    assert_eq!(
        empty.reading[1], "opens 2031-06-01 at the latest",
        "T-GR-105"
    );
    assert_eq!(
        empty.hover[2],
        format!(
            "This wallet holds no coins. Each deposit opens to your heirs {wait} after it confirms, or on 2031-06-01 if that comes first"
        ),
        "T-GR-34 then T-GR-107"
    );
    fx.coin(2, 0, 0, TIP - 100, 50);
    let t = text_or_empty(&fx, 2, 0);
    assert_eq!(
        t.hover,
        vec![
            GLOSS0.to_owned(),
            amt_line(50, "Rainy-day refuge"),
            format!(
                "The oldest coins here open to your heirs at {}.",
                when(TIP as i64 - 100 + 52_560, d)
            ),
            "Origin itself opens to your heirs on 2031-06-01, if that comes first.".to_owned(),
            CLICK.to_owned(),
        ],
        "T-WS-07 then T-GR-106"
    );
}

#[test]
fn grid_due_hover_by_target() {
    let due = |trim: bool| {
        let mut fx = Fx::new();
        fx.paths(2, 0, 0, &paths_of("wait_plain"));
        if trim {
            fx.trim(2, 0);
            fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
        } else {
            fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
        }
        fx.coin(2, 0, 0, TIP - 60_000, 50);
        (text_or_empty(&fx, 2, 0), tag(&fx.grid(), 2, 0))
    };
    let (t, tg) = due(false);
    assert_eq!(tg, Some(Tag::OpenToHeir));
    assert_eq!(
        t.hover[2..4],
        [
            "Your heirs can spend these coins now.".to_owned(),
            "Move them forward to put them back under a later date.".to_owned(),
        ],
        "T-GR-39 then T-GR-109 where a target exists"
    );
    assert_eq!(
        t.name,
        "Rainy-day refuge, Origin epoch: Open to heir, 0.00000050 sBTC"
    );
    let (t, tg) = due(true);
    assert_eq!(tg, Some(Tag::OpenToHeir));
    assert_eq!(
        t.hover[2..4],
        [
            "Your heirs can spend these coins now.".to_owned(),
            "Refresh the wait to start their wait again.".to_owned(),
        ],
        "T-GR-39 then T-GR-41 with no epoch axis"
    );
    assert_eq!(
        t.name,
        "Rainy-day refuge, Origin epoch: Open to heir, 0.00000050 sBTC"
    );
}

#[test]
fn grid_hover_card_texts() {
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, FirstEpoch::None);
    fx.coin(0, 0, 0, TIP - 5, 50).coin(0, 1, 0, TIP - 5, 70);
    let d = fx.dating();
    assert_eq!(
        text_or_empty(&fx, 0, 0).hover,
        vec![
            GLOSS0.to_owned(),
            amt_line(50, "Family vault"),
            "Your heirs can spend these coins now.".to_owned(),
            "Coins sent here later are open to your heirs at once.".to_owned(),
            CLICK.to_owned(),
        ],
        "Origin open"
    );
    let h1 = fx.h(0, 1);
    assert_eq!(
        text_or_empty(&fx, 0, 1).hover,
        vec![
            "Epoch I (epoch 1 in mr)".to_owned(),
            amt_line(70, "Family vault"),
            format!(
                "Every coin in this wallet opens to your heirs at {}.",
                when(h1, d)
            ),
            "Move these coins forward before then.".to_owned(),
            CLICK.to_owned(),
        ],
        "Move soon adds T-GR-36 after T-WS-09"
    );
    // unconfirmed coins add T-GR-32 to the amount line.
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, FirstEpoch::None);
    fx.coin(0, 0, 0, TIP - 5, 50).unconfirmed(0, 0, 0, 7);
    assert_eq!(
        text_or_empty(&fx, 0, 0).hover[1],
        format!(
            "{}, of which {} is not confirmed yet",
            amt_line(57, "Family vault"),
            sbtc(7)
        )
    );
}

#[test]
fn grp_about_when() {
    assert_eq!(format::about_date("2036-02-21"), "about Feb 2036");
    assert_eq!(
        format::about_date("after the year 9999"),
        "after the year 9999"
    );
    let t = Tip {
        height: 1_302_560,
        time: 1_893_456_000,
    };
    let live = Dating::Live(t);
    assert_eq!(
        format::about_when(300_000_000_000, live).as_deref(),
        Some("after the year 9999")
    );
    assert_eq!(
        format::about_when(1_312_560, Dating::Unknown),
        None,
        "no tip gives T-GR-96"
    );
    assert_eq!(
        format::about_when(1_312_560, Dating::Stored(t)),
        format::about_when(1_312_560, live),
        "a stored tip gives the same short form"
    );
    let early = mr_codec::tip::height_band(1_312_560, t).0;
    assert_eq!(
        format::about_when(1_312_560, live),
        Some(format::about_date(&early))
    );
}

#[test]
fn grp_gr18_texts_verbatim() {
    let spec = include_str!("../../../design/SPEC_grid.md");
    let mut rows = vec![];
    for line in spec.lines().filter(|l| l.starts_with("| T-GR-")) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        rows.push((cols[1].to_owned(), cols[3].to_owned()));
    }
    assert!(rows.len() >= 100, "the GR-18 table has {} rows", rows.len());
    for (id, text) in &rows {
        assert_eq!(
            texts::t(id),
            text,
            "{id} equals the spec's text with its placeholders"
        );
        let lower = text.to_lowercase();
        for word in ["card", "hidden"] {
            assert!(
                !lower
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == word),
                "{id} holds \"{word}\""
            );
        }
    }
    for id in ["T-DB-04", "T-DB-05", "T-DB-06"] {
        assert!(!texts::t(id).is_empty(), "{id} is held once");
    }
    let mut ids: Vec<&str> = texts::TABLE.iter().map(|(i, _)| *i).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "each text is held once");
}

#[test]
fn grp_a11y_names() {
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    fx.coin(0, 0, 0, TIP - 5, 50).coin(0, 3, 0, TIP - 5, 70);
    let g = fx.grid();
    let row = g.row(0).cloned().unwrap_or_else(|| panic!("row 0"));
    assert_eq!(
        texts::label_name(&row, 1, 3),
        "Family vault, row 1 of 3, 0.00000120 sBTC",
        "T-GR-14"
    );
    assert_eq!(
        text_or_empty(&fx, 0, 0).name,
        "Family vault, Origin epoch: Open to heir, 0.00000050 sBTC",
        "T-GR-56"
    );
    assert_eq!(
        text_or_empty(&fx, 0, 3).name,
        "Family vault, Epoch 3: Funded, 0.00000070 sBTC",
        "Epoch 3, not Epoch III"
    );
    assert_eq!(
        text_or_empty(&fx, 0, 4).name,
        "Family vault, Epoch 4: Empty, 0.00000000 sBTC"
    );
    let mut fx = Fx::new();
    fx.set_d(0, Refused("x".to_owned()));
    fx.coin(0, 0, 0, TIP - 5, 50);
    assert_eq!(
        text_or_empty(&fx, 0, 0).name,
        "Family vault, Origin epoch: 0.00000050 sBTC",
        "no tag part with d(k) refused"
    );
    assert_eq!(
        texts::move_up_name("Rainy-day refuge"),
        "Move Rainy-day refuge up"
    );
    assert_eq!(
        texts::move_down_name("Rainy-day refuge"),
        "Move Rainy-day refuge down"
    );
    assert_eq!(
        texts::top_row_reason("Family vault"),
        "Family vault is already the top row."
    );
    assert_eq!(
        texts::bottom_row_reason("Family vault"),
        "Family vault is already the bottom row."
    );
    assert_eq!(
        texts::moved_text("Rainy-day refuge", 2, 3),
        "Rainy-day refuge moved to row 2 of 3"
    );
    assert_eq!(
        texts::order_chosen("Largest balance"),
        "Rows in Largest balance"
    );
    assert_eq!(
        texts::marker_name(MarkerLook::NotFunded, "Family vault"),
        "Family vault: more epochs to the right, none holding coins"
    );
    assert_eq!(
        texts::marker_name(MarkerLook::Funded, "Family vault"),
        "Family vault: more epochs to the right, funded"
    );
    assert_eq!(
        texts::marker_name(MarkerLook::Approaching, "Family vault"),
        "Family vault: more epochs to the right, funded, deadline approaching"
    );
    assert_eq!(
        texts::marker_name(MarkerLook::Past, "Family vault"),
        "Family vault: more epochs to the right, funded, past its deadline, your heirs can spend"
    );
}

// ---- step 1.3: the window, the scale, the placement and the footer sums ----------------------

use refugium_view::dashboard::grid::layout::{Layout, MarkKind, tick_step};

fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 0.05, "{what}: {a} is not {b}");
}

/// The x in px of block height `h` in `l`.
fn at(l: &Layout, h: f64) -> f64 {
    (h - l.edge) * l.scale
}

const YEAR: f64 = 52_560.0;

#[test]
fn grid_window_starts_at_oldest_funded_epoch() {
    let tip = TIP as f64;
    let mut fx = Fx::new();
    fx.coin(0, 1, 0, TIP - 5, 10).coin(0, 2, 0, TIP - 5, 10);
    let g = fx.grid();
    let l = g.layout(false);
    near(l.edge, tip + 32_560.0 - 45_990.0, "0.875 pitch before H(1)");
    assert!(
        l.cell(0, 0).is_none() && l.cell(1, 0).is_none(),
        "epoch 0 of Family vault and Long horizon not drawn"
    );
    assert!(l.cell(2, 0).is_some(), "Rainy-day's epoch 0 is drawn");
    assert_eq!(l.earlier_button.as_deref(), Some("Show 1 earlier epoch"));
    let l = g.layout(true);
    assert!(
        l.cell(0, 0).is_some() && l.cell(1, 0).is_some(),
        "pressing it draws the two cells"
    );
    assert_eq!(l.earlier_button.as_deref(), Some("Hide earlier epochs"));
    let mut fx = Fx::new();
    fx.coin(0, 3, 0, TIP - 5, 10);
    let l = fx.grid().layout(false);
    near(l.edge, tip + 91_690.0, "the left edge");
    assert!(
        l.tip_x.is_none() && l.today.is_none(),
        "the tip lies left of the edge: no today line"
    );
    assert_eq!(l.earlier_button.as_deref(), Some("Show 3 earlier epochs"));
    assert_eq!(l.earlier, 3, "epoch indices 0, 1 and 2");
}

/// Q24 (architect-canvas-q12-27): with the earlier epochs shown the left edge sits 0.875 pitch
/// before Origin's date, so Origin's cell lies whole inside the track.
#[test]
fn canvas_q24_earlier_shown_edge_before_origin() {
    let mut fx = Fx::new();
    fx.coin(0, 1, 0, TIP - 5, 10).coin(0, 2, 0, TIP - 5, 10);
    let g = fx.grid();
    let l = g.layout(true);
    let origins: Vec<_> = (0..3)
        .filter_map(|k| l.cell(k, 0))
        .map(|c| (c.x, c.ideal_x))
        .collect();
    assert!(!origins.is_empty(), "the Origin cells are drawn");
    assert!(
        origins.iter().all(|(x, _)| *x >= 0.0),
        "every Origin cell starts inside the track: {origins:?}"
    );
    let earliest = origins
        .iter()
        .map(|(_, i)| *i)
        .fold(f64::INFINITY, f64::min);
    near(
        earliest,
        0.875 * 131.0,
        "the earliest Origin 0.875 pitch from the left edge",
    );
}

#[test]
fn grid_no_funded_cell_subtitle() {
    let l = Fx::new().grid().layout(false);
    assert_eq!(l.subtitle, "Starts today: no epoch holds coins yet");
    assert_eq!(l.earlier_button, None);
    near(l.edge, TIP as f64 - 45_990.0, "the tip minus 0.875 pitch");
    near(at(&l, TIP as f64), 114.625, "114.6 px");
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 5, 10);
    assert_eq!(
        fx.grid().layout(false).subtitle,
        "Starts at the oldest epoch still holding coins"
    );
}

#[test]
fn grid_window_shows_due_wait_cell() {
    let mut fx = Fx::new();
    fx.reanchor(2, TIP as i64 + 52_560, 52_560);
    fx.coin(2, 1, 0, TIP - 105_120, 10);
    let g = fx.grid();
    assert_eq!(
        g.cell(2, 1).and_then(|c| c.first).map(|f| f.f),
        Some(TIP - 52_560)
    );
    let l = g.layout(false);
    let c = l.cell(2, 1).expect("the Epoch I cell is drawn");
    near(
        c.ideal_x,
        at(&l, TIP as f64 + 105_120.0),
        "the cell sits at H(I)'s x",
    );
    let m = c.mark.as_ref().expect("its amber X");
    assert_eq!(m.kind, MarkKind::X);
    near(m.x, at(&l, TIP as f64 - 52_560.0), "at F");
    assert!(
        m.x > 0.0 && m.x < l.tip_x.unwrap_or(0.0),
        "inside the panel, left of the today line"
    );
    assert!(c.leader, "joined by its leader");
}

#[test]
fn grid_rows_draw_to_one_epoch_past() {
    let mut fx = Fx::new();
    fx.set_d(0, Epoch(2));
    fx.coin(0, 0, 0, TIP - 5, 10).coin(0, 1, 0, TIP - 5, 10);
    assert_eq!(fx.grid().layout(true).drawn(0), vec![0, 1, 2, 3]);
    let mut fx = Fx::new();
    fx.set_d(0, Epoch(2));
    fx.coin(0, 4, 0, TIP - 5, 10);
    assert_eq!(fx.grid().layout(true).drawn(0), vec![0, 1, 2, 3, 4, 5]);
    let mut fx = Fx::new();
    fx.set_d(0, FirstEpoch::None);
    assert_eq!(
        fx.grid().layout(false).drawn(0),
        vec![0, 1],
        "no funded cell and d none"
    );
    fx.set_d(0, Refused("x".to_owned()));
    assert_eq!(
        fx.grid().layout(false).drawn(0),
        vec![0, 1],
        "a refused d(k) counts as 0"
    );
    let mut fx = Fx::new();
    fx.with_epochs(3);
    fx.set_d(0, Epoch(2));
    fx.coin(0, 2, 0, TIP - 5, 10);
    assert_eq!(
        fx.grid().layout(true).drawn(0),
        vec![0, 1, 2],
        "never past mr's last valid epoch"
    );
}

#[test]
fn grid_scale_per_shortest_delta() {
    let l = Fx::new().grid().layout(false);
    assert_eq!(l.p, 52_560, "yearly refuges only");
    near(l.scale * YEAR, 131.0, "131 px per 52,560 blocks");
    // one refuge with delta 367,920.
    let mut fx = Fx::new();
    fx.reanchor(0, TIP as i64 - 20_000, 367_920);
    fx.trim(1, 0).trim(2, 0);
    let l = fx.grid().layout(false);
    assert_eq!(l.p, 367_920);
    near(l.scale * 367_920.0, 131.0, "131 px per 367,920 blocks");
    near(l.tau, 18.714, "ticks 18.7 px apart");
    let labelled: Vec<&refugium_view::dashboard::grid::layout::Tick> =
        l.ticks.iter().filter(|t| t.label.is_some()).collect();
    assert_eq!(
        labelled.first().and_then(|t| t.label.clone()).as_deref(),
        Some("+5 yr")
    );
    assert_eq!(
        labelled.get(1).and_then(|t| t.label.clone()).as_deref(),
        Some("+10 yr")
    );
    near(labelled[1].x - labelled[0].x, 93.57, "93.6 px apart");
    // a 1-year and a 7-year refuge.
    let mut fx = Fx::new();
    fx.reanchor(1, TIP as i64 - 40_000, 367_920);
    let l = fx.grid().layout(false);
    assert_eq!(l.p, 52_560);
    let (a, b) = (l.cell(1, 0), l.cell(1, 1));
    near(
        b.map_or(0.0, |c| c.ideal_x) - a.map_or(0.0, |c| c.ideal_x),
        917.0,
        "the 7-year row's cells 917 px apart",
    );
    // no refuge with a delta.
    let mut fx = Fx::new();
    fx.trim(0, 0).trim(1, 0).trim(2, 0);
    let l = fx.grid().layout(false);
    assert_eq!(l.p, 52_560);
}

#[test]
fn grid_tick_labels_thin() {
    for (tau, k) in [
        (131.0, 1),
        (65.5, 2),
        (37.4, 2),
        (18.7, 5),
        (13.1, 10),
        (1.0, 50),
    ] {
        assert_eq!(tick_step(tau), k, "tau {tau}");
    }
    let l = Fx::new().grid().layout(false);
    assert!(l.ticks.len() >= 3);
    for t in &l.ticks {
        assert_eq!(
            t.label,
            Some(format!("+{} yr", t.n)),
            "k = 1 labels every tick"
        );
    }
    near(
        l.ticks[1].x - l.ticks[0].x,
        131.0,
        "a tick every 52,560 blocks",
    );
    near(
        l.ticks[0].x,
        at(&l, TIP as f64 + YEAR),
        "the first tick after the tip",
    );
    let mut fx = Fx::new();
    fx.reanchor(0, TIP as i64 - 20_000, 367_920);
    fx.trim(1, 0).trim(2, 0);
    let l = fx.grid().layout(false);
    for t in &l.ticks {
        assert_eq!(t.label.is_some(), t.n % 5 == 0, "tick {}", t.n);
    }
}

#[test]
fn grid_scale_counts_time_lock_delta() {
    let mut fx = Fx::new();
    let k = fx.add_refuge("Time lock", TIP as i64, 0, Kind::Date);
    fx.trim(k, 1);
    fx.paths(k, 0, 0, "@0 any time; @1 from 2030-01-01");
    fx.paths(k, 1, 0, "@0 any time; @1 from 2030-07-02");
    fx.reanchor(0, TIP as i64 - 20_000, 105_120);
    fx.trim(1, 0).trim(2, 0);
    let l = fx.grid().layout(false);
    assert_eq!(l.p, 26_208, "182 x 86,400 / 600");
    near(l.tau, 262.73, "tau");
    assert_eq!(l.step, 1);
}

fn calendar_fixture(first: &str, second: &str, fund_first: bool, fund_second: bool) -> (Fx, usize) {
    let mut fx = Fx::new();
    let k = fx.add_refuge("Calendar refuge", TIP as i64, 0, Kind::Date);
    fx.trim(k, 1);
    fx.paths(k, 0, 0, &format!("@0 any time; @1 from {first}"));
    fx.paths(k, 1, 0, &format!("@0 any time; @1 from {second}"));
    fx.coin(0, 0, 0, TIP - 5, 10);
    if fund_first {
        fx.coin(k, 0, 0, TIP - 5, 10);
    }
    if fund_second {
        fx.coin(k, 1, 0, TIP - 5, 10);
    }
    fx.set_o(k, Epoch(0)).set_d(k, Epoch(0));
    (fx, k)
}

#[test]
fn grid_calendar_date_placement_future() {
    let (fx, k) = calendar_fixture("2031-01-01", "2033-01-01", true, false);
    let g = fx.grid();
    assert_eq!(
        g.cell(k, 0).and_then(|c| c.calendar.clone()).map(|c| c.hp),
        Some(TIP as i64 + 52_560)
    );
    assert_eq!(
        g.cell(k, 1).and_then(|c| c.calendar.clone()).map(|c| c.hp),
        Some(TIP as i64 + 157_824)
    );
    let l = g.layout(false);
    near(l.edge, TIP as f64 - 20_000.0 - 45_990.0, "the left edge");
    let today = l.tip_x.expect("the today line");
    let (c0, c1) = (l.cell(k, 0).expect("cell 0"), l.cell(k, 1).expect("cell 1"));
    near(
        c0.ideal_x - today,
        131.0,
        "cell 0 is centred 131 px right of the today line",
    );
    assert!(
        (c1.ideal_x - today - 393.0).abs() < 0.5,
        "cell 1 about 393 px right: {}",
        c1.ideal_x - today
    );
    assert!(
        c0.mark.is_none() && c1.mark.is_none() && !c0.leader && !c1.leader,
        "no rail mark or leader"
    );
    assert_eq!(tag(&g, k, 0), Some(Tag::Funded));
    assert_eq!(tag(&g, k, 1), Some(Tag::Empty));
    assert_eq!(
        g.rule_line(k),
        "Opens on dates mr counts in time, not blocks."
    );
}

#[test]
fn grid_calendar_date_placement_past() {
    let (fx, k) = calendar_fixture("2025-01-01", "2029-12-22", false, true);
    let g = fx.grid();
    assert_eq!(
        g.cell(k, 1).and_then(|c| c.calendar.clone()).map(|c| c.hp),
        Some(TIP as i64 - 1_440)
    );
    assert_eq!(
        g.cell(k, 0).and_then(|c| c.calendar.clone()).map(|c| c.hp),
        Some(TIP as i64 - 262_944)
    );
    let l = g.layout(false);
    near(l.edge, TIP as f64 - 65_990.0, "the left edge");
    let c1 = l.cell(k, 1).expect("cell 1");
    near(
        l.tip_x.unwrap_or(0.0) - c1.ideal_x,
        3.589,
        "3.589 px left of the today line",
    );
    assert!(
        l.cell(k, 0).is_none(),
        "cell 0 lies left of the edge: not drawn"
    );
    assert_eq!(l.earlier_button.as_deref(), Some("Show 1 earlier epoch"));
    let mut fx = Fx::new();
    fx.paths(0, 0, 0, "@0 any time; @1 from 2030-01-01");
    assert_eq!(
        fx.grid()
            .cell(0, 0)
            .and_then(|c| c.calendar.clone())
            .map(|c| c.hp),
        Some(TIP as i64),
        "a date equal to the tip's date maps to the tip"
    );
}

#[test]
fn grid_empty_cell_ideal_x() {
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
    // an empty wait cell with an epoch date sits at that date's x; one without at tip + N.
    let l = fx.grid().layout(false);
    near(
        l.cell(2, 0).map_or(0.0, |c| c.ideal_x),
        at(&l, TIP as f64 + 10_000.0),
        "epoch date",
    );
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    let l = fx.grid().layout(false);
    near(
        l.cell(2, 0).map_or(0.0, |c| c.ideal_x),
        at(&l, TIP as f64 + YEAR),
        "tip + N",
    );
    // only unconfirmed wait coins: tip + N, no mark, no leader.
    fx.unconfirmed(2, 0, 0, 10);
    let l = fx.grid().layout(false);
    let c = l.cell(2, 0).expect("cell");
    near(c.ideal_x, at(&l, TIP as f64 + YEAR), "tip + N");
    assert!(c.mark.is_none() && !c.leader);
    // the dashed dot of an empty d(k) wait cell is at min(tip + N, H(d(k))).
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
    let l = fx.grid().layout(false);
    let m = l
        .cell(2, 1)
        .and_then(|c| c.mark.clone())
        .expect("a dashed dot");
    assert_eq!(m.kind, MarkKind::DashedDot);
    near(
        m.x,
        at(&l, TIP as f64 + YEAR),
        "H(d) is tip + 62,560, tip + N is lower",
    );
    fx.paths(2, 1, 0, "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,322,560 (estimated between 2034-11-27 and 2035-05-26)");
    let l = fx.grid().layout(false);
    let m = l
        .cell(2, 1)
        .and_then(|c| c.mark.clone())
        .expect("a dashed dot");
    near(m.x, at(&l, TIP as f64 + 20_000.0), "H = tip + 20,000");
}

#[test]
fn grid_no_opening_cell() {
    let mut fx = Fx::new();
    fx.trim(0, 1);
    fx.paths(0, 0, 0, &paths_of("no_lock"));
    fx.paths(0, 1, 0, &paths_of("no_lock"));
    fx.set_o(0, Epoch(0)).set_d(0, Epoch(0));
    fx.coin(0, 0, 0, TIP - 5, 10);
    let g = fx.grid();
    assert_eq!(g.row(0).map(|r| r.axis), Some(Axis::NoLock));
    for e in 0..2 {
        assert_eq!(tag(&g, 0, e), None, "no tag");
    }
    let t = g.cell_text(0, 0, fx.dating()).unwrap_or_default();
    assert_eq!(t.reading, vec!["any time".to_owned()], "T-GR-111");
    assert_eq!(
        t.hover[2], "No path of this wallet waits for a time: these coins can be spent now.",
        "T-GR-112"
    );
    assert_eq!(
        g.cell_text(0, 1, fx.dating()).unwrap_or_default().hover[2],
        "This wallet holds no coins.",
        "T-WS-10"
    );
    assert_eq!(g.rule_line(0), "No path waits for a time");
    let l = g.layout(false);
    let (c0, c1) = (l.cell(0, 0).expect("c0"), l.cell(0, 1).expect("c1"));
    assert!(c0.mark.is_none() && !c0.leader && c1.mark.is_none() && !c1.leader);
    near(c0.ideal_x, 114.625, "the left edge plus 0.875 pitch");
    near(c1.ideal_x - c0.ideal_x, 131.0, "one pitch on");
    // Family vault is not a no-lock refuge.
    let mut fx = Fx::new();
    fx.paths(0, 0, 0, &date_paths(1_282_560));
    let g = fx.grid();
    assert_eq!(g.row(0).map(|r| r.axis), Some(Axis::Blocks));
    assert_eq!(
        g.rule_line(0),
        "Opens on a date, one epoch every 52,560 blocks (328 to 402 days)"
    );
}

#[test]
fn grid_footer_cells_131_wide() {
    let mut fx = Fx::new();
    fx.with_epochs(30);
    fx.set_d(0, Epoch(28));
    fx.coin(0, 0, 0, TIP - 5, 10);
    let l = fx.grid().layout(false);
    assert_eq!(l.footer.len(), 30, "30 epoch indices");
    for (i, f) in l.footer.iter().enumerate() {
        assert_eq!(f.e, i as u64, "epoch order");
        near(f.width, 131.0, "131 px wide");
        near(
            f.x,
            131.0 * i as f64,
            "from the track's left edge, not aligned to the time line",
        );
    }
    near(
        l.scroll_width,
        l.extent.max(30.0 * 131.0),
        "the larger of the extent and the footer's total",
    );
    assert!(l.extent > 0.0);
}

#[test]
fn grp_cell_placement_and_leaders() {
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    // epoch 2 sits 10,000 blocks (about 25 px) after epoch 1's date: pushed right.
    fx.paths(0, 2, 0, &date_paths(fx.h(0, 1) + 10_000));
    for e in 0..4 {
        fx.coin(0, e, 0, TIP - 5, 10);
    }
    let g = fx.grid();
    let l = g.layout(false);
    let c: Vec<_> = (0..4)
        .map(|e| l.cell(0, e).cloned().expect("drawn"))
        .collect();
    near(c[1].x - c[0].x, 131.0, "a yearly row has 7 px gaps");
    near(
        c[2].x,
        c[1].x + 124.0 + 7.0,
        "pushed to the previous right edge plus the 7 px a yearly row keeps",
    );
    assert!(
        c[2].leader,
        "its top centre and rail mark differ by more than 1 px"
    );
    assert!(!c[1].leader, "an unpushed cell has none");
    assert!(c.windows(2).all(|w| w[0].x < w[1].x), "epoch order");
    for cell in &c {
        let off = cell
            .mark
            .as_ref()
            .map_or(0.0, |m| (cell.x + 62.0 - m.x).abs());
        assert_eq!(
            cell.leader,
            off > 1.0,
            "a leader exactly when the offset exceeds 1 px"
        );
    }
    let right = l.cells.iter().map(|c| c.x + 124.0).fold(0.0, f64::max);
    near(
        l.extent,
        right + 16.0,
        "the track ends 16 px right of the rightmost cell",
    );
}

#[test]
fn grp_rail_marks() {
    let mut fx = Fx::new();
    let k3 = fx.add_refuge("Calendar refuge", TIP as i64, 0, Kind::Date);
    let k4 = fx.add_refuge("No lock", TIP as i64, 0, Kind::Date);
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    for e in 0..3 {
        fx.coin(0, e, 0, TIP - 5, 10);
    }
    fx.set_d(2, Epoch(1));
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.set_o(2, Epoch(0));
    fx.coin(2, 0, 0, TIP - 43_800, 10);
    fx.trim(k3, 0);
    fx.paths(k3, 0, 0, "@0 any time; @1 from 2031-01-01");
    fx.coin(k3, 0, 0, TIP - 5, 10);
    fx.trim(k4, 0);
    fx.paths(k4, 0, 0, &paths_of("no_lock"));
    fx.coin(k4, 0, 0, TIP - 5, 10);
    fx.coin(1, 0, 0, TIP - 5, 10);
    fx.set_d(1, Refused("x".to_owned()));
    let l = fx.grid().layout(true);
    let mark = |k: usize, e: u64| l.cell(k, e).and_then(|c| c.mark.clone());
    let h = |k: usize, e: u64| fx.h(k, e) as f64;
    let m = mark(0, 0).expect("Open to heir");
    assert_eq!(m.kind, MarkKind::X);
    near(m.x, at(&l, h(0, 0)), "at F");
    assert_eq!(mark(0, 1).map(|m| m.kind), Some(MarkKind::X), "Move soon");
    let m = mark(0, 2).expect("Funded");
    assert_eq!(m.kind, MarkKind::IceDot);
    near(m.x, at(&l, h(0, 2)), "at F");
    let m = mark(0, 3).expect("an empty date cell");
    assert_eq!(m.kind, MarkKind::DimDot);
    near(m.x, at(&l, h(0, 3)), "at its date's x");
    assert_eq!(
        mark(2, 0).map(|m| m.kind),
        Some(MarkKind::X),
        "Refresh soon"
    );
    assert_eq!(
        mark(2, 1).map(|m| m.kind),
        Some(MarkKind::DashedDot),
        "the empty d(k) wait cell"
    );
    assert_eq!(mark(2, 2), None, "an empty wait cell that is not d(k)");
    assert_eq!(mark(k3, 0), None, "a calendar cell");
    assert_eq!(mark(k4, 0), None, "a no-opening cell");
    assert_eq!(mark(1, 0), None, "a refused row");
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.unconfirmed(2, 0, 0, 10);
    assert_eq!(
        fx.grid()
            .layout(true)
            .cell(2, 0)
            .and_then(|c| c.mark.clone()),
        None,
        "a funded cell with no F"
    );
}

#[test]
fn grp_axis_and_heading_texts() {
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    fx.set_o(1, Epoch(0)).set_d(1, Epoch(0));
    fx.coin(0, 0, 0, TIP - 5, 50)
        .coin(1, 0, 0, TIP - 5, 20)
        .coin(2, 0, 0, TIP - 5, 5);
    let g = fx.grid();
    let l = g.layout(false);
    assert_eq!(l.subtitle, "Starts at the oldest epoch still holding coins");
    assert_eq!(
        l.today,
        Some(("Today".to_owned(), "block 1,302,560".to_owned())),
        "T-GR-07 and T-GR-08"
    );
    assert_eq!(l.total_chip, format!("Total {}", sbtc(75)));
    let f0 = l.footer.first().expect("footer cell 0");
    assert_eq!(
        (f0.e, f0.sum, f0.open_sum),
        (0, 75, Some(70)),
        "sums and open-to-heir sums (Long horizon's date has passed: its coins are due, so Open to heir too)"
    );
    assert!(
        l.footer
            .iter()
            .skip(1)
            .all(|f| f.open_sum.is_none() && f.sum == 0)
    );
    // ticks: "+<n> yr" on the multiples of k.
    assert_eq!(
        l.ticks.first().and_then(|t| t.label.clone()).as_deref(),
        Some("+1 yr")
    );
    // the footer totals are the header total.
    assert_eq!(g.rows.iter().map(|r| r.total).sum::<u64>(), 75);
}

// ---- step 1.4: the wait ring ----------------------------------------------------------------

use refugium_view::dashboard::grid::Ring;

/// A Rainy-day wait cell (2, 0) with no epoch date whose first coins have `l` blocks left.
fn ring_at(l: i64) -> Option<Ring> {
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.coin(2, 0, 0, (TIP as i64 + l - 52_560) as u64, 10);
    fx.grid().cell(2, 0).and_then(|c| c.ring())
}

fn arc(r: Option<Ring>) -> Option<f64> {
    r.and_then(|r| r.arc)
}

#[test]
fn grid_ring_drains_from_twelve() {
    // L 13,140 of N 52,560: a quarter turn, amber (soon).
    let r = ring_at(13_140);
    near(
        arc(r).unwrap_or(-1.0),
        0.25,
        "a quarter turn from 12 o'clock",
    );
    assert_eq!(r.map(|r| r.amber), Some(true));
    // L / N = 5 / 12 ends at the 5 o'clock point: 150 degrees.
    let five = arc(ring_at(21_900)).unwrap_or(-1.0);
    near(five * 360.0, 150.0, "12:00 to 5:00");
    assert!(
        arc(ring_at(21_899)).unwrap_or(9.0) < five,
        "one block lower ends earlier"
    );
    assert_eq!(arc(ring_at(0)), None, "L 0: no arc");
    assert_eq!(
        ring_at(30_000).map(|r| r.amber),
        Some(false),
        "ice-300 when not soon"
    );
    assert!(ring_at(1).is_some_and(|r| r.amber));
    assert!(
        ring_at(lead_blocks()).is_some_and(|r| !r.amber),
        "L = S is not soon"
    );
}

#[test]
fn grid_ring_follows_date_path() {
    let wait_with_h = |h: i64| {
        format!(
            "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height {} (estimated between 2034-11-27 and 2035-05-26)",
            n(h)
        )
    };
    let tip = TIP as i64;
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(2)).set_d(2, Epoch(3));
    fx.paths(2, 2, 0, &wait_with_h(tip + 20_000));
    fx.coin(2, 2, 0, (tip + 40_000 - 52_560) as u64, 10);
    let g = fx.grid();
    let r = g.cell(2, 2).and_then(|c| c.ring());
    near(
        arc(r).unwrap_or(-1.0),
        20_000.0 / 52_560.0,
        "the arc is H - blocks over N",
    );
    assert_eq!(r.map(|r| r.amber), Some(true));
    assert_eq!(tag(&g, 2, 2), Some(Tag::MoveSoon));
    let l = g.layout(true);
    let m = l
        .cell(2, 2)
        .and_then(|c| c.mark.clone())
        .expect("the rail mark");
    near(m.x, at(&l, tip as f64 + 20_000.0), "at H's x");
    // H = tip + 40,000 and d = 2: ice-300 and Funded.
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(2)).set_d(2, Epoch(2));
    fx.paths(2, 2, 0, &wait_with_h(tip + 40_000));
    fx.coin(2, 2, 0, (tip + 40_000 - 52_560) as u64, 10);
    let g = fx.grid();
    let r = g.cell(2, 2).and_then(|c| c.ring());
    near(arc(r).unwrap_or(-1.0), 40_000.0 / 52_560.0, "the arc");
    assert_eq!(r.map(|r| r.amber), Some(false));
    assert_eq!(tag(&g, 2, 2), Some(Tag::Funded));
}

#[test]
fn grp_ring_cases() {
    // clamped to 0..1.
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.paths(2, 0, 0, &format!("@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height {} (estimated between 2034-11-27 and 2035-05-26)", n(TIP as i64 + 100_000)));
    fx.coin(2, 0, 0, TIP - 5, 10);
    near(
        arc(fx.grid().cell(2, 0).and_then(|c| c.ring())).unwrap_or(-1.0),
        1.0,
        "L above N clamps to a full turn",
    );
    // only unconfirmed wait coins: full arc, ice-300.
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.unconfirmed(2, 0, 0, 10);
    let r = fx.grid().cell(2, 0).and_then(|c| c.ring());
    near(arc(r).unwrap_or(-1.0), 1.0, "full arc");
    assert_eq!(r.map(|r| r.amber), Some(false));
    // an empty wait cell: bezel and track, no arc.
    let r = Fx::new().grid().cell(2, 0).and_then(|c| c.ring());
    assert_eq!(
        r,
        Some(Ring {
            arc: None,
            amber: false
        })
    );
    // a first-coins wallet with no N (seconds): no arc.
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.paths(2, 0, 0, &format!("@0 each UTXO's confirmation + 15,552,000 seconds; @1 from height {} (estimated between 2034-11-27 and 2035-05-26)", n(TIP as i64 + 10_000)));
    fx.coin(2, 0, 0, TIP - 5, 10);
    let r = fx.grid().cell(2, 0).and_then(|c| c.ring());
    assert!(r.is_some(), "still a wait cell");
    assert_eq!(arc(r), None);
    // d(k) refused: no arc.
    let mut fx = Fx::new();
    fx.set_d(2, Refused("x".to_owned()));
    fx.paths(2, 0, 0, &paths_of("wait_plain"));
    fx.coin(2, 0, 0, TIP - 5, 10);
    assert_eq!(arc(fx.grid().cell(2, 0).and_then(|c| c.ring())), None);
    // a calendar cell: no arc (a calendar page, no ring).
    let mut fx = Fx::new();
    fx.paths(0, 0, 0, "@0 any time; @1 from 2031-01-01");
    fx.coin(0, 0, 0, TIP - 5, 10);
    assert_eq!(arc(fx.grid().cell(0, 0).and_then(|c| c.ring())), None);
    // first coins in a wallet with N 1,000 and a variant with N 500 (same F): the arc is L / 500 (Q2).
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.paths(
        2,
        0,
        0,
        "@0 any time; @1 each UTXO's confirmation + 1,000 blocks",
    );
    fx.paths(
        2,
        0,
        1,
        "@0 any time; @1 each UTXO's confirmation + 500 blocks",
    );
    fx.coin(2, 0, 0, TIP - 600, 10);
    fx.coin(2, 0, 1, TIP - 100, 10);
    let g = fx.grid();
    assert_eq!(g.cell(2, 0).and_then(|c| c.first).map(|f| f.l), Some(400));
    near(
        arc(g.cell(2, 0).and_then(|c| c.ring())).unwrap_or(-1.0),
        400.0 / 500.0,
        "L / 500",
    );
}

// ---- step 3.1: orders and the settings file -------------------------------------------------

use refugium_view::dashboard::grid::order::{Order, OrderState};
use refugium_view::dashboard::grid::settings::{Record, Store, dismissed_entry, key};

/// GR-9.1: Soonest to open: a refuge with no coins last, ties in creation order; Largest balance by row total.
#[test]
fn grid_sorts_and_ties() {
    let mut fx = Fx::new();
    // (0, 1): F = tip + 32,560; (1, 0) and (2, 0) are due (the tip); k3 has no coins.
    fx.coin(0, 1, 0, TIP - 5, 100);
    fx.coin(1, 0, 0, TIP - 5, 300);
    let kf = fx.add_refuge("Fourth", TIP as i64 - 30_000, 52_560, Kind::Date);
    fx.coin(kf, 0, 0, TIP - 5, 300);
    let ku = fx.add_refuge("Unfunded", TIP as i64 + 10_000, 52_560, Kind::Date);
    assert_eq!((kf, ku), (3, 4));
    let g = fx.grid();
    assert_eq!(
        g.order(Order::Soonest, &[]),
        vec![1, 3, 0, 2, 4],
        "due cells count as the tip and tie in creation order; no coins last"
    );
    assert_eq!(
        g.order(Order::Largest, &[]),
        vec![1, 3, 0, 2, 4],
        "by row total, ties in creation order, no coins last"
    );
    assert_eq!(g.order(Order::Creation, &[]), vec![0, 1, 2, 3, 4]);
}

/// GR-9.1 (review r3 I-2): a funded calendar cell counts at its placement height.
#[test]
fn grid_sort_calendar_refuge_by_placement() {
    let order = |date: &str| {
        let mut fx = Fx::new();
        fx.coin(0, 1, 0, TIP - 5, 10);
        let k = fx.add_refuge("Calendar refuge", TIP as i64, 0, Kind::Date);
        fx.trim(k, 0);
        fx.paths(k, 0, 0, &format!("@0 any time; @1 from {date}"));
        fx.coin(k, 0, 0, TIP - 5, 10);
        fx.set_o(k, Epoch(0)).set_d(k, Epoch(0));
        assert_eq!(k, 3);
        fx.grid().order(Order::Soonest, &[])
    };
    assert_eq!(order("2030-03-01"), vec![3, 0, 1, 2], "Hp = tip + 8,496");
    assert_eq!(order("2031-01-01"), vec![0, 3, 1, 2], "Hp = tip + 52,560");
    assert_eq!(
        order("2029-12-22"),
        vec![3, 0, 1, 2],
        "Hp = tip - 1,440 counts as the tip"
    );
}

/// GR-9.7: a move starts from the rows shown, not the stored order, and the active order becomes Your order.
#[test]
fn grid_move_switches_to_your_order() {
    let mut fx = Fx::new();
    fx.coin(0, 1, 0, TIP - 5, 100);
    fx.coin(1, 0, 0, TIP - 5, 300);
    fx.coin(2, 0, 0, TIP - 5, 200);
    let g = fx.grid();
    let mut s = OrderState {
        order: Order::Creation,
        yours: vec![2, 1, 0],
    };
    assert!(s.move_row(&g, 0, true));
    assert_eq!(s.order, Order::Yours);
    assert_eq!(
        s.shown(&g),
        vec![1, 0, 2],
        "from the rows shown, not the stored order"
    );
    let mut s = OrderState {
        order: Order::Largest,
        yours: vec![2, 1, 0],
    };
    assert_eq!(s.shown(&g), vec![1, 2, 0]);
    assert!(s.move_row(&g, 1, true));
    assert_eq!(s.order, Order::Yours, "the menu checks Your order");
    assert_eq!(
        s.shown(&g),
        vec![2, 1, 0],
        "the sorted order with that move"
    );
    assert!(
        !s.move_row(&g, 0, true),
        "Move down on the bottom row does nothing"
    );
    let before = s.clone();
    assert!(!s.move_row(&g, 2, false));
    assert_eq!(s, before, "Move up on the top row does nothing");
}

/// GR-9.8: a saved Your order [2, 0] on a card with K = 3: rows 2, 0, 1.
#[test]
fn grid_new_refuge_joins_end() {
    let g = Fx::new().grid();
    assert_eq!(g.order(Order::Yours, &[2, 0]), vec![2, 0, 1]);
    assert_eq!(
        g.order(Order::Yours, &[]),
        vec![0, 1, 2],
        "before the first move it equals Creation order"
    );
    assert_eq!(
        g.order(Order::Yours, &[1, 1, 7, 0]),
        vec![1, 0, 2],
        "a repeat or an unknown index is dropped"
    );
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("grid-settings-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    if let Err(e) = std::fs::create_dir_all(&d) {
        panic!("a scratch folder: {e}");
    }
    d
}

/// GR-9.8, GR-21 item 6: Your order survives a reopen; the file holds neither the set id nor a refuge name in clear;
/// it parses as the JSON of GR-21 item 6 under SHA-256("refugium-grid\n" + the set id); a file that does not parse
/// reads as absent and is replaced at the next write.
#[test]
fn grid_order_remembered_hashed() {
    let dir = scratch("hashed");
    let set_id = "52f7710efc8c50c5";
    let mut st = Store::open(Some(&dir));
    st.set(
        set_id,
        Record {
            order: Order::Yours,
            yours: vec![2, 0, 1],
            dismissed: vec![],
        },
    );
    let again = Store::open(Some(&dir));
    let r = again.record(set_id);
    assert_eq!(r.order, Order::Yours);
    assert_eq!(r.yours, vec![2, 0, 1]);
    let text = std::fs::read_to_string(dir.join("grid-settings")).expect("the file");
    assert!(!text.contains(set_id), "no set id in clear");
    for name in ["Family vault", "Long horizon", "Rainy-day refuge"] {
        assert!(!text.contains(name), "no refuge name in clear");
    }
    let v: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(v["v"], 1);
    assert_eq!(v["refugia"][key(set_id)]["order"], "yours");
    assert_eq!(
        v["refugia"][key(set_id)]["yours"],
        serde_json::json!([2, 0, 1])
    );
    // The key is SHA-256("refugium-grid\n" + set id), lowercase hex.
    assert_eq!(key(set_id).len(), 64);
    assert!(
        key(set_id)
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    // A file that does not parse is absent, and replaced at the next write.
    std::fs::write(dir.join("grid-settings"), "{ not json").expect("write");
    let mut st = Store::open(Some(&dir));
    assert_eq!(st.record(set_id), Record::default(), "absent");
    st.set(
        set_id,
        Record {
            order: Order::Largest,
            ..Record::default()
        },
    );
    let text = std::fs::read_to_string(dir.join("grid-settings")).expect("the file");
    assert!(
        serde_json::from_str::<serde_json::Value>(&text).is_ok(),
        "replaced"
    );
    assert_eq!(Store::open(Some(&dir)).record(set_id).order, Order::Largest);
    let _ = std::fs::remove_dir_all(&dir);
}

/// GR-21 item 6: written as `.tmp`, flush, rename; failures silent; a write keeps the other Refugia's records; a file
/// with another `v` is absent; a txid in the dismissed hash is hex; a folder the `.tmp` cannot be created in leaves the
/// choice applying for the session, nothing shown, nothing panicking, no file.
#[test]
fn grp_settings_file_robustness() {
    let dir = scratch("robust");
    let (a, b) = ("52f7710efc8c50c5", "aaaaaaaaaaaaaaaa");
    let mut st = Store::open(Some(&dir));
    st.set(
        a,
        Record {
            order: Order::Soonest,
            yours: vec![1, 0],
            dismissed: vec![dismissed_entry(a, &"ab".repeat(32), 1)],
        },
    );
    assert!(
        !dir.join("grid-settings.tmp").exists(),
        "the .tmp is renamed away"
    );
    let mut other = Store::open(Some(&dir));
    // This process has already read A when another changes it. Its write
    // to B must leave the new value of A alone.
    st.set(
        a,
        Record {
            order: Order::Largest,
            ..st.record(a)
        },
    );

    other.set(
        b,
        Record {
            order: Order::Largest,
            ..Record::default()
        },
    );
    let newer = Store::open(Some(&dir));
    assert_eq!(newer.record(a).order, Order::Largest);
    assert_eq!(newer.record(b).order, Order::Largest);
    st.set(
        a,
        Record {
            order: Order::Soonest,
            ..st.record(a)
        },
    );
    let both = Store::open(Some(&dir));
    assert_eq!(
        both.record(a).order,
        Order::Soonest,
        "a write keeps the other Refugia's records"
    );
    assert_eq!(both.record(b).order, Order::Largest);
    let e = dismissed_entry(a, &"ab".repeat(32), 1);
    assert_eq!(e.len(), 64);
    assert!(
        e.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "hex"
    );
    assert_ne!(e, dismissed_entry(a, &"ab".repeat(32), 2));
    // Another `v`: absent.
    std::fs::write(dir.join("grid-settings"), r#"{"v":2,"refugia":{}}"#).expect("write");
    assert_eq!(Store::open(Some(&dir)).record(a), Record::default());
    // A folder path through a regular file: the choice applies for the session, no file, no panic.
    let file = dir.join("a-file");
    std::fs::write(&file, "x").expect("write");
    let mut st = Store::open(Some(&file.join("sub")));
    st.set(
        a,
        Record {
            order: Order::Largest,
            ..Record::default()
        },
    );
    assert_eq!(
        st.record(a).order,
        Order::Largest,
        "applies for the session"
    );
    assert!(!file.join("sub").exists(), "no file appears");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- step 4.1: the arrival banners ----------------------------------------------------------

use refugium_view::dashboard::grid::banner::{banners, dismiss};

/// GR-12.1: o = 1: a coin in wallet (0, 0) confirmed at a height at or above its epoch date shows the Main banner alone,
/// T-GR-66 and T-GR-67, and no variant banner; a coin confirmed below it shows no banner; an unconfirmed one shows T-GR-68.
#[test]
fn grid_banner_arrived_coin() {
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 5, 10_000);
    let b = banners(&fx.read, &[]);
    let m = b.main.expect("the Main banner");
    assert!(b.variant.is_none(), "no variant banner");
    assert_eq!(
        m.heading,
        "Coins arrived in an epoch that is already open to your heirs"
    );
    assert_eq!(
        m.body,
        "0.00010000 sBTC reached Family vault, Origin in block 1,302,555. Your heirs can spend these coins now. Open the wallet to move them forward."
    );
    assert_eq!(m.open.as_deref(), Some("Open Origin"));
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 30_000, 10_000);
    assert_eq!(
        banners(&fx.read, &[]),
        Default::default(),
        "a coin confirmed below the epoch date shows none"
    );
    let mut fx = Fx::new();
    fx.unconfirmed(0, 0, 0, 10_000);
    let m = banners(&fx.read, &[]).main.expect("the Main banner");
    assert!(
        m.body.contains("is not confirmed yet"),
        "T-GR-68: {}",
        m.body
    );
}

#[test]
fn grid_banner_arrival_boundaries() {
    // date cell (0, 0): epoch date H = TIP - 20,000: a coin confirmed AT H arrives, one block before does not.
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 20_000, 10_000);
    assert!(
        banners(&fx.read, &[]).main.is_some(),
        "confirmed at H arrives"
    );
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 20_001, 10_000);
    assert_eq!(
        banners(&fx.read, &[]),
        Default::default(),
        "confirmed at H - 1 does not"
    );
    // floored wait (2, 0): the coin's own opening h + N <= tip: at the tip arrives, one past does not.
    let floored = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";
    let build = |tip: u64, at: u64| {
        let mut fx = Fx::at(tip);
        let k = fx.add_refuge("Floored", 1_260_000, 0, Kind::Date);
        fx.trim(k, 0);
        fx.paths(k, 0, 0, floored);
        fx.set_o(k, Epoch(1)).set_d(k, Epoch(1));
        fx.coin(k, 0, 0, at, 1_000);
        banners(&fx.read, &[]).main.is_some()
    };
    assert!(
        build(1_332_560, 1_280_000),
        "h + N = tip: open now, arrives"
    );
    assert!(
        !build(1_332_559, 1_280_000),
        "h + N = tip + 1: not open yet"
    );
    assert!(
        build(1_340_000, 1_260_000),
        "confirmed at the floor arrives"
    );
    assert!(
        !build(1_340_000, 1_259_999),
        "confirmed one block before the floor does not"
    );
}

#[test]
fn grid_o_refused_no_open_claim() {
    let mut fx = Fx::new();
    fx.coin(0, 3, 0, TIP - 10, 50_000);
    fx.unconfirmed(0, 4, 0, 7_000);
    fx.set_o(0, Refused("mr: no".to_owned()));
    let g = fx.grid();
    assert_ne!(g.cell(0, 3).and_then(|c| c.tag), Some(Tag::OpenToHeir));
    assert_eq!(g.cell(0, 3).expect("confirmed coins").tag, None);
    let hover = g.cell_text(0, 3, fx.dating()).unwrap().hover;
    assert!(
        !hover
            .iter()
            .any(|l| l == "Your heirs can spend these coins now."),
        "{hover:?}"
    );
    assert_eq!(banners(&fx.read, &[]).main, None);

    // a cell whose epoch is open by its date, one confirmed and one unconfirmed coin: arrives with o(k) normal,
    // never with o(k) refused (GR-12.1, Brian 2026-11-20).
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 20_000, 10_000);
    fx.unconfirmed(0, 0, 0, 7_000);
    assert!(banners(&fx.read, &[]).main.is_some(), "control: arrives");
    fx.set_o(0, Refused("mr: no".to_owned()));
    assert_eq!(
        banners(&fx.read, &[]).main,
        None,
        "o refused: no arrived coin"
    );
}

#[test]
fn grid_banner_unconfirmed_needs_height_reached() {
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(5));
    fx.unconfirmed(0, 4, 0, 7_000);
    assert_eq!(
        banners(&fx.read, &[]).main,
        None,
        "from height above blocks"
    );
}

#[test]
fn grid_floored_due_coin_hover_has_no_open_at_once() {
    for floor in ["ordered_floor", "calendar_floor"] {
        let mut fx = Fx::at(1_400_000);
        fx.paths(2, 0, 0, &paths_of(floor));
        fx.set_o(2, Epoch(1)).set_d(2, Epoch(2));
        fx.coin(2, 0, 0, 1_300_000, 50_000);
        let g = fx.grid();
        assert_eq!(
            g.cell(2, 0).and_then(|c| c.tag),
            Some(Tag::OpenToHeir),
            "{floor}: due"
        );
        let hover = g.cell_text(2, 0, fx.dating()).unwrap().hover;
        assert!(
            !hover
                .iter()
                .any(|l| l == "Coins sent here later are open to your heirs at once."),
            "{floor}: {hover:?}"
        );
    }
}

#[test]
fn grid_floored_wait_open_epoch_not_open_to_heir() {
    for floor in ["ordered_floor", "calendar_floor"] {
        let mut fx = Fx::at(1_300_000);
        fx.paths(2, 0, 0, &paths_of(floor));
        fx.set_o(2, Epoch(1)).set_d(2, Epoch(2));
        fx.coin(2, 0, 0, 1_299_990, 50_000);
        let g = fx.grid();
        assert_ne!(
            g.cell(2, 0).and_then(|c| c.tag),
            Some(Tag::OpenToHeir),
            "{floor}"
        );
        let hover = g.cell_text(2, 0, fx.dating()).unwrap().hover;
        assert!(
            !hover
                .iter()
                .any(|l| l == "Your heirs can spend these coins now."
                    || l == "Coins sent here later are open to your heirs at once."),
            "{floor}: {hover:?}"
        );
    }
}

#[test]
fn grp_tag_soon_boundary_and_two_heir_parts_and_oldest_coin() {
    // 0 < L < S: L = S - 1 is soon, L = S and L = 1 + S are not; L = 1 is soon, L = 0 is due.
    let s = lead_blocks();
    let l = |l: i64| {
        let mut fx = Fx::new();
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
        fx.paths(2, 0, 0, &paths_of("wait_plain"));
        fx.coin(2, 0, 0, (TIP as i64 + l - 52_560) as u64, 10);
        let g = fx.grid();
        (tag(&g, 2, 0), g.cell(2, 0).map(|c| c.soon()))
    };
    assert_eq!(l(s - 1), (Some(Tag::RefreshSoon), Some(true)));
    assert_eq!(l(s), (Some(Tag::Funded), Some(false)), "L = S is not soon");
    assert_eq!(l(s + 1), (Some(Tag::Funded), Some(false)));
    assert_eq!(l(1), (Some(Tag::RefreshSoon), Some(true)));
    assert_eq!(l(0).0, Some(Tag::OpenToHeir));
    // a coin opens at the earliest of its heir parts (GR-2): two wait parts of one wallet.
    let mut fx = Fx::at(1_250_000);
    fx.paths(
        0,
        0,
        0,
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @2 each UTXO's confirmation + 26,280 blocks",
    );
    fx.coin(0, 0, 0, 1_200_000, 100);
    assert_eq!(
        first_f(&fx.grid(), 0, 0),
        Some(1_226_280),
        "the shorter wait"
    );
    // a calendar floor: the card names the OLDEST coin's opening, not the newest's.
    let mut fx = Fx::at(1_060_000);
    fx.paths(2, 0, 0, &paths_of("calendar_floor"));
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.coin(2, 0, 0, 1_000_000, 50).coin(2, 0, 0, 1_050_000, 50);
    let oldest = fx.grid().cell(2, 0).and_then(|c| c.oldest_open);
    assert_eq!(oldest, Some(1_000_000 + 52_560), "oldest coin h + N");
}

#[test]
fn grp_about_when_early_edge_far_height() {
    let t = Tip {
        height: 1_302_560,
        time: 1_893_456_000,
    };
    let h = 1_302_560 + 1_052_800;
    let (early, late) = mr_codec::tip::height_band(h, t);
    assert_ne!(
        format::about_date(&early),
        format::about_date(&late),
        "the band spans months, so the edges differ"
    );
    assert_eq!(
        format::about_when(h, Dating::Live(t)),
        Some(format::about_date(&early)),
        "the early edge"
    );
}

/// GR-12.3: Dismiss hides it; the same coins at the next read: hidden; one more arrived coin: shown again.
#[test]
fn grid_banner_dismiss_until_new_coin() {
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 5, 10_000);
    let m = banners(&fx.read, &[]).main.expect("shown");
    let set = dismiss(&fx.read, &[], &m);
    assert_eq!(
        banners(&fx.read, &set),
        Default::default(),
        "hidden at the next read"
    );
    fx.coin(0, 0, 0, TIP - 3, 5_000);
    let again = banners(&fx.read, &set).main.expect("shown again");
    assert!(
        again.body.starts_with("0.00005000 sBTC"),
        "only the new coin: {}",
        again.body
    );
}

/// GR-12.4: a read with a Refresh soon cell, a Move soon cell and no arrived coin: no banner is drawn.
#[test]
fn grid_no_d2_banner() {
    let mut fx = Fx::new();
    // (0, 1) opens at tip + 32,560: inside the lead (25,920)? no: funded far epochs only.
    fx.coin(0, 1, 0, TIP - 5, 10_000);
    fx.coin(2, 0, 0, TIP - 5, 10_000);
    assert_eq!(banners(&fx.read, &[]), Default::default());
}

/// GR-12.1, GR-12.2 (E-G12): the only arrived coin is at slot 1 of cell (0, 0): the variant banner alone, T-GR-117 with
/// <W> "Family vault, Origin", no T-GR-70; unconfirmed: T-GR-118.
#[test]
fn grid_banner_variant_only() {
    let mut fx = Fx::new();
    fx.coin(0, 0, 1, TIP - 5, 10_000);
    let b = banners(&fx.read, &[]);
    assert!(b.main.is_none(), "no Main banner");
    let v = b.variant.expect("the variant banner");
    assert!(v.open.is_none(), "no T-GR-70");
    assert_eq!(v.dismiss, "Dismiss");
    assert!(v.body.starts_with("0.00010000 sBTC reached a variant wallet of Family vault, Origin, which this version does not show."), "{}", v.body);
    let mut fx = Fx::new();
    fx.unconfirmed(0, 0, 1, 10_000);
    let v = banners(&fx.read, &[]).variant.expect("the variant banner");
    assert!(
        v.body
            .contains("is reaching a variant wallet of Family vault, Origin"),
        "{}",
        v.body
    );
}

/// GR-12.2 (E-G12): confirmed coins at slot 1 of cells (0, 0) and (1, 0): T-GR-119 with <COUNT> 2; a coin at slot 2 of
/// cell (0, 0) added: <COUNT> still 2 (cells).
#[test]
fn grid_banner_variant_only_several() {
    let mut fx = Fx::new();
    fx.coin(0, 0, 1, TIP - 5, 10_000);
    fx.coin(1, 0, 1, TIP - 5, 20_000);
    let v = banners(&fx.read, &[]).variant.expect("the variant banner");
    assert_eq!(
        v.body,
        "0.00030000 sBTC reached variant wallets of 2 open wallets, first Family vault, Origin, which this version does not show. Your heirs can spend these coins now; on each wallet's screen, Move them into this wallet moves them into its Main wallet, where your heirs can still spend them."
    );
    assert!(v.open.is_none());
    fx.coin(0, 0, 2, TIP - 5, 1_000);
    let v = banners(&fx.read, &[]).variant.expect("the variant banner");
    assert!(
        v.body.contains("variant wallets of 2 open wallets"),
        "cells, not variant wallets: {}",
        v.body
    );
}

/// GR-12.1, GR-12.2 (E-G12): a coin in wallet (1, 0) and one at slot 1 of cell (0, 0): two banners, each from its own coins.
#[test]
fn grid_banner_both_stacked() {
    let mut fx = Fx::new();
    fx.coin(1, 0, 0, TIP - 5, 10_000);
    fx.coin(0, 0, 1, TIP - 5, 20_000);
    let b = banners(&fx.read, &[]);
    let m = b.main.expect("Main");
    let v = b.variant.expect("variant");
    assert!(
        m.body
            .starts_with("0.00010000 sBTC reached Long horizon, Origin in block"),
        "{}",
        m.body
    );
    assert_eq!(m.open.as_deref(), Some("Open Origin"));
    assert!(
        v.body
            .starts_with("0.00020000 sBTC reached a variant wallet of Family vault, Origin"),
        "{}",
        v.body
    );
    assert!(v.open.is_none());
    // A cell of both banners: wallets (0, 0) and (0, 1) hold Main coins, slot 1 of (0, 0) and (1, 0) variant ones.
    let mut fx = Fx::new();
    fx.reanchor(0, TIP as i64 - 60_000, 52_560);
    fx.coin(0, 0, 0, TIP - 5, 1_000);
    fx.coin(0, 1, 0, TIP - 5, 2_000);
    fx.coin(0, 0, 1, TIP - 5, 4_000);
    fx.coin(1, 0, 1, TIP - 5, 8_000);
    let b = banners(&fx.read, &[]);
    let (m, v) = (b.main.expect("Main"), b.variant.expect("variant"));
    assert!(
        m.body.contains("reached 2 wallets") && m.body.contains("first Family vault, Origin"),
        "{}",
        m.body
    );
    assert!(
        v.body
            .contains("variant wallets of 2 open wallets, first Family vault, Origin"),
        "{}",
        v.body
    );
    assert_eq!(
        (m.amount, v.amount),
        (3_000, 12_000),
        "each from its own coins"
    );
}

/// GR-12.3 (E-G12): Dismiss on the Main banner hides it and leaves the variant banner; a new coin of one kind raises
/// only its own banner again.
#[test]
fn grid_banner_dismiss_each() {
    let mut fx = Fx::new();
    fx.coin(1, 0, 0, TIP - 5, 10_000);
    fx.coin(0, 0, 1, TIP - 5, 20_000);
    let b = banners(&fx.read, &[]);
    let set = dismiss(&fx.read, &[], &b.main.clone().expect("Main"));
    let after = banners(&fx.read, &set);
    assert!(after.main.is_none(), "Main hidden");
    assert_eq!(
        after.variant, b.variant,
        "the variant banner stays with the same texts"
    );
    let set = dismiss(&fx.read, &set, &after.variant.expect("variant"));
    assert_eq!(set.len(), 2, "the two coins' entries");
    assert_eq!(
        banners(&fx.read, &set),
        Default::default(),
        "no banner at the next read"
    );
    fx.coin(1, 0, 0, TIP - 4, 1_000);
    let b = banners(&fx.read, &set);
    assert!(
        b.variant.is_none() && b.main.expect("Main").body.starts_with("0.00001000 sBTC"),
        "the new coin only"
    );
    fx.coin(0, 0, 1, TIP - 4, 2_000);
    let b = banners(&fx.read, &set);
    assert!(
        b.variant
            .expect("variant")
            .body
            .starts_with("0.00002000 sBTC"),
        "the new variant coin only"
    );
}

/// GR-12.2 (E-G12): the body is judged over each banner's own coins: Main T-GR-67 with <HEIGHT> its newest coin's height,
/// variant T-GR-118 for a mix; then the reverse.
#[test]
fn grid_banner_confirmed_over_own_coins() {
    let mut fx = Fx::new();
    fx.coin(1, 0, 0, TIP - 100, 1_000);
    fx.coin(0, 0, 1, TIP - 90, 2_000);
    fx.unconfirmed(0, 0, 1, 3_000);
    let b = banners(&fx.read, &[]);
    assert!(
        b.main.expect("Main").body.contains("in block 1,302,460."),
        "block(h), not h + 10 and not T-GR-68"
    );
    assert!(
        b.variant
            .expect("variant")
            .body
            .contains("is reaching a variant wallet"),
        "T-GR-118"
    );
    let mut fx = Fx::new();
    fx.unconfirmed(1, 0, 0, 1_000);
    fx.coin(0, 0, 1, TIP - 90, 2_000);
    let b = banners(&fx.read, &[]);
    assert!(
        b.main.expect("Main").body.contains("is reaching"),
        "T-GR-68"
    );
    assert!(
        b.variant
            .expect("variant")
            .body
            .contains("Your heirs can spend these coins now"),
        "T-GR-117"
    );
}

/// GR-12.1 (DQ-2): a floored wait's coin raises a banner only from its own opening h + N; a coin before the floor never does.
#[test]
fn grid_banner_coin_own_opening() {
    let floored = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";
    let build = |tip: u64, at: u64, slot: usize, unconf: bool| {
        let mut fx = Fx::at(tip);
        let k = fx.add_refuge("Floored", 1_260_000, 0, Kind::Date);
        fx.trim(k, 0);
        fx.paths(k, 0, slot, floored);
        fx.set_o(k, Epoch(1)).set_d(k, Epoch(1));
        if unconf {
            fx.unconfirmed(k, 0, slot, 1_000);
        } else {
            fx.coin(k, 0, slot, at, 1_000);
        }
        banners(&fx.read, &[])
    };
    assert_eq!(
        build(1_302_560, 1_280_000, 0, false),
        Default::default(),
        "before its opening h + N"
    );
    assert_eq!(
        build(1_302_560, 0, 0, true),
        Default::default(),
        "an unconfirmed coin raises none"
    );
    let b = build(1_340_000, 1_280_000, 0, false);
    assert!(
        b.main.expect("Main").body.contains("in block 1,280,000."),
        "at tip 1,340,000"
    );
    assert_eq!(
        build(1_340_000, 1_250_000, 0, false),
        Default::default(),
        "a coin before the floor raises none"
    );
    assert_eq!(
        build(1_302_560, 1_280_000, 1, false),
        Default::default(),
        "a variant before its opening"
    );
    assert!(
        build(1_340_000, 1_280_000, 1, false).variant.is_some(),
        "the variant banner at tip 1,340,000"
    );
}

/// GR-5.4, GR-8.4, GR-12.1, GR-13.1 (review r3 I-2): a fourth refuge of calendar-date wallets, one epoch every 182 days:
/// each cell takes its kind's tag, its date lines and hover, no rail mark, ring or leader; the open cell counts in the
/// footer's Origin cell; its confirmed coin raises no banner, an unconfirmed one T-GR-66 with T-GR-68.
#[test]
fn grid_calendar_cell_tags_by_kind() {
    let mut fx = Fx::new();
    let k = fx.add_refuge("Calendar four", TIP as i64, 0, Kind::Date);
    assert_eq!(k, 3, "a fourth refuge");
    fx.trim(k, 3);
    for (e, date) in [
        (0, "2029-12-22"),
        (1, "2030-06-22"),
        (2, "2030-12-21"),
        (3, "2031-06-21"),
    ] {
        fx.paths(k, e, 0, &format!("@0 any time; @1 from {date}"));
    }
    fx.set_o(k, Epoch(1)).set_d(k, Epoch(2));
    fx.coin(k, 0, 0, TIP - 5, 100)
        .coin(k, 1, 0, TIP - 5, 200)
        .coin(k, 2, 0, TIP - 5, 400);
    let g = fx.grid();
    assert_eq!(tag(&g, k, 0), Some(Tag::OpenToHeir), "epoch 0 is open");
    assert_eq!(
        tag(&g, k, 1),
        Some(Tag::MoveSoon),
        "172 days away, inside the lead"
    );
    assert_eq!(tag(&g, k, 2), Some(Tag::Funded), "354 days away");
    assert_eq!(tag(&g, k, 3), Some(Tag::Empty));
    let d = fx.dating();
    let text = |e: u64| g.cell_text(k, e, d).expect("cell text");
    let hover_has = |e: u64, lines: &[&str]| {
        let h = text(e).hover;
        for l in lines {
            assert!(
                h.iter().any(|x| x == l),
                "hover of ({k}, {e}) lacks {l:?}: {h:?}"
            );
        }
    };
    // Open to heir alone: T-GR-39, T-GR-40 then T-GR-109.
    hover_has(
        0,
        &[
            "Your heirs can spend these coins now.",
            "Coins sent here later are open to your heirs at once.",
            "Move them forward to put them back under a later date.",
        ],
    );
    hover_has(
        1,
        &[
            "Every coin in this wallet opens to your heirs on 2030-06-22.",
            "Move these coins forward before then.",
        ],
    );
    hover_has(
        2,
        &["Every coin in this wallet opens to your heirs on 2030-12-21."],
    );
    hover_has(
        3,
        &["This wallet holds no coins. Coins sent here open to your heirs on 2031-06-21."],
    );
    // The reading lines are the date lines: T-GR-104 for the date already passed, T-GR-100 for the others.
    for (e, line) in [
        (0, "opened 2029-12-22"),
        (1, "opens 2030-06-22"),
        (2, "opens 2030-12-21"),
        (3, "opens 2031-06-21"),
    ] {
        assert_eq!(
            text(e).reading,
            vec![line.to_owned()],
            "the reading line of ({k}, {e})"
        );
    }
    let l = g.layout(false);
    for e in 0..4 {
        let c = l.cell(k, e).expect("drawn");
        assert!(
            c.mark.is_none() && !c.leader,
            "no rail mark or leader on ({k}, {e})"
        );
        assert!(
            g.cell(k, e).and_then(|c| c.ring()).is_none(),
            "no ring arc on ({k}, {e})"
        );
    }
    // The footer's Origin cell counts (k, 0)'s amount and its open amount.
    let origin = l
        .footer
        .iter()
        .find(|f| f.e == 0)
        .expect("the Origin footer cell");
    let own = g.cell(k, 0).map(|c| c.amount);
    assert_eq!(own, Some(100));
    assert!(
        origin.sum >= 100,
        "the Origin sum counts it: {}",
        origin.sum
    );
    assert!(
        origin.open_sum.is_some_and(|s| s >= 100),
        "T-GR-74 counts it: {:?}",
        origin.open_sum
    );
    // Banners: the confirmed coin of (k, 0) raises none; an unconfirmed one T-GR-66 with T-GR-68.
    assert_eq!(
        banners(&fx.read, &[]),
        Default::default(),
        "no other arrived coin"
    );
    fx.unconfirmed(k, 0, 0, 50);
    let m = banners(&fx.read, &[]).main.expect("the Main banner");
    assert_eq!(
        m.heading, "Coins arrived in an epoch that is already open to your heirs",
        "T-GR-66"
    );
    assert!(
        m.body.contains("is not confirmed yet"),
        "T-GR-68: {}",
        m.body
    );
}

/// GR-12 (E-G12): zero, one or two banners, Main then variant; each banner's cells, text and amount from its own coins;
/// Dismiss on one adds only its coins to the one `dismissed` list; a spent coin leaves the set; a failing write still hides.
#[test]
fn grp_banner_texts_and_set() {
    use refugium_view::dashboard::grid::banner::prune;
    let fresh = || {
        let mut fx = Fx::new();
        fx.reanchor(0, TIP as i64 - 60_000, 52_560);
        fx
    };
    assert_eq!(
        banners(&fresh().read, &[]),
        Default::default(),
        "zero banners"
    );
    // Main, one cell, several coins: T-GR-67 with the newest coin's confirmation height.
    let mut fx = fresh();
    fx.coin(0, 0, 0, TIP - 5, 1_000)
        .coin(0, 0, 0, TIP - 3, 2_000);
    let m = banners(&fx.read, &[]).main.expect("Main");
    assert_eq!(
        m.body,
        format!(
            "0.00003000 sBTC reached Family vault, Origin in block {}. Your heirs can spend these coins now. Open the wallet to move them forward.",
            n(TIP as i64 - 3)
        ),
        "T-GR-67: the newest coin's height, both coins' amount"
    );
    assert_eq!(m.cells, vec![(0, 0)]);
    // T-GR-68: any coin of the cell unconfirmed.
    fx.unconfirmed(0, 0, 0, 500);
    let m = banners(&fx.read, &[]).main.expect("Main");
    assert_eq!(
        m.body,
        "0.00003500 sBTC is reaching Family vault, Origin and is not confirmed yet. Once it confirms your heirs can spend it at once. Open the wallet to move it forward.",
        "T-GR-68"
    );
    // T-GR-69: two cells, refuge then epoch order, <W> the first, the Open target its wallet.
    let mut fx = fresh();
    fx.coin(1, 0, 0, TIP - 5, 4_000)
        .coin(0, 1, 0, TIP - 5, 2_000)
        .coin(0, 0, 0, TIP - 5, 1_000);
    let m = banners(&fx.read, &[]).main.expect("Main");
    assert_eq!(
        m.cells,
        vec![(0, 0), (0, 1), (1, 0)],
        "refuge then epoch order"
    );
    assert_eq!(
        m.body,
        "0.00007000 sBTC reached 3 wallets that are already open to your heirs, first Family vault, Origin. Your heirs can spend these coins now. Open each wallet to move them forward.",
        "T-GR-69"
    );
    assert_eq!(
        m.open.as_deref(),
        Some("Open Origin"),
        "the first cell's wallet"
    );
    // Variant banner: T-GR-117, T-GR-118, T-GR-119, no Open target.
    let mut fx = fresh();
    fx.coin(0, 0, 1, TIP - 5, 20_000);
    let b = banners(&fx.read, &[]);
    assert!(b.main.is_none());
    let v = b.variant.expect("variant");
    assert_eq!(
        v.body,
        "0.00020000 sBTC reached a variant wallet of Family vault, Origin, which this version does not show. Your heirs can spend these coins now; on Family vault, Origin's screen, Move them into this wallet moves them into its Main wallet, where your heirs can still spend them.",
        "T-GR-117"
    );
    assert!(v.open.is_none(), "no Open target");
    fx.unconfirmed(0, 0, 1, 100);
    let v = banners(&fx.read, &[]).variant.expect("variant");
    assert_eq!(
        v.body,
        "0.00020100 sBTC is reaching a variant wallet of Family vault, Origin, which this version does not show, and is not confirmed yet. Once it confirms your heirs can spend it at once; once it confirms, Move them into this wallet on Family vault, Origin's screen can move it.",
        "T-GR-118"
    );
    fx.coin(0, 1, 1, TIP - 5, 300);
    let v = banners(&fx.read, &[]).variant.expect("variant");
    assert!(
        v.body.starts_with("0.00020400 sBTC reached variant wallets of 2 open wallets, first Family vault, Origin, which this version does not show."),
        "T-GR-119: {}",
        v.body
    );
    // Both, Main first; each amount its own coins only; Dismiss adds only its own coins.
    let mut fx = fresh();
    fx.coin(0, 0, 0, TIP - 5, 1_000)
        .coin(1, 0, 1, TIP - 5, 8_000);
    let b = banners(&fx.read, &[]);
    let (m, v) = (
        b.main.clone().expect("Main"),
        b.variant.clone().expect("variant"),
    );
    assert_eq!(
        (m.amount, v.amount),
        (1_000, 8_000),
        "each over its own coins"
    );
    assert_eq!(m.cells, vec![(0, 0)]);
    assert_eq!(v.cells, vec![(1, 0)], "a hidden variant's cell");
    let set = dismiss(&fx.read, &[], &m);
    assert_eq!(set.len(), 1, "only the Main banner's coin");
    let after = banners(&fx.read, &set);
    assert!(
        after.main.is_none() && after.variant.is_some(),
        "the variant banner stays"
    );
    let both = dismiss(&fx.read, &set, &v);
    assert_eq!(both.len(), 2, "one list for both banners");
    assert_eq!(banners(&fx.read, &both), Default::default());
    // A spent coin leaves the set at the next read that does not list it.
    let mut spent = fx.read.clone();
    for w in spent.wallets.iter_mut().filter(|w| w.k == 0 && w.s == 0) {
        w.coins.clear();
    }
    assert_eq!(
        prune(&spent, &both).len(),
        1,
        "the unlisted coin leaves the set"
    );
    // The settings write failing: the dismissal still hides the banner for the session.
    let dir = scratch("banner-write");
    let file = dir.join("a-file");
    std::fs::write(&file, "x").expect("write");
    let mut st = Store::open(Some(&file.join("sub")));
    st.set(
        &fx.read.set_id,
        Record {
            dismissed: both.clone(),
            ..Record::default()
        },
    );
    let kept = st.record(&fx.read.set_id).dismissed;
    assert_eq!(kept, both, "applies for the session");
    assert_eq!(
        banners(&fx.read, &kept),
        Default::default(),
        "nothing is shown"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// W-A1 (architect ruling): Move forward has a target per cell: cell (2, 1) with d = 1 targets
/// epoch 2, which the read (epochs 0 and 1) does not list: T-GR-41, not T-GR-109.
#[test]
fn grid_due_hover_target_must_be_listed() {
    let mut fx = Fx::new();
    fx.trim(2, 1);
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
    fx.coin(2, 1, 0, TIP - 60_000, 50);
    let t = text_or_empty(&fx, 2, 1);
    assert_eq!(tag(&fx.grid(), 2, 1), Some(Tag::OpenToHeir));
    assert_eq!(
        t.hover[2..4],
        [
            "Your heirs can spend these coins now.".to_owned(),
            "Refresh the wait to start their wait again.".to_owned(),
        ],
        "T-GR-39 then T-GR-41: no listed target"
    );
}

/// W-E6 (review s2): a cell's Move forward target is on only up to mr's hand-out limit.
#[test]
fn grp_move_target_stops_at_the_hand_out_limit() {
    let mut fx = Fx::new();
    fx.set_d(0, FirstEpoch::Epoch(0));
    fx.coin(0, 0, 0, TIP - 10, 100);
    let on = |fx: &Fx| fx.grid().cell(0, 0).map(|c| c.move_target);
    assert_eq!(
        on(&fx),
        Some(true),
        "no limit: the listed wallet (0, 1) is the target"
    );
    fx.read.epochs.limit = vec![Some(1)];
    assert_eq!(on(&fx), Some(true), "target 1 at the limit 1");
    fx.read.epochs.limit = vec![Some(0)];
    assert_eq!(on(&fx), Some(false), "target 1 beyond the limit 0");
}

#[test]
fn grid_later_floored_date_part_is_not_reached() {
    // Epoch 0 is open (set_o: first receivable epoch 1; d = 3). Part A is floored by the earliest
    // date 2033-05-18 and waits 52,560 blocks; part B is floored by a LATER date 2040-01-01 and
    // waits 100. Only the earliest date is the one the epoch's opening reaches, so B holds: the
    // coin opens at h + 52,560, never at h + 100.
    let paths = "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks; \
                 @2 from 2040-01-01 and each UTXO's confirmation + 100 blocks";
    let mut fx = Fx::at(1_300_000);
    fx.paths(2, 0, 0, paths);
    fx.set_o(2, Epoch(1)).set_d(2, Epoch(3));
    fx.coin(2, 0, 0, 1_299_990, 50_000);
    let g = fx.grid();
    assert_eq!(first_f(&g, 2, 0), Some(1_299_990 + 52_560));
    // rw-grid-reached-calendar-floor-at-the-earliest: with the earliest date passed, the cell no
    // longer reads that it opens at that date "at the earliest".
    fx.read.epochs.time_axis = vec![None, None, Some((1_800_000_000, 31_536_000))];
    let t = text_or_empty(&fx, 2, 0);
    assert!(
        !t.reading.iter().any(|l| l.contains("at the earliest")),
        "{:?}",
        t.reading
    );
}

#[test]
fn rw207_grid_open_epoch_before_its_date_keeps_the_wait() {
    let mut fx = Fx::at(1_300_000);
    fx.paths(
        2,
        0,
        0,
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18",
    );
    fx.set_o(2, Epoch(1)).set_d(2, Epoch(3));
    fx.coin(2, 0, 0, 1_299_990, 50_000);
    fx.read.epochs.time_axis = vec![None, None, Some((2_000_000_000, 31_536_000))];
    assert_eq!(first_f(&fx.grid(), 2, 0), Some(1_352_550));
    fx.read.epochs.time_axis = vec![None, None, Some((1_800_000_000, 31_536_000))];
    assert_eq!(
        first_f(&fx.grid(), 2, 0),
        Some(1_300_000),
        "a passed date opens at the tip"
    );
}

/// rw-open-kind-claims-anchor-only: epoch 0 reads Open while no date on the label is reached
/// (an anchor-only axis). No tag, text or banner says it opened.
#[test]
fn rw_grid_open_kind_claims_reached_date_only() {
    for paths in [
        "@0 any time; @1 from 2033-05-18",
        "@0 any time; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)",
        "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2033-05-18",
    ] {
        let mut fx = Fx::at(1_000_000);
        fx.paths(0, 0, 0, paths);
        fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
        fx.coin(0, 0, 0, 999_990, 50);
        // D_time(0) is far above the median time: the label's date is ahead.
        fx.read.epochs.time_axis = vec![Some((4_000_000_000, 31_536_000))];
        let g = fx.grid();
        assert_ne!(tag(&g, 0, 0), Some(Tag::OpenToHeir), "{paths}");
        let t = text_or_empty(&fx, 0, 0);
        let all = format!("{:?} {:?}", t.reading, t.hover);
        for claim in [
            "opened",
            "can spend these coins now",
            "open to your heirs at once",
        ] {
            assert!(!all.contains(claim), "{paths}: {claim:?} in {all}");
        }
        fx.unconfirmed(0, 0, 0, 60);
        assert_eq!(banners(&fx.read, &[]), Default::default(), "{paths}");
    }
}

#[test]
fn rw207_date_passed_is_the_time_deadline_below_the_mtp() {
    let mut v = refugium_view::epoch::EpochValues {
        mediantime: 2_000_000_000,
        time_axis: vec![None, Some((1_968_464_000, 31_536_000))],
        ..Default::default()
    };
    assert!(!v.date_passed(1, 1), "D = MTP is not below it");
    assert!(v.date_passed(1, 0));
    assert!(v.date_passed(0, 7));
    v.mediantime = 2_000_000_001;
    assert!(v.date_passed(1, 1));
    assert!(!v.date_passed(1, u64::MAX));
}

#[test]
fn grid_cell_warn_words_the_earliest_heir_deadline_of_a_warned_cell() {
    // Brian 2026-12-04 (e): a Refresh soon wait cell, a Move soon date cell and an Open to
    // heir cell carry a warning; a Funded or Empty cell does not.
    let wait = |l: i64| {
        let mut fx = Fx::new();
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(1));
        fx.paths(2, 0, 0, &paths_of("wait_plain"));
        fx.coin(2, 0, 0, (TIP as i64 + l - 52_560) as u64, 10);
        fx.grid()
    };
    let g = wait(8_760);
    let w = g.cell_warn(2, 0).expect("Refresh soon is warned");
    assert_eq!(w.left, 8_760);
    assert_eq!(
        w.text,
        format!("your heirs can spend in {}", wait_text(8_760))
    );
    assert!(w.text.starts_with("your heirs can spend in 8,760 blocks ("));
    assert_eq!(g.cell_edge_title(2, 0), "Origin of Rainy-day refuge");
    assert_eq!(wait(30_000).cell_warn(2, 0), None, "Funded is not warned");
    let due = wait(0).cell_warn(2, 0).expect("Open to heir is warned");
    assert_eq!(
        (due.left, due.text.as_str()),
        (0, "your heirs can spend now")
    );
    // A date cell inside the lead is Move soon.
    let mut fx = Fx::new();
    fx.set_o(0, Epoch(1)).set_d(0, Epoch(2));
    fx.coin(0, 1, 0, TIP - 5, 10);
    let g = fx.grid();
    let m = g.cell_warn(0, 1).expect("Move soon is warned");
    assert!(
        m.left > 0 && m.text.starts_with("your heirs can spend in "),
        "{m:?}"
    );
    assert_eq!(g.cell_warn(0, 3), None, "an Empty cell is not warned");
}

/// `rw-wait-page-hides-open-key`: a wait cell whose wallet has another path open now says who can
/// spend, and gives the wait to the path that has one.
#[test]
fn grid_wait_cell_names_who_can_spend_now() {
    let paths = "@0, @1 any time; @2 any time; @3 each UTXO's confirmation + 26,280 blocks (164 to 201 days)";
    let at = |l: i64| {
        let mut fx = Fx::new();
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
        fx.paths(2, 0, 0, paths);
        fx.coin(2, 0, 0, (TIP as i64 + l - 26_280) as u64, 10);
        fx
    };
    let fx = at(26_000);
    let hover = text_or_empty(&fx, 2, 0).hover;
    assert_eq!(
        hover[2..hover.len() - 1],
        [
            "2-of-2: any time".to_owned(),
            "Heir 1: any time".to_owned(),
            format!(
                "The oldest coins here open to Heir 2 at {}.",
                when(TIP as i64 + 26_000, fx.dating())
            ),
        ]
    );
    assert_eq!(fx.grid().cell_warn(2, 0), None);
    let soon = at(8_760).grid().cell_warn(2, 0).expect("Refresh soon");
    assert_eq!(
        soon.text,
        format!("Heir 2 can spend in {}", wait_text(8_760))
    );
    // Due: the list stays, and the lines name whose wait ended.
    let hover = text_or_empty(&at(0), 2, 0).hover;
    assert_eq!(
        hover[2..5],
        [
            "2-of-2: any time",
            "Heir 1: any time",
            "Heir 2 can spend these coins now."
        ]
    );
    // An empty cell.
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, paths);
    let hover = text_or_empty(&fx, 2, 0).hover;
    assert_eq!(
        hover[4],
        "This wallet holds no coins. Each deposit opens to Heir 2, 26,280 blocks (164 to 201 days) after it confirms"
    );
}

/// One open path that several keys can each use alone: the cell says so, as the wallet's page does.
#[test]
fn grid_wait_cell_says_each_key_alone() {
    let mut fx = Fx::new();
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.paths(
        2,
        0,
        0,
        "1 of @0, @1, @2 any time; @3 each UTXO's confirmation + 26,280 blocks (164 to 201 days)",
    );
    fx.coin(2, 0, 0, TIP - 280, 10);
    let hover = text_or_empty(&fx, 2, 0).hover;
    assert_eq!(hover[2], "1-of-3: any time, each key alone");
    assert_eq!(
        hover[3],
        format!(
            "The oldest coins here open to your heirs at {}.",
            when(TIP as i64 + 26_000, fx.dating())
        )
    );
}

/// The cell's other sentences on a wait (a floor, a date beside the wait, an ordered floor), each with
/// the name of the path it is about.
#[test]
fn grid_wait_cell_names_the_path_in_every_sentence() {
    let open = "@0, @1 any time; @2 any time";
    let wait = "each UTXO's confirmation + 52,560 blocks";
    let hover = |paths: String, coin: bool| {
        let mut fx = Fx::at(1_060_000);
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
        fx.paths(2, 0, 0, &paths);
        if coin {
            fx.coin(2, 0, 0, 1_059_900, 50);
        }
        text_or_empty(&fx, 2, 0).hover[4..].join(" | ")
    };
    let floor = format!("{open}; @3 from 2033-05-18 and {wait}; @4 from 2035-01-01");
    let dated = format!("{open}; @3 {wait}; @4 from 2031-06-01");
    let ordered = format!("{open}; @3 {wait} and from height 1,260,000");
    let empty = "This wallet holds no coins.";
    let oldest = "The oldest coins here open to";
    let left = "estimated between 2030-12-13 and 2031-01-18";
    let floor_at = "estimated between 2033-08-12 and 2033-12-29";
    for (paths, coin, want) in [
        (
            &floor,
            false,
            format!(
                "{empty} Each deposit opens to Heir 2, 52,560 blocks (328 to 402 days) after it confirms, or on 2033-05-18, whichever comes later | Origin itself opens to Heir 3 on 2035-01-01, if that comes first."
            ),
        ),
        (
            &floor,
            true,
            format!(
                "{oldest} Heir 2 at block 1,112,460, {left} or on 2033-05-18, whichever comes later. | Origin itself opens to Heir 3 on 2035-01-01, if that comes first."
            ),
        ),
        (
            &dated,
            false,
            format!(
                "{empty} Each deposit opens to Heir 2 and Heir 3, 52,560 blocks (328 to 402 days) after it confirms, or on 2031-06-01 if that comes first"
            ),
        ),
        (
            &dated,
            true,
            format!(
                "{oldest} Heir 2 at block 1,112,460, {left}. | Origin itself opens to Heir 3 on 2031-06-01, if that comes first."
            ),
        ),
        (
            &ordered,
            false,
            format!(
                "{empty} A deposit confirmed in the next block opens to Heir 2 at block 1,260,000, {floor_at}."
            ),
        ),
        (
            &ordered,
            true,
            format!("{oldest} Heir 2 at block 1,260,000, {floor_at}."),
        ),
    ] {
        assert_eq!(hover(paths.clone(), coin), format!("{want} | {CLICK}"));
    }
}

#[test]
fn a_missing_outpoint_never_hides_another_arrival() {
    let mut fx = Fx::new();
    fx.coin(0, 0, 0, TIP - 5, 10_000);
    fx.coin(0, 0, 0, TIP - 3, 5_000);
    for coin in fx.read.wallets.iter_mut().flat_map(|w| &mut w.coins) {
        coin.txid.clear();
        coin.vout = 0;
    }
    let banner = banners(&fx.read, &[]).main.expect("both shown");
    let set = dismiss(&fx.read, &[], &banner);
    assert!(set.is_empty());
    assert_eq!(banners(&fx.read, &set).main, Some(banner));
}

#[test]
fn grid_floor_can_come_from_the_variant_alone() {
    let mut fx = Fx::new();
    let plain = "@0 any time; @1 each UTXO's confirmation + 1,000 blocks";
    fx.paths(2, 0, 0, plain);
    fx.paths(2, 0, 1, plain);
    fx.coin(2, 0, 0, TIP - 10, 1_000);
    fx.coin(2, 0, 1, TIP - 10, 2_000);
    assert!(!fx.grid().cell(2, 0).unwrap().floored);
    fx.paths(2, 0, 1, "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)");
    let grid = fx.grid();
    let cell = grid.cell(2, 0).unwrap();
    assert_eq!(cell.variant_amount, 2_000);
    assert!(cell.floored);
}

/// deep-read rw-action I-1: a wait wallet whose calendar date (or calendar floor) is tomorrow,
/// with a coin confirmed ten blocks ago. The dashboard says what the wallet page says: Move soon,
/// with no ring left to run, an edge warning and the refuge first under "Soonest".
#[test]
fn grid_wait_cell_with_a_calendar_date_inside_the_lead_says_move_soon() {
    // (label, blocks the oldest coin has, epoch 0's kind is Open by an anchor whose date is ahead)
    let calendar = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2030-01-02";
    let floor = "@0 any time; @1 from 2030-01-02 and each UTXO's confirmation + 52,560 blocks";
    let mut wrong = vec![];
    for (name, paths, conf, open) in [
        ("calendar date, inside the lead", calendar, 10, false),
        ("calendar floor, inside the lead", floor, 60_000, false),
        (
            "calendar date, epoch open by its height",
            calendar,
            10,
            true,
        ),
        (
            "calendar date, wait inside the lead",
            calendar,
            40_000,
            false,
        ),
    ] {
        let mut fx = Fx::new();
        fx.paths(2, 0, 0, paths);
        // The median time is 2030-01-01; the date is one day ahead.
        fx.read.epochs.time_axis = vec![None, None, Some((MEDIANTIME as i64 + 86_400, 31_536_000))];
        fx.set_o(2, Epoch(u64::from(open))).set_d(2, Epoch(1));
        fx.coin(2, 0, 0, TIP - conf, 150_000);
        let g = fx.grid();
        let c = g.cell(2, 0).unwrap();
        let hover = text_or_empty(&fx, 2, 0).hover.join(" ");
        let got = (
            c.tag,
            c.ring().and_then(|r| r.arc),
            g.cell_warn(2, 0).map(|w| w.left),
            hover.contains("Move these coins forward before then."),
        );
        let want = (Some(Tag::MoveSoon), None, Some(144), true);
        if got != want {
            wrong.push(format!("{name}: {got:?}; {hover}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The other side: a date beyond the lead, a date reached, and a plain wait keep their tags.
#[test]
fn grid_wait_cell_with_no_calendar_date_inside_the_lead_keeps_its_tag() {
    let calendar = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from 2032-01-02";
    let plain = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks";
    for (paths, d) in [(calendar, 0), (plain, 1)] {
        let mut fx = Fx::new();
        fx.paths(2, 0, 0, paths);
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(d));
        fx.coin(2, 0, 0, TIP - 10, 150_000);
        assert_eq!(tag(&fx.grid(), 2, 0), Some(Tag::Funded), "{paths}");
        assert!(fx.grid().cell_warn(2, 0).is_none(), "{paths}");
    }
}

/// A wait in days counts from the time of the coin's block to the tip's median time, and the
/// earliest of all heirs decides the cell: inside the lead Move soon with the days left, past it
/// open now. The texts name a date, never a block.
#[test]
fn grid_wait_in_days_is_counted_from_the_coins_block() {
    const DAY: u64 = 86_400;
    let mixed = "@0 any time; @1 each UTXO's confirmation + 25,920,000 seconds; @2 each UTXO's confirmation + 52,560 blocks";
    let alone = "@0 any time; @1 each UTXO's confirmation + 25,920,000 seconds";
    for paths in [mixed, alone] {
        for (age, want, reading) in [
            (10, Some(Tag::Funded), "290 days left"),
            (119, Some(Tag::Funded), "181 days left"),
            (121, Some(Tag::MoveSoon), "179 days left"),
            (299, Some(Tag::MoveSoon), "1 day left"),
            (300, Some(Tag::OpenToHeir), "open now"),
            (400, Some(Tag::OpenToHeir), "open now"),
        ] {
            let mut fx = Fx::new();
            fx.paths(2, 0, 0, paths);
            // One wallet with a later epoch to move to, one without.
            let d = if paths == mixed {
                Epoch(0)
            } else {
                FirstEpoch::None
            };
            fx.set_o(2, Epoch(0)).set_d(2, d);
            // The blocks came slowly: by their count alone nothing is near.
            fx.coin(2, 0, 0, TIP - 100, 150_000);
            fx.wallet(2, 0, 0).coins[0].time = Some(MEDIANTIME - age * DAY);
            let g = fx.grid();
            let c = g.cell(2, 0).unwrap();
            let t = text_or_empty(&fx, 2, 0);
            let what = format!("{paths}, {age} days: {t:?}");
            assert_eq!(c.tag, want, "{what}");
            assert_eq!(t.reading[0], reading, "{what}");
            assert_eq!(c.ring().and_then(|r| r.arc), None, "{what}");
            let hover = t.hover.join(" ");
            assert!(!hover.contains("at block"), "{what}");
            let ends = refugium_view::dashboard::format::unix_date(
                MEDIANTIME + (300 - age.min(300)) * DAY,
            );
            let warn = g.cell_warn(2, 0).map(|w| w.text);
            match want {
                Some(Tag::Funded) => assert_eq!(warn, None, "{what}"),
                Some(Tag::MoveSoon) => {
                    assert_eq!(
                        warn,
                        Some(format!("your heirs can spend from {ends}")),
                        "{what}"
                    );
                    assert_eq!(c.move_target, paths == mixed, "{what}");
                    let todo = if c.move_target {
                        "Move these coins forward before then."
                    } else {
                        "Refresh the wait before then."
                    };
                    assert!(hover.contains(todo), "{what}");
                }
                _ => assert!(
                    hover.contains("Your heirs can spend these coins now."),
                    "{what}"
                ),
            }
            if want != Some(Tag::OpenToHeir) {
                let line = format!("The oldest coins here open to your heirs on {ends}.");
                assert!(hover.contains(&line), "{what}");
            }
        }
    }
    // Not confirmed yet: its wait has not begun, in days as in blocks.
    let mut fx = Fx::new();
    fx.paths(2, 0, 0, alone);
    fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
    fx.unconfirmed(2, 0, 0, 150_000);
    let t = text_or_empty(&fx, 2, 0);
    assert_eq!(t.reading, ["wait starts when confirmed"], "{t:?}");
}

/// 500 random wallets with waits in blocks and in days, against a second calculation: what is left
/// of every heir's wait for every coin, one by one, and the least of them. While one heir is not
/// counted (Core gave no time for a coin's block) nothing says Funded and no opening is named.
#[test]
fn grid_mixed_waits_match_a_second_calculation_500() {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    let mut seen = std::collections::BTreeMap::<String, u32>::new();
    for i in 0..500 {
        let mut fx = Fx::new();
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
        // (blocks left, the wait counts time) of every heir and coin; None: not known.
        let mut left: Vec<(Option<i64>, bool)> = vec![];
        for slot in 0..=(next(2) as usize) {
            let heirs: Vec<(u64, bool)> = (0..1 + next(3))
                .map(|_| match next(2) {
                    0 => (1 + next(65_535), false),
                    _ => (512 * (1 + next(65_535)), true),
                })
                .collect();
            let label: Vec<String> = heirs
                .iter()
                .enumerate()
                .map(|(j, (n, secs))| {
                    let unit = if *secs { "seconds" } else { "blocks" };
                    format!(
                        "@{} each UTXO's confirmation + {} {unit}",
                        j + 1,
                        crate::grid_support::n(*n as i64)
                    )
                })
                .collect();
            fx.paths(2, 0, slot, &format!("@0 any time; {}", label.join("; ")));
            for _ in 0..1 + next(3) {
                let age = next(70_000);
                // A block takes 8 to 12 minutes; one coin in ten has no time from Core.
                let time = (next(10) > 0).then(|| MEDIANTIME - age * (480 + next(240)));
                fx.coin(2, 0, slot, TIP - age, 1 + next(1_000_000));
                fx.wallet(2, 0, slot).coins.last_mut().unwrap().time = time;
                for (n, secs) in &heirs {
                    let l = if *secs {
                        time.map(|t| {
                            let s = (t + n) as i64 - MEDIANTIME as i64;
                            if s <= 0 { 0 } else { (s + 599) / 600 }
                        })
                    } else {
                        Some(*n as i64 - age as i64)
                    };
                    left.push((l, *secs));
                }
            }
        }
        let missing = left.iter().any(|(l, _)| l.is_none());
        let known = left.iter().filter_map(|(l, secs)| Some(((*l)?, *secs)));
        let least = known.clone().map(|(l, _)| l).min();
        let in_time = known.clone().any(|(l, secs)| Some(l) == least && secs);
        let in_blocks = known.clone().any(|(l, secs)| Some(l) == least && !secs);
        if in_time && in_blocks {
            continue;
        }
        let want = match least {
            Some(l) if l <= 0 => Some(Tag::OpenToHeir),
            Some(l) if l < LEAD && in_time => Some(Tag::MoveSoon),
            Some(l) if l < LEAD => Some(Tag::RefreshSoon),
            _ if missing => None,
            _ => Some(Tag::Funded),
        };
        let g = fx.grid();
        let c = g.cell(2, 0).unwrap();
        assert_eq!(c.tag, want, "{i}: {left:?} {:?}", fx.read.wallets);
        assert_eq!(
            c.first.map(|f| f.l),
            least.filter(|l| !missing || *l <= 0),
            "{i}: {left:?}"
        );
        if missing && want != Some(Tag::OpenToHeir) {
            assert_eq!(text_or_empty(&fx, 2, 0).reading[0], "not known", "{i}");
        }
        *seen.entry(format!("{want:?}")).or_default() += 1;
    }
    assert_eq!(seen.len(), 5, "every state came up: {seen:?}");
}

/// deep-read rw-action C-1: Heir 1 waits 90 days counted in time, Heir 2 a year in blocks (or a
/// far height), and Core gave no time for the coin's block. The coin is about 139 days old, so
/// Heir 1 has been able to spend it for weeks. The cell must not count the blocks to Heir 2's path
/// as the time left.
#[test]
fn grid_cell_with_a_wait_counted_in_time_claims_no_later_opening() {
    let mut wrong = vec![];
    for paths in [
        "@0 any time; @1 each UTXO's confirmation + 7,776,256 seconds; @2 each UTXO's confirmation + 52,560 blocks",
        "@0 any time; @1 each UTXO's confirmation + 7,776,256 seconds; @2 from height 1,400,000 (estimated between 2034-11-27 and 2035-05-26)",
    ] {
        let mut fx = Fx::new();
        fx.paths(2, 0, 0, paths);
        fx.set_o(2, Epoch(0)).set_d(2, Epoch(0));
        fx.coin(2, 0, 0, TIP - 20_000, 150_000);
        let tag = tag(&fx.grid(), 2, 0);
        let t = text_or_empty(&fx, 2, 0);
        let all = format!("{:?} {:?} {}", t.reading, t.hover, t.name);
        if tag.is_some()
            || t.reading != ["not known"]
            || all.contains("at block")
            || !all.contains("This wait counts time, not blocks")
            || !all.contains("Open this wallet to see.")
        {
            wrong.push(format!("{paths}\n  tag {tag:?}\n  {all}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 1,500 random Refugiums, each over three epochs, against a calculation of its own, written from
/// the rules (BIP 68 and the ruling: every heir's wait of every coin and the epoch's own height,
/// the earliest decides) and not from the code: several heirs, waits in blocks and in time, coins
/// at different heights and not yet confirmed, openings one block (or one second) to each side of
/// the tip and of the 180 days, and blocks without a time.
#[test]
fn deep_read_every_cell_names_the_earliest_heir_1500() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move |below: u64| {
        seed ^= seed << 7;
        seed ^= seed >> 9;
        seed % below
    };
    let tip = TIP as i64;
    let mt = MEDIANTIME as i64;
    let mut seen = std::collections::BTreeMap::<String, u32>::new();
    for i in 0..1_500 {
        let mut fx = Fx::new();
        let edge = [0, 1, LEAD, LEAD + 1][next(4) as usize] + next(3) as i64 - 1;
        let h0 = match next(4) {
            0 => tip + edge,
            _ => tip - 20_000 + next(160_000) as i64,
        };
        let delta = 1 + next(60_000) as i64;
        fx.with_epochs(3).reanchor(2, h0, delta);
        // The same heirs in every epoch.
        let heirs: Vec<(i64, bool)> = (0..1 + next(3))
            .map(|_| match next(2) {
                0 => (1 + next(65_535) as i64, false),
                _ => (512 * (1 + next(65_535) as i64), true),
            })
            .collect();
        for e in 0..3 {
            let date = h0 + delta * e as i64;
            let mut parts: Vec<String> = heirs
                .iter()
                .enumerate()
                .map(|(j, (n, secs))| {
                    let unit = if *secs { "seconds" } else { "blocks" };
                    format!(
                        "@{} each UTXO's confirmation + {} {unit}",
                        j + 1,
                        crate::grid_support::n(*n)
                    )
                })
                .collect();
            parts.push(format!(
                "@1 from height {} (estimated between 2034-11-27 and 2035-05-26)",
                crate::grid_support::n(date)
            ));
            fx.paths(2, e, 0, &format!("@0 any time; {}", parts.join("; ")));
            // What opens first, in blocks from the tip, and whether a block's time is missing.
            let mut least: Option<i64> = None;
            let mut missing = false;
            let coins = next(4);
            for _ in 0..coins {
                let mut opens: Vec<i64> = vec![];
                if next(8) == 0 {
                    fx.unconfirmed(2, e, 0, 1 + next(1_000_000));
                    // Its waits begin in the next block at the earliest.
                    let soonest = heirs
                        .iter()
                        .map(|(n, secs)| if *secs { 1.max((n + 599) / 600) } else { 1 + n })
                        .min()
                        .unwrap();
                    if date - tip <= soonest {
                        opens.push(date - tip);
                    }
                } else {
                    // One coin in two sits at an edge of one heir's wait.
                    let (n, secs) = heirs[next(heirs.len() as u64) as usize];
                    let edge = [0, LEAD][next(2) as usize];
                    let (age, time) = match (next(2), secs) {
                        (0, false) => {
                            let age = (n - edge + next(3) as i64 - 1).clamp(0, 900_000);
                            (age, mt - age * 600)
                        }
                        (0, true) => {
                            let secs_old = (n - edge * 600 + next(3) as i64 - 1).max(0);
                            (secs_old / 600, mt - secs_old)
                        }
                        _ => {
                            let most = [70_000, 6_000][next(2) as usize];
                            let age = next(most) as i64;
                            (age, mt - age * (480 + next(240) as i64))
                        }
                    };
                    let time = (next(6) > 0).then_some(time);
                    fx.coin(2, e, 0, (tip - age) as u64, 1 + next(1_000_000));
                    fx.wallet(2, e, 0).coins.last_mut().unwrap().time = time.map(|t| t as u64);
                    for (n, secs) in &heirs {
                        match (secs, time) {
                            (false, _) => opens.push(n - age),
                            (true, Some(t)) => {
                                let left = t + n - mt;
                                opens.push(if left <= 0 { 0 } else { (left + 599) / 600 });
                            }
                            (true, None) => missing = true,
                        }
                    }
                    opens.push(date - tip);
                }
                least = opens.into_iter().chain(least).min();
            }
            let g = fx.grid();
            let c = g.cell(2, e).unwrap();
            let text = text_or_empty(&fx, 2, e);
            let what = format!(
                "{i} epoch {e}: date {}, heirs {heirs:?}, least {least:?}, missing {missing}: {:?} {text:?}",
                date - tip,
                fx.wallet(2, e, 0).coins,
            );
            let says = format!("{} {}", text.reading.join(" "), text.hover.join(" "));
            if coins == 0 {
                assert_eq!(c.tag, Some(Tag::Empty), "{what}");
                continue;
            }
            let warn = g.cell_warn(2, e).map(|w| w.text);
            let open = least.is_some_and(|l| l <= 0);
            let state = if open || date <= tip {
                assert_eq!(c.tag, Some(Tag::OpenToHeir), "{what}");
                "open"
            } else if missing {
                // An heir's wait is not known: it may have ended. No opening is named, and the
                // warning a known one gives stays.
                assert_ne!(c.tag, Some(Tag::Funded), "{what}");
                assert_ne!(c.tag, Some(Tag::OpenToHeir), "{what}");
                assert_eq!(c.first, None, "{what}");
                assert_eq!(text.reading[0], "not known", "{what}");
                assert!(says.contains("Open this wallet to see."), "{what}");
                assert!(!says.contains("open to your heirs at"), "{what}");
                let near = least.is_some_and(|l| l < LEAD);
                assert!(!near || c.tag.is_some(), "{what}");
                assert_eq!(
                    warn.as_deref(),
                    c.tag.map(|_| "your heirs may be able to spend now"),
                    "{what}"
                );
                if c.tag.is_some() {
                    "unknown, near"
                } else {
                    "unknown"
                }
            } else if let Some(l) = least {
                assert_eq!(c.first.map(|f| f.l), Some(l), "{what}");
                assert!(!says.contains("not known"), "{what}");
                if l < LEAD {
                    assert!(
                        matches!(c.tag, Some(Tag::MoveSoon | Tag::RefreshSoon)),
                        "{what}"
                    );
                    assert!(warn.is_some(), "{what}");
                    "soon"
                } else if l == LEAD || date - tip <= LEAD {
                    "at the lead"
                } else {
                    assert_eq!(c.tag, Some(Tag::Funded), "{what}");
                    assert_eq!(warn, None, "{what}");
                    "funded"
                }
            } else {
                assert_eq!(c.first, None, "{what}");
                assert_ne!(c.tag, Some(Tag::OpenToHeir), "{what}");
                "not confirmed"
            };
            *seen.entry(state.to_owned()).or_default() += 1;
        }
    }
    assert_eq!(seen.len(), 7, "every state came up: {seen:?}");
    println!("{seen:?}");
}
