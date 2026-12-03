//! Lane U's Done-when: an automated contrast check (text 4.5:1, controls and
//! graphics 3:1; UI §5.1, §5.5; WCAG 2.2 AA) over every foreground and
//! background token pair the shell uses. The colours are read from the compiled
//! `Theme` global, so the check follows the tokens the screens really use.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mr_gui::ui::{AppWindow, Theme};
use slint::{Color, ComponentHandle};

/// WCAG 2.2 relative luminance.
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

fn hex(c: Color) -> String {
    format!("#{:02X}{:02X}{:02X}", c.red(), c.green(), c.blue())
}

#[test]
fn spec_figures_reproduce() {
    // UI §5.1 quotes these; the formula must give them back.
    let c = |s: u32| Color::from_rgb_u8((s >> 16) as u8, (s >> 8) as u8, s as u8);
    let close = |got: f64, want: f64| (got - want).abs() < 0.06;
    assert!(close(ratio(c(0xE8F3FF), c(0x050B17)), 17.5));
    assert!(close(ratio(c(0xB7CBE4), c(0x0B1628)), 10.9));
    assert!(close(ratio(c(0x8FA8C8), c(0x0B1628)), 7.4));
    assert!(close(ratio(c(0x5F80AE), c(0x0B1628)), 4.47));
    assert!(close(ratio(c(0x5F80AE), c(0x12284A)), 3.6));
    assert!(close(ratio(c(0x9FF0CF), c(0x0E3A31)), 9.5));
}

#[test]
fn every_token_pair_meets_its_minimum() {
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
    for design in ["Map", "Register", "Guided", "Cards"] {
        t.set_dashboard_view(design.into());
        check_design(&t);
    }
}

fn check_design(t: &Theme<'_>) {
    // Grounds text and controls sit on.
    let grounds = [
        ("ground", t.get_ground()),
        ("glow", t.get_glow()),
        ("panel", t.get_panel()),
        ("panel-raised", t.get_panel_raised()),
        ("notice", t.get_notice()),
        ("panel-deep", t.get_panel_deep()),
        ("card", t.get_card()),
        ("nav-active", t.get_nav_active()),
        ("nav-hover", t.get_nav_hover()),
        ("button-hover", t.get_button_hover()),
    ];
    let mut failures = Vec::new();
    let mut check = |what: &str, fg: (&str, Color), bg: (&str, Color), min: f64| {
        let r = ratio(fg.1, bg.1);
        if r < min {
            failures.push(format!(
                "{what}: {} {} on {} {} is {r:.2}:1, needs {min}:1",
                fg.0,
                hex(fg.1),
                bg.0,
                hex(bg.1)
            ));
        }
    };
    // Text, 4.5:1, on every ground.
    for bg in grounds {
        check("text", ("text", t.get_text()), bg, 4.5);
        check("text", ("text-muted", t.get_text_muted()), bg, 4.5);
        check("text", ("ice", t.get_ice()), bg, 4.5);
        check("text", ("ice-light", t.get_ice_light()), bg, 4.5);
        check("text", ("amber", t.get_amber()), bg, 4.5);
    }
    // `caption` only for captions of 12 px or more on `panel` (UI §5.1).
    check(
        "text",
        ("caption", t.get_caption()),
        ("panel", t.get_panel()),
        4.5,
    );
    // Text on filled controls and the band.
    check(
        "text",
        ("on-frost", t.get_on_frost()),
        ("frost", t.get_frost()),
        4.5,
    );
    check(
        "text",
        ("on-frost", t.get_on_frost()),
        ("frost-hover", t.get_frost_hover()),
        4.5,
    );
    check(
        "text",
        ("on-amber", t.get_on_amber()),
        ("amber", t.get_amber()),
        4.5,
    );
    check(
        "text",
        ("network-text", t.get_network_text()),
        ("network-ground", t.get_network_ground()),
        4.5,
    );
    // Controls and graphics, 3:1: borders, fills, the focus ring, icons, dots.
    for bg in grounds {
        check("control", ("control-edge", t.get_control_edge()), bg, 3.0);
        check("control", ("frost", t.get_frost()), bg, 3.0);
        check("control", ("amber", t.get_amber()), bg, 3.0);
        check("focus ring", ("ice", t.get_ice()), bg, 3.0);
        check("icon", ("text-muted", t.get_text_muted()), bg, 3.0);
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
    // The focus ring on a frost button: a ground ring inside the ice ring.
    check(
        "focus ring",
        ("ground", t.get_ground()),
        ("frost", t.get_frost()),
        3.0,
    );
    assert!(
        failures.is_empty(),
        "contrast failures:\n{}",
        failures.join("\n")
    );
}
