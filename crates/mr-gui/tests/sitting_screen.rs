//! W-14 stage 4, B4: the Make a root screen (S4-5 to S4-9, S4-11) on Slint's
//! testing backend, one holder path per row (S4-15). Controls are found by
//! their accessible label; the three Next buttons by element id.
#![cfg(feature = "sitting")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_codec::app::common::Failure;
use mr_codec::app::root::{NONE_WARNING, TOSS_RULE};
use mr_codec::root::{Source, root_from_draws};
use mr_gui::sitting::dir::{self, Sitting};
use mr_gui::sitting::screen::{self, CoreGate};
use mr_gui::sitting::texts;
use mr_gui::ui::{SittingBridge, SittingWindow};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model, Timer, TimerMode};

use common::{by_label, has_label};

const P: &str = "orbit sudden lamp vessel cradle ozone fiber humble tunnel walnut eager spice ritual blanket canyon mirror pledge zebra harbor velvet quarter anchor";
const PV: &str = "abandon ability able about above absent absorb abstract absurd abuse access accident account accuse achieve acid acoustic acquire across act action actor";
const G1_FP: &str = "root fingerprint with this passphrase: 3c69d3d5 (screen only: compare it with what `mr child` and `create` print; never write it down)";
const G2_FP: &str = "root fingerprint with this passphrase: a7b59809 (screen only: compare it with what `mr child` and `create` print; never write it down)";
const A5_FP: &str = "root fingerprint with this passphrase: 564ba2c9 (screen only: compare it with what `mr child` and `create` print; never write it down)";
const T22_ROOT_FORM: &str = mr_codec::error::T22_ROOT_FORM;

fn po() -> String {
    ["orbit"; 22].join(" ")
}

fn lines(t: &str) -> Vec<&str> {
    t.lines().collect()
}

/// The window on a fresh sitting directory, tall enough to show everything.
struct Env {
    w: SittingWindow,
    dir: PathBuf,
    _start: Result<Sitting, dir::StartError>,
}

fn env_with(name: &str, gate: CoreGate) -> Env {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("w14s4-screen-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("base");
    let start = dir::start(&[base.join("sitting")]);
    let dir = start.as_ref().expect("start").path().to_path_buf();
    let w = SittingWindow::new().expect("window");
    w.window().set_size(slint::LogicalSize::new(900.0, 3000.0));
    screen::open_with(&w, &start, gate);
    w.show().expect("show");
    Env {
        w,
        dir,
        _start: start,
    }
}

fn env(name: &str) -> Env {
    env_with(name, Arc::new(|| {}))
}

/// A gate that blocks every core while the flag is set.
fn holding(hold: &Arc<AtomicBool>) -> CoreGate {
    let hold = hold.clone();
    Arc::new(move || {
        while hold.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(5));
        }
    })
}

/// Press a Next button by its element id (they share one label).
fn press_id(w: &SittingWindow, id: &str) {
    ElementHandle::find_by_element_id(w, &format!("SittingWindow::{id}"))
        .next()
        .unwrap_or_else(|| panic!("no element {id}"))
        .invoke_accessible_default_action();
}

fn id_enabled(w: &SittingWindow, id: &str) -> bool {
    ElementHandle::find_by_element_id(w, &format!("SittingWindow::{id}"))
        .next()
        .unwrap_or_else(|| panic!("no element {id}"))
        .accessible_enabled()
        .unwrap_or(true)
}

fn press(w: &SittingWindow, label: &str) {
    by_label(w, label).invoke_accessible_default_action();
}

fn type_into(w: &SittingWindow, label: &str, text: &str) {
    by_label(w, label).set_accessible_value(text);
}

/// Wait until no core is pending.
fn settle(w: &SittingWindow) {
    let weak = w.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut quit = false;
    let t = Timer::default();
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let busy = weak
            .upgrade()
            .is_some_and(|w| w.global::<SittingBridge>().get_cores_pending() > 0);
        if !busy || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().expect("quit");
        }
    });
    slint::run_event_loop_until_quit().expect("loop");
    t.stop();
}

fn bridge(w: &SittingWindow) -> SittingBridge<'_> {
    w.global::<SittingBridge>()
}

fn read(dir: &Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).expect("read")
}

fn exists(dir: &Path, rel: &str) -> bool {
    dir.join(rel).exists()
}

