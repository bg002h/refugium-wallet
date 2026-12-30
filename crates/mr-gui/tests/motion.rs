//! mr-gui motion, first batch (design rules section E and F, moments M1-M5,
//! M6, M10 and M16). Every row reads the value
//! a holder sees, at the window's mock time: mid-flight it lies strictly
//! between the two ends, at the duration it is the target. The controls are
//! the real components, on the test-only `MotionHarness` window (the app's
//! own windows where a row needs a screen).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::time::Duration;

use common::{BoxItem, boxes, opacities, shadows};
use i_slint_backend_testing::{ElementHandle, mock_elapsed_time};
use mr_gui::ui::{
    AppWindow, CrPreset, CreateBridge, Motion, MotionHarness, NodeBridge, RestoreBridge,
    RoundBridge, RoundPartsWindow, Route, SaveLoadBridge, ShellBridge,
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
    new_harness()
}

fn new_harness() -> MotionHarness {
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
        disabled: "".into(),
        note: "".into(),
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
        blur > 0.0 && blur < 24.0,
        "glow blur at 60 ms {blur} (was {s0:?})"
    );
    ms(130);
    let (g, b, s) = shape(&h);
    assert!(near(g, PANEL_RAISED), "ground at 190 ms {g:?}");
    assert!(near(b, ICE), "border at 190 ms {b:?}");
    assert_eq!(s.map(|s| s.0), Some(24.0));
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
    // The status mark is the rail's node mark now (SPEC_screens_plan E21): the Node screen with
    // the rail shown.
    let app = start_app();
    let shell = app.global::<mr_gui::ui::ShellBridge>();
    shell.set_route(mr_gui::ui::Route::Node);
    shell.set_rail_shown(true);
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
    app.global::<ShellBridge>().set_route(Route::Node);
    let _ = rects(app.window());
    ms(900);
    origin(&app, true);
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
    app.global::<ShellBridge>().set_route(Route::Node);
    let _ = rects(app.window());
    ms(900);
    origin(&app, true);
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

/// The six start-screen entrance steps' opacities, in tree order: the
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

/// M6: on launch and on every return to Start by a pointer press, Brand with
/// "START" (step 1) then the five buttons (steps 2-5; "How Refugium works" shares step 5 with Connect),
/// 150 ms apart, 750 ms
/// each, 1350 ms in all; opacity only (Brian walk D7b, 2026-11-18: 50 % longer).
fn assert_start_entrance(app: &AppWindow) {
    let at0 = start_steps(app.window());
    assert_eq!(at0.len(), 6, "six entrance steps: {at0:?}");
    assert!(at0.iter().all(|o| *o < 0.1), "at 0 ms {at0:?}");
    // Each step, 75 ms after its own stagger offset (150 ms x its index).
    for k in 0..5 {
        ms(if k == 0 { 75 } else { 150 });
        let now = start_steps(app.window());
        assert!(
            now[k] > 0.0 && now[k] < 1.0,
            "step {} at {} ms: {now:?}",
            k + 1,
            150 * k + 75
        );
        if k == 4 {
            assert!(
                now[5] > 0.0 && now[5] < 1.0,
                "shared step at 675 ms: {now:?}"
            );
        }
        assert!(
            now[..k].iter().all(|o| *o > 0.0),
            "earlier steps have begun: {now:?}"
        );
    }
    // Now at 675 ms; the last step began at 600 ms and is not whole at 1200 ms
    // (80 % of its 750 ms, as the first build's row read it at 80 % of 500 ms).
    ms(1200 - 675);
    let near_end = start_steps(app.window());
    assert!(
        (near_end[4] - 1.0).abs() >= 0.001,
        "last step already whole at 1200 ms {near_end:?}"
    );
    assert!(
        (near_end[5] - 1.0).abs() >= 0.001,
        "How Refugium works (step 5, with Connect) already whole at 1200 ms {near_end:?}"
    );
    ms(1350 - 1200);
    let end = start_steps(app.window());
    assert!(
        end.iter().all(|o| (o - 1.0).abs() < 0.01),
        "at 1350 ms {end:?}"
    );
}

#[test]
fn m6_start_screen_steps_fade_in_150ms_apart_and_are_whole_by_1350ms() {
    let app = start_app();
    assert_start_entrance(&app);
}

