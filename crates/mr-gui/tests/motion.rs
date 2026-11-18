//! mr-gui motion, first batch (design rules section E and F, moments M1-M5,
//! M6, M10 and M16). Every row reads the value
//! a holder sees, at the window's mock time: mid-flight it lies strictly
//! between the two ends, at the duration it is the target. The controls are
//! the real components, on the test-only `MotionHarness` window (the app's
//! own windows where a row needs a screen).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::time::Duration;

use common::{BoxItem, boxes, opacities, shadows};
use i_slint_backend_testing::{ElementHandle, mock_elapsed_time};
use mr_gui::ui::{
    AppWindow, CrPreset, MotionHarness, NodeBridge, RoundBridge, RoundPartsWindow, Route,
    SaveLoadBridge, ShellBridge,
};
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

type Rgba = [u8; 4];

fn rgba(c: slint::Color) -> Rgba {
    [c.red(), c.green(), c.blue(), c.alpha()]
}

const fn hex(rgb: u32) -> Rgba {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}

/// `button-hover`, `button-pressed`, `nav-hover`, `frost`, `frost-hover`,
/// `frost-pressed`, `amber`, `amber-hover`, `amber-pressed`, `panel`,
/// `panel-raised`, `ice` (walk M1a ruling, set C).
const BUTTON_HOVER: Rgba = hex(0x1C3459);
const BUTTON_PRESSED: Rgba = hex(0x2C5288);
const NAV_HOVER: Rgba = hex(0x0B1A31);
const FROST: Rgba = hex(0xCFE9FF);
const FROST_HOVER: Rgba = hex(0xFFFFFF);
const FROST_PRESSED: Rgba = hex(0x6FB0E8);
const AMBER: Rgba = hex(0xF2B35B);
const AMBER_HOVER: Rgba = hex(0xFAD08E);
const AMBER_PRESSED: Rgba = hex(0xD17F1A);
const PANEL: Rgba = hex(0x0B1628);
const PANEL_RAISED: Rgba = hex(0x12284A);
const ICE: Rgba = hex(0x7CC4FF);

/// A colour that is the "nothing" end of a transition: alpha 0.
const CLEAR: Rgba = [0, 0, 0, 0];

fn ms(n: u64) {
    mock_elapsed_time(Duration::from_millis(n));
}

fn near(a: Rgba, b: Rgba) -> bool {
    if a[3] == 0 && b[3] == 0 {
        return true;
    }
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1)
}

/// `c` is neither end and lies between them (an end of alpha 0 lends its
/// colour channels from the other end).
fn between(c: Rgba, a: Rgba, b: Rgba) -> bool {
    let a_ = if a[3] == 0 { [b[0], b[1], b[2], 0] } else { a };
    let b_ = if b[3] == 0 { [a[0], a[1], a[2], 0] } else { b };
    !near(c, a)
        && !near(c, b)
        && (0..4).all(|i| {
            let (lo, hi) = (a_[i].min(b_[i]), a_[i].max(b_[i]));
            u16::from(c[i]) + 1 >= u16::from(lo) && u16::from(c[i]) <= u16::from(hi) + 1
        })
}

fn harness() -> MotionHarness {
    i_slint_backend_testing::init_no_event_loop();
    let h = MotionHarness::new().unwrap();
    h.window().set_size(slint::LogicalSize::new(700.0, 1500.0));
    h.show().unwrap();
    h
}

fn el(h: &impl ComponentHandle, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(h, label)
        .next()
        .unwrap_or_else(|| panic!("no element labelled {label:?}"))
}

fn centre(e: &ElementHandle) -> slint::LogicalPosition {
    let p = e.absolute_position();
    let s = e.size();
    slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0)
}

fn pointer(h: &impl ComponentHandle, e: WindowEvent) {
    h.window().dispatch_event(e);
}

fn away(h: &impl ComponentHandle) {
    pointer(
        h,
        WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(690.0, 1495.0),
        },
    );
}

