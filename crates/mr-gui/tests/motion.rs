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
    CreateBridge, Motion, RestoreBridge,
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
            .find(|b| (b.rect.0 - r.0).abs() < 0.6 && (b.rect.1 - r.1).abs() < 0.6 && (b.rect.2 - r.2).abs() < 0.6)
            .unwrap();
        assert!((b.border_width - border).abs() < 0.01, "{off}: border {}", b.border_width);
        // The enabled twin is whole.
        assert!(own_opacity(&h, on).is_none_or(|o| (o - 1.0).abs() < 0.001), "{on}");
    }
}

/// G4 (architect I-1): the TouchArea stays on, so the `not-allowed` cursor
/// shows; the testing backend reports no cursor, so the source is read.
#[test]
fn g4_disabled_ice_button_shows_not_allowed_cursor() {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/widgets.slint"),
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
    assert!(near(ground(&h, "Ice off"), rest), "hover {:?}", ground(&h, "Ice off"));
    down(&h, at);
    ms(200);
    assert!(near(ground(&h, "Ice off"), rest), "pressed {:?}", ground(&h, "Ice off"));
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
    assert!(near(ground_at(&h, rect), CLEAR), "rest {:?}", ground_at(&h, rect));
    h.set_rail_state(1);
    let _ = ground_at(&h, rect);
    ms(60);
    let mid = ground_at(&h, rect);
    assert!(between(mid, CLEAR, NAV_ACTIVE), "at 60 ms {mid:?}");
    ms(130);
    assert!(near(ground_at(&h, rect), NAV_ACTIVE), "at 190 ms {:?}", ground_at(&h, rect));

    let h = harness();
    let rect = rect_of(&el(&h, "Step 1, Rail, reached"));
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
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
    assert!(near(ground(&h, "Pill"), FROST), "at 140 ms {:?}", ground(&h, "Pill"));

    let h = harness();
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
    let _ = ground(&h, "Pill");
    h.set_pill_chosen(true);
    assert!(near(ground(&h, "Pill"), FROST), "by a key {:?}", ground(&h, "Pill"));
}

/// The tick box's 22 px square.
fn tick_square(h: &impl ComponentHandle) -> Rgba {
    let b = boxes(h.window())
        .into_iter()
        .find(|b| b.within("TickBox") && (b.rect.2 - 22.0).abs() < 0.6 && (b.rect.3 - 22.0).abs() < 0.6)
        .expect("the tick box's square");
    rgba(b.background)
}

/// The check mark's opacity: its one `ArriveIn` while ticked.
fn tick_mark(h: &impl ComponentHandle) -> f32 {
    opacities(h.window())
        .into_iter()
        .find(|o| o.within("TickBox") && o.types.iter().any(|t| t == "ArriveIn"))
        .expect("the check mark's fade")
        .opacity
}

#[test]
fn m12_tick_box_ground_eases_in_120ms_by_pointer_and_is_instant_by_key() {
    let h = harness();
    pointer_origin(&h, "Ice plain");
    assert!(near(tick_square(&h), CLEAR), "rest {:?}", tick_square(&h));
    h.set_ticked(true);
    let _ = tick_square(&h);
    assert!(tick_mark(&h) < 0.2, "mark at 0 ms {}", tick_mark(&h));
    ms(40);
    let m = tick_mark(&h);
    assert!(m > 0.0 && m < 1.0, "mark at 40 ms {m}");
    let mid = tick_square(&h);
    assert!(between(mid, CLEAR, ICE), "at 40 ms {mid:?}");
    ms(100);
    assert!(near(tick_square(&h), ICE), "at 140 ms {:?}", tick_square(&h));
    assert!((tick_mark(&h) - 1.0).abs() < 0.01, "mark at 140 ms {}", tick_mark(&h));

    let h = harness();
    let at = centre(&el(&h, "Motion field"));
    down(&h, at);
    up(&h, at);
    common::press(h.window(), "a");
    let _ = tick_square(&h);
    h.set_ticked(true);
    assert!(near(tick_square(&h), ICE), "by a key {:?}", tick_square(&h));
    assert!((tick_mark(&h) - 1.0).abs() < 0.01, "mark by a key {}", tick_mark(&h));
}