#[test]
fn m6_m7_return_to_start_by_a_pointer_press_plays_the_arrival_again() {
    let app = start_app();
    assert_start_entrance(&app);
    let shell = app.global::<ShellBridge>();
    // `navigate` is Rust's (bridge.slint:50): set the route itself.
    shell.set_route(Route::Node);
    assert_eq!(shell.get_route(), Route::Node);
    ms(50);
    origin(&app, true);
    shell.set_route(Route::Start);
    // Read the steps first: that builds the start screen (its init replays the glow).
    let _ = start_steps(app.window());
    assert!(
        glow_opacity(&app) < 0.1,
        "glow at 0 ms {}",
        glow_opacity(&app)
    );
    assert_start_entrance(&app);
    assert!(
        (glow_opacity(&app) - 1.0).abs() < 0.01,
        "glow at 1350 ms {}",
        glow_opacity(&app)
    );
}

#[test]
fn m6_m7_return_to_start_by_a_key_is_whole_at_once() {
    let app = start_app();
    assert_start_entrance(&app);
    let shell = app.global::<ShellBridge>();
    // `navigate` is Rust's (bridge.slint:50): set the route itself.
    shell.set_route(Route::Node);
    assert_eq!(shell.get_route(), Route::Node);
    ms(50);
    origin(&app, false);
    shell.set_route(Route::Start);
    let again = start_steps(app.window());
    assert!(
        again.iter().all(|o| (o - 1.0).abs() < 0.01),
        "second show {again:?}"
    );
    assert!(
        (glow_opacity(&app) - 1.0).abs() < 0.01,
        "glow {}",
        glow_opacity(&app)
    );
    ms(10);
    let later = start_steps(app.window());
    assert!(later.iter().all(|o| (o - 1.0).abs() < 0.01), "{later:?}");
}

// ---------------------------------------------------------------------------
// Design-rules build 1 (rulings of Brian 2026-11-18): G3, G4, G13, M12, M13,
// M14 (the rail), and the rows after them in this file.

const NAV_ACTIVE: Rgba = hex(0x102442);
const CONTROL_EDGE: Rgba = hex(0x5F80AE);

/// The ground of the first box at `rect` (x, y, w, h).
fn ground_at(h: &impl ComponentHandle, rect: (f32, f32, f32, f32)) -> Rgba {
    let b = boxes(h.window())
        .into_iter()
        .find(|b| {
            (b.rect.0 - rect.0).abs() < 0.6
                && (b.rect.1 - rect.1).abs() < 0.6
                && (b.rect.2 - rect.2).abs() < 0.6
                && (b.rect.3 - rect.3).abs() < 0.6
        })
        .unwrap_or_else(|| panic!("no box at {rect:?}"));
    rgba(b.background)
}

fn rect_of(e: &ElementHandle) -> (f32, f32, f32, f32) {
    let p = e.absolute_position();
    let s = e.size();
    (p.x, p.y, s.width, s.height)
}

/// The opacity of the `Opacity` item laid over the element `label`, if it has one.
fn own_opacity(h: &impl ComponentHandle, label: &str) -> Option<f32> {
    let r = rect_of(&el(h, label));
    opacities(h.window())
        .into_iter()
        .find(|o| {
            (o.rect.0 - r.0).abs() < 0.6
                && (o.rect.1 - r.1).abs() < 0.6
                && (o.rect.2 - r.2).abs() < 0.6
                && (o.rect.3 - r.3).abs() < 0.6
        })
        .map(|o| o.opacity)
}

fn text_colour(h: &impl ComponentHandle, text: &str) -> Rgba {
    let t = common::text_items(h.window())
        .into_iter()
        .find(|t| t.text == text)
        .unwrap_or_else(|| panic!("no text {text:?}"));
    rgba(t.color)
}

#[test]
fn g3_disabled_wiz_button_is_its_enabled_look_at_half_opacity() {
    let h = harness();
    // (disabled label, its enabled twin, ground, text colour, border width)
    let sites: &[(&str, &str, Rgba, Rgba, f32)] = &[
        ("Wiz off plain", "Wiz plain", CLEAR, hex(0xE8F3FF), 1.0),
        ("Wiz off frost", "Wiz frost", FROST, hex(0x05213F), 0.0),
        ("Wiz off amber", "Wiz amber", AMBER, hex(0x2A1A04), 0.0),
    ];
    for &(off, on, rest, ink, border) in sites {
        assert_eq!(own_opacity(&h, off), Some(0.5), "{off}: opacity");
        assert!(
            near(ground(&h, off), rest),
            "{off}: ground {:?}",
            ground(&h, off)
        );
        assert!(
            near(text_colour(&h, off), ink),
            "{off}: text {:?}",
            text_colour(&h, off)
        );
        let r = rect_of(&el(&h, off));
        let b = boxes(h.window())
            .into_iter()
            .find(|b| {
                (b.rect.0 - r.0).abs() < 0.6
                    && (b.rect.1 - r.1).abs() < 0.6
                    && (b.rect.2 - r.2).abs() < 0.6
            })
            .unwrap();
        assert!(
            (b.border_width - border).abs() < 0.01,
            "{off}: border {}",
            b.border_width
        );
        // The enabled twin is whole.
        assert!(
            own_opacity(&h, on).is_none_or(|o| (o - 1.0).abs() < 0.001),
            "{on}"
        );
    }
}

