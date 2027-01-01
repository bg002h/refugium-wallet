//! The boards' looks (B2 to B11, Brian 2026-12-23). Each row draws the window with the software
//! renderer's platform, so it needs its own process (nextest).

use crate::common::{BoxItem, boxes, paths};
use i_slint_backend_testing::ElementHandle;
use mr_gui::screenshot;
use mr_gui::ui::{
    ActionBridge, AppWindow, BalanceBridge, GridBridge, PicTile, Route, ShellBridge, Theme,
    WalletControl, WalletLane,
};
use refugium_view::balance::FirstEpoch;
use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
use refugium_view::epoch::EpochValues;
use slint::{ComponentHandle, Model, ModelRc, VecModel};

const SIZE: (u32, u32) = (1440, 1800);

fn window() -> (
    std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    AppWindow,
) {
    mr_gui::grid_round::set_settings_dir(None);
    let window = screenshot::headless_window().unwrap();
    let app = AppWindow::new().unwrap();
    app.show().unwrap();
    (window, app)
}

/// Test data with variants: a date refuge whose Origin holds 200,000 sats in the main wallet and in
/// two variant wallets together, and whose Epoch I holds half that; a wait refuge with one coin.
fn read() -> GridRead {
    let aged = |k: usize, e: u64, s: usize, path: &str, sats: u64, confirmations| GridWallet {
        descriptor: String::new(),
        k,
        e,
        s,
        label: format!(
            "member ({e}, {s}) [card 0011aabb]: chain 0, change chain 1; @0 any time; {path}; shape {k} (id 0102030{k})"
        ),
        coins: (sats > 0)
            .then(|| GridCoin {
                before: None,
                sats,
                confirmations,
                txid: format!("{:064x}", k * 100 + e as usize * 10 + s),
                vout: 0,
                time: None,
            })
            .into_iter()
            .collect(),
    };
    let wallet = |k: usize, e: u64, s: usize, path: &str, sats: u64| aged(k, e, s, path, sats, 10);
    let date = "@1 from height 1,400,000 (estimated between 2034-11-27 and 2035-05-26)";
    let wait = "@1 each UTXO's confirmation + 52,560 blocks";
    GridRead {
        refuges: vec!["Family reserve".to_owned(), "Continuity".to_owned()],
        wallets: vec![
            wallet(0, 0, 0, date, 170_000),
            wallet(0, 0, 1, date, 20_000),
            wallet(0, 0, 2, date, 10_000),
            wallet(0, 1, 0, date, 100_000),
            wallet(0, 2, 0, date, 0),
            // Refresh soon: 12,561 of 52,560 blocks left.
            aged(1, 0, 0, wait, 50_000, 40_000),
            wallet(1, 1, 0, wait, 0),
        ],
        epochs: EpochValues {
            blocks: 1_302_560,
            mediantime: 1_893_456_000,
            d: vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(1)],
            o: vec![FirstEpoch::Epoch(0); 2],
            limit: vec![],
            time_axis: vec![],
        },
        set_id: "52f7710efc8c50c5".to_owned(),
        complete: true,
        roles_known: true,
    }
}

fn draw(
    window: &std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    app: &AppWindow,
    palette: &str,
    view: &str,
) -> Vec<BoxItem> {
    app.global::<ShellBridge>().set_route(Route::Dashboard);
    app.global::<BalanceBridge>().set_has_sums(true);
    let theme = app.global::<Theme>();
    // The pickers' callbacks need the session's handlers; set what they set.
    theme.set_paper(palette == "Paper");
    theme.set_dashboard_view(view.into());
    mr_gui::grid_round::show(app, Some(&read()));
    // Twice: a view switch builds its items on the first frame.
    screenshot::capture(window, SIZE, 1.0);
    screenshot::capture(window, SIZE, 1.0);
    boxes(app.window())
}

fn dashboard(palette: &str, view: &str) -> (AppWindow, Vec<BoxItem>) {
    let (window, app) = window();
    let found = draw(&window, &app, palette, view);
    (app, found)
}

fn own<'a>(all: &'a [BoxItem], t: &'a str) -> impl Iterator<Item = &'a BoxItem> {
    all.iter().filter(move |b| b.types.iter().any(|n| n == t))
}

