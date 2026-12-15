//! MOH (minimal owner-heir journey) restore screens on Slint's testing backend, over a
//! scripted Core (rw-restore lane; its own file so the create lane's moh_gui.rs merges cleanly).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, shows_line};
use i_slint_backend_testing::AccessibleRole;
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

fn app_with(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

fn settle(app: &AppWindow) {
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let busy = weak.upgrade().is_some_and(|a| {
            a.global::<NodeBridge>().get_job_running()
                || a.global::<RoundBridge>().get_mr_running() != 0
        });
        if !busy || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
}

/// Start up (a Connect that gives Synced), then open Restore from the start screen.
fn open_restore() -> AppWindow {
    let sc = ScriptedCore::new().synced(SystemClock.now());
    let app = app_with(&sc);
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Restore);
    app
}

#[test]
fn moh_r3_never_scan_root_or_seed_line() {
    let app = open_restore();
    // Shown from the first frame with an empty field, before any scan.
    assert!(shows_line(
        &app,
        "Never scan a page titled ROOT or SEED here: this computer is online."
    ));
    assert!(shows_line(
        &app,
        "Scan each QR code on your kit's wallet restore page, or type the string under it."
    ));
}

// ---- W13: R4 Watch with A5, the month line, no More --------------------------------

const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const CHECKED: &str = "mr checked the Refugium plate, the key plates and every seat.";
const N: &str = "watch-2137a84b";
const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

fn usable(txcount: u64) -> serde_json::Value {
    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": txcount,
            "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } })
}

/// A Connect that gives Synced, the Check's tip read, then Watch's run on a new wallet with the
/// scan start at the signet floor, block 300,000 (R4: no birth, no month).
fn watch_script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    sc.reply(Method::CreateWallet, json!({ "name": N, "warning": "" }));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    sc.reply(Method::GetBlockHash, json!(format!("{:064x}", 300_000)));
    sc.reply(
        Method::GetBlockHeader,
        json!({ "height": 300_000, "mediantime": TIP_TIME - 24_700 * 600 }),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array((0..34).map(|_| json!({ "success": true })).collect()),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    sc
}

struct Rig {
    app: AppWindow,
    sc: ScriptedCore,
    dir: std::path::PathBuf,
}

fn services_in(dir: &std::path::Path) -> refugium_view::saveload::file::SaveServices {
    use refugium_view::restore::scan_record::ConfigEnv;
    let cfg = dir.join("cfg").to_string_lossy().into_owned();
    let mut svc = refugium_view::saveload::file::SaveServices::production();
    svc.kdf = refugium_view::saveload::format::KdfParams::TEST;
    svc.env = ConfigEnv {
        xdg_config_home: Some(cfg.clone()),
        home: Some(dir.join("home").to_string_lossy().into_owned()),
        appdata: Some(cfg),
    };
    svc
}

fn scratch_dir(name: &str) -> std::path::PathBuf {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("moh_gui_restore")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("cfg")).unwrap();
    std::fs::create_dir_all(d.join("home")).unwrap();
    d
}

fn pump_saved(app: &AppWindow) {
    let sl = app.global::<SaveLoadBridge>();
    let until = Instant::now() + Duration::from_secs(60);
    while sl.get_save_open() && Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Restore opened over `sc`, save services in a scratch folder.
fn rig_in(name: &str, sc: ScriptedCore) -> Rig {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    let dir = scratch_dir(name);
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    installed.create.set_services(services_in(&dir));
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Restore);
    Rig { app, sc, dir }
}

/// The restore set typed in: every code but code 1 (the card digest and code 1 never hold the
/// check back).
fn read_all_but_code_1(app: &AppWindow) {
    let b = app.global::<RestoreBridge>();
    b.invoke_edit_card(CARD.into());
    let i = b.invoke_add_plate();
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    let k = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(k, SC0.into());
    let l = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(l, SC1.into());
}

fn button(app: &AppWindow, label: &str) -> Option<i_slint_backend_testing::ElementHandle> {
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
}