/// The status bar's dot: the one 8 by 8 `PulseDot` box.
fn status_dot(app: &AppWindow) -> Rgba {
    let dots: Vec<_> = boxes(app.window())
        .into_iter()
        .filter(|b| b.within("PulseDot") && (b.rect.2 - 8.0).abs() < 0.6 && (b.rect.3 - 8.0).abs() < 0.6)
        .collect();
    assert!(!dots.is_empty(), "no status dot");
    rgba(dots[0].background)
}

#[test]
fn g13_status_dot_tone_follows_the_node_state() {
    let app = start_app();
    let node = app.global::<NodeBridge>();
    // Ice: fine. Amber: the holder must act. Dim control edge: not connected.
    let table: &[(&str, Rgba)] = &[
        ("Synced", ICE),
        ("Syncing", ICE),
        ("Node not reachable", AMBER),
        ("Node too old", AMBER),
        ("Wrong network", AMBER),
        ("Tip old", AMBER),
        ("Wallets disabled", AMBER),
        ("Pruned", AMBER),
        ("Node error", AMBER),
        ("Not connected", CONTROL_EDGE),
    ];
    for &(name, tone) in table {
        node.set_state_name(name.into());
        ms(1);
        assert!(near(status_dot(&app), tone), "{name}: {:?}", status_dot(&app));
    }
}

/// A pointer press (the last input was a pointer's) or a key press (it was a
/// keyboard's), as `InputOrigin` records it.
fn origin(app: &AppWindow, pointer: bool) {
    app.global::<Motion>().set_pointer_input(pointer);
}

/// M7: the page glow (a 1400 by 1000 rectangle) fades in with the start
/// screen's entrance, 500 ms, once.
fn glow_opacity(app: &AppWindow) -> f32 {
    opacities(app.window())
        .into_iter()
        .find(|o| o.within("IceGround") && (o.rect.2 - 1400.0).abs() < 0.6 && (o.rect.3 - 1000.0).abs() < 0.6)
        .expect("the page glow's opacity")
        .opacity
}

#[test]
fn m7_page_glow_fades_in_over_500ms_on_the_first_show_only() {
    let app = start_app();
    assert!(glow_opacity(&app) < 0.1, "at 0 ms {}", glow_opacity(&app));
    ms(100);
    let mid = glow_opacity(&app);
    assert!(mid > 0.0 && mid < 1.0, "at 100 ms {mid}");
    ms(450);
    assert!((glow_opacity(&app) - 1.0).abs() < 0.01, "at 550 ms {}", glow_opacity(&app));
    let shell = app.global::<ShellBridge>();
    shell.set_route(Route::Node);
    shell.set_route(Route::Start);
    assert!((glow_opacity(&app) - 1.0).abs() < 0.01, "second show {}", glow_opacity(&app));
}

/// The opacities of the details a "Show details" press revealed.
fn revealed(app: &AppWindow) -> Vec<f32> {
    opacities(app.window())
        .into_iter()
        .filter(|o| o.types.iter().any(|t| t == "ArriveIn"))
        .map(|o| o.opacity)
        .collect()
}

fn node_with_details() -> AppWindow {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::Node);
    app.global::<NodeBridge>().set_challenge("The signet challenge".into());
    ms(1);
    app
}

#[test]
fn m8_show_details_reveal_fades_in_180ms_by_pointer_hide_and_key_are_instant() {
    let app = node_with_details();
    assert!(revealed(&app).is_empty());
    origin(&app, true);
    let at = centre(&el(&app, "Show details"));
    down(&app, at);
    up(&app, at);
    let at0 = revealed(&app);
    assert_eq!(at0.len(), 1, "one revealed part {at0:?}");
    assert!(at0[0] < 0.1, "at 0 ms {at0:?}");
    ms(40);
    let mid = revealed(&app)[0];
    assert!(mid > 0.0 && mid < 1.0, "at 40 ms {mid}");
    ms(160);
    assert!((revealed(&app)[0] - 1.0).abs() < 0.01, "at 200 ms {:?}", revealed(&app));
    // Hide: at once.
    let at = centre(&el(&app, "Hide details"));
    down(&app, at);
    up(&app, at);
    assert!(revealed(&app).is_empty(), "hide is instant {:?}", revealed(&app));
    // Show again by the keyboard (the click left the focus on the button): whole at once.
    common::press(app.window(), " ");
    let again = revealed(&app);
    assert_eq!(again.len(), 1, "{again:?}");
    assert!((again[0] - 1.0).abs() < 0.01, "by a key {again:?}");
}

