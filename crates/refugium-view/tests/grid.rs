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
            "Each deposit opens to your heirs 180 days after it confirms. This wait counts time, not blocks, so no date is shown for each coin.".to_owned(),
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