/// The option lines (S4-T9), the draws labels (S4-T11) and the passphrase
/// labels (S4-T12).
fn option(i: usize) -> &'static str {
    lines(texts::T9)[i]
}
fn draws_label(i: usize) -> &'static str {
    lines(texts::T11)[i]
}
fn pass_label(i: usize) -> &'static str {
    lines(texts::T12)[i]
}
const COINS: usize = 0;
const PILLS: usize = 2;

fn tick(w: &SittingWindow, letters: &[&str]) {
    for l in letters {
        press(w, l);
    }
}

/// Letters Next, pick the source, type the draws, draws Next.
fn to_draws(e: &Env, letters: &[&str], source: usize, draws: &str) {
    tick(&e.w, letters);
    press_id(&e.w, "letters-next");
    press(&e.w, option(source));
    type_into(&e.w, draws_label(source), draws);
    press_id(&e.w, "draws-next");
    settle(&e.w);
}

/// The whole path to the result (rows G-1, G-2).
fn to_result(e: &Env, letters: &[&str], pass: &str) {
    to_draws(e, letters, PILLS, P);
    type_into(&e.w, pass_label(0), pass);
    type_into(&e.w, pass_label(1), pass);
    press_id(&e.w, "passphrase-next");
    settle(&e.w);
}

/// The oracle for a refusal text: the same library call the core makes.
fn failure(source: Source, draws: &str, mask: u16) -> String {
    Failure::from(root_from_draws(source, draws, mask).expect_err("refused")).message
}

#[test]
fn w14s4_s3_checklist_boxes() {
    let e = env("boxes");
    let boxes: Vec<String> = common::dump(&e.w)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Checkbox)
        .map(|n| n.label)
        .collect();
    let mut want: Vec<String> = (b'B'..=b'P').map(|c| char::from(c).to_string()).collect();
    want.push(texts::T4.to_string());
    assert_eq!(boxes, want);
    assert!(!boxes.iter().any(|b| b == "A"));
}

#[test]
fn w14s4_s3_order_on_screen() {
    // Row G-2 on screen.
    let e = env("order");
    press(&e.w, texts::T4);
    to_result(&e, &[], "ab");
    assert_eq!(read(&e.dir, "in/root-1.letters"), "none\n");
    let t9 = lines(texts::T9);
    let expected: Vec<&str> = vec![
        texts::T1,
        texts::T2,
        texts::T3,
        texts::T4,
        NONE_WARNING,
        texts::T8,
        t9[0],
        t9[1],
        t9[2],
        TOSS_RULE,
        draws_label(PILLS),
        pass_label(0),
        pass_label(1),
        T22_ROOT_FORM,
        G2_FP,
        texts::T16,
        texts::T18,
    ];
    let nodes = common::dump(&e.w);
    let mut last = f32::MIN;
    for want in expected {
        let hits: Vec<_> = nodes.iter().filter(|n| n.label == want).collect();
        assert!(!hits.is_empty(), "not shown: {want}");
        let y = hits[0].y;
        assert!(y > last, "out of order: {want} at {y} after {last}");
        last = y;
    }
    for n in &nodes {
        assert!(
            !n.label.contains(mr_codec::error::HISTORY_OFF_LINE)
                && !n.label.contains("then an empty line to end"),
            "{}",
            n.label
        );
    }
}

#[test]
fn w14s4_s3_none_warning_on_tick() {
    let e = env("none-warning");
    assert!(!has_label(&e.w, NONE_WARNING));
    press(&e.w, texts::T4);
    assert!(has_label(&e.w, NONE_WARNING));
    // Whatever else is ticked (G-7).
    press(&e.w, "B");
    assert!(has_label(&e.w, NONE_WARNING));
    press_id(&e.w, "letters-next");
    assert!(has_label(&e.w, texts::T7));
    assert!(has_label(&e.w, NONE_WARNING));
    press(&e.w, texts::T4);
    assert!(!has_label(&e.w, NONE_WARNING));
    // A refusal line clears when a box is ticked or unticked.
    assert!(!has_label(&e.w, texts::T7));
}