fn down(h: &impl ComponentHandle, at: slint::LogicalPosition) {
    pointer(h, WindowEvent::PointerMoved { position: at });
    pointer(
        h,
        WindowEvent::PointerPressed {
            position: at,
            button: PointerEventButton::Left,
        },
    );
}

fn up(h: &impl ComponentHandle, at: slint::LogicalPosition) {
    pointer(
        h,
        WindowEvent::PointerReleased {
            position: at,
            button: PointerEventButton::Left,
        },
    );
}

/// A pointer press on the control labelled `label`, released away from it (so
/// nothing is clicked): the last input was a pointer's (M16).
fn pointer_origin(h: &impl ComponentHandle, label: &str) {
    let at = centre(&el(h, label));
    down(h, at);
    let off = slint::LogicalPosition::new(2.0, 2.0);
    pointer(h, WindowEvent::PointerMoved { position: off });
    up(h, off);
}

/// Two Tab presses: the second reaches a focused control, so the last input
/// was a keyboard's.
fn key_origin(h: &impl ComponentHandle) {
    common::tab(h.window());
    common::tab(h.window());
}

/// The ground of the element labelled `label`: the first drawn box of its
/// own rectangle, in tree order (the control's own root).
fn ground(h: &impl ComponentHandle, label: &str) -> Rgba {
    let e = el(h, label);
    let p = e.absolute_position();
    let s = e.size();
    let hit = |b: &BoxItem| {
        (b.rect.0 - p.x).abs() < 0.6
            && (b.rect.1 - p.y).abs() < 0.6
            && (b.rect.2 - s.width).abs() < 0.6
            && (b.rect.3 - s.height).abs() < 0.6
    };
    let b = boxes(h.window())
        .into_iter()
        .find(hit)
        .unwrap_or_else(|| panic!("no box for {label:?}"));
    rgba(b.background)
}

// (label, rest, hover): the sites of M2 whose ground changes on hover.
const HOVER_SITES: &[(&str, Rgba, Rgba)] = &[
    ("Ice plain", CLEAR, BUTTON_HOVER),
    ("Ice frost", FROST, FROST_HOVER),
    ("Wiz plain", CLEAR, BUTTON_HOVER),
    ("Wiz frost", FROST, FROST_HOVER),
    ("Dash plain", CLEAR, BUTTON_HOVER),
    ("Dash frost", FROST, FROST_HOVER),
    ("Ice amber", AMBER, AMBER_HOVER),
    ("Wiz amber", AMBER, AMBER_HOVER),
    ("Dash amber", AMBER, AMBER_HOVER),
    ("Quiet", CLEAR, BUTTON_HOVER),
    ("Nav", CLEAR, NAV_HOVER),
    ("Mode", CLEAR, BUTTON_HOVER),
    ("Pill", PANEL, BUTTON_HOVER),
    ("Setup", CLEAR, NAV_HOVER),
    ("Step 1, Rail, reached", CLEAR, NAV_HOVER),
];

#[test]
fn m2_hover_blends_ground_in_120ms() {
    let h = harness();
    for &(label, rest, hover) in HOVER_SITES {
        let e = el(&h, label);
        assert!(
            near(ground(&h, label), rest),
            "{label}: rest {:?}",
            ground(&h, label)
        );
        pointer(
            &h,
            WindowEvent::PointerMoved {
                position: centre(&e),
            },
        );
        let _ = ground(&h, label); // the first read starts the clock, as a frame would
        ms(30);
        let mid = ground(&h, label);
        assert!(between(mid, rest, hover), "{label}: at 30 ms {mid:?}");
        ms(100);
        assert!(
            near(ground(&h, label), hover),
            "{label}: at 130 ms {:?}",
            ground(&h, label)
        );
        away(&h);
        let _ = ground(&h, label);
        ms(30);
        let mid = ground(&h, label);
        assert!(
            between(mid, rest, hover),
            "{label}: leaving, at 30 ms {mid:?}"
        );
        ms(100);
        assert!(
            near(ground(&h, label), rest),
            "{label}: left, at 130 ms {:?}",
            ground(&h, label)
        );
    }
}

