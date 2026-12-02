//! Lane U's Done-when for the create wizard: every foreground and background
//! token pair its screens add to the shell's (text 4.5:1, controls and icons
//! 3:1; UI §5.1, §5.5), read from the compiled `Theme` global.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mr_gui::ui::{AppWindow, Theme};
use slint::{Color, ComponentHandle};

fn luminance(c: Color) -> f64 {
    let lin = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.red()) + 0.7152 * lin(c.green()) + 0.0722 * lin(c.blue())
}

fn ratio(a: Color, b: Color) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[test]
fn wizard_token_pairs_meet_their_minimum() {
    check_palette(false);
}

#[test]
fn paper_palette_contrast() {
    check_palette(true);
}

fn check_palette(paper: bool) {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    let t = app.global::<Theme>();
    t.set_paper(paper);
    let mut failures = Vec::new();
    let mut check = |what: &str, fg: (&str, Color), bg: (&str, Color), min: f64| {
        let r = ratio(fg.1, bg.1);
        if r < min {
            failures.push(format!(
                "{what}: {} on {} is {r:.2}:1, needs {min}:1",
                fg.0, bg.0
            ));
        }
    };
    // Grounds of the wizard: the screen, cards, the selected preset and the
    // current rail step, notes, the hovered button.
    let grounds = [
        ("ground", t.get_ground()),
        ("glow", t.get_glow()),
        ("panel", t.get_panel()),
        ("panel-raised", t.get_panel_raised()),
        ("panel-deep", t.get_panel_deep()),
        ("nav-active", t.get_nav_active()),
        ("nav-hover", t.get_nav_hover()),
        ("button-hover", t.get_button_hover()),
    ];
    for bg in grounds {
        for fg in [
            ("text", t.get_text()),
            ("text-muted", t.get_text_muted()),
            ("ice-light", t.get_ice_light()),
            ("heir", t.get_heir()),
            ("amber", t.get_amber()),
        ] {
            check("text", fg, bg, 4.5);
        }
        for fg in [
            ("control-edge", t.get_control_edge()),
            ("ice", t.get_ice()),
            ("heir", t.get_heir()),
            ("amber", t.get_amber()),
        ] {
            check("control/icon", fg, bg, 3.0);
        }
    }
    // Amber cards: refusals, confirmations, the next-start guidance.
    let amber_ground = ("amber-ground", t.get_amber_ground());
    check("text", ("amber", t.get_amber()), amber_ground, 4.5);
    check(
        "text",
        ("amber-pale", t.get_amber_pale()),
        amber_ground,
        4.5,
    );
    check("text", ("text", t.get_text()), amber_ground, 4.5);
    check(
        "text",
        ("text-muted", t.get_text_muted()),
        amber_ground,
        4.5,
    );
    check(
        "control",
        ("control-edge", t.get_control_edge()),
        amber_ground,
        3.0,
    );
    check("focus ring", ("ice", t.get_ice()), amber_ground, 3.0);
    check("icon", ("ice", t.get_ice()), amber_ground, 3.0);
    // Filled controls: the selected mode tab and rail disc, the primary and
    // amber buttons, and their focus rings.
    check(
        "text",
        ("on-frost", t.get_on_frost()),
        ("frost", t.get_frost()),
        4.5,
    );
    check(
        "text",
        ("on-amber", t.get_on_amber()),
        ("amber", t.get_amber()),
        4.5,
    );
    check(
        "focus ring",
        ("ground", t.get_ground()),
        ("frost", t.get_frost()),
        3.0,
    );
    // Button shades, set C (walk M1a): the button's own text on each end.
    for (fg, bg) in [
        (
            ("text", t.get_text()),
            ("button-hover", t.get_button_hover()),
        ),
        (
            ("text", t.get_text()),
            ("button-pressed", t.get_button_pressed()),
        ),
        (
            ("on-frost", t.get_on_frost()),
            ("frost-hover", t.get_frost_hover()),
        ),
        (
            ("on-frost", t.get_on_frost()),
            ("frost-pressed", t.get_frost_pressed()),
        ),
        (
            ("on-amber", t.get_on_amber()),
            ("amber-hover", t.get_amber_hover()),
        ),
        (
            ("on-amber", t.get_on_amber()),
            ("amber-pressed", t.get_amber_pressed()),
        ),
    ] {
        check("text", fg, bg, 4.5);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
