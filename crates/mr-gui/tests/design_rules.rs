//! mr-gui design rules, build 1 (rulings of Brian 2026-11-18, the architect's
//! recommendations for every open point): the static looks, rows R4, R7, R8,
//! R17 and R18. The motion and cursor rows (G3, G4, M12-M14) are in `motion.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use common::{boxes, shadows, text_items};
use mr_gui::ui::{
    AppWindow, CrRail, CreateBridge, MotionHarness, Route, ShellBridge, WizardBridge,
};
use slint::ComponentHandle;
use slint::{ModelRc, VecModel};
use std::time::Duration;

type Rgba = [u8; 4];

fn rgba(c: slint::Color) -> Rgba {
    [c.red(), c.green(), c.blue(), c.alpha()]
}

const fn hex(rgb: u32) -> Rgba {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}

fn near(a: Rgba, b: Rgba) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1)
}

fn harness() -> MotionHarness {
    i_slint_backend_testing::init_no_event_loop();
    let h = MotionHarness::new().unwrap();
    h.window().set_size(slint::LogicalSize::new(700.0, 1700.0));
    h.show().unwrap();
    h
}

fn app() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    app
}

#[test]
fn r4_done_step_disc_is_filled_surface_done_with_an_ice_border() {
    let h = harness();
    h.set_rail_state(2);
    let disc = boxes(h.window())
        .into_iter()
        .find(|b| {
            b.within("RailStep") && (b.rect.2 - 36.0).abs() < 0.6 && (b.rect.3 - 36.0).abs() < 0.6
        })
        .expect("the rail disc");
    assert!(
        near(rgba(disc.background), hex(0x16335A)),
        "{:?}",
        rgba(disc.background)
    );
    assert!(
        near(rgba(disc.border_color), hex(0x7CC4FF)),
        "{:?}",
        rgba(disc.border_color)
    );
    assert!((disc.border_width - 1.0).abs() < 0.01);
}

/// The glow of the card whose own box has type `ty`: blur and colour.
fn glow_of(h: &MotionHarness, ty: &str) -> Option<(f32, Rgba)> {
    let b = boxes(h.window())
        .into_iter()
        .find(|b| b.types.iter().any(|t| t == ty))
        .unwrap_or_else(|| panic!("no {ty} box"));
    shadows(h.window())
        .into_iter()
        .find(|s| {
            (s.rect.0 - b.rect.0).abs() < 0.6
                && (s.rect.1 - b.rect.1).abs() < 0.6
                && (s.rect.2 - b.rect.2).abs() < 0.6
        })
        .map(|s| (s.blur, rgba(s.color)))
}

#[test]
fn r7_every_selected_card_glows_24px_ice_at_25_percent() {
    let h = harness();
    h.set_glow_selected(true);
    h.set_card(mr_gui::ui::CrPreset {
        name: "owner-heir".into(),
        title: "Shape card".into(),
        blurb: "".into(),
        lines: slint::ModelRc::default(),
        heir_note: "".into(),
        spoken: "".into(),
        selected: true,
        disabled: "".into(),
        note: "".into(),
    });
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    for ty in ["ShapeCard", "PresetCard", "EpochColumn"] {
        let (blur, colour) = glow_of(&h, ty).unwrap_or_else(|| panic!("{ty}: no glow"));
        assert!((blur - 24.0).abs() < 0.01, "{ty}: blur {blur}");
        assert!(
            near(colour, [0x7C, 0xC4, 0xFF, 0x40]),
            "{ty}: colour {colour:?}"
        );
    }
    h.set_glow_selected(false);
    for ty in ["PresetCard", "EpochColumn"] {
        assert!(
            glow_of(&h, ty).is_none_or(|(blur, c)| blur == 0.0 || c[3] == 0),
            "{ty}: an unselected card glows"
        );
    }
}

#[test]
fn r8_funded_bar_runs_frost_to_ice_deep() {
    let h = harness();
    let bar = boxes(h.window())
        .into_iter()
        .find(|b| b.within("EpochColumn") && (b.rect.2 - 36.0).abs() < 0.6 && b.rect.3 > 20.0)
        .expect("the funded bar");
    assert!(
        near(rgba(bar.background), hex(0xCFE9FF)),
        "{:?}",
        rgba(bar.background)
    );
}

