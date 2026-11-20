//! The grid's glue (design/SPEC_grid.md): the model's rows, cells, ticks and texts into
//! `GridBridge`. Every number and text is refugium-view's `dashboard::grid`; this file formats
//! the model for the screen and holds no rule of its own.

use refugium_view::balance::sbtc;
use refugium_view::dashboard::format::{Dating, Tip, epoch_numeral};
use refugium_view::dashboard::grid::layout::{CELL_W, Layout, MarkKind};
use refugium_view::dashboard::grid::{Cell, Grid, GridRead, Tag};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ui::{AppWindow, GridBridge, GridCard, GridCellItem, GridRowItem, GridTickItem};

/// The row's height without a taller cell (GR-4.1).
const ROW_H: f32 = 222.0;
/// A cell's least height (GR-5.1).
const CELL_H: f32 = 190.0;
/// The bar well's height (GR-5.2).
const BAR_WELL: f32 = 58.0;
/// The stopwatch's dial radius (GR-6).
const RING_R: f32 = 14.28;

fn px(v: f64) -> f32 {
    v as f32
}

fn tag_kind(tag: Option<Tag>) -> i32 {
    match tag {
        None => 0,
        Some(Tag::Empty) => 1,
        Some(Tag::OpenToHeir) => 2,
        Some(Tag::MoveSoon) => 3,
        Some(Tag::RefreshSoon) => 4,
        Some(Tag::Funded) => 5,
    }
}

/// The SVG path of an arc from 12 o'clock clockwise over `f` of a turn (48 x 48 view box).
fn arc_path(f: f64) -> String {
    let (c, r) = (24.0_f64, f64::from(RING_R));
    let a = std::f64::consts::TAU * f;
    let (x, y) = (c + r * a.sin(), c - r * a.cos());
    let large = i32::from(f > 0.5);
    format!("M {c} {} A {r} {r} 0 {large} 1 {x:.3} {y:.3}", c - r)
}

/// An estimate of the lines a text takes at about 15 characters a line (12 px mono in 112 px).
fn lines(s: &str) -> usize {
    s.chars().count().div_ceil(15).max(1)
}