/// G4 (architect I-1): the TouchArea stays on, so the `not-allowed` cursor
/// shows; the testing backend reports no cursor, so the source is read.
#[test]
fn g4_disabled_ice_button_shows_not_allowed_cursor() {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui/widgets.slint"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    let b = &src[src.find("export component IceButton").unwrap()..];
    let b = &b[..b.find("\n}\n").unwrap()];
    assert!(
        b.contains("mouse-cursor: root.enabled ? pointer : not-allowed;"),
        "IceButton's cursor"
    );
    assert!(
        !b.contains("enabled: root.enabled;\n        clicked"),
        "IceButton's TouchArea must stay enabled so the cursor shows"
    );
}

/// G4: whatever the TouchArea does, a disabled button takes no click, no key
/// and shows no hover or pressed shade (passes on the base too: a guard for the
/// change above).
#[test]
fn g4_disabled_ice_button_takes_no_click_no_key_and_no_shade() {
    let h = harness();
    let e = el(&h, "Ice off");
    let at = centre(&e);
    let rest = ground(&h, "Ice off");
    pointer(&h, WindowEvent::PointerMoved { position: at });
    let _ = ground(&h, "Ice off");
    ms(200);
    assert!(
        near(ground(&h, "Ice off"), rest),
        "hover {:?}",
        ground(&h, "Ice off")
    );
    down(&h, at);
    ms(200);
    assert!(
        near(ground(&h, "Ice off"), rest),
        "pressed {:?}",
        ground(&h, "Ice off")
    );
    up(&h, at);
    assert_eq!(h.get_clicks(), 0, "a click got through");
    // The click may have given it the focus: a key then does nothing either.
    common::press(h.window(), " ");
    common::enter(h.window());
    assert_eq!(h.get_clicks(), 0, "a key got through");
    // The disabled Wiz button too (its own twin of the rule).
    let w = centre(&el(&h, "Wiz off plain"));
    down(&h, w);
    up(&h, w);
    common::press(h.window(), " ");
    assert_eq!(h.get_clicks(), 0, "a Wiz click or key got through");
    away(&h);
}

#[test]
fn m14_rail_colour_eases_in_180ms_by_pointer_and_is_instant_by_key() {
    let h = harness();
    let rect = rect_of(&el(&h, "Step 1, Rail, reached"));
    pointer_origin(&h, "Ice plain");
    assert!(
        near(ground_at(&h, rect), CLEAR),
        "rest {:?}",
        ground_at(&h, rect)
    );
    h.set_rail_state(1);
    let _ = ground_at(&h, rect);
    ms(60);
    let mid = ground_at(&h, rect);
    assert!(between(mid, CLEAR, NAV_ACTIVE), "at 60 ms {mid:?}");
    ms(130);
    assert!(
        near(ground_at(&h, rect), NAV_ACTIVE),
        "at 190 ms {:?}",
        ground_at(&h, rect)
    );

    let h = key_harness();
    let rect = rect_of(&el(&h, "Step 1, Rail, reached"));
    let _ = ground_at(&h, rect);
    h.set_rail_state(1);
    assert!(
        near(ground_at(&h, rect), NAV_ACTIVE),
        "by a key, at 0 ms {:?}",
        ground_at(&h, rect)
    );
}

