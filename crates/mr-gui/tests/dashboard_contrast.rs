//! Lane U's Done-when for the dashboard (plan U2): the contrast of every
//! foreground and background token pair the dashboard uses beyond the shell's
//! (text 4.5:1, controls and graphics 3:1; UI §5.1, §5.5). Read from the
//! compiled `Theme` global, so it follows the tokens the screen really uses.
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
fn dashboard_token_pairs_meet_their_minimums() {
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
    // Grounds of the dashboard's panels: cards, the selected column, the
    // detail box, the selected setup tab, the amber banner.
    let grounds = [
        ("panel", t.get_panel()),
        ("panel-raised", t.get_panel_raised()),
        ("panel-deep", t.get_panel_deep()),
        ("card", t.get_card()),
        ("nav-active", t.get_nav_active()),
        ("nav-hover", t.get_nav_hover()),
        ("ground", t.get_ground()),
        ("glow", t.get_glow()),
    ];
    for bg in grounds {
        // Text: numerals, amounts, dates, heights, paths, statuses.
        check("text", ("text", t.get_text()), bg, 4.5);
        check("text", ("text-muted", t.get_text_muted()), bg, 4.5);
        check("text", ("ice-light", t.get_ice_light()), bg, 4.5);
        check("text", ("amber", t.get_amber()), bg, 4.5);
        // Graphics: column borders when selected, tab outlines, the Empty tag's
        // outline, icons, dots.
        check("control", ("ice", t.get_ice()), bg, 3.0);
        check("control", ("control-edge", t.get_control_edge()), bg, 3.0);
        check("icon", ("amber", t.get_amber()), bg, 3.0);
    }
    // The amber banner and next-start notice.
    let amber_ground = ("amber-ground", t.get_amber_ground());
    check(
        "text",
        ("amber-pale", t.get_amber_pale()),
        amber_ground,
        4.5,
    );
    check(
        "text",
        ("amber-soft", t.get_amber_soft()),
        amber_ground,
        4.5,
    );
    check("icon", ("amber", t.get_amber()), amber_ground, 3.0);
    // The banner's button and the focus ring around it.
    check(
        "text",
        ("on-amber", t.get_on_amber()),
        ("amber", t.get_amber()),
        4.5,
    );
    check("focus ring", ("ice", t.get_ice()), amber_ground, 3.0);
    check(
        "focus ring",
        ("ground", t.get_ground()),
        ("amber", t.get_amber()),
        3.0,
    );
    // Tags: Funded is on-frost on ice-light; amber tags on-amber on amber.
    check(
        "text",
        ("on-frost", t.get_on_frost()),
        ("ice-light", t.get_ice_light()),
        4.5,
    );
    check(
        "text",
        ("on-amber", t.get_on_amber()),
        ("amber", t.get_amber()),
        4.5,
    );
    // Bars are graphics against the column: the empty bar is decorative (it
    // stands for "nothing"), the filled ones need 3:1 at their darkest stop.
    for bg in [
        ("card", t.get_card()),
        ("panel-raised", t.get_panel_raised()),
    ] {
        check("bar", ("ice-deep", t.get_ice_deep()), bg, 3.0);
        check("bar", ("amber", t.get_amber()), bg, 3.0);
    }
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
    assert!(
        failures.is_empty(),
        "contrast failures:\n{}",
        failures.join("\n")
    );
}