// (label, ground while hovered, pressed shade): M1.
const PRESS_SITES: &[(&str, Rgba, Rgba)] = &[
    ("Ice plain", BUTTON_HOVER, BUTTON_PRESSED),
    ("Ice frost", FROST_HOVER, FROST_PRESSED),
    ("Ice amber", AMBER_HOVER, AMBER_PRESSED),
    ("Wiz plain", BUTTON_HOVER, BUTTON_PRESSED),
    ("Wiz frost", FROST_HOVER, FROST_PRESSED),
    ("Wiz amber", AMBER_HOVER, AMBER_PRESSED),
    ("Dash plain", BUTTON_HOVER, BUTTON_PRESSED),
    ("Dash frost", FROST_HOVER, FROST_PRESSED),
    ("Dash amber", AMBER_HOVER, AMBER_PRESSED),
    ("Quiet", BUTTON_HOVER, BUTTON_PRESSED),
];

#[test]
fn m1_press_goes_to_the_pressed_shade_in_90ms_and_back_in_150ms() {
    let h = harness();
    for &(label, held, shade) in PRESS_SITES {
        let e = el(&h, label);
        let at = centre(&e);
        pointer(&h, WindowEvent::PointerMoved { position: at });
        let _ = ground(&h, label);
        ms(200);
        assert!(
            near(ground(&h, label), held),
            "{label}: hovered {:?}",
            ground(&h, label)
        );
        down(&h, at);
        let _ = ground(&h, label);
        // Strong ease-out is nearly done at half its time: sample early.
        ms(10);
        let mid = ground(&h, label);
        assert!(
            between(mid, held, shade),
            "{label}: pressing, at 10 ms {mid:?}"
        );
        ms(85);
        assert!(
            near(ground(&h, label), shade),
            "{label}: pressed, at 95 ms {:?}",
            ground(&h, label)
        );
        up(&h, at);
        let _ = ground(&h, label);
        ms(15);
        let mid = ground(&h, label);
        assert!(
            between(mid, shade, held),
            "{label}: releasing, at 15 ms {mid:?}"
        );
        ms(140);
        assert!(
            near(ground(&h, label), held),
            "{label}: released, at 155 ms {:?}",
            ground(&h, label)
        );
        away(&h);
        ms(200);
    }
}

/// Guard (passes on the base too): a disabled button takes no press, so it
/// shows no pressed shade.
#[test]
fn m1_disabled_button_shows_no_pressed_shade() {
    let h = harness();
    let e = el(&h, "Ice off");
    let at = centre(&e);
    let rest = ground(&h, "Ice off");
    down(&h, at);
    ms(200);
    assert!(
        near(ground(&h, "Ice off"), rest),
        "{:?}",
        ground(&h, "Ice off")
    );
    up(&h, at);
}

fn card(selected: bool) -> CrPreset {
    CrPreset {
        name: "owner-heir".into(),
        title: "Shape card".into(),
        blurb: "".into(),
        lines: slint::ModelRc::default(),
        heir_note: "".into(),
        spoken: "".into(),
        selected,
    }
}

