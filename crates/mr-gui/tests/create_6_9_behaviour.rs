//! Create steps 6 to 9 (the Create 6-9 spec and plan): the screen rows, on Slint's testing
//! backend over a scripted Core and the real `api::create`. Each test function carries its
//! TRACE row name.
#![allow(clippy::unwrap_used, clippy::expect_used)]
// Only the imported sitting fixture uses Unix-only helpers. Keep the independent rows portable.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::by_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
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
    common::keep_create(&installed.create);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    (app, installed)
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

/// UI §8.3's example, minted through the screens' callbacks.
fn minted_preset(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = open_create(sc);
    common::plane_preset_example(&app, &installed.create);
    let b = app.global::<CreateBridge>();
    settle(&app);
    assert!(b.invoke_open_step(5));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    (app, installed)
}

// ---- phase B rows ----------------------------------------------------------------

// ---- phase C rows: step 8 Register signers -----------------------------------------------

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

#[test]
fn s2_red_kit_qr_encodes_the_record_text() {
    use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let rows = b.get_public_kit_rows();
    assert!(rows.row_count() > 0);
    for r in rows.iter() {
        let v = r.value.as_str();
        let img = b.invoke_kit_qr(r.value.clone());
        let mut scratch = vec![0u8; Version::MAX.buffer_len()];
        scratch[..v.len()].copy_from_slice(v.as_bytes());
        let mut out = vec![0u8; scratch.len()];
        let code = QrCode::encode_binary(
            &mut scratch,
            v.len(),
            &mut out,
            QrCodeEcc::Medium,
            Version::MIN,
            Version::MAX,
            None,
            true,
        )
        .unwrap();
        let w = (code.size() + 8) as u32;
        assert_eq!(img.size().width, w, "QR size for {v}");
        let px = img.to_rgb8().unwrap();
        for (i, p) in px.as_slice().iter().enumerate() {
            let x = (i as u32 % w) as i32 - 4;
            let y = (i as u32 / w) as i32 - 4;
            let want = if code.get_module(x, y) { 0 } else { 255 };
            assert_eq!(p.r, want, "QR module ({x},{y}) of {v}");
        }
        assert_eq!(img.size().height, w, "QR height for {v}");
        assert_eq!(px.as_slice().len(), (w * w) as usize);
    }
    // the shown text file holds the same records
    let text = b.get_public_kit_text();
    for r in rows.iter() {
        assert!(text.contains(r.value.as_str()), "{}", r.value);
    }
}

#[test]
fn s2_red_leaving_create_closes_the_open_kit_and_its_readback() {
    use mr_gui::ui::KitReadbackBridge;
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let read = app.global::<KitReadbackBridge>();
    assert!(b.get_public_kit_open());
    assert!(read.get_kit_records().row_count() > 0);
    app.global::<ShellBridge>().invoke_navigate(Route::Node);
    settle(&app);
    assert!(
        !b.get_public_kit_open(),
        "kit stayed open after leaving Create"
    );
    assert_eq!(
        read.get_kit_records().row_count(),
        0,
        "readback rows survive"
    );
    assert_eq!(b.get_public_kit_text().as_str(), "");
}

#[test]
fn s2_red_editing_the_wallet_closes_the_open_kit() {
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    assert!(b.get_public_kit_open());
    let a = Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_set_name(a, "Renamed".into());
    settle(&app);
    assert!(
        !b.get_public_kit_open(),
        "kit of the old mint stayed open after an edit"
    );
    assert_eq!(b.get_public_kit_text().as_str(), "");
}

#[test]
fn walk1205_p2_kit_file_name_drops_the_repeated_token() {
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let path = b.get_public_kit_file();
    let name = std::path::Path::new(path.as_str())
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    let rest = name
        .strip_prefix("public-kit-")
        .and_then(|r| r.strip_suffix(".txt"))
        .unwrap_or_else(|| panic!("unexpected file name {name}"));
    let (set, tail) = rest.split_once('-').unwrap();
    assert_eq!(set.len(), 16, "{name}");
    assert_eq!(tail, "creator", "{name}");
}

