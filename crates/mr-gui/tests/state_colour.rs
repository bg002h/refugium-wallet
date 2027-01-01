//! One source for a cell's colour (B1, Brian 2026-12-23): the tag, the balance bar, the timeline
//! mark and the wait ring agree, for every state on both kinds of refuge, Origin included.
//! Drawn by the software renderer; each row sets the platform, so it needs its own process (nextest).

use i_slint_backend_testing::ElementHandle;
use mr_gui::screenshot::{self, Frame};
use mr_gui::ui::{AppWindow, BalanceBridge, GridBridge, Route, ShellBridge, Theme};
use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
use refugium_view::epoch::EpochValues;
use slint::{ComponentHandle, Model};

const SIZE: (u32, u32) = (1440, 7000);
const EMPTY: i32 = 1;
const OPEN: i32 = 2;
const MOVE: i32 = 3;
const REFRESH: i32 = 4;
const FUNDED: i32 = 5;

/// One refuge holding one wallet: what it is, and the tag it must show.
struct Case {
    wait: bool,
    e: u64,
    /// `(d, o)`: mr's first receivable and first unopened epoch.
    epochs: (u64, u64),
    confirmations: Option<u64>,
    tag_kind: i32,
    /// The wait wallet also has a date part opening 1,000 blocks from now.
    date_soon: bool,
}

fn cases() -> Vec<Case> {
    let case = |wait, e, epochs, confirmations, tag_kind| Case {
        wait,
        e,
        epochs,
        confirmations,
        tag_kind,
        date_soon: false,
    };
    let mut v = Vec::new();
    for e in [0, 1] {
        // Date refuges: the epoch decides.
        v.push(case(false, e, (0, 0), None, EMPTY));
        v.push(case(false, e, (e + 1, e + 1), Some(10), OPEN));
        v.push(case(false, e, (e + 1, e), Some(10), MOVE));
        v.push(case(false, e, (e, e), Some(10), FUNDED));
        // Wait refuges: the coin's age decides (wait 52,560 blocks, lead 25,920).
        v.push(case(true, e, (0, 0), None, EMPTY));
        v.push(case(true, e, (0, 0), Some(60_000), OPEN));
        v.push(case(true, e, (0, 0), Some(40_000), REFRESH));
        v.push(case(true, e, (0, 0), Some(10), FUNDED));
        // The sample's case: a height inside the lead on the date part, in an epoch mr does not
        // call inside the lead. The tag says Funded, so nothing may be amber.
        let mut early = case(true, e, (0, 0), Some(10), FUNDED);
        early.date_soon = true;
        v.push(early);
    }
    v
}

fn read(cases: &[Case]) -> GridRead {
    let wallets = cases
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let path = if c.date_soon {
                "@1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,303,560 (estimated between 2034-11-27 and 2035-05-26)"
            } else if c.wait {
                "@1 each UTXO's confirmation + 52,560 blocks"
            } else if c.tag_kind == OPEN {
                // Open to heir: the lock is at a height already mined (the tip is 1,302,560).
                "@1 from height 1,300,000 (estimated between 2034-11-27 and 2035-05-26)"
            } else {
                "@1 from height 1,400,000 (estimated between 2034-11-27 and 2035-05-26)"
            };
            GridWallet {
descriptor:String::new(),
                k,
                e: c.e,
                s: 0,
                label: format!(
                    "member ({}, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; {path}; shape {k} (id {k:08x})",
                    c.e
                ),
                coins: c
                    .confirmations
                    .map(|confirmations| GridCoin {
before:None,
                        sats: 100_000,
                        confirmations,
                        txid: format!("{k:064x}"),
                        vout: 0,
                        time: None,
                    })
                    .into_iter()
                    .collect(),
            }
        })
        .collect();
    GridRead {
        refuges: (0..cases.len()).map(|k| format!("case {k}")).collect(),
        wallets,
        epochs: EpochValues {
            blocks: 1_302_560,
            mediantime: 1_893_456_000,
            d: cases
                .iter()
                .map(|c| FirstEpoch::Epoch(c.epochs.0))
                .collect(),
            o: cases
                .iter()
                .map(|c| FirstEpoch::Epoch(c.epochs.1))
                .collect(),
            limit: vec![],
            time_axis: vec![],
        },
        set_id: "52f7710efc8c50c5".to_owned(),
        complete: true,
        roles_known: true,
    }
}

/// Pixels of `colour` in the box.
fn count(f: &Frame, colour: slint::Color, (x, y, w, h): (f32, f32, f32, f32)) -> usize {
    let want = [colour.red(), colour.green(), colour.blue()];
    let mut n = 0;
    for py in y.max(0.0) as usize..((y + h) as usize).min(f.height as usize) {
        for px in x.max(0.0) as usize..((x + w) as usize).min(f.width as usize) {
            let i = (py * f.width as usize + px) * 3;
            if (0..3).all(|c| f.rgb[i + c].abs_diff(want[c]) <= 6) {
                n += 1;
            }
        }
    }
    n
}