#[test]
fn w14s4_s3_toss_rule_pills_only() {
    let e = env("toss-rule");
    // G-6: nothing ticked, S4-T6, no source part.
    press_id(&e.w, "letters-next");
    assert!(has_label(&e.w, texts::T6));
    assert!(!has_label(&e.w, texts::T8));
    press(&e.w, "B");
    assert!(!has_label(&e.w, texts::T6));
    press_id(&e.w, "letters-next");
    assert!(has_label(&e.w, texts::T8));
    // None is picked at first: no rule, no draws field.
    assert!(!has_label(&e.w, TOSS_RULE));
    for i in 0..3 {
        assert!(!has_label(&e.w, draws_label(i)));
        assert_eq!(
            by_label(&e.w, option(i)).accessible_item_selected(),
            Some(false)
        );
    }
    for pick in 0..3 {
        press(&e.w, option(pick));
        assert_eq!(has_label(&e.w, TOSS_RULE), pick == PILLS, "source {pick}");
        for i in 0..3 {
            assert_eq!(has_label(&e.w, draws_label(i)), i == pick, "{pick} {i}");
            assert_eq!(
                by_label(&e.w, option(i)).accessible_item_selected(),
                Some(i == pick)
            );
        }
    }
}

#[test]
fn w14s4_s3_draws_field_unguarded() {
    let e = env("unguarded");
    tick(&e.w, &["B"]);
    press_id(&e.w, "letters-next");
    press(&e.w, option(PILLS));
    type_into(&e.w, draws_label(PILLS), P);
    let field = by_label(&e.w, draws_label(PILLS));
    assert_eq!(field.accessible_value().as_deref(), Some(P));
    assert_eq!(bridge(&e.w).get_draws_text().as_str(), P);
    // No GuardedField anywhere in the window (M9).
    let mut guarded = 0;
    e.w.root_element().visit_descendants(|el| {
        let named = el.type_name().is_some_and(|t| t == "GuardedField")
            || el
                .bases()
                .is_some_and(|mut b| b.any(|t| t == "GuardedField"));
        guarded += usize::from(named);
        std::ops::ControlFlow::<()>::Continue(())
    });
    assert_eq!(guarded, 0);
}

#[test]
fn w14s4_s3_refusal_keeps_or_clears() {
    // G-8: a count refusal keeps the field; no passphrase part; no draws file.
    let e = env("refusal-g8");
    to_draws(&e, &["B", "D"], COINS, "HT");
    let r1 = "coins: give exactly 237 flips (H/T), you gave 2";
    assert!(has_label(&e.w, r1));
    assert_eq!(bridge(&e.w).get_draws_text().as_str(), "HT");
    assert!(!has_label(&e.w, pass_label(0)));
    assert!(!exists(&e.dir, "in/root-1.draws"));
    // An edit clears the refusal.
    type_into(&e.w, draws_label(COINS), "HTH");
    assert!(!has_label(&e.w, r1));

    // G-11: the field is kept and the refusal does not hold the word.
    let e = env("refusal-g11");
    let pz = P.replace("anchor", "bitcoinz");
    to_draws(&e, &["B", "D"], PILLS, &pz);
    let want = failure(Source::Pills, &pz, 0x5000);
    assert!(has_label(&e.w, &want));
    assert!(!want.contains("bitcoinz"));
    assert_eq!(bridge(&e.w).get_draws_text().as_str(), pz);

    // G-12 and G-13: the field is cleared and the refusal stays (the clearing
    // is not an edit); no draws file.
    for (id, draws) in [("g12", po()), ("g13", PV.to_string())] {
        let e = env(&format!("refusal-{id}"));
        to_draws(&e, &["B", "D"], PILLS, &draws);
        let want = failure(Source::Pills, &draws, 0x5000);
        assert!(has_label(&e.w, &want), "{id}");
        assert_eq!(bridge(&e.w).get_draws_text().as_str(), "", "{id}");
        assert!(!exists(&e.dir, "in/root-1.draws"), "{id}");
        assert!(!has_label(&e.w, pass_label(0)), "{id}");
        // The next edit clears the refusal.
        type_into(&e.w, draws_label(PILLS), "orbit");
        assert!(!has_label(&e.w, &want), "{id}");
    }
}