/// Pw43 (DS-22, 3.3.3): every walk screen carries Skip; each of a seed's screens carries Back
/// and Skip. The buttons are the page's own, pressed through the real `walk-press` callback.
#[test]
fn open_walk_screens_have_skip_and_back() {
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    let (input, record) = common::walk_bytes(&refugium_view::create::walk::Walk::new(
        common::walk_test_input(),
    ));
    installed
        .create
        .with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    let buttons = |app: &AppWindow| -> Vec<String> {
        let b = app.global::<CreateBridge>();
        Model::iter(&b.get_walk_buttons())
            .map(|s| s.to_string())
            .collect()
    };
    let index = |app: &AppWindow, name: &str| -> i32 {
        i32::try_from(
            buttons(app)
                .iter()
                .position(|l| l == name)
                .unwrap_or_else(|| panic!("no {name} button among {:?}", buttons(app))),
        )
        .unwrap()
    };
    // The scripted node is connected: the walk starts at Signing devices, which carries Skip.
    assert_eq!(b.get_walk_title().as_str(), "Signing devices");
    assert!(
        buttons(&app).contains(&"Skip".to_owned()),
        "Signing devices"
    );
    // Seed A's screens: press the first device row's Load and register, then walk its screens.
    let load = Model::iter(&b.get_walk_rows())
        .next()
        .and_then(|r| Model::iter(&r.buttons).position(|l| l == "Load and register"))
        .expect("seed A's row offers Load and register");
    b.invoke_walk_press(0, i32::try_from(load).unwrap());
    // Four screens; the fifth, "registered", shows only for a device that is counted.
    for step in 0..4 {
        let seen = buttons(&app);
        assert!(
            seen.contains(&"Skip".to_owned()),
            "seed screen {step}: {seen:?}"
        );
        assert!(
            seen.contains(&"Back".to_owned()),
            "seed screen {step}: {seen:?}"
        );
        b.invoke_walk_press(-1, index(&app, "Skip"));
    }
    // Back at Signing devices, Skip moves on: Test receive and spend carries Skip too.
    b.invoke_walk_press(-1, index(&app, "Skip"));
    assert_eq!(b.get_walk_title().as_str(), "Test receive and spend");
    assert!(
        buttons(&app).contains(&"Skip".to_owned()),
        "Test receive and spend"
    );
}

// ---- RW-2 walk gaps 2a-2c on the screens ---------------------------------------------------

fn walk_texts(app: &AppWindow) -> (String, Vec<String>) {
    let b = app.global::<CreateBridge>();
    (
        b.get_walk_text().to_string(),
        Model::iter(&b.get_walk_buttons())
            .map(|s| s.to_string())
            .collect(),
    )
}