#[test]
fn m10_shape_card_pick_blends_ground_border_and_glow_in_180ms() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    h.set_card(card(false));
    ms(500);
    let shape = |h: &MotionHarness| {
        let b = boxes(h.window())
            .into_iter()
            .find(|b| b.types.iter().any(|t| t == "ShapeCard"))
            .expect("the ShapeCard's box");
        let blur = shadows(h.window())
            .into_iter()
            .find(|s| {
                (s.rect.0 - b.rect.0).abs() < 0.6
                    && (s.rect.1 - b.rect.1).abs() < 0.6
                    && (s.rect.2 - b.rect.2).abs() < 0.6
            })
            .map(|s| (s.blur, rgba(s.color)));
        (rgba(b.background), rgba(b.border_color), blur)
    };
    let (g0, b0, s0) = shape(&h);
    assert!(near(g0, PANEL), "{g0:?}");
    h.set_card(card(true));
    let _ = shape(&h);
    ms(60);
    let (g, b, s) = shape(&h);
    assert!(between(g, PANEL, PANEL_RAISED), "ground at 60 ms {g:?}");
    assert!(!near(b, b0) && !near(b, ICE), "border at 60 ms {b:?}");
    let blur = s.expect("the card's glow at 60 ms").0;
    assert!(
        blur > 0.0 && blur < 28.0,
        "glow blur at 60 ms {blur} (was {s0:?})"
    );
    ms(130);
    let (g, b, s) = shape(&h);
    assert!(near(g, PANEL_RAISED), "ground at 190 ms {g:?}");
    assert!(near(b, ICE), "border at 190 ms {b:?}");
    assert_eq!(s.map(|s| s.0), Some(28.0));
}

/// The opacity of the one `Opacity` item whose box is `w` by `h` (a dot is
/// 8 by 8), or 1 when the element has none (a constant 1).
fn dot_opacity(win: &slint::Window, w: f32, h: f32) -> f32 {
    let all: Vec<_> = opacities(win)
        .into_iter()
        .filter(|o| (o.rect.2 - w).abs() < 0.6 && (o.rect.3 - h).abs() < 0.6)
        .collect();
    assert!(all.len() <= 1, "{all:?}");
    all.first().map_or(1.0, |o| o.opacity)
}

/// The pulse of M3 and M5: 1 to 0.45 and back, 900 ms each way, only while
/// the work runs; at rest nothing loops.
fn assert_pulse(win: &slint::Window, start: impl Fn(), stop: impl Fn(), what: &str) {
    assert!(
        (dot_opacity(win, 8.0, 8.0) - 1.0).abs() < 0.01,
        "{what}: idle"
    );
    start();
    let _ = dot_opacity(win, 8.0, 8.0);
    ms(450);
    let o = dot_opacity(win, 8.0, 8.0);
    assert!(o > 0.47 && o < 0.98, "{what}: at 450 ms {o}");
    ms(450);
    let o = dot_opacity(win, 8.0, 8.0);
    assert!((o - 0.45).abs() < 0.02, "{what}: at 900 ms {o}");
    ms(900);
    let o = dot_opacity(win, 8.0, 8.0);
    assert!((o - 1.0).abs() < 0.02, "{what}: back at 1800 ms {o}");
    ms(450);
    let o = dot_opacity(win, 8.0, 8.0);
    assert!(o > 0.47 && o < 0.98, "{what}: looping, at 2250 ms {o}");
    stop();
    ms(2000);
    let (a, b) = (dot_opacity(win, 8.0, 8.0), {
        ms(500);
        dot_opacity(win, 8.0, 8.0)
    });
    assert!(
        (a - 1.0).abs() < 0.01 && (b - 1.0).abs() < 0.01,
        "{what}: at rest {a} {b}"
    );
}

#[test]
fn m3_status_dot_pulses_while_a_node_job_runs() {
    i_slint_backend_testing::init_no_event_loop();
    let app = mr_gui::ui::AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    let n = app.global::<NodeBridge>();
    assert_pulse(
        app.window(),
        || n.set_job_running(true),
        || n.set_job_running(false),
        "status dot",
    );
}