#[test]
fn w14s4_s3_passphrase_mismatch() {
    // G-14.
    let e = env("mismatch");
    to_draws(&e, &["B", "D"], PILLS, P);
    type_into(&e.w, pass_label(0), "ab");
    type_into(&e.w, pass_label(1), "ac");
    press_id(&e.w, "passphrase-next");
    settle(&e.w);
    let want = mr_gui::sitting::root::passphrase_next(&e.dir, "ab", "ac")
        .err()
        .expect("mismatch")
        .line;
    assert!(has_label(&e.w, &want));
    let b = bridge(&e.w);
    assert_eq!(b.get_pass1().as_str(), "");
    assert_eq!(b.get_pass2().as_str(), "");
    // Letters and draws stay accepted; nothing written; no result.
    assert!(has_label(&e.w, pass_label(0)));
    assert_eq!(b.get_draws_text().as_str(), P);
    assert!(exists(&e.dir, "in/root-1.draws"));
    assert!(!exists(&e.dir, "in/root-1.passphrase"));
    assert!(!has_label(&e.w, texts::T18));
    assert!(!b.get_result());
    // The refusal stays until a passphrase field is edited.
    type_into(&e.w, pass_label(0), "x");
    assert!(!has_label(&e.w, &want));
}

#[test]
fn w14s4_s3_change_drops_results() {
    // G-1 to the result, then G-15's change.
    let hold = Arc::new(AtomicBool::new(false));
    let e = env_with("change", holding(&hold));
    to_result(&e, &["B", "D"], "");
    assert!(has_label(&e.w, G1_FP));
    assert!(has_label(&e.w, texts::T15));
    assert!(has_label(&e.w, texts::T18));
    let words = read(&e.dir, "out/root-1.words");
    assert!(words.starts_with("anxiety above thank"));

    // Picking another source drops the draws part's acceptance and the result,
    // deletes the last two files and keeps what was typed.
    press(&e.w, option(COINS));
    assert!(!has_label(&e.w, G1_FP));
    assert!(!has_label(&e.w, pass_label(0)));
    assert!(!exists(&e.dir, "in/root-1.passphrase"));
    assert!(!exists(&e.dir, "out/root-1.words"));
    assert!(exists(&e.dir, "in/root-1.draws"));
    assert_eq!(bridge(&e.w).get_draws_text().as_str(), P);
    press(&e.w, option(PILLS));
    press_id(&e.w, "draws-next");
    settle(&e.w);
    press_id(&e.w, "passphrase-next");
    settle(&e.w);
    assert!(has_label(&e.w, G1_FP));

    press(&e.w, "B");
    press(&e.w, "D");
    press(&e.w, "C");
    assert!(!has_label(&e.w, G1_FP));
    assert!(!has_label(&e.w, texts::T18));
    assert!(!has_label(&e.w, texts::T8), "the source part is gone");
    assert!(
        !has_label(&e.w, pass_label(0)),
        "the passphrase part is gone"
    );
    for rel in [
        "out/root-1.words",
        "in/root-1.draws",
        "in/root-1.passphrase",
    ] {
        assert!(!exists(&e.dir, rel), "{rel}");
    }
    // The edited part's own file stays until its Next writes it again.
    assert_eq!(read(&e.dir, "in/root-1.letters"), "B,D\n");
    // What was typed is kept, the picked source too (r1-m5).
    assert_eq!(bridge(&e.w).get_draws_text().as_str(), P);
    assert_eq!(bridge(&e.w).get_source(), PILLS as i32);

    press_id(&e.w, "letters-next");
    assert!(has_label(&e.w, texts::T8));
    assert_eq!(
        by_label(&e.w, option(PILLS)).accessible_item_selected(),
        Some(true)
    );
    assert_eq!(
        by_label(&e.w, draws_label(PILLS))
            .accessible_value()
            .as_deref(),
        Some(P)
    );
    press_id(&e.w, "draws-next");
    settle(&e.w);
    press_id(&e.w, "passphrase-next");
    settle(&e.w);
    assert!(has_label(&e.w, A5_FP));
    assert!(read(&e.dir, "out/root-1.words").starts_with("advice above thank"));

    // A draws core still running when the letters change: its result is
    // dropped, and its Next stays disabled until it has returned (r3-m2).
    let e = env_with("change-late-draws", holding(&hold));
    tick(&e.w, &["B", "D"]);
    press_id(&e.w, "letters-next");
    press(&e.w, option(PILLS));
    type_into(&e.w, draws_label(PILLS), P);
    hold.store(true, Ordering::SeqCst);
    press_id(&e.w, "draws-next");
    assert_eq!(bridge(&e.w).get_cores_pending(), 1);
    assert!(!id_enabled(&e.w, "draws-next"));
    press(&e.w, "C");
    assert!(!has_label(&e.w, texts::T8));
    hold.store(false, Ordering::SeqCst);
    settle(&e.w);
    assert!(
        !has_label(&e.w, pass_label(0)),
        "the late result was dropped"
    );
    press_id(&e.w, "letters-next");
    assert!(id_enabled(&e.w, "draws-next"));
    assert!(
        !has_label(&e.w, pass_label(0)),
        "not accepted until its Next"
    );

    // A draws core still running when the source changes: its result is dropped.
    let e = env_with("change-late-source", holding(&hold));
    tick(&e.w, &["B", "D"]);
    press_id(&e.w, "letters-next");
    press(&e.w, option(PILLS));
    type_into(&e.w, draws_label(PILLS), P);
    hold.store(true, Ordering::SeqCst);
    press_id(&e.w, "draws-next");
    press(&e.w, option(COINS));
    hold.store(false, Ordering::SeqCst);
    settle(&e.w);
    assert!(
        !has_label(&e.w, pass_label(0)),
        "the late result was dropped"
    );
    assert!(id_enabled(&e.w, "draws-next"));

    // A root core still running when a passphrase field is edited: no result,
    // and no words file.
    let e = env_with("change-late-root", holding(&hold));
    to_draws(&e, &["B", "D"], PILLS, P);
    type_into(&e.w, pass_label(0), "ab");
    type_into(&e.w, pass_label(1), "ab");
    hold.store(true, Ordering::SeqCst);
    press_id(&e.w, "passphrase-next");
    assert_eq!(bridge(&e.w).get_cores_pending(), 1);
    assert!(!id_enabled(&e.w, "passphrase-next"));
    type_into(&e.w, pass_label(1), "abc");
    hold.store(false, Ordering::SeqCst);
    settle(&e.w);
    assert!(!has_label(&e.w, texts::T18));
    assert!(!exists(&e.dir, "out/root-1.words"));
    assert!(id_enabled(&e.w, "passphrase-next"));

    // An edit of a passphrase field after the result deletes the words file (S4-11).
    let e = env("change-pass-deletes-words");
    to_result(&e, &["B", "D"], "");
    assert!(exists(&e.dir, "out/root-1.words"));
    type_into(&e.w, pass_label(0), "x");
    assert!(!exists(&e.dir, "out/root-1.words"));
    assert!(exists(&e.dir, "in/root-1.draws"));

    // A root core still running when the letters change refuses (its files went):
    // that stale refusal is dropped, not shown under the passphrase part.
    let e = env_with("change-late-root-refused", holding(&hold));
    to_draws(&e, &["B", "D"], PILLS, P);
    type_into(&e.w, pass_label(0), "ab");
    type_into(&e.w, pass_label(1), "ab");
    hold.store(true, Ordering::SeqCst);
    press_id(&e.w, "passphrase-next");
    press(&e.w, "C");
    hold.store(false, Ordering::SeqCst);
    settle(&e.w);
    assert_eq!(bridge(&e.w).get_pass_refusal().as_str(), "");
}