#[test]
fn m13_pill_chosen_ground_eases_in_120ms_by_pointer_and_is_instant_by_key() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    let _ = ground(&h, "Pill");
    h.set_pill_chosen(true);
    let _ = ground(&h, "Pill");
    ms(40);
    let mid = ground(&h, "Pill");
    assert!(between(mid, PANEL, FROST), "at 40 ms {mid:?}");
    ms(100);
    assert!(
        near(ground(&h, "Pill"), FROST),
        "at 140 ms {:?}",
        ground(&h, "Pill")
    );

    let h = key_harness();
    let _ = ground(&h, "Pill");
    h.set_pill_chosen(true);
    assert!(
        near(ground(&h, "Pill"), FROST),
        "by a key {:?}",
        ground(&h, "Pill")
    );
}

/// The tick box's 22 px square.
fn tick_square(h: &impl ComponentHandle) -> Rgba {
    let b = boxes(h.window())
        .into_iter()
        .find(|b| {
            b.within("TickBox") && (b.rect.2 - 22.0).abs() < 0.6 && (b.rect.3 - 22.0).abs() < 0.6
        })
        .expect("the tick box's square");
    rgba(b.background)
}

#[test]
fn m12_tick_box_ground_eases_in_120ms_by_pointer_and_is_instant_by_key() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    assert!(near(tick_square(&h), CLEAR), "rest {:?}", tick_square(&h));
    h.set_ticked(true);
    let _ = tick_square(&h);
    ms(40);
    let mid = tick_square(&h);
    assert!(between(mid, CLEAR, ICE), "at 40 ms {mid:?}");
    ms(100);
    assert!(
        near(tick_square(&h), ICE),
        "at 140 ms {:?}",
        tick_square(&h)
    );

    // The check mark arrives over 120 ms, on a harness of its own.
    let h2 = new_harness();
    pointer_origin(&h2, "Ice plain");
    let marks = arrivals(h2.window(), || h2.set_ticked(true), 40, 140);
    assert_eq!(marks.len(), 1, "the check mark arrives: {marks:?}");
    assert!(
        marks[0].2 > 0.0 && marks[0].2 < 1.0,
        "mark at 40 ms {marks:?}"
    );

    let h3 = key_harness();
    let _ = tick_square(&h3);
    let by_key = arrivals(h3.window(), || h3.set_ticked(true), 40, 140);
    assert!(
        near(tick_square(&h3), ICE),
        "by a key {:?}",
        tick_square(&h3)
    );
    assert!(by_key.is_empty(), "by a key {by_key:?}");
}

/// The status bar's dot: the one 8 by 8 `PulseDot` box.
fn status_dot(app: &AppWindow) -> Rgba {
    let dots: Vec<_> = boxes(app.window())
        .into_iter()
        .filter(|b| {
            b.within("PulseDot")
                && b.within("RailNodeMark")
                && ((b.rect.2 - 8.0).abs() < 0.6 || (b.rect.2 - 10.0).abs() < 0.6)
                && (b.rect.2 - b.rect.3).abs() < 0.6
        })
        .collect();
    assert!(!dots.is_empty(), "no status dot");
    rgba(dots[0].background)
}

/// G13 (Brian walk D3b, 2026-11-18): when the holder must act the status mark
/// is an amber X, never a disc; ice and dim states keep the disc.
const STATUS_X: &str = "M5 5 L19 19 M19 5 L5 19";

fn status_x(app: &AppWindow) -> Vec<common::PathItem> {
    common::paths(app.window())
        .into_iter()
        .filter(|p| p.within("PulseDot") && p.within("RailNodeMark"))
        .collect()
}

#[test]
fn g13_status_dot_tone_follows_the_node_state() {
    let app = start_app();
    let shell = app.global::<mr_gui::ui::ShellBridge>();
    shell.set_route(mr_gui::ui::Route::Node);
    shell.set_rail_shown(true);
    let node = app.global::<NodeBridge>();
    // Ice disc: fine. Dim control-edge disc: not connected.
    let discs: &[(&str, Rgba)] = &[
        ("Synced", ICE),
        ("Syncing", ICE),
        ("Not connected", CONTROL_EDGE),
    ];
    for &(name, tone) in discs {
        node.set_state_name(name.into());
        ms(1);
        assert!(
            near(status_dot(&app), tone),
            "{name}: {:?}",
            status_dot(&app)
        );
        assert!(
            status_x(&app).is_empty(),
            "{name}: an X {:?}",
            status_x(&app)
        );
    }
    // Amber X, no disc: the holder must act.
    for name in [
        "Node not reachable",
        "Node too old",
        "Wrong network",
        "Tip old",
        "Wallets disabled",
        "Pruned",
        "Node error",
    ] {
        node.set_state_name(name.into());
        ms(1);
        let x = status_x(&app);
        assert_eq!(x.len(), 1, "{name}: one X {x:?}");
        assert_eq!(x[0].commands, STATUS_X, "{name}");
        assert!(
            near(rgba(x[0].stroke), AMBER),
            "{name}: {:?}",
            rgba(x[0].stroke)
        );
        assert!(
            (x[0].rect.2 - 10.0).abs() < 0.6 && (x[0].rect.3 - 10.0).abs() < 0.6,
            "{name}: 10 by 10 {:?}",
            x[0].rect
        );
        assert_eq!(status_dot(&app)[3], 0, "{name}: no disc under the X");
    }
}

