//! The grid's glue (design/SPEC_grid.md): the model's rows, cells, ticks and texts into
//! `GridBridge`. Every number and text is refugium-view's `dashboard::grid`; this file formats
//! the model for the screen and holds no rule of its own.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::balance::sbtc;
use refugium_view::dashboard::edge;
use refugium_view::dashboard::format::{Dating, Tip, epoch_numeral};
use refugium_view::dashboard::grid::banner::{banners, dismiss, prune};
use refugium_view::dashboard::grid::layout::{CELL_W, Layout, MarkKind};
use refugium_view::dashboard::grid::order::{Order, OrderState};
use refugium_view::dashboard::grid::settings::{Record, Store};
use refugium_view::dashboard::grid::texts::{
    MarkerLook, bottom_row_reason, marker_name, move_down_name, move_up_name, moved_text,
    order_chosen, top_row_reason,
};
use refugium_view::dashboard::grid::{Cell, Grid, GridRead, Tag};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::{Cell as StdCell, RefCell};

use crate::ui::{
    AppWindow, GridBridge, GridCard, GridCellItem, GridEdgeInfo, GridFooterItem, GridRowItem,
    GridTickItem,
};

/// A cell's least height (GR-5.1): a two-line reading and its tag end inside the cell (G-S1); each reading line
/// past two adds 16 px.
const CELL_H: f32 = 236.0;
/// The bar well's height (GR-5.2).
const BAR_WELL: f32 = 58.0;
/// The stopwatch's dial radius (GR-6).
const RING_R: f32 = 14.28;

fn px(v: f64) -> f32 {
    v as f32
}

pub(crate) fn tag_kind(tag: Option<Tag>) -> i32 {
    match tag {
        None => 0,
        Some(Tag::Empty) => 1,
        Some(Tag::OpenToHeir) => 2,
        Some(Tag::MoveSoon) => 3,
        Some(Tag::RefreshSoon) => 4,
        Some(Tag::Funded) => 5,
        Some(Tag::OpenNow) => 6,
    }
}