#[test]
fn m5_mr_working_dot_pulses_beside_the_unmoving_text() {
    i_slint_backend_testing::init_no_event_loop();
    let w = RoundPartsWindow::new().unwrap();
    w.window().set_size(slint::LogicalSize::new(900.0, 700.0));
    w.show().unwrap();
    let r = w.global::<RoundBridge>();
    r.set_working_text("mr is working".into());
    let texts_before = common::texts(w.window());
    r.set_mr_running(1);
    let _ = dot_opacity(w.window(), 8.0, 8.0);
    // The picture is new; the words are the same (no new words).
    let words: Vec<_> = common::texts(w.window())
        .into_iter()
        .map(|t| t.0)
        .filter(|t| t.contains("working"))
        .collect();
    assert_eq!(words, vec!["mr is working".to_string()], "{texts_before:?}");
    assert!(
        opacities(w.window())
            .iter()
            .filter(|o| o.within("MrWorking"))
            .all(|o| o.rect.2 < 8.6),
        "the text must not fade"
    );
    r.set_mr_running(0);
    assert_pulse(
        w.window(),
        || r.set_mr_running(1),
        || r.set_mr_running(0),
        "mr working dot",
    );
}

type Rect = (f32, f32, f32, f32);

fn rects(win: &slint::Window) -> Vec<Rect> {
    opacities(win).into_iter().map(|o| o.rect).collect()
}

/// The opacity of the one `Opacity` item that was not there in `before`
/// (the element that just arrived), or 1 when none is (a constant 1).
fn fade(win: &slint::Window, before: &[Rect]) -> (Rect, f32) {
    let all: Vec<_> = opacities(win)
        .into_iter()
        .filter(|o| !before.contains(&o.rect) && o.opacity < 0.5)
        .collect();
    assert!(all.len() <= 1, "{all:?}");
    all.first()
        .map_or(((0.0, 0.0, 0.0, 0.0), 1.0), |o| (o.rect, o.opacity))
}

fn opacity_at(win: &slint::Window, rect: Rect) -> f32 {
    opacities(win)
        .into_iter()
        .find(|o| o.rect == rect)
        .map_or(1.0, |o| o.opacity)
}

/// M4: a line that appears starts clear, is between at half the 220 ms and
/// is whole after it; nothing about its text changes.
fn assert_arrives(win: &slint::Window, before: &[Rect], what: &str) {
    let (rect, o) = fade(win, before);
    assert!(o < 0.1, "{what}: at 0 ms {o}");
    ms(110);
    let o = opacity_at(win, rect);
    assert!(o > 0.1 && o < 0.99, "{what}: at 110 ms {o}");
    ms(120);
    let o = opacity_at(win, rect);
    assert!((o - 1.0).abs() < 0.01, "{what}: at 230 ms {o}");
}

#[test]
fn m4_action_notice_arrives_in_220ms() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    let before = rects(h.window());
    h.set_notice("Check this first".into());
    assert_arrives(h.window(), &before, "ActionNotice");
}

#[test]
fn m4_job_line_arrives_in_220ms() {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    let n = app.global::<NodeBridge>();
    n.set_show_retry(true);
    n.set_state_text("The node is not reachable.".into());
    n.set_job_line("Connecting to your node".into());
    pointer_origin(&app, "Create a Refugium");
    let before = rects(app.window());
    n.set_job_running(true);
    assert_arrives(app.window(), &before, "job line");
}

#[test]
fn m4_start_refusal_arrives_in_220ms() {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    // The start screen's own entrance (M6) is over before the refusal arrives.
    let _ = rects(app.window());
    ms(900);
    pointer_origin(&app, "Create a Refugium");
    let before = rects(app.window());
    app.global::<SaveLoadBridge>()
        .set_open_refusal("Nothing to open here.".into());
    assert_arrives(app.window(), &before, "start refusal");
}

/// The scrim's alpha and the dialog box's opacity (the one `Opacity` item
/// within a `Modal` that is wider than a dot).
fn modal_state(win: &slint::Window) -> (u8, f32) {
    let scrim = boxes(win)
        .into_iter()
        .find(|b| b.types.iter().any(|t| t == "Modal"))
        .expect("the Modal's scrim");
    let boxes_op: Vec<_> = opacities(win)
        .into_iter()
        .filter(|o| o.within("Modal") && o.rect.2 > 100.0)
        .collect();
    assert!(boxes_op.len() <= 1, "{boxes_op:?}");
    (
        scrim.background.alpha(),
        boxes_op.first().map_or(1.0, |o| o.opacity),
    )
}