/// A pointer press (the last input was a pointer's) or a key press (it was a
/// keyboard's), as `InputOrigin` records it.
fn origin(app: &AppWindow, pointer: bool) {
    app.global::<Motion>().set_pointer_input(pointer);
}

/// M7: the page glow (a 1400 by 1000 rectangle) fades in with the start
/// screen's entrance, 750 ms.
fn glow_opacity(app: &AppWindow) -> f32 {
    opacities(app.window())
        .into_iter()
        .find(|o| {
            o.within("IceGround")
                && (o.rect.2 - 1400.0).abs() < 0.6
                && (o.rect.3 - 1000.0).abs() < 0.6
        })
        .expect("the page glow's opacity")
        .opacity
}

#[test]
fn m7_page_glow_fades_in_over_750ms_on_launch() {
    let app = start_app();
    assert!(glow_opacity(&app) < 0.1, "at 0 ms {}", glow_opacity(&app));
    ms(500);
    let mid = glow_opacity(&app);
    assert!(mid > 0.0 && mid < 1.0, "at 500 ms {mid}");
    ms(300);
    assert!(
        (glow_opacity(&app) - 1.0).abs() < 0.01,
        "at 800 ms {}",
        glow_opacity(&app)
    );
}

/// A second harness in one test, after a key press anywhere in the window.
fn key_harness() -> MotionHarness {
    let h = new_harness();
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
    h
}

type Rect4 = (i32, i32, i32, i32);

fn opmap(win: &slint::Window) -> Vec<(Rect4, f32)> {
    opacities(win)
        .into_iter()
        .map(|o| {
            (
                (
                    (o.rect.0 * 2.0).round() as i32,
                    (o.rect.1 * 2.0).round() as i32,
                    (o.rect.2 * 2.0).round() as i32,
                    (o.rect.3 * 2.0).round() as i32,
                ),
                o.opacity,
            )
        })
        .collect()
}

fn lookup(m: &[(Rect4, f32)], r: Rect4) -> Option<f32> {
    m.iter().find(|(k, _)| *k == r).map(|(_, o)| *o)
}

/// What arrives: run `trigger`, read every `Opacity` item at once, at `mid_ms`
/// and at `end_ms`; the ones that began below 0.2 and end whole, as
/// (rect, opacity at 0 ms, opacity at `mid_ms`), left to right.
fn arrivals(
    win: &slint::Window,
    trigger: impl FnOnce(),
    mid_ms: u64,
    end_ms: u64,
) -> Vec<(Rect4, f32, f32)> {
    let _ = opmap(win);
    trigger();
    let a0 = opmap(win);
    ms(mid_ms);
    let a1 = opmap(win);
    ms(end_ms - mid_ms);
    let a2 = opmap(win);
    let mut v: Vec<_> = a0
        .iter()
        .filter(|(r, o)| *o < 0.2 && lookup(&a2, *r).is_some_and(|e| (e - 1.0).abs() < 0.01))
        .map(|(r, o)| (*r, *o, lookup(&a1, *r).unwrap_or(-1.0)))
        .collect();
    v.sort_by_key(|(r, _, _)| r.0);
    v
}

fn node_with_details() -> AppWindow {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::Node);
    app.global::<NodeBridge>()
        .set_challenge("The signet challenge".into());
    // After the launch arrival (M6, M7), so only the reveal arrives.
    ms(1400);
    app
}

fn click(app: &AppWindow, label: &str) {
    let at = centre(&el(app, label));
    down(app, at);
    up(app, at);
}

