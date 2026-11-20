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
