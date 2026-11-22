//! Create steps 6 to 9 (the Create 6-9 spec and plan): the screen rows, on Slint's testing
//! backend over a scripted Core and the real `api::create`. Each test function carries its
//! TRACE row name.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

#[path = "../../refugium-view/tests/support/menu_records.rs"]
mod menu_records;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label, shows_line};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::seeds::Make;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

/// A Connect that gives Synced, then one Mint tip read that passes.
fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
}

fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
}

/// The window and its handles.
fn app_with(sc: &ScriptedCore) -> (AppWindow, Installed) {
    init();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    app.show().unwrap();
    (app, installed)
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no job and no mr call runs.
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
    assert!(!busy(app), "a job or an mr call did not end");
}

/// Start up (a Connect that gives Synced), then open the round's Create.
fn open_create(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = app_with(sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(app.global::<NodeBridge>().get_state_name(), "Synced");
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    (app, installed)
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

/// UI §8.3's example, minted through the screens' callbacks.
fn minted_preset(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = open_create(sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    (app, installed)
}

fn person(m: &mut CreateModel, name: &str, roles: &[Role]) -> RowId {
    let id = m.add_person();
    m.set_person_name(id, name);
    for r in roles {
        m.tick_role(id, *r, true);
    }
    id
}

fn add_path(m: &mut CreateModel, r: RefugeId, ticked: &[RowId], kind: PathKind) {
    m.open_picker(r);
    for t in ticked {
        m.picker_tick(*t, true);
    }
    m.picker_choose(kind);
    m.picker_add().expect("the path is added");
}

/// Build my own, ready to Mint: Alice (Creator) and Bob (Heir), one Vault refuge with Alice's
/// Multisig and Bob as Primary heir, every key a record.
fn bmo_ready(m: &mut CreateModel) {
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    assert!(m.choose_build_my_own());
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(m, v, &[a], PathKind::Multisig);
    add_path(m, v, &[b], PathKind::PrimaryHeir);
    for s in m.build_seeds() {
        m.set_seed_make(s, Make::Record);
    }
    for s in 0..m.seat_count() {
        assert!(!m.edit_key(s, menu_records::record(W[s % 7], s as u32)));
    }
    m.set_sibling_tick(true);
    for c in m.first_word_checks() {
        m.set_first_word_tick(c.letter, true);
    }
}

// ---- phase B rows ----------------------------------------------------------------

#[test]
fn c69_engrave_list() {
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    assert!(b.invoke_open_step(6));
    settle(&app);
    assert_eq!(b.get_kicker(), "STEP 6 OF 9");
    assert_eq!(b.get_page_title(), "Engrave");
    assert!(shows_line(&app, b.get_page_intro().as_str()));
    // One group per kit, in kit order; a row per MR1 and MK1 string; none for MS1.
    let groups: Vec<_> = b.get_engrave_groups().iter().collect();
    let titles: Vec<String> = groups.iter().map(|g| g.title.to_string()).collect();
    assert_eq!(titles, ["Ann's kit", "Ben's kit"]);
    for g in &groups {
        let rows: Vec<String> = g.rows.iter().map(|r| r.title.to_string()).collect();
        assert_eq!(
            rows,
            [
                format!("{}, card string 1 of 1", g.title),
                format!(
                    "{}, key {}, string 1 of 2",
                    g.title,
                    if g.title.starts_with("Ann") { "P" } else { "B" }
                ),
                format!(
                    "{}, key {}, string 2 of 2",
                    g.title,
                    if g.title.starts_with("Ann") { "P" } else { "B" }
                ),
            ]
        );
        assert!(g.rows.iter().all(|r| !r.string.contains(' ')));
    }
    // Each tick's accessible name is "<title>, Engraved"; T-CE-04 stands under the list.
    for g in &groups {
        for r in g.rows.iter() {
            let name = format!("{}, Engraved", r.title);
            let tick = by_role(&app, AccessibleRole::Checkbox, &name)
                .unwrap_or_else(|| panic!("no tick {name:?}"));
            assert_eq!(tick.accessible_checked(), Some(false));
        }
    }
    assert!(has_label(
        &app,
        "Seed plates (MS1) are not listed: each is engraved where its seed is made."
    ));
    // Pressing a tick ticks the model's row; step 6's last tick opens step 7.
    let first = by_role(
        &app,
        AccessibleRole::Checkbox,
        "Ann's kit, card string 1 of 1, Engraved",
    )
    .unwrap();
    first.invoke_accessible_default_action();
    settle(&app);
    let again = by_role(
        &app,
        AccessibleRole::Checkbox,
        "Ann's kit, card string 1 of 1, Engraved",
    )
    .unwrap();
    assert_eq!(again.accessible_checked(), Some(true));
    assert!(!b.invoke_open_step(7), "step 7 waits for the other ticks");
}

#[test]
fn c69_closing_bmo_block() {
    let sc = script();
    let (app, installed) = open_create(&sc);
    installed.create.with_model(&app, bmo_ready);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    // Step 7 (Build my own's Engrave) done: its ticks ticked through the screen.
    assert!(b.invoke_open_step(6));
    assert!(b.invoke_open_step(7));
    settle(&app);
    assert_eq!(b.get_kicker(), "STEP 7 OF 10");
    let rows: Vec<_> = b
        .get_engrave_groups()
        .iter()
        .flat_map(|g| g.rows.iter().collect::<Vec<_>>())
        .collect();
    assert!(!rows.is_empty());
    for r in rows {
        b.invoke_toggle_engraved(r.kit, r.string.clone(), true);
    }
    assert!(b.invoke_open_step(8), "step 8 opens once Engrave is done");
    settle(&app);
    assert_eq!(b.get_kicker(), "STEP 8 OF 10");
    assert_eq!(b.get_page_title(), "Closing sitting");
    // The W2 closing block of step 6 is drawn on step 8 as well, from the same bridge data (a
    // records-only card has no sitting, so the data is set here, after the last redraw), and its
    // action goes to the one `closing-do` callback.
    let line = "W2-C-01 stands in for the closing check's first line.";
    b.set_closing_lines(slint::ModelRc::new(slint::VecModel::from(vec![
        slint::SharedString::from(line),
    ])));
    b.set_closing_action("Read the closing result".into());
    let pressed = Rc::new(std::cell::Cell::new(0));
    let p = pressed.clone();
    b.on_closing_do(move || p.set(p.get() + 1));
    i_slint_backend_testing::mock_elapsed_time(10);
    assert!(shows_line(&app, line), "the closing block is on step 8");
    by_role(&app, AccessibleRole::Button, "Read the closing result")
        .expect("the action is on step 8")
        .invoke_accessible_default_action();
    assert_eq!(pressed.get(), 1);
}
