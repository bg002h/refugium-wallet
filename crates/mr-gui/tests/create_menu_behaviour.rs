//! Plan G8 (spec S4-4, S4-5): Build my own's pages on Slint's testing
//! backend. Each row builds the same state in a plain `CreateModel` and
//! checks the screen draws the texts that model returns.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create::menu::{self, Band, Offer};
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
    card.push("Remove refuge".into());
    all_shown(&app, &card);
}

#[test]
fn s4_editor_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    b.invoke_press_offer(0);
    b.invoke_open_path_editor(1, 1);
    let mut m = twin();
    assert!(m.open_step(3));
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = m.paths(r)[0];
    m.open_editor(p);
    use menu::path::EditorPart as E;
    let mut want = Vec::new();
    for part in m.editor_parts(p) {
        want.push(
            match part {
                E::People => "People:",
                E::Keys => "Keys needed",
                E::Units => "Waits counted in",
                E::DecayWait => "Wait before fewer keys are needed",
                E::Wait => "Wait after each deposit",
                E::NotBefore => "Not before",
            }
            .to_string(),
        );
    }
    want.push(m.editor_people_line(p));
    all_shown(&app, &want);
}

#[test]
fn s4p_people_on_screen() {
    let sc = script();
    let app = open_bmo(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    let mut m = twin();
    let _ = b.invoke_add_person();
    let new = m.add_person();
    m.tick_role(new, Role::Heir, true);
    let want = vec![
        m.person_title(new),
        m.people_gate().reason.unwrap_or_default(),
    ];
    for t in want.iter().filter(|t| !t.is_empty()) {
        assert!(has_label(&app, t), "the screen does not show {t:?}");
    }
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