#[test]
fn w14s4_slint_paste_space() {
    use i_slint_core::platform::Clipboard as Which;
    let e = env("paste");
    to_draws(&e, &["B", "D"], PILLS, P);
    i_slint_core::context::with_global_context(
        || Err(slint::PlatformError::NoPlatform),
        |ctx| {
            ctx.platform()
                .set_clipboard_text("a\nb", Which::DefaultClipboard)
        },
    )
    .expect("clipboard");
    // Focus the first passphrase field with a click, then Ctrl+V.
    let f = by_label(&e.w, pass_label(0));
    let (p, s) = (f.absolute_position(), f.size());
    let at = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let win = e.w.window();
    win.dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: slint::platform::PointerEventButton::Left,
    });
    win.dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: slint::platform::PointerEventButton::Left,
    });
    win.dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    win.dispatch_event(WindowEvent::KeyPressed { text: "v".into() });
    win.dispatch_event(WindowEvent::KeyReleased { text: "v".into() });
    win.dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
    assert_eq!(bridge(&e.w).get_pass1().as_str(), "a b");
}

const G1_WORDS: &str = "anxiety above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen elegant";
const G2_WORDS: &str = "abandon above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen enlist";
const T21_BD: &str = "this plate names letters B and D: the letters you PLAN to grow from it; its first card may grow any letter B … P from it, and that card and its kit notes list every letter it grows";
const T22_NONE: &str = "this plate names no letter: its first card may grow any letter B … P from it, and that card and its kit notes list every letter it grows";