/// The SVG path of an arc from 12 o'clock clockwise over `f` of a turn (48 x 48 view box).
pub(crate) fn arc_path(f: f64) -> String {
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

thread_local! {
    /// The read the panel shows and whether T-GR-03 is pressed (GR-3.3: not remembered across openings).
    static STATE: RefCell<Option<GridRead>> = const { RefCell::new(None) };
    static EARLIER: StdCell<bool> = const { StdCell::new(false) };
    /// The active order and Your order of the Refugium shown (GR-9).
    static ORDER: RefCell<OrderState> = RefCell::new(OrderState::default());
    /// The settings of the Refugium shown (GR-9.8); empty before one is shown.
    static STORE: RefCell<Store> = RefCell::new(Store::default());
    /// The open save file's record 0x0016, until the first grid is shown.
    static HELD: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
    /// The app-data folder a test gives (`Some(None)` keeps nothing); `None` is the real one.
    static DIR: RefCell<Option<Option<std::path::PathBuf>>> = const { RefCell::new(None) };
}

/// Tests give the app-data folder (`None`: keep nothing on disk); the real one is never read by a
/// test. The grid keeps nothing there: its settings start anew, as in a new run of the app.
pub fn set_settings_dir(dir: Option<std::path::PathBuf>) {
    DIR.with(|d| *d.borrow_mut() = Some(dir));
    item_opened(None);
    crate::app_settings::reset();
}

pub(crate) fn settings_dir() -> Option<std::path::PathBuf> {
    if let Some(d) = DIR.with(|d| d.borrow().clone()) {
        return d;
    }
    use refugium_view::restore::config_dir::{ConfigEnv, ConfigOs, config_dir};
    config_dir(ConfigOs::this(), &ConfigEnv::from_process())
}

/// A save file's item was opened, with its record 0x0016 when it holds one: that counts, and not
/// what a grid looked at before had. That grid is not drawn again: it would use the record up.
pub(crate) fn item_opened(held: Option<Vec<u8>>) {
    STATE.with(|s| *s.borrow_mut() = None);
    STORE.with(|s| *s.borrow_mut() = Store::default());
    HELD.with(|h| *h.borrow_mut() = held);
}

/// The record 0x0016 the open save file needs, when one is due.
pub(crate) fn due(held: Option<&[u8]>) -> Option<Vec<u8>> {
    STORE.with(|s| s.borrow().due(held))
}

/// How often the settings of the Refugium shown changed.
pub(crate) fn changes() -> u64 {
    STORE.with(|s| s.borrow().changes())
}

/// The Refugium the settings are of.
pub(crate) fn set_id() -> Option<String> {
    STORE.with(|s| s.borrow().set_id().map(str::to_owned))
}

/// Load Your order and the active order of the Refugium `set_id` when it is a new one.
fn load_settings(set_id: &str) {
    if self::set_id().as_deref() == Some(set_id) {
        return;
    }
    // The file's record serves the first grid after the opening only.
    let held = HELD.with(|h| h.borrow_mut().take());
    let store = Store::open(set_id, held.as_deref());
    let rec = store.record().clone();
    ORDER.with(|o| {
        *o.borrow_mut() = OrderState {
            order: rec.order,
            yours: rec.yours,
        };
    });
    STORE.with(|s| *s.borrow_mut() = store);
}

/// Keep the order choice (the other fields of the record stay).
fn save_settings() {
    let state = ORDER.with(|o| o.borrow().clone());
    STORE.with(|s| {
        let mut store = s.borrow_mut();
        let rec = Record {
            order: state.order,
            yours: state.yours,
            ..store.record().clone()
        };
        store.set(rec);
    });
}

fn order_index(o: Order) -> i32 {
    match o {
        Order::Creation => 0,
        Order::Yours => 1,
        Order::Soonest => 2,
        Order::Largest => 3,
    }
}

fn order_of(i: i32) -> Option<Order> {
    Some(match i {
        0 => Order::Creation,
        1 => Order::Yours,
        2 => Order::Soonest,
        3 => Order::Largest,
        _ => return None,
    })
}

/// Whether the earlier epochs are shown.
pub fn earlier_shown() -> bool {
    EARLIER.with(StdCell::get)
}

/// Show the earlier epochs (or hide them), and draw again.
pub fn set_earlier(app: &AppWindow, on: bool) {
    EARLIER.with(|e| e.set(on));
    render(app);
}

/// GR-10.6: back from wallet (k, e) the grid keeps its window, shows the earlier epochs when the cell
/// lies among them, and the cell takes the focus, in view.
pub fn returning(app: &AppWindow, k: usize, e: u64) {
    let b = app.global::<GridBridge>();
    b.set_keep(true);
    let read = STATE.with(|s| s.borrow().clone());
    let mut target = e;
    if let Some(read) = read {
        let grid = Grid::build(&read);
        if grid.layout(earlier_shown()).cell(k, e).is_none() {
            if grid.layout(true).cell(k, e).is_some() {
                set_earlier(app, true);
            } else if let Some(last) = grid.layout(earlier_shown()).drawn(k).last() {
                // The cell is no longer drawn (a read found its wallet empty past the row's end): the
                // row's last drawn cell, X + 1 (GR-3.6).
                target = *last;
            }
        }
    }
    let k = i32::try_from(k).unwrap_or(-1);
    let e = i32::try_from(target).unwrap_or(-1);
    let guided = app.global::<crate::ui::Theme>().get_dashboard_view() == "Guided"
        && b.get_attention_k() == k
        && b.get_attention_e() == e
        && b.get_rows().iter().any(|row| {
            row.cells
                .iter()
                .any(|c| c.k == k && c.e == e && (2..=4).contains(&c.tag_kind))
        });
    b.set_return_attention(guided);
    if !guided {
        b.set_attention_k(-1);
        b.set_focus_k(k);
        b.set_focus_e(e);
    }
    // The dashboard is constructed after the wallet closes. Scroll the final sized
    // cell (or restore the Guided shortcut) on the next event-loop turn.
    let weak = app.as_weak();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(app) = weak.upgrade()
            && app.global::<crate::ui::ShellBridge>().get_route() == crate::ui::Route::Dashboard
        {
            let grid = app.global::<GridBridge>();
            grid.set_wallet_return(grid.get_wallet_return().wrapping_add(1));
        }
    });
}

/// Wire the panel's callbacks (the earlier button, scroll, keys, the marker).
fn wire(app: &AppWindow) {
    let b = app.global::<GridBridge>();
    b.on_x_edges(|rows, from, to| x_edges(&rows, from, to));
    b.on_page_edges(|rows, footer, first, last| page_edges(&rows, &footer, first, last));
    let w = app.as_weak();
    b.on_choose_order(move |i| {
        if let (Some(app), Some(o)) = (w.upgrade(), order_of(i)) {
            ORDER.with(|s| s.borrow_mut().choose(o));
            save_settings();
            let b = app.global::<GridBridge>();
            b.set_order_desc(order_chosen(o.word()).into());
            render(&app);
        }
    });
    let w = app.as_weak();
    b.on_dismiss_banner(move |variant| {
        if let Some(app) = w.upgrade() {
            dismiss_banner(&app, variant);
        }
    });
    let w = app.as_weak();
    b.on_move_row(move |k, down| {
        if let Some(app) = w.upgrade() {
            move_row(&app, k, down);
        }
    });
    let w = app.as_weak();
    b.on_drag_moved(move |y| {
        if let Some(app) = w.upgrade() {
            drag_moved(&app, y);
        }
    });
    let w = app.as_weak();
    b.on_drag_dropped(move |inside| {
        if let Some(app) = w.upgrade() {
            drag_dropped(&app, inside);
        }
    });
    let w = app.as_weak();
    b.on_toggle_earlier(move || {
        if let Some(app) = w.upgrade() {
            set_earlier(&app, !earlier_shown());
        }
    });
    let w = app.as_weak();
    let station_window = app.as_weak();
    b.on_select_station(move |k, e| {
        if let Some(app) = station_window.upgrade() {
            let grid = app.global::<GridBridge>();
            if let Some(cell) = grid
                .get_rows()
                .iter()
                .find(|row| row.k == k)
                .and_then(|row| row.cells.iter().find(|c| c.e == e))
            {
                grid.set_map_selection(cell);
                grid.set_map_has_selection(true);
            }
        }
    });
    b.on_opened(move || {
        if let Some(app) = w.upgrade()
            && earlier_shown()
        {
            set_earlier(&app, false);
        }
    });
    let w = app.as_weak();
    b.on_scrolled(move || {
        if let Some(app) = w.upgrade() {
            refresh_markers(&app);
        }
    });
    let w = app.as_weak();
    b.on_cell_key(move |k, e, dir| {
        if let Some(app) = w.upgrade() {
            cell_key(&app, k, e, dir);
        }
    });
    let w = app.as_weak();
    b.on_cell_tab(move |k, e, back| w.upgrade().is_some_and(|app| cell_tab(&app, k, e, back)));
    let w = app.as_weak();
    b.on_marker_pressed(move |k| {
        if let Some(app) = w.upgrade() {
            marker_pressed(&app, k);
        }
    });
}

