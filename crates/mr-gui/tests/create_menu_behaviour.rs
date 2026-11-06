//! Plan G8 (spec S4-4, S4-5): Build my own's pages on Slint's testing
//! backend. Each row builds the same state in a plain `CreateModel` and
//! checks the screen draws the texts that model returns.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create::menu::path::{EDITOR_PEOPLE_HINT, NB_LOCKED_HINT, PathId, PathKind};
use refugium_view::create::menu::{self, Band, Offer};
use refugium_view::create::{ADD_PARTICIPANT, HEIR_MODE_LABEL, PEOPLE_INSTRUCTION};
use refugium_view::create::{CreateModel, Role};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

fn now() -> u64 {
    SystemClock.now()
}

fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

fn settle(app: &AppWindow) {
    let busy = |a: &AppWindow| {
        a.global::<NodeBridge>().get_job_running() || a.global::<RoundBridge>().get_mr_running() > 0
    };
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let still = weak.upgrade().is_some_and(|a| busy(&a));
        if !still || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
}

/// Open the round's Create and choose Build my own.
fn open_bmo(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a setup").invoke_accessible_default_action();
    let _ = app.global::<ShellBridge>().get_route();
    app.global::<CreateBridge>()
        .invoke_choose_preset(menu::BMO_CARD.into());
    app
}

fn twin() -> CreateModel {
    let mut m = CreateModel::new();
    assert!(m.choose_build_my_own());
    m
}

fn all_shown(app: &AppWindow, texts: &[String]) {
    for t in texts {
        assert!(!t.is_empty(), "an empty expected text matches any screen");
        assert!(has_label(app, t), "the screen does not show {t:?}");
    }
}

#[test]
fn s4_plane_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    let mut m = twin();
    assert!(m.open_step(3));
    let mut want: Vec<String> = vec![
        menu::AXIS_ABOVE.into(),
        menu::AXIS_BELOW.into(),
        menu::W22_WARNING.into(),
        menu::ADD_REFUGE_HERE.into(),
    ];
    for band in Band::ALL {
        want.push(band.title().into());
        want.push(band.caption().into());
        for o in band.offers() {
            want.push(m.offer_label(*o).unwrap());
        }
    }
    all_shown(&app, &want);
    // An offer adds a refuge with its first path: the card, its path row and buttons.
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = m.paths(r)[0];
    let mut card = vec![
        m.path_row(p),
        "Refuge name".to_string(),
        "Edit".into(),
        "Remove".into(),
    ];
    card.push(m.add_path_label(r).into());
    card.push(m.remove_refuge_spoken(r));
    all_shown(&app, &card);
}

/// The top of the first element labelled `t`.
fn top(app: &AppWindow, t: &str) -> f32 {
    ElementHandle::find_by_accessible_label(app, t)
        .next()
        .unwrap_or_else(|| panic!("the screen does not show {t:?}"))
        .absolute_position()
        .y
}

/// Press the `nth` element (from 0) labelled `label`.
fn click(app: &AppWindow, label: &str, nth: usize) {
    ElementHandle::find_by_accessible_label(app, label)
        .nth(nth)
        .unwrap_or_else(|| panic!("no element {nth} labelled {label:?}"))
        .invoke_accessible_default_action();
}

/// The editor's labels for path `p`, in its parts' order (S4-5 "The path editor", items 1-6).
fn editor_labels(m: &CreateModel, p: PathId) -> Vec<String> {
    use menu::path::EditorPart as E;
    let decaying = m.path_kind(p) == Some(PathKind::Decaying);
    let mut v: Vec<String> = Vec::new();
    for part in m.editor_parts(p) {
        match part {
            E::People => v.push(m.editor_people_line(p)),
            E::Keys if decaying => {
                v.push("Keys needed at first".into());
                v.push("Keys needed after the wait".into());
            }
            E::Keys => v.push("Keys needed".into()),
            E::Units => v.push("Waits counted in".into()),
            E::DecayWait => v.push("Wait before fewer keys are needed".into()),
            E::Wait => v.push("Wait after each deposit".into()),
            E::NotBefore => v.push("Not before".into()),
        }
    }
    v
}

/// Each label drawn, each below the one before.
fn in_order(app: &AppWindow, labels: &[String]) {
    all_shown(app, labels);
    let ys: Vec<f32> = labels.iter().map(|t| top(app, t)).collect();
    assert!(
        ys.windows(2).all(|w| w[0] < w[1]),
        "the editor's parts are out of order: {labels:?} at {ys:?}"
    );
}

