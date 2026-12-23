//! The hover card and its point are one shape (GR-8.2, board D1 `.vtip:after`): drawn by the
//! software renderer, with the grid's facts set by hand. The point's base carries no border line
//! and its fill is the card's. `POPUP_PNG=<file>` also writes the frame drawn over a last-row cell.
//! Each row sets the platform, so it needs its own process (nextest).

use crate::common;

use i_slint_backend_testing::ElementHandle;
use mr_gui::screenshot::{self, Frame};
use mr_gui::ui::{
    AppWindow, BalanceBridge, GridBridge, GridCellItem, GridRowItem, Route, ShellBridge, Theme,
};
use slint::platform::WindowEvent;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;

const SIZE: (u32, u32) = (1440, 900);
/// `surface-300` (the card's fill) and `line-strong` (its border).
const CARD: [u8; 3] = [0x0D, 0x1A, 0x30];
const EDGE: [u8; 3] = [0x5F, 0x80, 0xAE];

fn cell(k: i32, e: i32, x: f32, last: bool) -> GridCellItem {
    let name = format!("cell {k} {e}");
    let hover: Vec<slint::SharedString> = vec![
        "Epoch II (epoch 2 in mr)".into(),
        "0.37 BTC in this epoch of Rainy-day refuge".into(),
        "Click or press Enter to open this wallet.".into(),
    ];
    GridCellItem {
        k,
        e,
        x,
        h: 190.0,
        first: e == 0,
        last,
        numeral: if e == 0 { "I".into() } else { "II".into() },
        reading: "3 of 6 mo left".into(),
        amount: "0.37".into(),
        unit: "BTC".into(),
        tag: "Funded".into(),
        tag_kind: 5,
        name: name.clone().into(),
        desc: name.into(),
        hover: ModelRc::new(VecModel::from(hover)),
        ..Default::default()
    }
}

/// Two rows of two cells on the dashboard's grid.
fn grid(window: &Rc<MinimalSoftwareWindow>) -> AppWindow {
    let app = AppWindow::new().unwrap();
    app.show().unwrap();
    app.global::<ShellBridge>().set_route(Route::Dashboard);
    app.global::<BalanceBridge>().set_has_sums(true);
    let rows: Vec<GridRowItem> = (0..2)
        .map(|k| GridRowItem {
            k,
            name: format!("Refuge {k}").into(),
            y: 222.0 * k as f32,
            h: 222.0,
            cells: ModelRc::new(VecModel::from(vec![
                cell(k, 0, 0.0, k == 1),
                cell(k, 1, 262.0, k == 1),
            ])),
            ..Default::default()
        })
        .collect();
    let g = app.global::<GridBridge>();
    g.set_rows(ModelRc::new(VecModel::from(rows)));
    g.set_rows_h(444.0);
    g.set_heading("Your refuges on one time line".into());
    g.set_shown(true);
    screenshot::capture(window, SIZE, 1.0);
    app
}

fn node(app: &AppWindow, type_name: &str) -> (f32, f32, f32, f32) {
    common::dump(app)
        .into_iter()
        .find(|n| n.type_name == type_name)
        .map(|n| (n.x, n.y, n.w, n.h))
        .unwrap_or_else(|| panic!("no {type_name}"))
}

/// x, y, width, height.
type Area = (f32, f32, f32, f32);

/// Hover the cell named `name`; the frame and the card's and the cell's boxes.
fn hover(
    app: &AppWindow,
    window: &Rc<MinimalSoftwareWindow>,
    name: &str,
) -> (Frame, Area, Area) {
    let cell = common::dump(app)
        .into_iter()
        .find(|n| n.type_name == "GridCell" && n.label == name)
        .expect("the cell");
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(cell.x + cell.w / 2.0, cell.y + cell.h / 2.0),
    });
    screenshot::capture(window, SIZE, 1.0);
    let frame = screenshot::capture(window, SIZE, 1.0);
    (
        frame,
        node(app, "HoverCard"),
        (cell.x, cell.y, cell.w, cell.h),
    )
}

fn px(f: &Frame, x: f32, y: f32) -> [u8; 3] {
    let i = (y as usize * f.width as usize + x as usize) * 3;
    [f.rgb[i], f.rgb[i + 1], f.rgb[i + 2]]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 6)
}