/// Gap 2a: connected, OP-ADDR asks the node and epoch path for the first address (a tip read
/// reaches the node) and shows its answer, an address or the line the read ended with, in
/// place of "Reading this address from your node."
#[test]
fn rw2_gap2a_gui_op_addr_reads_the_address_through_the_node() {
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    // The finish run would take the scripted tip reply; this row is about OP-ADDR's read.
    installed.create.hold_finish(&app, true);
    let b = app.global::<CreateBridge>();
    let mut input = common::walk_test_input();
    input.refuges[0].first_address = String::new();
    let walk = refugium_view::create::walk::Walk::new(input);
    let (input, record) = common::walk_bytes(&walk);
    installed
        .create
        .with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    // Core's own derivation of index 0: it differs from mr's, so the page shows T-RH-05 in the
    // address's place (the read ran through the epoch, export and Core steps to the end).
    sc.reply(Method::DeriveAddresses, json!(["tb1qcorederivation"]));
    let load = Model::iter(&b.get_walk_rows())
        .next()
        .and_then(|r| Model::iter(&r.buttons).position(|l| l == "Load and register"))
        .expect("seed A's row offers Load and register");
    b.invoke_walk_press(0, i32::try_from(load).unwrap());
    let before = sc
        .calls()
        .iter()
        .filter(|m| **m == Method::GetBlockchainInfo)
        .count();
    // OP-LOAD, OP-FP, OP-REG: Skip each, to OP-ADDR.
    for _ in 0..3 {
        let skip = walk_texts(&app).1.iter().position(|l| l == "Skip").unwrap();
        b.invoke_walk_press(-1, i32::try_from(skip).unwrap());
    }
    settle(&app);
    let (text, buttons) = walk_texts(&app);
    assert!(!text.contains("Connect to your node"), "connected: {text}");
    assert_ne!(
        text, "Reading this address from your node.",
        "the read ended"
    );
    assert_eq!(
        text,
        refugium_view::balance::texts::disagree_for(&common::walk_test_input().refuges[0].name, 0),
        "Core's derivation differs: T-RH-05, not an address"
    );
    let after = sc
        .calls()
        .iter()
        .filter(|m| **m == Method::GetBlockchainInfo)
        .count();
    assert!(
        after > before,
        "the read reached the node: {before} -> {after}"
    );
    assert!(
        buttons.contains(&"Skip".to_owned()) && buttons.contains(&"Back".to_owned()),
        "{buttons:?}"
    );
}

/// Review s1 I-4 / s2 I-1: OP-REG's two controls. "Save the registration file…" opens the save
/// dialog at `<name>.json` and writes mr's policy file (byte-equal to the model's file for the
/// refuge); "Show it as a QR code" shows a QR that decodes to the same bytes.
#[test]
fn rw2_op_reg_gui_saves_the_file_and_shows_its_qr() {
    use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    let (input, record) = common::walk_bytes(&refugium_view::create::walk::Walk::new(
        common::walk_test_input(),
    ));
    installed
        .create
        .with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    let b = app.global::<CreateBridge>();
    // Signing devices, then into a seed's screens up to OP-REG.
    let press = |name: &str| {
        let i = walk_texts(&app)
            .1
            .iter()
            .position(|l| l == name)
            .unwrap_or_else(|| panic!("no {name} among {:?}", walk_texts(&app).1));
        b.invoke_walk_press(-1, i32::try_from(i).unwrap());
        settle(&app);
    };
    let (row, load) = Model::iter(&b.get_walk_rows())
        .enumerate()
        .find_map(|(i, r)| {
            Model::iter(&r.buttons)
                .position(|l| l.starts_with("Register") || l.starts_with("Load"))
                .map(|p| (i, p))
        })
        .expect("a row offers Register or Load and register");
    b.invoke_walk_press(i32::try_from(row).unwrap(), i32::try_from(load).unwrap());
    while !walk_texts(&app)
        .1
        .contains(&"Save the registration file…".to_owned())
    {
        press("Skip");
    }
    let want = installed
        .create
        .with_model(&app, |m| m.walk_registration_file(0))
        .expect("the file");
    // Save: the dialog opens at the file's name; Save writes the file's bytes.
    press("Save the registration file…");
    let path = std::path::PathBuf::from(b.get_save_path().to_string());
    assert_eq!(
        path.file_name().unwrap().to_str().unwrap(),
        want.file_name,
        "the dialog's name"
    );
    let dir = temp_dir("opreg_save");
    let target = dir.join(&want.file_name);
    b.set_save_path(target.display().to_string().into());
    b.invoke_save();
    settle(&app);
    assert_eq!(std::fs::read(&target).unwrap(), want.bytes);
    // QR: modules equal an independent encoding of the same bytes.
    press("Show it as a QR code");
    let v = std::str::from_utf8(&want.bytes).unwrap();
    let mut scratch = vec![0u8; Version::MAX.buffer_len()];
    scratch[..v.len()].copy_from_slice(v.as_bytes());
    let mut out = vec![0u8; scratch.len()];
    let code = QrCode::encode_binary(
        &mut scratch,
        v.len(),
        &mut out,
        QrCodeEcc::Medium,
        Version::MIN,
        Version::MAX,
        None,
        true,
    )
    .unwrap();
    let img = b.get_walk_qr();
    let w = (code.size() + 8) as u32;
    assert_eq!(img.size().width, w, "QR size");
    let px = img.to_rgb8().unwrap();
    for (i, p) in px.as_slice().iter().enumerate() {
        let x = (i as u32 % w) as i32 - 4;
        let y = (i as u32 / w) as i32 - 4;
        let shade = if code.get_module(x, y) { 0 } else { 255 };
        assert_eq!(p.r, shade, "QR module ({x},{y})");
    }
}