/// B2: a 32 px bar in a 58 px well whose height is the balance; funded runs frost to ice-deep.
#[test]
fn looks_bar_height_is_the_balance() {
    let (app, all) = dashboard("Midnight", "Map");
    let theme = app.global::<Theme>();
    let bars: Vec<_> = own(&all, "BalanceBar").collect();
    let sized = |h: f32| {
        bars.iter()
            .filter(|b| (b.rect.2 - 32.0).abs() < 0.6 && (b.rect.3 - h).abs() < 0.6)
            .count()
    };
    assert_eq!(
        sized(58.0),
        1,
        "the largest amount fills the well: {bars:#?}"
    );
    assert_eq!(sized(29.0), 1, "half the amount, half the height");
    assert!(sized(3.0) >= 1, "an empty cell draws a stub");
    let full = bars.iter().find(|b| (b.rect.3 - 58.0).abs() < 0.6).unwrap();
    assert_eq!(
        full.background,
        theme.get_frost(),
        "the gradient starts frost"
    );
}

/// B3: every wallet card has an edge at rest, on the grid and on the Cards and Guided tiles, in
/// both palettes.
#[test]
fn looks_wallet_cards_have_an_edge_at_rest() {
    let (window, app) = window();
    for (palette, view, t) in [
        ("Midnight", "Map", "GridCell"),
        ("Midnight", "Cards", "WalletEntry"),
        ("Paper", "Cards", "WalletEntry"),
        // Guided's cards are the wallets that need attention; its table below holds none.
        ("Midnight", "Guided", "AttentionList"),
        ("Paper", "Guided", "AttentionList"),
    ] {
        let all = draw(&window, &app, palette, view);
        let soft = app.global::<Theme>().get_line_soft();
        let ground = app.global::<Theme>().get_nav_active();
        let cards: Vec<_> = if t == "AttentionList" {
            all.iter()
                .filter(|b| b.within(t) && b.background == ground && b.rect.3 > 100.0)
                .collect()
        } else {
            own(&all, t).filter(|b| b.rect.3 > 40.0).collect()
        };
        assert!(
            !cards.is_empty(),
            "{palette} {view}: no {t} ({} elements)",
            ElementHandle::find_by_element_type_name(&app, t).count()
        );
        for c in cards {
            assert!(
                c.border_width == 1.0 && c.border_color == soft,
                "{palette} {view}: {c:?}"
            );
        }
    }
}

/// B4: a stem joins every mark to the cell under it.
#[test]
fn looks_marks_have_stems() {
    let (app, all) = dashboard("Midnight", "Map");
    let straight: usize = app
        .global::<GridBridge>()
        .get_rows()
        .iter()
        .map(|r| {
            r.cells
                .iter()
                .filter(|c| c.mark_kind > 0 && c.mark_kind != 4 && !c.leader)
                .count()
        })
        .sum();
    assert!(straight > 0, "the data has marks over their cells");
    let stems = all
        .iter()
        .filter(|b| b.within("GridRow"))
        .filter(|b| (b.rect.2 - 1.5).abs() < 0.1 && (b.rect.3 - 14.0).abs() < 0.1)
        .count();
    assert_eq!(stems, straight);
}

/// B5: the refuge's label card is a card: its own ground and a `control-edge` outline.
#[test]
fn looks_label_card_is_a_card() {
    let (window, app) = window();
    let all = draw(&window, &app, "Midnight", "Map");
    let theme = app.global::<Theme>();
    let frame = screenshot::capture(&window, SIZE, 1.0);
    let edge = theme.get_control_edge();
    let cards: Vec<_> = own(&all, "LabelCard").collect();
    assert_eq!(cards.len(), 2);
    for c in cards {
        assert_eq!(c.background, theme.get_card());
        assert_eq!((c.border_width, c.border_color), (1.0, edge));
        // The outline is on the screen down the left side too, where the handle strip is.
        let (x, y, _, h) = c.rect;
        let column = x.round() as usize;
        let (top, bottom) = (y as usize + 20, (y + h) as usize - 20);
        let drawn = (top..bottom)
            .filter(|py| {
                let i = (py * frame.width as usize + column) * 3;
                [edge.red(), edge.green(), edge.blue()]
                    .iter()
                    .enumerate()
                    .all(|(n, want)| frame.rgb[i + n].abs_diff(*want) <= 6)
            })
            .count();
        assert_eq!(drawn, bottom - top, "the left edge at x {column}");
    }
}

/// B11: the "deposit made now" dot is dashed.
#[test]
fn looks_deposit_dot_is_dashed() {
    let (app, _) = dashboard("Midnight", "Map");
    let dashed = app
        .global::<GridBridge>()
        .get_rows()
        .iter()
        .flat_map(|r| r.cells.iter().collect::<Vec<_>>())
        .filter(|c| c.mark_kind == 4)
        .count();
    assert!(dashed > 0, "the data has a dashed dot");
    let rings = ElementHandle::find_by_element_type_name(&app, "DashedRing").count();
    // One more in the key under the grid.
    assert_eq!(rings, dashed + 1);
}