#[test]
fn m4b_modal_enter_by_a_pointer_press_is_mid_fade_at_220ms_and_whole_by_440ms() {
    let h = harness();
    let e = el(&h, "Ice plain");
    let at = centre(&e);
    down(&h, at);
    up(&h, at);
    away(&h);
    ms(300);
    h.set_modal_open(true);
    let (a, o) = modal_state(h.window());
    assert!(a < 20 && o < 0.1, "at 0 ms: scrim alpha {a}, box {o}");
    ms(110);
    let (a, o) = modal_state(h.window());
    assert!(
        a > 20 && a < 224 && o > 0.1 && o < 0.99,
        "at 110 ms: scrim alpha {a}, box {o}"
    );
    ms(110);
    let (a, o) = modal_state(h.window());
    assert!(
        a > 20 && a < 224 && o > 0.1 && o < 0.99,
        "at 220 ms: scrim alpha {a}, box {o}"
    );
    ms(230);
    let (a, o) = modal_state(h.window());
    assert!(
        a == 224 && (o - 1.0).abs() < 0.01,
        "at 450 ms: scrim alpha {a}, box {o}"
    );
}

#[test]
fn m16_dialog_opened_by_the_keyboard_shows_at_once() {
    let h = harness();
    common::tab(h.window());
    common::enter(h.window());
    h.set_modal_open(true);
    let (a, o) = modal_state(h.window());
    assert!(
        a == 224 && (o - 1.0).abs() < 0.01,
        "at 0 ms: scrim alpha {a}, box {o}"
    );
}

#[test]
fn m16_dialog_opened_after_a_key_in_a_text_field_shows_at_once() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    // A click in the field is no button's; a typed letter is a key press
    // away from every button's own key handler.
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
    h.set_modal_open(true);
    let (a, o) = modal_state(h.window());
    assert!(
        a == 224 && (o - 1.0).abs() < 0.01,
        "at 0 ms: scrim alpha {a}, box {o}"
    );
}

#[test]
fn m4_action_notice_after_a_key_arrives_at_once() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
    let before = rects(h.window());
    h.set_notice("Check this first".into());
    let (_, o) = fade(h.window(), &before);
    assert!((o - 1.0).abs() < 0.01, "opacity at 0 ms {o}");
}

#[test]
fn m4_job_line_after_a_key_arrives_at_once() {
    let app = start_app();
    ms(900);
    let n = app.global::<NodeBridge>();
    n.set_show_retry(true);
    n.set_state_text("The node is not reachable.".into());
    n.set_job_line("Connecting to your node".into());
    pointer_origin(&app, "Create a Refugium");
    key_origin(&app);
    let before = rects(app.window());
    n.set_job_running(true);
    let (_, o) = fade(app.window(), &before);
    assert!((o - 1.0).abs() < 0.01, "opacity at 0 ms {o}");
}

#[test]
fn m4_start_refusal_after_a_key_arrives_at_once() {
    let app = start_app();
    ms(900);
    pointer_origin(&app, "Create a Refugium");
    key_origin(&app);
    let before = rects(app.window());
    app.global::<SaveLoadBridge>()
        .set_open_refusal("Nothing to open here.".into());
    let (_, o) = fade(app.window(), &before);
    assert!((o - 1.0).abs() < 0.01, "opacity at 0 ms {o}");
}

#[test]
fn m10_shape_card_pick_after_a_key_is_at_once() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    h.set_card(card(false));
    ms(500);
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
    // Read the start ground first: Slint animates from the value last read.
    let _ = boxes(h.window());
    h.set_card(card(true));
    let b = boxes(h.window())
        .into_iter()
        .find(|b| b.types.iter().any(|t| t == "ShapeCard"))
        .expect("the ShapeCard's box");
    assert!(
        near(rgba(b.background), PANEL_RAISED),
        "ground at 0 ms {:?}",
        rgba(b.background)
    );
    assert!(
        near(rgba(b.border_color), ICE),
        "border at 0 ms {:?}",
        rgba(b.border_color)
    );
}