#[test]
fn m8_show_details_reveal_fades_in_380ms_by_pointer_hide_and_key_are_instant() {
    let app = node_with_details();
    origin(&app, true);
    // Brian walk D5a (2026-11-18): 380 ms. Still arriving at 300 ms, whole by 400 ms.
    let shown = arrivals(app.window(), || click(&app, "Show details"), 300, 400);
    assert_eq!(shown.len(), 1, "the revealed part arrives: {shown:?}");
    assert!(shown[0].2 > 0.0 && shown[0].2 < 1.0, "at 300 ms {shown:?}");
    // Hide: at once.
    click(&app, "Hide details");
    assert!(
        !common::text_items(app.window())
            .iter()
            .any(|t| t.text == "The signet challenge"),
        "hide is instant"
    );
    // Show again by the keyboard (the click left the focus on the button): whole at once.
    let by_key = arrivals(app.window(), || common::press(app.window(), " "), 40, 200);
    assert!(by_key.is_empty(), "by a key {by_key:?}");
    assert!(
        common::text_items(app.window())
            .iter()
            .any(|t| t.text == "The signet challenge")
    );
}

fn page_arrivals(app: &AppWindow, pointer: bool, step: impl FnOnce()) -> Vec<(Rect4, f32, f32)> {
    origin(app, pointer);
    arrivals(
        app.window(),
        || {
            step();
            ms(1);
        },
        30,
        231,
    )
}

#[test]
fn m14_create_page_fades_in_220ms_by_pointer_and_is_instant_by_key() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::CreateSetup);
    ms(600);
    let create = app.global::<CreateBridge>();
    let by_pointer = page_arrivals(&app, true, || create.set_step(2));
    assert_eq!(by_pointer.len(), 1, "the page arrives: {by_pointer:?}");
    assert!(
        by_pointer[0].2 > 0.0 && by_pointer[0].2 < 1.0,
        "at 31 ms {by_pointer:?}"
    );
    let by_key = page_arrivals(&app, false, || create.set_step(3));
    assert!(by_key.is_empty(), "by a key {by_key:?}");
}

#[test]
fn m14_restore_page_fades_in_220ms_by_pointer_and_is_instant_by_key() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::Restore);
    ms(600);
    let restore = app.global::<RestoreBridge>();
    let by_pointer = page_arrivals(&app, true, || restore.set_step(2));
    assert_eq!(by_pointer.len(), 1, "the page arrives: {by_pointer:?}");
    assert!(
        by_pointer[0].2 > 0.0 && by_pointer[0].2 < 1.0,
        "at 31 ms {by_pointer:?}"
    );
    let by_key = page_arrivals(&app, false, || restore.set_step(3));
    assert!(by_key.is_empty(), "by a key {by_key:?}");
}

#[test]
fn m15_restore_watch_wallet_state_name_arrives_in_220ms() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::Restore);
    let restore = app.global::<RestoreBridge>();
    restore.set_step(6);
    ms(600);
    origin(&app, true);
    let a = arrivals(
        app.window(),
        || {
            restore.set_s6_state_name("Watching".into());
            ms(1);
        },
        30,
        231,
    );
    assert_eq!(a.len(), 1, "the state name arrives: {a:?}");
    assert!(a[0].2 > 0.0 && a[0].2 < 1.0, "at 31 ms {a:?}");
}

/// M11: the check icon, then the title 60 ms later, 500 ms each.
#[test]
fn m11_minted_icon_then_title_arrive_by_pointer_and_at_once_by_key() {
    let minted = |pointer: bool| {
        let app = start_app();
        app.global::<ShellBridge>().set_route(Route::CreateSetup);
        let create = app.global::<CreateBridge>();
        create.set_step(4);
        ms(600);
        origin(&app, pointer);
        let a = arrivals(
            app.window(),
            || {
                create.set_minted(true);
                ms(1);
            },
            40,
            700,
        );
        (app, a)
    };
    let (_app, a) = minted(true);
    assert_eq!(a.len(), 2, "icon and title arrive: {a:?}");
    assert!(a[0].2 > 0.0 && a[0].2 < 1.0, "icon at 41 ms {a:?}");
    assert!(a[1].2 <= a[0].2, "the title is behind the icon {a:?}");
}

#[test]
fn m11_minted_icon_and_title_show_at_once_by_key() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::CreateSetup);
    let create = app.global::<CreateBridge>();
    create.set_step(4);
    ms(600);
    origin(&app, false);
    let a = arrivals(
        app.window(),
        || {
            create.set_minted(true);
            ms(1);
        },
        40,
        700,
    );
    assert!(a.is_empty(), "by a key {a:?}");
    assert!(
        common::text_items(app.window())
            .iter()
            .any(|t| t.text == "Refugium minted")
    );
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