/// Check one words view: the lines in reading order, the words in three
/// columns of eight read down, only T26 pressable, nothing selectable.
fn check_words_view(e: &Env, words: &str, g14: &str) {
    press(&e.w, texts::T18);
    let nodes = common::dump(&e.w);
    let idx = |label: &str| {
        nodes
            .iter()
            .position(|n| n.label == label)
            .unwrap_or_else(|| panic!("not shown: {label}"))
    };
    let list: Vec<&str> = words.split(' ').collect();
    assert_eq!(list.len(), 24);
    let mut at = vec![idx(texts::T19), idx(texts::T20)];
    for (i, w) in list.iter().enumerate() {
        at.push(idx(&format!("{}. {w}", i + 1)));
    }
    at.push(idx(g14));
    at.push(idx(mr_codec::app::root::ENGRAVE));
    at.push(idx(&mr_codec::error::destroy_line()));
    at.push(idx(texts::T26));
    assert!(at.windows(2).all(|p| p[0] < p[1]), "reading order: {at:?}");
    // Three columns of eight, read down.
    let pos: Vec<(f32, f32)> = (0..24)
        .map(|i| (nodes[at[2 + i]].x, nodes[at[2 + i]].y))
        .collect();
    for c in 0..3 {
        for k in 1..8 {
            assert_eq!(pos[c * 8 + k].0, pos[c * 8].0, "column {c} shares x");
            assert!(
                pos[c * 8 + k].1 > pos[c * 8 + k - 1].1,
                "column {c} reads down"
            );
        }
        if c > 0 {
            assert!(pos[c * 8].0 > pos[(c - 1) * 8].0, "columns go right");
        }
    }
    // Not selectable: every word is a plain text, and no text input shows.
    for i in 0..24 {
        assert_eq!(nodes[at[2 + i]].role, AccessibleRole::Text);
    }
    assert!(!nodes.iter().any(|n| n.role == AccessibleRole::TextInput));
    assert!(
        !nodes
            .iter()
            .any(|n| n.value.contains(list[0]) && n.role != AccessibleRole::Text)
    );
    // T26 is the only button.
    let buttons: Vec<&str> = nodes
        .iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| n.label.as_str())
        .collect();
    assert_eq!(buttons, vec![texts::T26]);
}