/// The five start-screen entrance steps' opacities, in tree order: the
/// `Opacity` items of the start screen that are not inside a step (a step's
/// buttons carry their own, constant, one).
fn start_steps(win: &slint::Window) -> Vec<f32> {
    opacities(win)
        .into_iter()
        .filter(|o| o.within("StartScreen") && !o.within("EntranceStep"))
        .map(|o| o.opacity)
        .collect()
}

fn start_app() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    app.show().unwrap();
    app
}

/// M6: once after launch, Brand with "START" (step 1) then the four buttons
/// (steps 2-5), 100 ms apart, 500 ms each, 900 ms in all; opacity only.
fn assert_start_entrance(app: &AppWindow) {
    let at0 = start_steps(app.window());
    assert_eq!(at0.len(), 5, "five entrance steps: {at0:?}");
    assert!(at0.iter().all(|o| *o < 0.1), "at 0 ms {at0:?}");
    // Each step, 50 ms after its own stagger offset (100 ms x its index).
    for k in 0..5 {
        ms(if k == 0 { 50 } else { 100 });
        let now = start_steps(app.window());
        assert!(
            now[k] > 0.0 && now[k] < 1.0,
            "step {} at {} ms: {now:?}",
            k + 1,
            100 * k + 50
        );
        assert!(
            now[..k].iter().all(|o| *o > 0.0),
            "earlier steps have begun: {now:?}"
        );
    }
    // Now at 450 ms; the last step began at 400 ms and is not whole at 800 ms.
    ms(800 - 450);
    let near_end = start_steps(app.window());
    assert!(
        (near_end[4] - 1.0).abs() >= 0.001,
        "last step already whole at 800 ms {near_end:?}"
    );
    ms(900 - 800);
    let end = start_steps(app.window());
    assert!(
        end.iter().all(|o| (o - 1.0).abs() < 0.01),
        "at 900 ms {end:?}"
    );
}

#[test]
fn m6_start_screen_steps_fade_in_100ms_apart_and_are_whole_by_900ms() {
    let app = start_app();
    assert_start_entrance(&app);
}

#[test]
fn m6_start_screen_shown_again_is_whole_at_once() {
    let app = start_app();
    assert_start_entrance(&app);
    let shell = app.global::<ShellBridge>();
    shell.invoke_navigate(Route::Node);
    ms(50);
    shell.invoke_navigate(Route::Start);
    let again = start_steps(app.window());
    assert!(
        again.iter().all(|o| (o - 1.0).abs() < 0.01),
        "second show {again:?}"
    );
    ms(10);
    let later = start_steps(app.window());
    assert!(later.iter().all(|o| (o - 1.0).abs() < 0.01), "{later:?}");
}

/// Review repro (rw126 I-1): the dialogs of `AppWindow` sit outside `IceGround`,
/// so a key pressed inside one never clears the pointer flag.
#[test]
fn rw126_key_inside_a_dialog_then_next_dialog_shows_at_once() {
    let app = start_app();
    ms(900);
    pointer_origin(&app, "Create a Refugium");
    let sl = app.global::<SaveLoadBridge>();
    sl.set_mint_question("Mint it?".into());
    let _ = boxes(app.window());
    ms(500);
    common::tab(app.window());
    common::tab(app.window());
    sl.set_delete_question("Delete it?".into());
    let alpha = boxes(app.window())
        .into_iter()
        .filter(|b| b.types.iter().any(|t| t == "Modal"))
        .map(|b| b.background.alpha())
        .collect::<Vec<_>>();
    assert!(
        alpha.len() >= 2 && alpha.iter().all(|a| *a == 224),
        "scrim alphas at 0 ms after a key: {alpha:?}"
    );
}