/// GR-12.3: Dismiss on a banner hides that banner only; its coins join the Refugium's dismissed set.
fn dismiss_banner(app: &AppWindow, variant: bool) {
    let Some(read) = STATE.with(|s| s.borrow().clone()) else {
        return;
    };
    let old = dismissed();
    let shown = banners(&read, &old);
    let banner = if variant { shown.variant } else { shown.main };
    let Some(banner) = banner else { return };
    let set = dismiss(&read, &old, &banner);
    save_dismissed(set);
    render(app);
}

fn dismissed() -> Vec<String> {
    STORE.with(|s| s.borrow().record().dismissed.clone())
}

fn save_dismissed(set: Vec<String>) {
    STORE.with(|s| {
        let mut store = s.borrow_mut();
        let rec = Record {
            dismissed: set,
            ..store.record().clone()
        };
        store.set(rec);
    });
}

/// GR-9.5: Move up or Move down: the row moves one place at once; focus stays on the same arrow of the
/// moved row, or goes to its other arrow when this one disables itself at an end.
fn move_row(app: &AppWindow, k: i32, down: bool) {
    let Ok(ku) = usize::try_from(k) else { return };
    let Some(read) = STATE.with(|s| s.borrow().clone()) else {
        return;
    };
    let grid = Grid::build(&read);
    let moved = ORDER.with(|o| o.borrow_mut().move_row(&grid, ku, down));
    if !moved {
        return;
    }
    save_settings();
    let shown = ORDER.with(|o| o.borrow().shown(&grid));
    let at = shown.iter().position(|r| *r == ku).unwrap_or(0);
    let of = shown.len();
    let b = app.global::<GridBridge>();
    let name = grid.row(ku).map(|r| r.name.clone()).unwrap_or_default();
    b.set_moved_desc(moved_text(&name, at + 1, of).into());
    let at_end = if down { at + 1 == of } else { at == 0 };
    b.set_moved_gen(b.get_moved_gen() + 1);
    render(app);
    b.set_moved_k(k);
    b.set_moved_down(if at_end { !down } else { down });
    b.set_arrow_k(k);
    b.set_arrow_down(if at_end { !down } else { down });
}

/// GR-9.6: where a dragged row would land, from the pointer's y in the rows' area.
fn drag_moved(app: &AppWindow, y: f32) {
    let b = app.global::<GridBridge>();
    let rows = b.get_rows();
    let mut at = 0;
    for r in rows.iter() {
        if y > r.y + r.h / 2.0 {
            at += 1;
        }
    }
    b.set_drop_at(at);
}

/// GR-9.6: the release: over the panel the rows take the new order at once; outside, the row goes back.
fn drag_dropped(app: &AppWindow, inside: bool) {
    let b = app.global::<GridBridge>();
    let k = b.get_drag_k();
    let at = usize::try_from(b.get_drop_at()).unwrap_or(0);
    b.set_drag_k(-1);
    b.set_drop_at(-1);
    if !inside {
        return;
    }
    let (Ok(ku), Some(read)) = (usize::try_from(k), STATE.with(|s| s.borrow().clone())) else {
        return;
    };
    let grid = Grid::build(&read);
    let changed = ORDER.with(|o| o.borrow_mut().move_to(&grid, ku, at));
    if changed {
        save_settings();
        render(app);
        b.set_arrow_k(-1);
    }
}