#[test]
fn w14s4_words_view_rows() {
    // G-1: letters B and D, pills, empty passphrase.
    let e = env("words-g1");
    to_result(&e, &["B", "D"], "");
    assert_eq!(read(&e.dir, "out/root-1.words").trim_end(), G1_WORDS);
    check_words_view(&e, G1_WORDS, T21_BD);
    assert_eq!(
        mr_codec::app::root::plate_letters_line(mr_codec::app::root::mask_of_letters(&[
            "B".to_string(),
            "D".to_string()
        ])),
        T21_BD
    );
    // T26 returns to S3 with every field and result as it was.
    press(&e.w, texts::T26);
    assert!(has_label(&e.w, G1_FP));
    assert!(has_label(&e.w, texts::T18));
    assert!(!has_label(&e.w, texts::T19));
    assert_eq!(bridge(&e.w).get_draws_text().as_str(), P);
    assert!(bridge(&e.w).get_ticks().row_data(0).unwrap_or(false));
    // G-2: No letter, passphrase ab.
    let e2 = env("words-g2");
    press(&e2.w, texts::T4);
    to_result(&e2, &[], "ab");
    check_words_view(&e2, G2_WORDS, T22_NONE);
    // A words file the core cannot read: only S4-T27's form and T26.
    let e3 = env("words-unreadable");
    to_result(&e3, &["B", "D"], "");
    let path = e3.dir.join("out/root-1.words");
    std::fs::remove_file(&path).expect("remove");
    press(&e3.w, texts::T18);
    let nodes = common::dump(&e3.w);
    let want_prefix = format!("could not read {}: ", path.display());
    assert!(nodes.iter().any(|n| n.label.starts_with(&want_prefix)));
    assert!(
        !nodes
            .iter()
            .any(|n| n.label == texts::T19 || n.label == T21_BD)
    );
    let buttons: Vec<&str> = nodes
        .iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| n.label.as_str())
        .collect();
    assert_eq!(buttons, vec![texts::T26]);
    // The letters file (the G14 line's source) unreadable: the same form.
    let e4 = env("words-no-letters");
    to_result(&e4, &["B", "D"], "");
    let lpath = e4.dir.join("in/root-1.letters");
    std::fs::remove_file(&lpath).expect("remove");
    press(&e4.w, texts::T18);
    let nodes = common::dump(&e4.w);
    let want_prefix = format!("could not read {}: ", lpath.display());
    assert!(nodes.iter().any(|n| n.label.starts_with(&want_prefix)));
    assert!(
        !nodes
            .iter()
            .any(|n| n.label == texts::T19 || n.label == T21_BD)
    );
    // A words file that does not hold exactly 24 words (S4-10): S4-T27's form
    // with the reason "not a list of 24 words", no word, and T26 only.
    let mut g1: Vec<&str> = G1_WORDS.split(' ').collect();
    let short = g1[..23].join(" ");
    g1.push("abandon");
    let long = g1.join(" ");
    for (name, text) in [("23", short), ("25", long), ("0", String::new())] {
        let e5 = env(&format!("words-count-{name}"));
        to_result(&e5, &["B", "D"], "");
        let wpath = e5.dir.join("out/root-1.words");
        std::fs::write(&wpath, format!("{text}\n")).expect("write");
        press(&e5.w, texts::T18);
        let nodes = common::dump(&e5.w);
        let want = format!("could not read {}: not a list of 24 words", wpath.display());
        assert!(nodes.iter().any(|n| n.label == want), "{name} words");
        assert!(
            !nodes
                .iter()
                .any(|n| n.label == texts::T19 || n.label == T21_BD || n.label.starts_with("1. ")),
            "{name} words"
        );
        let buttons: Vec<&str> = nodes
            .iter()
            .filter(|n| n.role == AccessibleRole::Button)
            .map(|n| n.label.as_str())
            .collect();
        assert_eq!(buttons, vec![texts::T26], "{name} words");
    }
}

fn close_request(w: &SittingWindow) {
    w.window().dispatch_event(WindowEvent::CloseRequested);
}

fn key(w: &SittingWindow, k: Key) {
    w.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    w.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
}