/// Another wallet in the same window: the place in the seed's screens and the registration file's
/// QR of the wallet before it are gone. Shown under the next wallet's page, that QR registers the
/// wrong wallet on the device.
#[test]
fn rw_walk_next_wallet_shows_no_code_or_place_of_the_one_before() {
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    installed.create.hold_finish(&app, true);
    let b = app.global::<CreateBridge>();
    let open_walk = |name: &str| {
        let mut input = common::walk_test_input();
        input.refuges[0].name = name.to_owned();
        let (input, record) = common::walk_bytes(&refugium_view::create::walk::Walk::new(input));
        installed
            .create
            .with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    };
    open_walk("Savings");
    let press = |name: &str| {
        let i = walk_texts(&app)
            .1
            .iter()
            .position(|l| l == name)
            .unwrap_or_else(|| panic!("no {name} among {:?}", walk_texts(&app).1));
        b.invoke_walk_press(-1, i32::try_from(i).unwrap());
        settle(&app);
    };
    let load = Model::iter(&b.get_walk_rows())
        .next()
        .and_then(|r| Model::iter(&r.buttons).position(|l| l == "Load and register"))
        .expect("seed A's row offers Load and register");
    b.invoke_walk_press(0, i32::try_from(load).unwrap());
    press("Skip");
    press("Skip");
    press("Show it as a QR code");
    assert!(b.get_walk_qr().size().width > 0, "the first wallet's code");

    let s = app.global::<mr_gui::ui::SaveLoadBridge>();
    s.invoke_start_create();
    settle(&app);
    s.invoke_open_question_close();
    settle(&app);
    assert!(!b.get_walk_open(), "the first wallet's work ended");

    open_walk("Second wallet");
    settle(&app);
    assert_eq!(b.get_walk_qr().size().width, 0, "no code of another wallet");
    assert_eq!(b.get_walk_title().as_str(), "Signing devices");
    assert!(
        b.get_walk_rows().row_count() > 0,
        "the next wallet's walk starts at its devices, not inside a seed: {:?}",
        walk_texts(&app)
    );
}

/// Gap 2b: "Connect" on the walk's node screen runs the existing node-connect path (the node
/// sees a connect call); with the node connected the screen is not shown.
#[cfg(unix)]
#[test]
fn rw2_gap2b_gui_connect_runs_the_node_connect_path() {
    let sc = script();
    let (app, installed) = app_with(&sc);
    // No start-up connect: the window has no node, so the walk opens at its node screen.
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    // MOH A2: this window kept no Create handle for `blank_start`, so the fresh model is made here.
    installed
        .create
        .with_model(&app, |m| *m = refugium_view::create::CreateModel::new());
    installed
        .create
        .with_model(&app, |m| common::imported::import_example(m, "gap2b"));
    settle(&app);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_walk_title().as_str(), "Connect your node");
    let connect = walk_texts(&app)
        .1
        .iter()
        .position(|l| l == "Connect")
        .expect("the node screen's Connect");
    let before = sc.calls().len();
    b.invoke_walk_press(-1, i32::try_from(connect).unwrap());
    settle(&app);
    assert!(
        sc.calls().len() > before,
        "the connect path reached the node"
    );
}