/// GR-10.2 (STOP-G13): Left and Right along the row, Up and Down to the nearest cell of the next row.
fn cell_key(app: &AppWindow, k: i32, e: i32, dir: i32) {
    let b = app.global::<GridBridge>();
    let rows = b.get_rows();
    let Some(i) = (0..rows.row_count()).find(|i| rows.row_data(*i).is_some_and(|r| r.k == k))
    else {
        return;
    };
    let target = |row: &GridRowItem, from: Option<(f32, usize)>| -> Option<(i32, i32)> {
        let cells: Vec<GridCellItem> = row.cells.iter().collect();
        match from {
            None => None,
            Some((cx, _)) => cells
                .iter()
                .map(|c| (((c.x + 62.0) - cx).abs(), c))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, c)| (c.k, c.e)),
        }
    };
    let Some(row) = rows.row_data(i) else { return };
    let cells: Vec<GridCellItem> = row.cells.iter().collect();
    let Some(at) = cells.iter().position(|c| c.e == e) else {
        return;
    };
    let to = match dir {
        0 => at.checked_sub(1).map(|j| (cells[j].k, cells[j].e)),
        1 => cells.get(at + 1).map(|c| (c.k, c.e)),
        2 | 3 => {
            let j = if dir == 2 {
                i.checked_sub(1)
            } else {
                Some(i + 1)
            };
            j.and_then(|j| rows.row_data(j))
                .and_then(|r| target(&r, Some((cells[at].x + 62.0, at))))
        }
        _ => None,
    };
    if let Some((tk, te)) = to {
        b.set_focus_k(tk);
        b.set_focus_e(te);
    }
}

/// Tab and Shift+Tab: a neighbour cell in the row that is scrolled out of view is not reached by the
/// toolkit's focus chain, so the glue takes the key and moves the focus there (true: taken).
fn cell_tab(app: &AppWindow, k: i32, e: i32, back: bool) -> bool {
    let b = app.global::<GridBridge>();
    let rows = b.get_rows();
    let Some(row) = rows.iter().find(|r| r.k == k) else {
        return false;
    };
    let cells: Vec<GridCellItem> = row.cells.iter().collect();
    let Some(at) = cells.iter().position(|c| c.e == e) else {
        return false;
    };
    let next = if back {
        at.checked_sub(1).map(|j| &cells[j])
    } else {
        cells.get(at + 1)
    };
    let Some(next) = next else { return false };
    let (scroll, track) = (b.get_scroll_x(), b.get_track_w());
    // The marker's 104 px at the right edge are not cells' (W-E4, as the slint `reveal`).
    let hidden = next.x < scroll || next.x + 124.0 > scroll + track - 104.0;
    if hidden {
        b.set_focus_k(next.k);
        b.set_focus_e(next.e);
    }
    hidden
}

/// One warned cell as an edge indicator sees it, with the place that brings it into view.
struct Warned {
    col: edge::Column,
    k: i32,
    e: i32,
}

fn warned(c: &GridCellItem) -> edge::Column {
    edge::Column {
        title: c.warn_title.to_string(),
        warn: c.warn.then(|| edge::Warn {
            left: i64::from(c.warn_left),
            text: c.warn_text.to_string(),
        }),
    }
}

fn edge_info(
    cols: &[Warned],
    hidden: impl Fn(usize) -> Option<edge::Side>,
    page: impl Fn(usize) -> i32,
) -> GridEdgeInfo {
    let plain: Vec<edge::Column> = cols.iter().map(|w| w.col.clone()).collect();
    let (l, r) = edge::edges_where(&plain, hidden);
    let side = |e: Option<edge::Edge>| match e {
        Some(e) => {
            let w = &cols[e.index];
            (e.text, w.k, w.e, page(e.index))
        }
        None => (String::new(), -1, -1, -1),
    };
    let (lt, lk, le, li) = side(l);
    let (rt, rk, re, ri) = side(r);
    GridEdgeInfo {
        left_text: lt.into(),
        left_k: lk,
        left_e: le,
        left_i: li,
        right_text: rt.into(),
        right_k: rk,
        right_e: re,
        right_i: ri,
    }
}

/// The edge indicators of cells placed by x (the Grid and the Map): a warned cell whose x lies
/// before `from` is hidden on the left, after `to` on the right. Cells are in track order.
fn x_edges(rows: &ModelRc<GridRowItem>, from: f32, to: f32) -> GridEdgeInfo {
    let mut cells: Vec<(f32, Warned)> = rows
        .iter()
        .flat_map(|r| r.cells.iter().collect::<Vec<_>>())
        .filter(|c| c.warn)
        .map(|c| {
            (
                c.x,
                Warned {
                    col: warned(&c),
                    k: c.k,
                    e: c.e,
                },
            )
        })
        .collect();
    cells.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.k.cmp(&b.1.k)));
    let xs: Vec<f32> = cells.iter().map(|c| c.0).collect();
    let cols: Vec<Warned> = cells.into_iter().map(|c| c.1).collect();
    edge_info(
        &cols,
        |i| match xs.get(i) {
            Some(x) if *x < from => Some(edge::Side::Left),
            Some(x) if *x > to => Some(edge::Side::Right),
            _ => None,
        },
        |_| -1,
    )
}