/// Push the grid of `read` (or nothing) into `GridBridge`.
pub fn show(app: &AppWindow, read: Option<&GridRead>) {
    // GR-8.1: a read ending closes the card; no cell of the old read survives it.
    let card = app.global::<GridCard>();
    card.set_shown_key(-1);
    card.set_ptr_key(-1);
    card.set_foc_key(-1);
    card.set_esc_key(-1);
    card.set_card_over(false);
    card.set_dismissed(false);
    let b = app.global::<GridBridge>();
    let Some(read) = read else {
        b.set_shown(false);
        return;
    };
    let grid = Grid::build(read);
    let layout = grid.layout(false);
    let dating = Dating::Live(Tip {
        height: i64::try_from(read.epochs.blocks).unwrap_or(i64::MAX),
        time: i64::try_from(read.epochs.mediantime).unwrap_or(i64::MAX),
    });
    let max_amount = layout
        .cells
        .iter()
        .filter_map(|l| grid.cell(l.k, l.e))
        .map(|c| c.amount)
        .max()
        .unwrap_or(0);
    let mut rows = vec![];
    let mut y = 0.0_f32;
    let k_total = grid.rows.len();
    for (n, row) in grid.rows.iter().enumerate() {
        let drawn: Vec<(&Cell, &refugium_view::dashboard::grid::layout::CellLayout)> = layout
            .cells
            .iter()
            .filter(|l| l.k == row.k)
            .filter_map(|l| grid.cell(l.k, l.e).map(|c| (c, l)))
            .collect();
        let texts: Vec<_> = drawn
            .iter()
            .map(|(c, _)| grid.cell_text(c.k, c.e, dating).unwrap_or_default())
            .collect();
        let tallest = texts
            .iter()
            .map(|t| {
                let extra = (lines(&t.reading.join(" ")) + t.reading.len().saturating_sub(1))
                    .saturating_sub(3);
                CELL_H + 16.0 * extra as f32
            })
            .fold(CELL_H, f32::max);
        let h = ROW_H.max(tallest + 32.0);
        let cells: Vec<GridCellItem> = drawn
            .iter()
            .zip(&texts)
            .map(|((c, l), t)| {
                let ring = c.ring();
                let (amount, unit) = sbtc(c.amount)
                    .split_once(' ')
                    .map(|(a, u)| (a.to_owned(), u.to_owned()))
                    .unwrap_or_default();
                let bar = if c.amount == 0 || max_amount == 0 {
                    3.0
                } else {
                    (c.amount as f64 / max_amount as f64 * f64::from(BAR_WELL)).max(3.0) as f32
                };
                let (mark_kind, mark_x) = match &l.mark {
                    None => (0, 0.0),
                    Some(m) => (
                        match m.kind {
                            MarkKind::X => 1,
                            MarkKind::IceDot => 2,
                            MarkKind::DimDot => 3,
                            MarkKind::DashedDot => 4,
                        },
                        px(m.x),
                    ),
                };
                let top = px(l.x + CELL_W / 2.0);
                GridCellItem {
                    k: i32::try_from(c.k).unwrap_or(0),
                    e: i32::try_from(c.e).unwrap_or(0),
                    refuge: row.name.as_str().into(),
                    first: l.e == drawn.first().map_or(0, |(c, _)| c.e),
                    x: px(l.x),
                    h: tallest,
                    numeral: epoch_numeral(c.e).into(),
                    origin: c.e == 0,
                    wait: ring.is_some(),
                    ring: ring.is_some(),
                    arc_path: ring
                        .and_then(|r| r.arc)
                        .filter(|f| *f > 0.0 && *f < 0.9999)
                        .map(arc_path)
                        .unwrap_or_default()
                        .into(),
                    arc_full: ring.and_then(|r| r.arc).is_some_and(|f| f >= 0.9999),
                    ring_amber: ring.is_some_and(|r| r.amber),
                    reading: t.reading.first().cloned().unwrap_or_default().into(),
                    second: t
                        .reading
                        .iter()
                        .skip(1)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n")
                        .into(),
                    bar,
                    amount: amount.into(),
                    unit: unit.into(),
                    empty: c.amount == 0,
                    tag: c
                        .tag
                        .map(refugium_view::dashboard::grid::texts::tag_word)
                        .unwrap_or_default()
                        .into(),
                    tag_kind: tag_kind(c.tag),
                    name: t.name.as_str().into(),
                    desc: t.hover.join(" ").into(),
                    hover: ModelRc::new(VecModel::from(
                        t.hover
                            .iter()
                            .map(|l| l.as_str().into())
                            .collect::<Vec<slint::SharedString>>(),
                    )),
                    last: n + 1 == k_total,
                    variants: i32::try_from(c.variant_count).unwrap_or(i32::MAX),
                    chip: if c.variant_count > 99 {
                        "99+".to_owned()
                    } else {
                        c.variant_count.to_string()
                    }
                    .into(),
                    mark_kind,
                    mark_x,
                    leader: l.leader,
                    leader_path: if l.leader {
                        format!("M {mark_x} 2 L {top} 20").into()
                    } else {
                        "".into()
                    },
                }
            })
            .collect();
        let wait = row.wait_refuge;
        rows.push(GridRowItem {
            k: i32::try_from(row.k).unwrap_or(0),
            name: row.name.as_str().into(),
            rule: grid.rule_line(row.k).into(),
            total: sbtc(row.total).into(),
            wait,
            a11y: refugium_view::dashboard::grid::texts::label_name(row, n + 1, k_total).into(),
            y,
            h,
            cells: ModelRc::new(VecModel::from(cells)),
        });
        y += h;
    }
    b.set_heading(refugium_view::dashboard::grid::texts::t("T-GR-01").into());
    b.set_subtitle(layout.subtitle.as_str().into());
    b.set_corner(refugium_view::dashboard::grid::texts::t("T-GR-06").into());
    b.set_total_chip(layout.total_chip.as_str().into());
    b.set_ticks(ticks(&layout));
    b.set_tip_x(layout.tip_x.map_or(-1.0, px));
    let (today, block) = layout.today.clone().unwrap_or_default();
    b.set_today(today.into());
    b.set_today_block(block.into());
    b.set_extent(px(layout.extent));
    b.set_tau(px(layout.tau));
    b.set_rows_h(y);
    b.set_rows(ModelRc::new(VecModel::from(rows)));
    b.set_shown(true);
}

fn ticks(l: &Layout) -> ModelRc<GridTickItem> {
    let v: Vec<GridTickItem> = l
        .ticks
        .iter()
        .map(|t| GridTickItem {
            x: px(t.x),
            label: t.label.clone().unwrap_or_default().into(),
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}