#[test]
fn s4_editor_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    let mut m = twin();
    // Step 2: an Heir row (for the Secondary heir path below).
    assert!(b.invoke_open_step(2));
    assert!(m.open_step(2));
    let hid = b.invoke_add_person();
    let h = m.add_person();
    b.invoke_tick_role(hid, 2, true);
    m.tick_role(h, Role::Heir, true);
    // Step 3: Everyday's path, its editor open.
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = m.paths(r)[0];
    b.invoke_open_path_editor(1, 1);
    m.open_editor(p);
    in_order(&app, &editor_labels(&m, p));
    all_shown(&app, &[EDITOR_PEOPLE_HINT.into(), "Done".into()]);
    // A Secondary heir path in a Vault refuge, through the picker.
    click(&app, menu::ADD_REFUGE_HERE, 2);
    let v = m.add_refuge(Band::Vault).unwrap();
    click(&app, menu::ADD_FIRST_PATH, 0);
    m.open_picker(v);
    let title = m.person_title(h);
    click(&app, &title, 0);
    m.picker_tick(h, true);
    click(&app, PathKind::SecondaryHeir.label(), 0);
    m.picker_choose(PathKind::SecondaryHeir);
    click(&app, "Add this path", 0);
    let s = m.picker_add().unwrap();
    b.invoke_open_path_editor(2, 1);
    m.open_editor(s);
    assert!(m.nb_locked(s));
    in_order(&app, &editor_labels(&m, s));
    all_shown(&app, &[NB_LOCKED_HINT.into()]);
    // Its Not before box: drawn ticked and disabled, and a press leaves it ticked.
    let nb = || {
        ElementHandle::find_by_accessible_label(&app, "Not before")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Checkbox))
            .expect("the Not before box")
    };
    assert_eq!(nb().accessible_checked(), Some(true));
    assert_eq!(nb().accessible_enabled(), Some(false));
    nb().invoke_accessible_default_action();
    assert_eq!(nb().accessible_checked(), Some(true));
}

#[test]
fn s4p_people_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    let mut m = twin();
    assert!(m.open_step(2));
    // The page's own texts (S4-3), not today's.
    all_shown(
        &app,
        &[
            menu::BMO_INTRO_2.into(),
            menu::BMO_PEOPLE_INSTRUCTION.into(),
            menu::ROLES_LABEL.into(),
            menu::ADD_PERSON.into(),
        ],
    );
    for today in [PEOPLE_INSTRUCTION, ADD_PARTICIPANT] {
        assert!(!has_label(&app, today), "today's {today:?} is shown");
    }
    // "Add a person" adds a row with no role: its title, the gate in the bar, its notice.
    let id = b.invoke_add_person();
    let new = m.add_person();
    let reason = m.people_gate().reason.expect("a row with no role holds the gate");
    let mut want = vec![m.person_title(new)];
    want.extend(m.person_notices(new));
    all_shown(&app, &want);
    assert_eq!(b.get_bar_reason().as_str(), reason);
    // Four role checkboxes on each of the two rows.
    let boxes = |label: &str| -> Vec<ElementHandle> {
        ElementHandle::find_by_accessible_label(&app, label)
            .filter(|e| e.accessible_role() == Some(AccessibleRole::Checkbox))
            .collect()
    };
    for role in Role::ALL {
        assert_eq!(boxes(role.label()).len(), 2, "{} boxes", role.label());
    }
    // Ticking Heir: the row's title, its heir card choice, no gate.
    b.invoke_tick_role(id, 2, true);
    m.tick_role(new, Role::Heir, true);
    assert_eq!(m.people_gate().reason, None);
    all_shown(&app, &[m.person_title(new), HEIR_MODE_LABEL.into()]);
    assert_eq!(b.get_bar_reason().as_str(), "");
    let ticked = boxes(Role::Heir.label())
        .iter()
        .filter(|e| e.accessible_checked() == Some(true))
        .count();
    assert_eq!(ticked, 1);
}

/// Alice's Everyday refuge on both sides: a seed with one seat.
fn one_seed_state(app: &AppWindow) -> CreateModel {
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    b.invoke_press_offer(0);
    let mut m = twin();
    assert!(m.open_step(3));
    m.offer_press(Offer::Everyday).unwrap();
    m
}

#[test]
fn s4p_seeds_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let mut m = one_seed_state(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    assert!(m.open_step(4));
    // One block per seed: its title, "Letter", the help; the key field's label.
    let mut want: Vec<String> = vec!["Letter".into(), m.seed_letter_help().into()];
    for s in m.build_seeds() {
        want.push(m.seed_title(s));
    }
    want.push(refugium_view::create::KEY_RECORD_LABEL.into());
    all_shown(&app, &want);
    // A letter pressed on seed 1 reaches the model: step 5's first-word check names it.
    let s = m.build_seeds()[0];
    assert!(m.set_seed_letter(s, 'B'));
    b.invoke_set_seed_letter(1, "B".into());
    assert!(b.invoke_open_step(5));
    assert!(m.open_step(5));
    let checks: Vec<String> = m.first_word_checks().into_iter().map(|c| c.label).collect();
    assert!(!checks.is_empty());
    all_shown(&app, &checks);
}

#[test]
fn s4p_mint_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let mut m = one_seed_state(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    assert!(m.open_step(5));
    let sum = m
        .mint_summary(refugium_view::dashboard::format::Dating::Unknown)
        .expect("a summary before Mint");
    let mut want: Vec<String> = vec!["What Mint makes".into(), sum.kits.clone()];
    for r in &sum.refuges {
        want.push(r.name.clone());
        want.extend(r.rows.iter().cloned());
    }
    for row in &sum.rows {
        want.push(row.seat.clone());
        want.push(row.held_by.clone());
    }
    want.extend(sum.heirs.iter().cloned());
    assert!(!sum.refuges.is_empty());
    all_shown(&app, &want);
}