fn save(f: &Frame) {
    if let Some(path) = std::env::var_os("POPUP_PNG") {
        let file = std::fs::File::create(path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), f.width, f.height);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&f.rgb)
            .unwrap();
    }
}

/// The pixel rows of one card: `base` is the card's border row on the cell's side, `out` one pixel
/// step from the card towards the cell.
fn check(f: &Frame, card: (f32, f32, f32, f32), cell: (f32, f32, f32, f32), out: f32) {
    let aim = (cell.0 + 62.0).floor();
    let base = if out > 0.0 {
        card.1 + card.3 - 1.0
    } else {
        card.1
    }
    .floor();
    // The border runs beside the point.
    for dx in [-30.0, 30.0] {
        assert!(
            near(px(f, aim + dx, base), EDGE),
            "the border beside the point at {dx}: {:?}",
            px(f, aim + dx, base)
        );
    }
    // No border line crosses the point's base, and the point is filled as the card is.
    for dx in -6..=5 {
        let x = aim + dx as f32;
        assert!(
            near(px(f, x, base), CARD),
            "a line across the point's base at {dx}: {:?}",
            px(f, x, base)
        );
    }
    for step in 1..=5 {
        let p = px(f, aim, base + out * step as f32);
        assert!(near(p, CARD), "the point's fill at {step}: {p:?}");
    }
    // The outline goes round the tip.
    assert!(
        (6..=9).any(|step| {
            let p = px(f, aim, base + out * step as f32);
            p[2] > 0x60
        }),
        "no outline at the point's tip"
    );
}

#[test]
fn grid_hover_card_point_is_one_shape_with_the_card_above() {
    let window = screenshot::headless_window().unwrap();
    let app = grid(&window);
    let (f, card, cell) = hover(&app, &window, "cell 1 1");
    save(&f);
    assert!(card.1 < cell.1, "above the last row's cell");
    check(&f, card, cell, 1.0);
}

/// The other popup of a thing, a disabled button's hover text (`HoverTip`), is the same shape: its
/// point aims at the button from 12 px under it.
#[test]
fn grid_hover_tip_carries_the_same_point() {
    tip_carries_the_point(false, CARD);
}

/// The light theme (Paper, `surface-300` white): the grid's own card is not drawn there (the Map is
/// the station map), the hover text is.
#[test]
fn grid_hover_tip_carries_the_same_point_on_paper() {
    tip_carries_the_point(true, [0xFF, 0xFF, 0xFF]);
}

fn tip_carries_the_point(paper: bool, fill: [u8; 3]) {
    let window = screenshot::headless_window().unwrap();
    let app = grid(&window);
    app.global::<Theme>().set_paper(paper);
    let b = app.global::<BalanceBridge>();
    b.set_receive_label("Receive".into());
    b.set_header_receive_needs("Receiving needs your node.".into());
    b.set_header_receive_enabled(false);
    screenshot::capture(&window, SIZE, 1.0);
    let button = common::dump(&app)
        .into_iter()
        .find(|n| n.label == "Receive")
        .expect("the button");
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(button.x + button.w / 2.0, button.y + button.h / 2.0),
    });
    screenshot::capture(&window, SIZE, 1.0);
    let f = screenshot::capture(&window, SIZE, 1.0);
    save(&f);
    let (bottom, aim) = (button.y + button.h, button.x + button.w / 2.0);
    let points: Vec<_> = ElementHandle::find_by_element_id(&app, "Callout::point")
        .map(|e| (e.absolute_position(), e.size()))
        .collect();
    assert!(
        points.iter().any(|(p, s)| {
            (p.x + s.width / 2.0 - aim).abs() < 0.6 && (p.y - (bottom + 3.0)).abs() < 0.6
        }),
        "no point under the button ({aim}, {bottom}): {points:?}"
    );
    for step in 0..=4 {
        let p = px(&f, aim, bottom + 8.0 + step as f32);
        assert!(near(p, fill), "the point's fill at {step}: {p:?}");
    }
}

#[test]
fn grid_hover_card_point_is_one_shape_with_the_card_below() {
    let window = screenshot::headless_window().unwrap();
    let app = grid(&window);
    let (f, card, cell) = hover(&app, &window, "cell 0 1");
    assert!(card.1 > cell.1, "below the first row's cell");
    check(&f, card, cell, -1.0);
}