#[test]
fn r4_round_create_done_step_disc_is_filled_and_its_title_ice() {
    // Brian walk D8a/D8b (2026-11-18): on Create a done step's disc is filled
    // and its title is ice; the current and the open steps are not.
    let a = app();
    a.global::<ShellBridge>().set_route(Route::CreateSetup);
    let step = |n: i32, title: &str, status: i32, current: bool| CrRail {
        number: n,
        numeral: ["I", "II", "III"][n as usize - 1].into(),
        status,
        title: title.into(),
        open: true,
        current,
        reason: "".into(),
    };
    a.global::<CreateBridge>()
        .set_rail(ModelRc::new(VecModel::from(vec![
            step(1, "Done step", 1, false),
            step(2, "Current step", 0, true),
            step(3, "Open step", 0, false),
        ])));
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(400));
    let discs: Vec<_> = boxes(a.window())
        .into_iter()
        .filter(|b| {
            b.within("RailStep") && (b.rect.2 - 36.0).abs() < 0.6 && (b.rect.3 - 36.0).abs() < 0.6
        })
        .collect();
    assert_eq!(discs.len(), 3, "three discs {discs:?}");
    assert!(
        near(rgba(discs[0].background), hex(0x16335A)),
        "done {:?}",
        rgba(discs[0].background)
    );
    assert!(
        near(rgba(discs[0].border_color), hex(0x7CC4FF)),
        "done border"
    );
    assert!(
        near(rgba(discs[1].background), hex(0xCFE9FF)),
        "current {:?}",
        rgba(discs[1].background)
    );
    assert_eq!(rgba(discs[2].background)[3], 0, "open: no fill");
    let colour = |t: &str| {
        let it = text_items(a.window())
            .into_iter()
            .find(|x| x.text == t && x.within("RailStep"))
            .unwrap_or_else(|| panic!("no rail title {t:?}"));
        rgba(it.color)
    };
    assert!(
        near(colour("Done step"), hex(0x7CC4FF)),
        "done title {:?}",
        colour("Done step")
    );
    assert!(
        near(colour("Open step"), hex(0xE8F3FF)),
        "open title {:?}",
        colour("Open step")
    );
}

#[test]
fn r17_every_heading_is_tracked_004_em() {
    let a = app();
    a.global::<ShellBridge>().set_route(Route::CreateWizard);
    a.global::<WizardBridge>()
        .set_heading("Create a Refugium".into());
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(50));
    let heads: Vec<_> = text_items(a.window())
        .into_iter()
        .filter(|t| t.within("Heading"))
        .collect();
    assert!(!heads.is_empty(), "no Heading on the stand-in wizard");
    for t in heads {
        let (size, ls) = (t.size.unwrap(), t.letter_spacing.unwrap());
        assert!(
            (ls - 0.04 * size).abs() < 0.01,
            "{:?}: {ls} at {size}",
            t.text
        );
    }
}

#[test]
fn r18_kicker_is_12px_tracked_018_em_in_caption() {
    let a = app();
    a.global::<ShellBridge>().set_route(Route::Start);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(50));
    let k = text_items(a.window())
        .into_iter()
        .find(|t| t.text == "START" && t.within("Kicker"))
        .expect("the START kicker");
    assert_eq!(k.size, Some(12.0));
    assert!(
        (k.letter_spacing.unwrap() - 2.16).abs() < 0.01,
        "{:?}",
        k.letter_spacing
    );
    assert!(near(rgba(k.color), hex(0x8FA8C8)), "{:?}", rgba(k.color));
}

/// Every radial gradient the window draws: its stops as (colour, position).
fn radial_stops(win: &slint::Window) -> Vec<Vec<(Rgba, f32)>> {
    use i_slint_core::item_tree::ItemRc;
    use i_slint_core::items::Rectangle;
    use i_slint_core::window::WindowInner;
    let root = ItemRc::new_root(WindowInner::from_pub(win).component());
    let mut out = Vec::new();
    root.visit_descendants(&mut |item: &ItemRc| {
        if let Some(r) = item.downcast::<Rectangle>()
            && let slint::Brush::RadialGradient(g) = r.as_pin_ref().background()
        {
            let stops = g.stops().map(|s| (rgba(s.color), s.position)).collect();
            out.push(stops);
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

#[test]
fn r6_page_glow_is_glow_to_ground_by_60_percent() {
    let a = app();
    let grads = radial_stops(a.window());
    assert!(!grads.is_empty(), "no radial gradient drawn");
    for stops in grads {
        assert_eq!(
            stops,
            vec![(hex(0x0F2A4D), 0.0), (hex(0x050B17), 0.6)],
            "page glow stops"
        );
    }
}

#[test]
fn r11_modal_scrim_is_the_scrim_token_ground_at_88_percent() {
    use mr_gui::ui::Theme;
    let h = harness();
    let scrim = h.global::<Theme>().get_scrim();
    assert_eq!(rgba(scrim), [0x05, 0x0B, 0x17, 0xE0], "Theme.scrim");
    common::tab(h.window());
    common::enter(h.window());
    h.set_modal_open(true);
    let shown = boxes(h.window())
        .into_iter()
        .find(|b| b.types.iter().any(|t| t == "Modal"))
        .expect("the Modal's scrim");
    assert_eq!(rgba(shown.background), rgba(scrim), "modal scrim");
}