/// The edge indicators of epoch pages (Register, Cards, Guided): the footer's epochs outside the
/// indexes `first..=last` are hidden; an epoch is named by its soonest warned cell.
fn page_edges(
    rows: &ModelRc<GridRowItem>,
    footer: &ModelRc<GridFooterItem>,
    first: i32,
    last: i32,
) -> GridEdgeInfo {
    let cells: Vec<GridCellItem> = rows
        .iter()
        .flat_map(|r| r.cells.iter().collect::<Vec<_>>())
        .filter(|c| c.warn)
        .collect();
    let cols: Vec<Warned> = footer
        .iter()
        .map(|f| {
            // The soonest warned cell of this epoch; the first row wins a tie.
            let best = cells
                .iter()
                .filter(|c| c.e == f.epoch)
                .min_by_key(|c| c.warn_left);
            Warned {
                col: best.map_or(
                    edge::Column {
                        title: String::new(),
                        warn: None,
                    },
                    warned,
                ),
                k: best.map_or(-1, |c| c.k),
                e: f.epoch,
            }
        })
        .collect();
    edge_info(
        &cols,
        |i| {
            let i = i32::try_from(i).unwrap_or(i32::MAX);
            if i < first {
                Some(edge::Side::Left)
            } else if i > last {
                Some(edge::Side::Right)
            } else {
                None
            }
        },
        |i| i32::try_from(i).unwrap_or(-1),
    )
}

/// GR-3.7: the marker scrolls its most urgent hidden cell into view and focuses it.
fn marker_pressed(app: &AppWindow, k: i32) {
    let b = app.global::<GridBridge>();
    let rows = b.get_rows();
    let Some(row) = rows.iter().find(|r| r.k == k) else {
        return;
    };
    if row.marker_e < 0 {
        return;
    }
    b.set_focus_k(k);
    b.set_focus_e(row.marker_e);
}

/// GR-3.7: each row's marker follows the scroll: the most urgent hidden cell's look.
pub fn refresh_markers(app: &AppWindow) {
    let b = app.global::<GridBridge>();
    let rows = b.get_rows();
    let (scroll, track) = (b.get_scroll_x(), b.get_track_w());
    for i in 0..rows.row_count() {
        let Some(mut row) = rows.row_data(i) else {
            continue;
        };
        let mut best: Option<(i32, i32, i32)> = None; // rank, tag kind, e
        for c in row.cells.iter() {
            if c.x + 124.0 <= scroll + track - 104.0 {
                continue;
            }
            let rank = if c.tag_kind == 2 {
                4
            } else if c.tag_kind == 3 || c.tag_kind == 4 {
                3
            } else if c.empty {
                1
            } else {
                2
            };
            if best.is_none_or(|(r, _, _)| rank > r) {
                best = Some((rank, c.tag_kind, c.e));
            }
        }
        let (kind, name, e) = match best {
            None => (0, String::new(), -1),
            Some((rank, tag_kind, e)) => {
                let look = match rank {
                    4 => MarkerLook::Past,
                    3 => MarkerLook::Approaching,
                    2 => MarkerLook::Funded,
                    _ => MarkerLook::NotFunded,
                };
                let kind = match rank {
                    4 => 2,
                    3 => tag_kind,
                    2 => 5,
                    _ => 1,
                };
                (kind, marker_name(look, row.name.as_str()), e)
            }
        };
        if row.marker_kind != kind || row.marker_e != e {
            row.marker_kind = kind;
            row.marker_name = name.into();
            row.marker_e = e;
            rows.set_row_data(i, row);
        }
    }
}

/// Push the grid of `read` (or nothing) into `GridBridge`.
pub fn show(app: &AppWindow, read: Option<&GridRead>) {
    wire(app);
    let same_set = STATE.with(|s| {
        s.borrow()
            .as_ref()
            .zip(read)
            .is_some_and(|(a, b)| a.set_id == b.set_id)
    });
    if !same_set {
        app.global::<GridBridge>().set_map_has_selection(false);
    }
    STATE.with(|s| *s.borrow_mut() = read.cloned());
    render(app);
}