fn rect(h: &ElementHandle) -> (f32, f32, f32, f32) {
    let (p, s) = (h.absolute_position(), h.size());
    (p.x, p.y, s.width, s.height)
}

fn inside(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    let (x, y) = (a.0 + a.2 / 2.0, a.1 + a.3 / 2.0);
    x > b.0 && x < b.0 + b.2 && y > b.1 && y < b.1 + b.3
}

#[test]
fn grid_state_colour_follows_tag() {
    mr_gui::grid_round::set_settings_dir(None);
    let window = screenshot::headless_window().unwrap();
    let app = AppWindow::new().unwrap();
    app.show().unwrap();
    app.global::<ShellBridge>().set_route(Route::Dashboard);
    app.global::<BalanceBridge>().set_has_sums(true);
    let cases = cases();
    for palette in ["Midnight", "Paper"] {
        let theme = app.global::<Theme>();
        // The pickers' callbacks need the session's handlers; set what they set.
        theme.set_paper(palette == "Paper");
        theme.set_dashboard_view("Map".into());
        mr_gui::grid_round::show(&app, Some(&read(&cases)));
        screenshot::capture(&window, SIZE, 1.0);
        let grid = app.global::<GridBridge>();
        let mut names = vec![String::new(); cases.len()];
        let mut wrong = Vec::new();
        for row in grid.get_rows().iter() {
            for cell in row.cells.iter() {
                let c = &cases[usize::try_from(cell.k).unwrap()];
                let who = format!(
                    "{palette}: {} epoch {} {}",
                    if c.wait { "wait" } else { "date" },
                    c.e,
                    cell.tag
                );
                // The read holds one wallet per refuge; the other cells of a row are Empty.
                if cell.e != i32::try_from(c.e).unwrap() {
                    continue;
                }
                names[usize::try_from(cell.k).unwrap()] = cell.name.to_string();
                assert_eq!(cell.tag_kind, c.tag_kind, "{who}: the case shows its state");
                let warned = (OPEN..=REFRESH).contains(&c.tag_kind);
                let mark = match c.tag_kind {
                    _ if warned => cell.mark_kind == 1,
                    FUNDED => cell.mark_kind == 2,
                    _ => cell.mark_kind != 1 && cell.mark_kind != 2,
                };
                if !mark {
                    wrong.push(format!("{who}: mark {}", cell.mark_kind));
                }
            }
        }
        assert!(
            names.iter().all(|n| !n.is_empty()),
            "{palette}: every case has its cell"
        );
        // The Paper Map view is the station map: it draws no bar or ring of this kind.
        if palette == "Paper" {
            assert!(wrong.is_empty(), "{wrong:#?}");
            continue;
        }
        let frame = screenshot::capture(&window, SIZE, 1.0);
        let (amber, ice) = (theme.get_amber(), theme.get_ice());
        let cells: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "GridCell").collect();
        let bars: Vec<_> = ElementHandle::find_by_element_type_name(&app, "BalanceBar")
            .map(|b| rect(&b))
            .collect();
        for (k, c) in cases.iter().enumerate() {
            let numeral = if c.e == 0 { "Origin" } else { "Epoch I" };
            let cell = cells
                .iter()
                .find(|h| h.accessible_label().is_some_and(|l| l.as_str() == names[k]))
                .unwrap_or_else(|| panic!("{palette}: no cell named {}", names[k]));
            let at = rect(cell);
            assert!(at.1 + at.3 < SIZE.1 as f32, "case {k}: inside the frame");
            let who = format!(
                "{palette}: {} {numeral} tag {}",
                if c.wait { "wait" } else { "date" },
                c.tag_kind
            );
            let warned = (OPEN..=REFRESH).contains(&c.tag_kind);
            let other = if warned { ice } else { amber };
            if c.tag_kind != EMPTY {
                let bar = bars
                    .iter()
                    .find(|b| inside(**b, at))
                    .unwrap_or_else(|| panic!("{who}: no bar"));
                // Warned: solid amber. Funded: the gradient, whose top rows are frost.
                let (right, wrong_one) = if warned {
                    (amber, theme.get_frost())
                } else {
                    (theme.get_frost(), amber)
                };
                if count(&frame, right, *bar) == 0 || count(&frame, wrong_one, *bar) != 0 {
                    wrong.push(format!("{who}: bar"));
                }
            }
            if c.wait {
                // The instrument: the top 56 px of the cell.
                let ring = (at.0, at.1, at.2, 58.0);
                if count(&frame, other, ring) != 0 {
                    wrong.push(format!("{who}: ring"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
