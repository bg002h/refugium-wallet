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