/// The opacity of the one `StepFade` item.
fn page_opacity(app: &AppWindow) -> f32 {
    let v: Vec<f32> = opacities(app.window())
        .into_iter()
        .filter(|o| o.types.iter().any(|t| t == "StepFade"))
        .map(|o| o.opacity)
        .collect();
    assert_eq!(v.len(), 1, "one step page fade: {v:?}");
    v[0]
}

#[test]
fn m14_create_page_fades_in_220ms_by_pointer_and_is_instant_by_key() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::CreateSetup);
    ms(600);
    origin(&app, true);
    let create = app.global::<CreateBridge>();
    let _ = page_opacity(&app);
    create.set_step(2);
    ms(1);
    let _ = page_opacity(&app);
    ms(30);
    let mid = page_opacity(&app);
    assert!(mid > 0.0 && mid < 1.0, "at 30 ms {mid}");
    ms(200);
    assert!((page_opacity(&app) - 1.0).abs() < 0.01, "at 231 ms {}", page_opacity(&app));
    origin(&app, false);
    create.set_step(3);
    ms(1);
    assert!((page_opacity(&app) - 1.0).abs() < 0.01, "by a key {}", page_opacity(&app));
}

#[test]
fn m14_restore_page_fades_in_220ms_by_pointer_and_is_instant_by_key() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::Restore);
    ms(600);
    origin(&app, true);
    let restore = app.global::<RestoreBridge>();
    let _ = page_opacity(&app);
    restore.set_step(2);
    ms(1);
    let _ = page_opacity(&app);
    ms(30);
    let mid = page_opacity(&app);
    assert!(mid > 0.0 && mid < 1.0, "at 30 ms {mid}");
    ms(200);
    assert!((page_opacity(&app) - 1.0).abs() < 0.01, "at 231 ms {}", page_opacity(&app));
    origin(&app, false);
    restore.set_step(3);
    ms(1);
    assert!((page_opacity(&app) - 1.0).abs() < 0.01, "by a key {}", page_opacity(&app));
}

#[test]
fn m15_restore_watch_wallet_state_name_arrives_in_220ms() {
    let app = start_app();
    app.global::<ShellBridge>().set_route(Route::Restore);
    let restore = app.global::<RestoreBridge>();
    restore.set_step(6);
    ms(600);
    origin(&app, true);
    restore.set_s6_state_name("Watching".into());
    ms(1);
    let op = |app: &AppWindow| {
        opacities(app.window())
            .into_iter()
            .filter(|o| o.types.iter().any(|t| t == "FadeInText") && o.within("Step6"))
            .map(|o| o.opacity)
            .collect::<Vec<_>>()
    };
    let at0 = op(&app);
    assert_eq!(at0.len(), 1, "the state name's fade {at0:?}");
    assert!(at0[0] < 0.2, "at 0 ms {at0:?}");
    ms(200);
    assert!((op(&app)[0] - 1.0).abs() < 0.01, "at 200 ms {:?}", op(&app));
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
        create.set_minted(true);
        ms(1);
        app
    };
    let ops = |app: &AppWindow| {
        opacities(app.window())
            .into_iter()
            .filter(|o| o.types.iter().any(|t| t == "ArriveIn") && o.within("MintedSection"))
            .map(|o| o.opacity)
            .collect::<Vec<_>>()
    };
    let app = minted(true);
    let at0 = ops(&app);
    assert_eq!(at0.len(), 2, "icon and title {at0:?}");
    assert!(at0.iter().all(|o| *o < 0.2), "at 0 ms {at0:?}");
    ms(40);
    let mid = ops(&app);
    assert!(mid[0] > 0.0 && mid[0] < 1.0, "icon at 40 ms {mid:?}");
    assert!(mid[1] <= mid[0], "the title is behind the icon {mid:?}");
    ms(600);
    assert!(ops(&app).iter().all(|o| (o - 1.0).abs() < 0.01), "at 640 ms {:?}", ops(&app));
    let app = minted(false);
    assert!(ops(&app).iter().all(|o| (o - 1.0).abs() < 0.01), "by a key {:?}", ops(&app));
}
