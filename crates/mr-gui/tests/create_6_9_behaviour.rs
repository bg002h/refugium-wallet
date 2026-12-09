//! Create steps 6 to 9 (the Create 6-9 spec and plan): the screen rows, on Slint's testing
//! backend over a scripted Core and the real `api::create`. Each test function carries its
//! TRACE row name.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use crate::menu_records;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, shows_line};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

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
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(m, v, &[a], PathKind::Multisig);
    add_path(m, v, &[b], PathKind::PrimaryHeir);
    m.type_keys_by_hand();
    for s in 0..m.seat_count() {
        assert!(!m.edit_key(s, menu_records::record(W[s % 7], s as u32)));
    }
    m.set_sibling_tick(true);
}

// ---- phase B rows ----------------------------------------------------------------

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
    // Step 7 (Build my own's Engrave) done: its ticks ticked through the screen, after step 6's
    // card check.
    assert!(b.invoke_open_step(6));
    b.invoke_toggle_card_check(true);
    assert!(b.invoke_open_step(7));
    settle(&app);
    assert_eq!(b.get_kicker(), "CREATE A REFUGIUM · STEP 7 OF 10");
    let rows: Vec<_> = b
        .get_engrave_groups()
        .iter()
        .flat_map(|g| g.rows.iter().collect::<Vec<_>>())
        .collect();
    assert!(!rows.is_empty());
    for r in rows {
        b.invoke_toggle_engraved(r.kit, r.string.clone(), true);
    }
    // Parts 1 and 4 through the model (no bridge callback for them before A4).
    installed.create.with_model(&app, |m| {
        for r in m.seed_rows() {
            m.set_seed_ticked(r.kit, &r.name, true);
        }
        m.set_end_choice(late::EndChoice::Wiped);
    });
    assert!(b.invoke_open_step(8), "step 8 opens once Engrave is done");
    settle(&app);
    assert_eq!(b.get_kicker(), "CREATE A REFUGIUM · STEP 8 OF 10");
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
    assert!(shows_line(&app, line), "the closing block is on step 8");
    by_role(&app, AccessibleRole::Button, "Read the closing result")
        .expect("the action is on step 8")
        .invoke_accessible_default_action();
    assert_eq!(pressed.get(), 1);
}

// ---- phase C rows: step 8 Register signers -----------------------------------------------

use refugium_view::create::late;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("c69-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

// ---- phase D rows: step 9 First address ------------------------------------------------

// ---- phase E: local settings (C9-11) -------------------------------------------------------

/// A fresh settings folder, given to the settings seam (`grid_round::set_settings_dir`).
fn settings_folder(name: &str) -> std::path::PathBuf {
    let d = temp_dir(name);
    mr_gui::grid_round::set_settings_dir(Some(d.clone()));
    d
}

const SET_ID: &str = "2137a84b584e5429a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718";

#[test]
fn c69_app_settings_file() {
    use mr_gui::app_settings as s;
    let dir = settings_folder("c69_app_settings_file");
    assert!(s::definitions(), "the default is On");
    assert!(!s::is_explained(SET_ID));
    s::set_definitions(false);
    s::mark_explained(SET_ID);
    assert!(s::is_explained(SET_ID));
    let text = std::fs::read_to_string(dir.join("app-settings")).expect("the file is written");
    let v: serde_json::Value = serde_json::from_str(&text).expect("UTF-8 JSON");
    let key = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(b"refugium-explained\n");
        h.update(SET_ID.as_bytes());
        h.finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    assert_eq!(
        v,
        json!({"v": 1, "definitions": false, "explained": [key]}),
        "the file's content"
    );
    assert_eq!(key.len(), 64);
    assert!(
        !text.contains(SET_ID),
        "the set id does not occur in the file"
    );
    assert!(!text.contains(&SET_ID[..8]), "nor a part of it");
    // An unparsable file reads as the defaults.
    std::fs::write(dir.join("app-settings"), "{ not json").unwrap();
    mr_gui::grid_round::set_settings_dir(Some(dir));
    assert!(s::definitions(), "defaults: On");
    assert!(!s::is_explained(SET_ID), "defaults: nothing explained");
}

#[test]
fn settings_keep_edits_from_another_open_window() {
    use mr_gui::app_settings as s;

    let dir = settings_folder("two_open_windows");
    assert!(s::definitions()); // This window has read its starting preferences.
    std::thread::spawn(move || {
        mr_gui::grid_round::set_settings_dir(Some(dir));
        s::set_dashboard_view("Register");
        s::mark_explained(SET_ID);
    })
    .join()
    .unwrap();
    s::set_paper(true);
    s::set_definitions(false);
    s::reset();
    assert_eq!(s::appearance(), ("Register".into(), true));
    assert!(s::is_explained(SET_ID));
    assert!(!s::definitions());
}

#[test]
fn simultaneous_windows_keep_each_explained_set() {
    use mr_gui::app_settings as s;
    let dir = settings_folder("simultaneous_windows");
    let start = std::sync::Barrier::new(4);
    std::thread::scope(|threads| {
        for i in 0..4 {
            let (dir, start) = (dir.clone(), &start);
            threads.spawn(move || {
                mr_gui::grid_round::set_settings_dir(Some(dir));
                let id = format!("set-{i}");
                assert!(!s::is_explained(&id));
                start.wait();
                s::mark_explained(&id);
            });
        }
    });
    s::reset();
    for i in 0..4 {
        assert!(s::is_explained(&format!("set-{i}")));
    }
}

#[test]
fn c69p_e_settings_file_io() {
    use mr_gui::app_settings as s;
    // Written .tmp, flush, rename: the file is whole and no .tmp is left.
    let dir = settings_folder("c69p_e_settings_file_io");
    s::set_definitions(false);
    assert!(dir.join("app-settings").is_file());
    assert!(
        !dir.join("app-settings.tmp").exists(),
        "the .tmp was renamed"
    );
    // The file is read at start: Off survives a restart.
    mr_gui::grid_round::set_settings_dir(Some(dir.clone()));
    assert!(!s::definitions(), "Off survives a restart");
    // A file that does not parse reads as the defaults and is replaced at the next write.
    std::fs::write(dir.join("app-settings"), [0xff, 0xfe, 0x00]).unwrap();
    mr_gui::grid_round::set_settings_dir(Some(dir.clone()));
    assert!(s::definitions(), "defaults");
    s::set_definitions(false);
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("app-settings")).unwrap()).unwrap();
    assert_eq!(v["v"], 1, "replaced at the next write");
    assert_eq!(v["definitions"], false);
    // With no folder nothing is written and the state lives in memory.
    mr_gui::grid_round::set_settings_dir(None);
    s::set_definitions(false);
    s::mark_explained(SET_ID);
    assert!(!s::definitions());
    assert!(s::is_explained(SET_ID));
    assert!(!dir.join("app-settings.none").exists());
    // An unwritable folder shows no error (a file stands where the folder should be).
    let blocker = temp_dir("c69p_e_settings_file_io_blocker").join("a-file");
    std::fs::write(&blocker, "x").unwrap();
    mr_gui::grid_round::set_settings_dir(Some(blocker.join("inside")));
    s::set_definitions(false);
    assert!(!s::definitions(), "the choice applies for the session");
    assert!(!blocker.join("inside").exists());
}