pub(crate) fn render(app: &AppWindow) {
    let read = STATE.with(|s| s.borrow().clone());
    let read = read.as_ref();
    // GR-8.1: a read ending closes the card; no cell of the old read survives it.
    let card = app.global::<GridCard>();
    // GR-10.5: a read that ends while a row is held cancels the drag and closes the menu and any card;
    // the focused cell keeps focus when it is still drawn.
    let prev_focus = card.get_foc_key();
    {
        let g = app.global::<GridBridge>();
        g.set_drag_k(-1);
        g.set_drop_at(-1);
        g.set_drag_armed(false);
        g.set_menu_open(false);
    }
    card.set_shown_key(-1);
    card.set_ptr_key(-1);
    card.set_foc_key(-1);
    card.set_esc_key(-1);
    card.set_card_over(false);
    card.set_dismissed(false);
    let b = app.global::<GridBridge>();
    // GR-10.5: where the focus was, by the stop the glue last saw focused (a stop that went keeps its id).
    let stop = b.get_stop();
    let Some(read) = read else {
        // A read that ends without amounts while focus is in the grid panel or a banner: Recheck balance.
        if stop != 0 || prev_focus >= 0 {
            b.set_grab_recheck(b.get_grab_recheck().wrapping_add(1));
        }
        b.set_stop(0);
        b.set_shown(false);
        return;
    };
    load_settings(&read.set_id);
    // A spent coin leaves the dismissed set at the next read that does not list it (GR-12.3).
    let dismissed = dismissed();
    let pruned = prune(read, &dismissed);
    if pruned != dismissed {
        save_dismissed(pruned.clone());
    }
    let shown_banners = banners(read, &pruned);
    let grid = Grid::build(read);
    let layout = grid.layout(earlier_shown());
    let order_state = ORDER.with(|o| o.borrow().clone());
    let shown = order_state.shown(&grid);
    b.set_single(shown.len() < 2);
    b.set_order_checked(order_index(order_state.order));
    b.set_order_name(
        refugium_view::dashboard::grid::texts::fill(
            "T-GR-50",
            &[("<ORDER>", order_state.order.word())],
        )
        .into(),
    );
    b.set_order_word(order_state.order.word().into());
    b.set_order_heading(refugium_view::dashboard::grid::texts::t("T-GR-51").into());
    b.set_order_items(ModelRc::new(VecModel::from(
        [
            Order::Creation,
            Order::Yours,
            Order::Soonest,
            Order::Largest,
        ]
        .map(|o| slint::SharedString::from(o.word()))
        .to_vec(),
    )));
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
    let mut attention_count = 0;
    let mut any_warn = false;
    let mut y = 0.0_f32;
    // Alternative views size their own entries.
    let base_height = CELL_H;
    let k_total = grid.rows.len();
    for (n, row) in shown.iter().filter_map(|k| grid.row(*k)).enumerate() {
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
                    .saturating_sub(2);
                base_height + 16.0 * extra as f32
            })
            .fold(base_height, f32::max);
        let h = tallest + 32.0;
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
                let warn = grid.cell_warn(c.k, c.e);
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
                    warned: c.warns(),
                    fixed_date: c.calendar.is_some(),
                    station_reading: if let Some(cal) = &c.calendar {
                        refugium_view::dashboard::format::record_date(&cal.date)
                    } else if let Some(first) = c
                        .first
                        .filter(|f| ring.is_some() && f.l > 0 && f.timed.is_none())
                    {
                        format!(
                            "{} blocks left",
                            refugium_view::dashboard::format::int(first.l)
                        )
                    } else if ring.is_some()
                        && !c.funded
                        && c.kind.is_some()
                        && !c.no_opening
                        && !c.floored
                    {
                        "On deposit".into()
                    } else {
                        t.reading.first().cloned().unwrap_or_default()
                    }
                    .into(),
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
                    warn: warn.is_some(),
                    warn_left: warn
                        .as_ref()
                        .map_or(0, |w| i32::try_from(w.left).unwrap_or(i32::MAX)),
                    warn_text: warn.as_ref().map_or("", |w| w.text.as_str()).into(),
                    warn_title: if warn.is_some() {
                        grid.cell_edge_title(c.k, c.e).into()
                    } else {
                        "".into()
                    },
                    leader: l.leader,
                    leader_path: if l.leader {
                        format!("M {mark_x} 2 L {top} 20").into()
                    } else {
                        "".into()
                    },
                }
            })
            .collect();
        attention_count += cells.iter().filter(|c| matches!(c.tag_kind, 2..=4)).count();
        any_warn |= cells.iter().any(|c| c.warn);
        let wait = row.wait_refuge;
        rows.push(GridRowItem {
            k: i32::try_from(row.k).unwrap_or(0),
            name: row.name.as_str().into(),
            rule: grid.rule_line(row.k).into(),
            short_rule: match (row.refused, row.axis, wait) {
                (false, refugium_view::dashboard::grid::Axis::TimeLock, false) => {
                    "Absolute dates".into()
                }
                (false, refugium_view::dashboard::grid::Axis::Blocks, true)
                    if row.cells.iter().all(|c| c.epoch_date.is_none()) =>
                {
                    "Relative waits".into()
                }
                _ => grid.rule_line(row.k).into(),
            },
            total: sbtc(row.total).into(),
            wait,
            a11y: refugium_view::dashboard::grid::texts::label_name(row, n + 1, k_total).into(),
            y,
            h,
            cells: ModelRc::new(VecModel::from(cells)),
            marker_kind: 0,
            marker_name: "".into(),
            marker_e: -1,
            up_name: move_up_name(&row.name).into(),
            down_name: move_down_name(&row.name).into(),
            up_reason: if n == 0 {
                top_row_reason(&row.name).into()
            } else {
                "".into()
            },
            down_reason: if n + 1 == k_total {
                bottom_row_reason(&row.name).into()
            } else {
                "".into()
            },
        });
        y += h;
    }
    b.set_attention_count(i32::try_from(attention_count).unwrap_or(i32::MAX));
    b.set_any_warn(any_warn);
    {
        use refugium_view::dashboard::grid::texts::{fill, t};
        let main = shown_banners.main.as_ref();
        let var = shown_banners.variant.as_ref();
        b.set_main_shown(main.is_some());
        b.set_var_shown(var.is_some());
        b.set_banner_heading(t("T-GR-66").into());
        b.set_dismiss_text(t("T-GR-71").into());
        b.set_main_body(main.map(|m| m.body.as_str()).unwrap_or_default().into());
        b.set_var_body(var.map(|m| m.body.as_str()).unwrap_or_default().into());
        b.set_main_open(
            main.and_then(|m| m.open.as_deref())
                .unwrap_or_default()
                .into(),
        );
        if let Some((k, e)) = main.and_then(|m| m.cells.first().copied()) {
            b.set_main_k(i32::try_from(k).unwrap_or(0));
            b.set_main_e(i32::try_from(e).unwrap_or(0));
            b.set_main_refuge(
                grid.row(k)
                    .map(|r| r.name.as_str())
                    .unwrap_or_default()
                    .into(),
            );
        }
        // The footer (GR-13.1).
        let total: u64 = grid.rows.iter().fold(0, |t, r| t.saturating_add(r.total));
        b.set_footer_label(t("T-GR-72").into());
        b.set_footer_total(sbtc(total).into());
        let footer: Vec<GridFooterItem> = layout
            .footer
            .iter()
            .map(|f| GridFooterItem {
                epoch: i32::try_from(f.e).unwrap_or(i32::MAX),
                epoch_title: refugium_view::dashboard::format::epoch_title(f.e).into(),
                decimal_total: refugium_view::dashboard::format::amount(f.sum).into(),
                register_date: {
                    // A fixed-date heading describes the dated refuges. Relative waits have their own row label.
                    let mut fixed = grid
                        .rows
                        .iter()
                        .filter_map(|r| grid.cell(r.k, f.e))
                        .filter(|c| !c.reading.as_ref().is_some_and(|r| r.is_wait))
                        .map(|c| c.calendar.as_ref().map(|cal| cal.date.as_str()));
                    fixed
                        .next()
                        .flatten()
                        .filter(|d| fixed.all(|other| other == Some(*d)))
                        .map(refugium_view::dashboard::format::record_date)
                        .unwrap_or_default()
                        .into()
                },
                shared_date: {
                    // A column date is truthful only when its wallets share a fixed date.
                    let mut dates = grid
                        .rows
                        .iter()
                        .filter_map(|r| grid.cell(r.k, f.e))
                        .map(|c| c.calendar.as_ref().map(|cal| cal.date.as_str()));
                    dates
                        .next()
                        .flatten()
                        .filter(|first| dates.all(|date| date == Some(*first)))
                        .unwrap_or_default()
                        .into()
                },
                x: px(f.x),
                width: px(f.width),
                label: fill(
                    "T-GR-73",
                    &[("<E>", &refugium_view::dashboard::format::epoch_title(f.e))],
                )
                .into(),
                sum: sbtc(f.sum).into(),
                open: f
                    .open_sum
                    .map(|o| fill("T-GR-74", &[("<OPEN AMOUNT>", &sbtc(o))]))
                    .unwrap_or_default()
                    .into(),
            })
            .collect();
        // S-6: two more lines of 12 px text under the label and sum when any epoch has an open line.
        b.set_footer_h(px(if footer.iter().any(|f| !f.open.is_empty()) {
            78.0
        } else {
            56.0
        }));
        b.set_footer(ModelRc::new(VecModel::from(footer)));
        // The key (GR-13.3).
        let wait_line = grid
            .rows
            .iter()
            .find(|r| r.wait_refuge)
            .map(|r| grid.rule_line(r.k))
            .unwrap_or_default();
        let key: Vec<slint::SharedString> = [
            t("T-GR-75"),
            t("T-GR-76"),
            t("T-GR-77"),
            refugium_view::wallet::texts::LW_58,
            t("T-GR-78"),
            t("T-GR-79"),
            t("T-GR-80"),
        ]
        .iter()
        .map(|s| (*s).into())
        .chain([wait_line.as_str().into()])
        .chain(
            [
                "T-GR-81", "T-GR-82", "T-GR-83", "T-GR-84", "T-GR-85", "T-GR-86", "T-GR-87",
                "T-GR-94",
            ]
            .iter()
            .map(|id| t(id).into()),
        )
        .collect();
        b.set_key(ModelRc::new(VecModel::from(key)));
        b.set_key_tags(ModelRc::new(VecModel::from(
            [
                Tag::OpenToHeir,
                Tag::MoveSoon,
                Tag::RefreshSoon,
                Tag::Funded,
                Tag::OpenNow,
                Tag::Empty,
            ]
            .map(|g| slint::SharedString::from(refugium_view::dashboard::grid::texts::tag_word(g)))
            .to_vec(),
        )));
        b.set_key_stack(
            layout
                .cells
                .iter()
                .filter_map(|l| grid.cell(l.k, l.e))
                .any(|c| c.variant_count > 0),
        );
    }
    let heading = refugium_view::dashboard::grid::texts::t("T-GR-01");
    b.set_heading(heading.into());
    // C9-10 item 1: T-GR-01 carries the one defined word.
    match refugium_view::texts::first_defined_word(heading) {
        Some(r) => {
            b.set_heading_before(heading[..r.start].into());
            b.set_heading_word(heading[r.clone()].into());
            b.set_heading_after(heading[r.end..].into());
        }
        None => {
            b.set_heading_before("".into());
            b.set_heading_word("".into());
            b.set_heading_after("".into());
        }
    }
    b.set_subtitle(layout.subtitle.as_str().into());
    b.set_corner(refugium_view::dashboard::grid::texts::t("T-GR-06").into());
    b.set_more_text(refugium_view::dashboard::grid::texts::t("T-GR-89").into());
    b.set_total_chip(layout.total_chip.as_str().into());
    b.set_ticks(ticks(&layout));
    b.set_tip_x(layout.tip_x.map_or(-1.0, px));
    let (today, block) = layout.today.clone().unwrap_or_default();
    b.set_today(today.into());
    b.set_today_block(block.into());
    let centres = layout.cells.iter().map(|cell| cell.x + CELL_W / 2.);
    let start = centres
        .clone()
        .chain(layout.tip_x)
        .reduce(f64::min)
        .unwrap_or(0.);
    let end = centres
        .chain(layout.tip_x)
        .reduce(f64::max)
        .unwrap_or(start);
    b.set_map_start(px(start));
    b.set_map_span(px(end - start));
    let mut dates: Vec<_> = layout
        .cells
        .iter()
        .filter_map(|placed| {
            let date = &grid.cell(placed.k, placed.e)?.calendar.as_ref()?.date;
            let iso = refugium_view::dashboard::format::record_date(date);
            let label = iso.split_once(' ')?.1.to_owned();
            Some((placed.ideal_x, label))
        })
        .collect();
    dates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut dated = Vec::new();
    let mut previous = f64::NEG_INFINITY;
    for (x, label) in dates {
        if x - previous >= 70. && layout.tip_x.is_none_or(|tip| (tip - x).abs() >= 44.) {
            dated.push(GridTickItem {
                x: px(x),
                label: label.into(),
            });
            previous = x;
        }
    }
    b.set_map_ticks(if dated.is_empty() {
        ticks(&layout)
    } else {
        ModelRc::new(VecModel::from(dated))
    });
    b.set_extent(px(layout.extent));
    b.set_tau(px(layout.tau));
    b.set_rows_h(y);
    b.set_earlier_button(layout.earlier_button.clone().unwrap_or_default().into());
    b.set_scroll_width(px(layout.scroll_width));
    let max = (px(layout.scroll_width) - (b.get_track_w() - 104.0)).max(0.0);
    b.set_scroll_x(b.get_scroll_x().clamp(0.0, max));
    // The cells and the order button read a focus request when they are made (their `init`), so it is set
    // before the rows are; one not taken (its cell is not drawn) is cleared at the next read.
    let mut want: Option<(i32, i32, bool)> = None;
    if prev_focus >= 0 {
        let (pk, pe) = (prev_focus / 100_000, prev_focus % 100_000);
        if layout
            .cell(
                usize::try_from(pk).unwrap_or(usize::MAX),
                u64::try_from(pe).unwrap_or(0),
            )
            .is_some()
        {
            want = Some((pk, pe, false));
        } else if shown.len() > 1 {
            want = Some((-1, -1, true));
        } else {
            want = Some((pk, -1, false));
        }
    }
    b.set_focus_k(-1);
    b.set_focus_e(-1);
    b.set_focus_order(false);
    if let Some((k, e, order)) = want {
        b.set_focus_k(k);
        b.set_focus_e(e);
        b.set_focus_order(order);
    }
    // GR-10.5: a banner that held focus and goes (its Dismiss, or a read that leaves it nothing) passes it to the
    // other banner's first button when that banner is shown, else to the panel's first Tab stop.
    if (101..=103).contains(&stop) {
        let main_stop = stop != 103;
        let gone = if main_stop {
            shown_banners.main.is_none()
        } else {
            shown_banners.variant.is_none()
        };
        if gone {
            if main_stop && shown_banners.variant.is_some() {
                b.set_grab_dv(b.get_grab_dv().wrapping_add(1));
            } else if !main_stop && shown_banners.main.is_some() {
                b.set_grab_open(b.get_grab_open().wrapping_add(1));
            } else if layout.earlier_button.is_some() {
                b.set_grab_earlier(b.get_grab_earlier().wrapping_add(1));
            } else if shown.len() > 1 {
                b.set_focus_order(true);
            } else if let Some(k) = shown.first() {
                b.set_focus_k(i32::try_from(*k).unwrap_or(-1));
                b.set_focus_e(-1);
            }
            b.set_stop(0);
        }
    }
    let previous = b.get_map_selection();
    let selected = rows
        .iter()
        .find(|row| b.get_map_has_selection() && row.k == previous.k)
        .and_then(|row| row.cells.iter().find(|c| c.e == previous.e))
        .or_else(|| rows.iter().find_map(|row| row.cells.row_data(0)));
    b.set_map_has_selection(selected.is_some());
    b.set_map_selection(selected.unwrap_or_default());
    b.set_rows(ModelRc::new(VecModel::from(rows)));
    b.set_shown(true);
    refresh_markers(app);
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