/// R-12 (spec 5.1 R3, R4): once every code but code 1 is read the panel checks at once: no
/// "Review and check" and no "Check" click. One "Watch this Refugium" click shows A5's Save, and
/// the Save makes the wallet: no "Create the wallet" screen, no Core wallet before the Save.
#[test]
fn moh_r3_scan_checks_at_once_and_watch_creates() {
    use refugium_view::restore::scan_record::{ConfigOs, config_dir};
    let r = rig_in("r12", watch_script());
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    read_all_but_code_1(app);
    assert!(
        button(app, "Review and check").is_none(),
        "no click to review"
    );
    settle(app);
    assert_eq!(b.get_step(), 5, "the check ran by itself and R4 is shown");
    assert!(shows_line(app, CHECKED), "Checked");
    assert!(b.get_watch_enabled(), "{}", b.get_watch_reason());
    assert!(!r.sc.calls().contains(&Method::CreateWallet));

    button(app, "Watch this Refugium")
        .unwrap()
        .invoke_accessible_default_action();
    settle(app);
    let sl = app.global::<SaveLoadBridge>();
    assert!(sl.get_save_open(), "A5's Save opens first");
    assert!(
        !r.sc.calls().contains(&Method::CreateWallet),
        "no wallet before the Save"
    );
    let cfg = config_dir(ConfigOs::this(), &services_in(&r.dir).env).unwrap();
    let file = cfg.join(format!("{N}.refugium"));
    assert_eq!(sl.get_save_to().as_str(), file.display().to_string());
    sl.invoke_save_press();
    pump_saved(app);
    settle(app);
    assert!(file.exists(), "the file is written");
    assert!(
        r.sc.calls().contains(&Method::CreateWallet),
        "the Save made the wallet"
    );
    assert!(
        button(app, "Create the wallet").is_none(),
        "today's second click is gone"
    );
    assert!(common::has_label(app, "Watching"));
}

/// R-50 (RW-6, RW-18): R4 exposes no More, and no rw text holds "Skip Checks".
#[test]
fn moh_r4_w3_no_more_and_no_skip_checks() {
    let r = rig_in("r50", watch_script());
    let app = &r.app;
    read_all_but_code_1(app);
    settle(app);
    assert_eq!(app.global::<RestoreBridge>().get_step(), 5);
    assert!(shows_line(app, CHECKED));
    for more in ["Show details", "Hide details", "More", "More options"] {
        assert!(!common::has_label(app, more), "R4 shows no {more:?}");
    }
    assert!(
        !refugium_view::create::REGISTER_INTRO.contains("Skip Checks"),
        "REGISTER_INTRO"
    );
    assert!(
        !common::dump(app)
            .iter()
            .any(|n| n.label.contains("Skip Checks")),
        "no screen text"
    );
}

/// P-W13b: R4's lines, and the refusal of a code 1 for another chain.
#[test]
fn moh_p_r4_lines_and_chain_refusal() {
    let r = rig_in("w13b", watch_script());
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    // R3: another chain's code 1 is refused with the line; the session's own is not.
    button(app, "Scan or import public kit")
        .expect("the scan button")
        .invoke_accessible_default_action();
    b.invoke_scan_public_records("wallet birth: testnet4 301234 2026-12-14 Owner and Heir".into());
    let refusal = "That code is for a testnet4 wallet, and this Refugium runs on signet.";
    assert!(shows_line(app, refusal));
    b.invoke_scan_public_records("wallet birth: signet 301234 2026-12-14 Owner and Heir".into());
    assert!(
        !shows_line(app, refusal),
        "the session's own chain is not refused"
    );
    // R4 with code 1 read: today's check line and the Watch line, no month question.
    read_all_but_code_1(app);
    settle(app);
    assert_eq!(b.get_step(), 5);
    assert!(shows_line(
        app,
        "Press Watch this Refugium to make its watch-only wallet in Bitcoin Core."
    ));
    assert!(!shows_line(
        app,
        "Code 1 was not read. In which month did you make this wallet? Leave empty if unsure."
    ));
    // Without code 1 R4 asks the month question above Watch, and has the year field.
    let r = rig_in("w13m", watch_script());
    let app = &r.app;
    read_all_but_code_1(app);
    settle(app);
    assert!(shows_line(
        app,
        "Code 1 was not read. In which month did you make this wallet? Leave empty if unsure."
    ));
    assert!(common::has_label(app, "Year"), "the year field");
}