#[test]
fn w14s4_close_asks() {
    // Raised over the words view (first: it runs cores, and a hidden window
    // ends the event loop `settle` runs): the question is shown in place of
    // the words, and S4-T30 shows the words view again as it was.
    {
        let e = env("close-words");
        to_result(&e, &["B", "D"], "");
        press(&e.w, texts::T18);
        assert!(has_label(&e.w, "1. anxiety"));
        close_request(&e.w);
        assert!(e.w.window().is_visible());
        assert!(has_label(&e.w, texts::T28));
        assert!(!has_label(&e.w, texts::T19) && !has_label(&e.w, "1. anxiety"));
        press(&e.w, texts::T30);
        assert!(!has_label(&e.w, texts::T28));
        assert!(has_label(&e.w, texts::T19) && has_label(&e.w, "24. elegant"));
    }
    // Each kind of input asks first.
    type Kind = (&'static str, fn(&Env));
    let kinds: [Kind; 8] = [
        // First: it runs a core, and a hidden window ends the event loop `settle` runs.
        ("pass", |e| {
            to_draws(e, &["B", "D"], PILLS, P);
            type_into(&e.w, pass_label(0), "x");
        }),
        ("box", |e| press(&e.w, "B")),
        ("none-box", |e| press(&e.w, texts::T4)),
        // Each text field alone asks (S4-12 **Closing asks first**: "text in any
        // field"), set on the bridge so no source or box is also held.
        ("draws-text", |e| bridge(&e.w).set_draws_text("H".into())),
        ("pass1-text", |e| bridge(&e.w).set_pass1("x".into())),
        ("pass2-text", |e| bridge(&e.w).set_pass2("x".into())),
        ("source", |e| {
            press(&e.w, "B");
            press_id(&e.w, "letters-next");
            press(&e.w, option(PILLS));
            // Only the picked source is left as input.
            press(&e.w, "B");
        }),
        ("draws", |e| {
            press(&e.w, "B");
            press_id(&e.w, "letters-next");
            press(&e.w, option(COINS));
            type_into(&e.w, draws_label(COINS), "H");
        }),
    ];
    for (name, make) in kinds {
        let e = env(&format!("close-{name}"));
        make(&e);
        close_request(&e.w);
        assert!(e.w.window().is_visible(), "{name}: window stays open");
        let nodes = common::dump(&e.w);
        let at = |l: &str| {
            nodes
                .iter()
                .position(|n| n.label == l)
                .unwrap_or_else(|| panic!("{name}: no {l}"))
        };
        assert!(
            at(texts::T28) < at(texts::T30) && at(texts::T30) < at(texts::T29),
            "{name}: order"
        );
        // Cancel keeps every field and the window; Enter and Escape choose it.
        let before = (
            bridge(&e.w).get_draws_text().to_string(),
            bridge(&e.w).get_source(),
            (0..16)
                .map(|i| bridge(&e.w).get_ticks().row_data(i).unwrap_or(false))
                .collect::<Vec<_>>(),
            bridge(&e.w).get_letters_ok(),
            bridge(&e.w).get_pass1().to_string(),
        );
        let after = |e: &Env| {
            (
                bridge(&e.w).get_draws_text().to_string(),
                bridge(&e.w).get_source(),
                (0..16)
                    .map(|i| bridge(&e.w).get_ticks().row_data(i).unwrap_or(false))
                    .collect::<Vec<_>>(),
                bridge(&e.w).get_letters_ok(),
                bridge(&e.w).get_pass1().to_string(),
            )
        };
        key(&e.w, Key::Return);
        assert!(e.w.window().is_visible());
        assert!(
            !has_label(&e.w, texts::T28),
            "{name}: Enter closes the question"
        );
        assert_eq!(before, after(&e));
        close_request(&e.w);
        key(&e.w, Key::Escape);
        assert!(e.w.window().is_visible());
        assert!(
            !has_label(&e.w, texts::T28),
            "{name}: Escape closes the question"
        );
        close_request(&e.w);
        press(&e.w, texts::T30);
        assert!(e.w.window().is_visible());
        assert!(
            !has_label(&e.w, texts::T28),
            "{name}: T30 closes the question"
        );
        assert_eq!(before, after(&e));
        // Close exits.
        close_request(&e.w);
        press(&e.w, texts::T29);
        assert!(!e.w.window().is_visible(), "{name}: T29 exits");
    }

    // No input: closing exits at once.
    let e = env("close-none");
    close_request(&e.w);
    assert!(!e.w.window().is_visible());
}

// monkey F2, FOLLOWUPS `monkey-f2-secret-field-length`: the passphrase fields
// take at most 100 characters (Unicode scalar values), refuse and clear a
// longer text with the length rule's text.
const PASS_LONG_TEXT: &str = "This is longer than this field takes: at most 100 characters. \
The field was cleared; nothing of it was kept.";

#[test]
fn password_length_sitting_passphrase_fields_take_100() {
    let e = env("pass-length");
    to_draws(&e, &["B", "D"], PILLS, P);
    for (i, held) in [
        (
            0,
            (|b: &SittingBridge| b.get_pass1().to_string()) as fn(&SittingBridge) -> String,
        ),
        (1, |b: &SittingBridge| b.get_pass2().to_string()),
    ] {
        let b = bridge(&e.w);
        type_into(&e.w, pass_label(i), &"a".repeat(100));
        assert_eq!(held(&b).chars().count(), 100, "field {i}: 100 kept");
        assert!(
            !has_label(&e.w, PASS_LONG_TEXT),
            "field {i}: no refusal at 100"
        );
        type_into(&e.w, pass_label(i), &"é".repeat(100));
        assert_eq!(held(&b), "é".repeat(100), "field {i}: 100 x é kept");
        assert!(
            !has_label(&e.w, PASS_LONG_TEXT),
            "field {i}: no refusal at 100 é"
        );
        type_into(&e.w, pass_label(i), &"a".repeat(101));
        assert_eq!(held(&b), "", "field {i}: 101 cleared");
        assert!(
            has_label(&e.w, PASS_LONG_TEXT),
            "field {i}: the rule's text"
        );
    }
}