/// The variant marks on the test data: the count chip and the two shelves (GR-17).
#[test]
fn looks_variant_test_data_draws_its_marks() {
    let (app, all) = dashboard("Midnight", "Map");
    let chips = ElementHandle::find_by_element_type_name(&app, "VariantChip").count();
    assert!(chips > 0, "a chip");
    assert!(own(&all, "VariantShelf").count() > 0, "the shelves");
}

fn wallet_screen() -> (
    std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    AppWindow,
) {
    let (window, app) = window();
    let shell = app.global::<ShellBridge>();
    shell.set_route(Route::Wallet);
    shell.set_wallet_body(true);
    shell.set_wallet_visual(true);
    shell.set_wallet_is_wait(true);
    let controls = ["Receive", "Send"].map(|label| WalletControl {
        label: label.into(),
        enabled: true,
        ..Default::default()
    });
    shell.set_wallet_controls(ModelRc::new(VecModel::from(controls.to_vec())));
    (window, app)
}

/// B6: the time waited is dim; what remains is a gradient, amber when the opening is near.
#[test]
fn looks_lanes_dim_the_waited_part_and_warn_when_near() {
    let (window, app) = wallet_screen();
    let lane = |x1: f32, near: bool| WalletLane {
        amount: "0.10000000 sBTC".into(),
        bar: true,
        x0: 0.2,
        x1,
        near,
        ..Default::default()
    };
    app.global::<ShellBridge>()
        .set_wallet_lanes(ModelRc::new(VecModel::from(vec![
            lane(0.6, true),
            lane(0.9, false),
        ])));
    screenshot::capture(&window, SIZE, 1.0);
    let theme = app.global::<Theme>();
    let all = boxes(app.window());
    let bars: Vec<_> = all
        .iter()
        .filter(|b| b.within("LaneBar") && (b.rect.3 - 10.0).abs() < 0.1)
        .collect();
    let with = |c: slint::Color| bars.iter().filter(|b| b.background == c).count();
    assert_eq!(
        with(theme.get_amber_pale()),
        1,
        "the near lane warns: {bars:#?}"
    );
    assert_eq!(with(theme.get_frost()), 1, "the far lane does not");
    let dim = bars
        .iter()
        .filter(|b| b.border_width == 1.0 && b.border_color == theme.get_empty_bar())
        .count();
    assert_eq!(dim, 2, "each lane's waited part is dim");
}

/// B10: Receive and Send are the diagonal pair.
#[test]
fn looks_wallet_receive_and_send_are_diagonal() {
    let (window, app) = wallet_screen();
    screenshot::capture(&window, SIZE, 1.0);
    let drawn: Vec<String> = paths(app.window())
        .into_iter()
        .map(|p| p.commands)
        .collect();
    for d in ["M18 6 6 18 M15 18H6V9", "M6 18 18 6 M9 6h9v9"] {
        assert!(drawn.iter().any(|c| c == d), "no {d:?} in {drawn:#?}");
    }
}

/// B8: the current step is a filled disc and a line joins the two steps.
#[test]
fn looks_step_bar_fills_the_current_disc_and_joins_the_steps() {
    let (window, app) = window();
    app.global::<ShellBridge>().set_route(Route::RoundRefresh);
    app.global::<ActionBridge>().set_has_view(true);
    screenshot::capture(&window, SIZE, 1.0);
    let frost = app.global::<Theme>().get_frost();
    let filled = own(&boxes(app.window()), "StepBadge")
        .filter(|b| b.background == frost)
        .count();
    assert_eq!(filled, 1, "the current step's disc is filled");
    let line = ElementHandle::find_by_element_id(&app, "ActionStepper::step-line")
        .next()
        .expect("the joining line");
    assert!(line.size().width >= 24.0 && line.size().height == 1.0);
}

/// B9: a calendar page on the confirm step has its two binder dots.
#[test]
fn looks_confirm_calendar_page_has_binder_dots() {
    let (window, app) = window();
    app.global::<ShellBridge>()
        .set_route(Route::RoundMoveForward);
    let a = app.global::<ActionBridge>();
    a.set_has_view(true);
    a.set_has_picture(true);
    a.set_pic_before(PicTile {
        big: "I".into(),
        ..Default::default()
    });
    a.set_pic_after(PicTile {
        big: "II".into(),
        ..Default::default()
    });
    screenshot::capture(&window, SIZE, 1.0);
    let all = boxes(app.window());
    let dots = all
        .iter()
        .filter(|b| b.within("PicTileView"))
        .filter(|b| (b.rect.2 - 6.0).abs() < 0.1 && (b.rect.3 - 6.0).abs() < 0.1)
        .count();
    assert!(dots >= 4, "two dots on each of the two pages, found {dots}");
}
