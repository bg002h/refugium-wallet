//! MOH (minimal owner-heir journey) restore screens on Slint's testing backend, over a
//! scripted Core (rw-restore lane; its own file so the create lane's moh_gui.rs merges cleanly).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::path::PathBuf;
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
use refugium_node::discover::{Host, Proc};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};

#[path = "restore_policy.rs"]
mod restore_policy;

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
    settle_within(app, 60);
}

/// [`settle`] while a run reads a million empty blocks of the made-up chain, on a busy computer.
fn settle_read(app: &AppWindow) {
    settle_within(app, 240);
}

fn settle_within(app: &AppWindow, seconds: u64) {
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(seconds);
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

const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const PLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const PLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const CHECKED: &str = "mr checked the Refugium plate, the key plates and every seat.";
const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

/// A Connect that gives Synced, the Check's tip read, then Watch's run over an
/// empty chain from the signet floor, block 300,000 (R4: no birth, no month).
fn watch_script() -> ScriptedCore {
    watch_script_at(324_700, TIP_TIME)
}

/// [`watch_script`] with the Check's tip at block `blocks`, median time `mediantime`.
fn watch_script_at(blocks: u64, mediantime: u64) -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": blocks, "headers": blocks, "time": now(),
            "mediantime": mediantime, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc.chain(common::chain_at(blocks, mediantime, Vec::new()));
    common::jobs_at(&sc, 1, blocks, mediantime);
    sc
}

struct Rig {
    app: AppWindow,
    sc: ScriptedCore,
    dir: std::path::PathBuf,
    restore: mr_gui::restore_round::RestoreHandle,
}

fn services_in(dir: &std::path::Path) -> refugium_view::saveload::file::SaveServices {
    use refugium_view::restore::config_dir::ConfigEnv;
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
    let restore = installed.restore.clone();
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Restore);
    Rig {
        app,
        sc,
        dir,
        restore,
    }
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
/// the Save starts the reading of the chain: nothing is read before it.
#[test]
fn moh_r3_scan_checks_at_once_and_watch_reads() {
    use refugium_view::restore::config_dir::{ConfigOs, config_dir};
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
    assert!(!r.sc.calls().contains(&Method::GetDescriptorActivity));

    button(app, "Watch this Refugium")
        .unwrap()
        .invoke_accessible_default_action();
    settle(app);
    let sl = app.global::<SaveLoadBridge>();
    assert!(sl.get_save_open(), "A5's Save opens first");
    assert!(
        !r.sc.calls().contains(&Method::GetDescriptorActivity),
        "nothing is read before the Save"
    );
    let cfg = config_dir(ConfigOs::this(), &services_in(&r.dir).env).unwrap();
    let file = cfg.join("refugium.refugium");
    assert_eq!(sl.get_save_to().as_str(), file.display().to_string());
    sl.invoke_save_press();
    pump_saved(app);
    settle(app);
    assert!(file.exists(), "the file is written");
    assert!(
        r.sc.calls().contains(&Method::GetDescriptorActivity),
        "the Save started the reading"
    );
    assert!(common::has_label(app, "Watching"));
}

/// One string of another wallet's key plate scanned before the seven good records: the check that
/// runs by itself is refused, and the refusal is shown at once (step 5), not left on a page the
/// holder is not on.
#[test]
fn moh_r3_refused_automatic_check_is_shown() {
    const FOREIGN: &str = "mk1ppwh20pqpcqhevn7haeutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4v3raepqeznq5p8ty";
    let r = rig_in("r12b", watch_script());
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    let good = [CARD]
        .into_iter()
        .chain(PLATE0.split(' '))
        .chain(PLATE1.split(' '))
        .chain([SC0, SC1]);
    for record in [FOREIGN].into_iter().chain(good) {
        b.invoke_scan_public_records(record.into());
        assert!(!b.get_scan_error(), "{}", b.get_scan_feedback());
    }
    settle(app);
    assert_eq!(b.get_step(), 5, "the refusal is on the holder's page");
    assert!(
        common::dump(app)
            .iter()
            .any(|n| n.label.contains("given without the plate's other strings")),
        "mr's refusal shows"
    );
    assert!(!b.get_watch_enabled());
}

/// The check that runs by itself is ended by the node (its newest block is 3 hours old): the
/// reason is shown at once (step 5), as a refusal is.
#[test]
fn moh_r3_interrupted_automatic_check_is_shown() {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now() - 3 * 3600,
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let r = rig_in("r12c", sc);
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    read_all_but_code_1(app);
    settle(app);
    assert_eq!(b.get_step(), 5, "the reason is on the holder's page");
    assert!(b.get_has_interrupted());
    assert!(
        common::dump(app).iter().any(|n| n
            .label
            .contains("Your node's newest block is more than 2 hours old.")),
        "the reason shows"
    );
    assert!(!b.get_watch_enabled());
}

/// The check that runs by itself finds no node (Bitcoin Core stopped since Connect, row E18): step 5
/// shows at once what the check waits for, as it does for a refusal.
#[test]
fn moh_r3_unreachable_automatic_check_is_shown() {
    let sc = ScriptedCore::new().synced(now());
    sc.fail(
        Method::GetBlockchainInfo,
        refugium_node::core::Failure::NoReply,
    );
    let r = rig_in("r12d", sc);
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    assert!(b.invoke_open_step(3));
    read_all_but_code_1(app);
    settle(app);
    assert_eq!(b.get_step(), 5, "the reason is on the holder's page");
    assert!(
        shows_line(
            app,
            "Check waits for a synced node (Node: Node not reachable)."
        ),
        "the reason shows"
    );
    assert!(!b.get_watch_enabled());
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
        "Press Watch this Refugium. Refugium Wallet then reads its payments from Bitcoin Core and makes no wallet there."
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
    // A month that has not come is refused in one line under Watch, once; clearing it opens Watch.
    let b = app.global::<RestoreBridge>();
    let not_yet = "That month has not come yet. Type the month in which the wallet was made, or leave it empty.";
    assert!(!shows_line(app, not_yet));
    b.invoke_set_month(5, "2072".into());
    settle(app);
    let lines = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == not_yet)
        .count();
    assert_eq!(lines, 1, "one line");
    assert!(!b.get_watch_enabled());
    b.invoke_set_month(0, "".into());
    settle(app);
    assert!(!shows_line(app, not_yet));
    assert!(b.get_watch_enabled());
}

const NO_SIGNER: &str = "No signing device is set up for this wallet on this computer.";
const SETUP: &str = "Set up a signing device";
const HOLDS: &str = "My device now holds my seed";
const FP0: &str = "9a6a2580";
const FP1: &str = "5d388376";

/// A restored wallet at Watching: every code but code 1 read, Watch, A5's Save, the run settled.
fn watched(name: &str) -> Rig {
    let r = rig_in(name, watch_script());
    let app = &r.app;
    read_all_but_code_1(app);
    settle(app);
    button(app, "Watch this Refugium")
        .unwrap()
        .invoke_accessible_default_action();
    settle(app);
    let sl = app.global::<SaveLoadBridge>();
    sl.invoke_save_press();
    pump_saved(app);
    settle(app);
    assert!(common::has_label(app, "Watching"));
    r
}

fn press_button(app: &AppWindow, label: &str) {
    button(app, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

fn type_fp(app: &AppWindow, typed: &str) {
    app.global::<RestoreBridge>()
        .invoke_device_edit(typed.into());
}

fn no_command(app: &AppWindow) {
    assert!(
        !common::dump(app)
            .iter()
            .any(|n| n.label.contains("mr-sitting child")),
        "no command on this screen"
    );
}

/// The index-0 address of the card's first descriptor on signet (what W4 compares).
fn first_address() -> String {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo, SeatCheckRequest};
    use mr_codec::network::Network;
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(TIP_TIME as u32),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let d = mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1;
            mr_codec::export::addresses(&d[0].descriptor, [0, 0], Network::Signet).unwrap()[0]
                .clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// W2r with `typed`, W3's Done, and W4's address read answered: W4 stands with the address.
fn walk_to_w4(r: &Rig, typed: &str) -> String {
    let app = &r.app;
    press_button(app, SETUP);
    press_button(app, "A device that already holds my seed");
    type_fp(app, typed);
    press_button(app, "Check");
    let a0 = first_address();
    r.sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    r.sc.reply(Method::DeriveAddresses, json!([a0.clone()]));
    press_button(app, "Done");
    settle(app);
    a0
}

/// R-13 (spec 5.3 R5): a restored owner-heir wallet shows the offer and no seed rows; W1r asks,
/// each answer leads on; the commands are W1g's alone.
#[test]
fn moh_r5_restored_wallet_offers_device_setup() {
    let r = watched("r13");
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    assert!(shows_line(app, NO_SIGNER));
    assert!(button(app, SETUP).is_some());
    no_command(app);
    press_button(app, SETUP);
    assert!(shows_line(app, "What do you have for this signing device?"));
    for a in [
        "A page titled SEED B or SEED P",
        "A device that already holds my seed",
        "Only a page titled ROOT 1",
    ] {
        assert!(button(app, a).is_some(), "{a}");
    }
    no_command(app);
    press_button(app, "A page titled SEED B or SEED P");
    no_command(app);
    press_button(app, "Back");
    press_button(app, "A device that already holds my seed");
    assert!(b.get_device_field(), "W2r has the field");
    press_button(app, "Back");
    press_button(app, "Only a page titled ROOT 1");
    assert!(common::dump(app).iter().any(|n| {
        n.label
            .contains("mr-sitting child --network signet --letters B")
    }));
}

/// R-54 (RW-9a): the line and a primary button until a seat is counted; then neither.
#[test]
fn moh_r5_setup_button_primary_until_a_seat_counted() {
    let r = watched("r54");
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    assert!(shows_line(app, NO_SIGNER));
    assert!(b.get_device_primary());
    let a0 = walk_to_w4(&r, FP0);
    assert!(common::dump(app).iter().any(|n| n.label.contains(&a0)));
    press_button(app, "Yes, it matches");
    settle(app);
    press_button(app, "Done");
    assert!(!shows_line(app, NO_SIGNER), "the line is gone");
    assert!(!b.get_device_primary(), "the button is secondary");
    assert!(button(app, SETUP).is_some());
    assert!(r.restore.with_model(|m| m.device_counted('B')));
}

/// NT 4.8: W3's button opens the save dialog, and only its Save writes the registration file.
#[test]
fn nt_registration_asks() {
    use mr_gui::ui::PolicyBridge;
    let r = watched("nt-registration");
    let (app, p) = (&r.app, r.app.global::<PolicyBridge>());
    let dir = scratch_dir("nt-registration-device");
    const SAVE: &str = "Save the registration file…";
    press_button(app, SETUP);
    press_button(app, "A device that already holds my seed");
    type_fp(app, FP0);
    press_button(app, "Check");
    let home = std::env::home_dir().unwrap_or_default();
    let ask = || {
        press_button(app, SAVE);
        assert!(p.get_save_open(), "the dialog");
        let path = std::path::PathBuf::from(p.get_save_path().as_str());
        assert_eq!(path.parent(), Some(home.as_path()));
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        assert!(name.ends_with(".json") && !path.exists(), "{name}");
        name
    };
    // Go back: nothing is written, nothing is said.
    let name = ask();
    p.invoke_cancel_save();
    assert!(!p.get_save_open());
    assert!(!home.join(&name).exists());
    // A wallet's page was shown before: the card that drew there does not close the dialog.
    let shell = app.global::<ShellBridge>();
    shell.invoke_open_wallet(0, 0, "Savings".into());
    settle(app);
    assert!(shell.get_route() == Route::Wallet);
    shell.invoke_navigate(Route::Restore);
    settle(app);
    ask();
    // The open save file is refused in its own words.
    let own = app.global::<SaveLoadBridge>().get_save_to();
    p.set_save_path(own.clone());
    p.invoke_save();
    assert!(p.get_save_open());
    assert_ne!(p.get_save_message().as_str(), "");
    let held = std::fs::read(own.as_str()).unwrap();
    // An existing file asks; "Go back" keeps it, "Replace" replaces it.
    let to = dir.join(&name);
    std::fs::write(&to, b"another file").unwrap();
    p.set_save_path(to.display().to_string().into());
    p.invoke_save();
    assert!(p.get_save_open() && p.get_save_ask_replace());
    assert_eq!(std::fs::read(&to).unwrap(), b"another file");
    p.invoke_cancel_save();
    assert!(p.get_save_open() && !p.get_save_ask_replace());
    p.invoke_save();
    p.invoke_replace();
    assert!(!p.get_save_open(), "{}", p.get_save_message());
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(&to).unwrap()).unwrap();
    assert!(file["desc_template"].is_string(), "{file}");
    assert_eq!(std::fs::read(own.as_str()).unwrap(), held);
    let line = refugium_view::restore::texts::registration_saved(to.display());
    assert!(shows_line(app, &line), "the panel says where it is");
    // The folder is gone: the error shows in the dialog.
    ask();
    p.set_save_path(dir.join("gone").join(&name).display().to_string().into());
    p.invoke_save();
    assert!(p.get_save_open());
    let said = p.get_save_message();
    assert!(
        said.starts_with("The registration file was not saved: "),
        "{said}"
    );
}

/// R-56 (RW-11): W1r's question and three answers with the card's letters; W1s's line and
/// button; Back from W1s returns to W1r.
#[test]
fn moh_w1r_asks_what_the_holder_has() {
    let r = watched("r56");
    let app = &r.app;
    press_button(app, SETUP);
    assert!(shows_line(app, "What do you have for this signing device?"));
    press_button(app, "A page titled SEED B or SEED P");
    assert!(shows_line(
        app,
        "Use a new or empty device. Loading a seed replaces the one the device holds now, and money of that seed is lost if its words are written down nowhere else. Type the 24 words from your SEED page into the device, or scan its words QR."
    ));
    assert!(button(app, HOLDS).is_some());
    press_button(app, "Back");
    assert!(shows_line(app, "What do you have for this signing device?"));
    press_button(app, "A device that already holds my seed");
    assert!(shows_line(
        app,
        "On the device, show its master key fingerprint, and type its 8 characters here."
    ));
    press_button(app, "Back");
    press_button(app, "Only a page titled ROOT 1");
    assert!(shows_line(
        app,
        "On the offline computer, regrow your seed from the page titled ROOT 1, with your seat's command below. Load it on a new or empty device, and on no other unless its own seed is backed up."
    ));
}

/// R-57 (RW-12): W1g shows the line and "How"; the six steps stand in order; "Close" returns.
#[test]
fn moh_no_offline_computer_guide() {
    let r = watched("r57");
    let app = &r.app;
    press_button(app, SETUP);
    press_button(app, "Only a page titled ROOT 1");
    assert!(shows_line(
        app,
        "No offline computer? You can make one from a spare computer and two USB sticks."
    ));
    press_button(app, "How");
    let steps = [
        "On another computer, write a live Linux image, such as Ubuntu, to a USB stick.",
        "Copy the Linux .tar.gz of Refugium Wallet to a second USB stick: mr-sitting is in it. If you download it, check it first as your printed page or the release page says. If there are no checks, do not use it.",
        "Unplug the spare computer's network cable, then start it from the first stick.",
        "In the live system, turn Wi-Fi off before anything else.",
        "Plug in the second stick and unpack the file into the home folder. Open a terminal in the new folder and type your command there, with ./ before mr-sitting.",
        "When done, shut the computer down: the live system keeps nothing.",
    ];
    let labels: Vec<String> = common::dump(app).into_iter().map(|n| n.label).collect();
    let mut at = 0;
    for s in steps {
        let i = labels[at..]
            .iter()
            .position(|l| l.contains(s))
            .unwrap_or_else(|| panic!("step missing or out of order: {s}"));
        at += i + 1;
    }
    // The page's header also has a file "Close"; the guide's is the last one.
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(app, "Close")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .last()
        .expect("the guide's Close")
        .invoke_accessible_default_action();
    assert!(button(app, "How").is_some(), "back on W1g");
}

/// R-58 (RW-16): W1g and W1s show "My device now holds my seed", no "Loaded" or "Done".
#[test]
fn moh_device_holds_seed_label() {
    let r = watched("r58");
    let app = &r.app;
    press_button(app, SETUP);
    for answer in [
        "A page titled SEED B or SEED P",
        "Only a page titled ROOT 1",
    ] {
        press_button(app, answer);
        assert!(button(app, HOLDS).is_some(), "{answer}");
        assert!(button(app, "Loaded").is_none());
        assert!(button(app, "Done").is_none());
        press_button(app, "Back");
    }
}

/// R-60 (RW-21): Watch shows A5 prefilled with `refugium.refugium` (no code 1); Cancel reads
/// nothing; after Save, W2r, W3 and W4 the seat's three dates are set in the file's state.
#[test]
fn moh_restore_watch_saves_file_first() {
    let r = rig_in("r60", watch_script());
    let (app, sl) = (&r.app, r.app.global::<SaveLoadBridge>());
    read_all_but_code_1(app);
    settle(app);
    press_button(app, "Watch this Refugium");
    settle(app);
    assert!(sl.get_save_open());
    let to = PathBuf::from(sl.get_save_to().as_str());
    assert_eq!(to.file_name().unwrap(), "refugium.refugium");
    assert!(!sl.get_save_to().contains("watch-"));
    sl.invoke_save_cancel();
    settle(app);
    assert!(!r.sc.calls().contains(&Method::GetDescriptorActivity));
    press_button(app, "Watch this Refugium");
    settle(app);
    sl.invoke_save_press();
    pump_saved(app);
    settle(app);
    assert!(common::has_label(app, "Watching"));
    walk_to_w4(&r, FP0);
    press_button(app, "Yes, it matches");
    settle(app);
    let [fp_at, reg_at, addr_at] = r.restore.with_model(|m| m.device_dates('B'));
    assert!(fp_at.is_some() && reg_at.is_some() && addr_at.is_some());
    assert!(
        r.restore
            .with_model(|m| m.wallet_state().is_some_and(|w| w.scan_from.is_some()))
    );
}

/// R-61 (H1 to H5): the heir seat's walk: W2r typed with the heir's fingerprint shows "spends
/// after block 1,260,000", W4 counts the seat, and the primary button turns secondary.
#[test]
fn moh_heir_restore_inherits_restore_rules() {
    let r = watched("r61");
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    assert!(b.get_device_primary());
    press_button(app, SETUP);
    press_button(app, "A device that already holds my seed");
    type_fp(app, "5D38 8376");
    press_button(app, "Check");
    assert!(shows_line(app, "This device spends after block 1,260,000."));
    drop(b);
    walk_after_w3(&r);
    assert!(!r.app.global::<RestoreBridge>().get_device_primary());
    assert!(r.restore.with_model(|m| m.device_counted('P')));
    let _ = FP1;
}

fn walk_after_w3(r: &Rig) {
    let app = &r.app;
    let a0 = first_address();
    r.sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    r.sc.reply(Method::DeriveAddresses, json!([a0]));
    press_button(app, "Done");
    settle(app);
    press_button(app, "Yes, it matches");
    settle(app);
}

/// One mistyped character after "A device that already holds my seed": the page never says to wipe
/// the device, which may hold the only copy of the seed.
#[test]
fn a_mistyped_fingerprint_never_says_to_wipe_the_device() {
    let r = watched("l1");
    let app = &r.app;
    press_button(app, SETUP);
    press_button(app, "A device that already holds my seed");
    type_fp(app, "5d388377");
    press_button(app, "Check");
    assert!(shows_line(
        app,
        "No seat of this wallet has fingerprint 5D388377."
    ));
    for n in common::dump(app) {
        assert!(!n.label.contains("wipe it"), "{}", n.label);
    }
    assert!(shows_line(
        app,
        "Look at the 8 characters on the device again and compare them with what you typed. If the seed has a passphrase, type it on the device and look again. Do not wipe this device: it may hold the only copy of a seed. If it still does not match, use another device, one that is new or empty, and load your seed there."
    ));
}

/// P-W15: W1s's More and W1g's More: the ROOT 1 warning, and today's grown Load text.
#[test]
fn moh_p_w1s_line_and_w1g_more() {
    let r = watched("p15");
    let app = &r.app;
    press_button(app, SETUP);
    press_button(app, "A page titled SEED B or SEED P");
    assert!(shows_line(
        app,
        "A page titled ROOT 1 never goes on a signing device. If you loaded it, do not wipe the device yet: first make sure that every seed on it, and the words of ROOT 1, are written down elsewhere. Only then wipe it."
    ));
    press_button(app, "Back");
    press_button(app, "Only a page titled ROOT 1");
    assert!(common::dump(app).iter().any(|n| {
        n.label
            .contains("grows from root 1, and root 1's plate is never loaded on a device")
    }));
    // mr refuses an edge-space passphrase without the flag.
    assert!(common::dump(app).iter().any(|n| n.label.contains(
        "If root 1's passphrase begins or ends with a space or a tab, add --passphrase-exact to that command."
    )));
}

const OTHER_BLOCK_1: &str = "00000000000000000000000000000000000000000000000000000000000000aa";

fn connects(app: &AppWindow) -> usize {
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(app, "Connect").count()
}

/// Run the event loop until `done` holds (60 s at most).
fn settle_until(app: &AppWindow, done: fn(&AppWindow) -> bool) {
    let weak = app.as_weak();
    let deadline = Instant::now() + Duration::from_secs(60);
    let t = Timer::default();
    let mut quit = false;
    t.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        if quit {
            return;
        }
        let waiting = weak.upgrade().is_some_and(|a| !done(&a));
        if !waiting || Instant::now() > deadline {
            quit = true;
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
    assert!(done(app), "the wait did not end");
}

// rw#323 fold, s1 I-1: the start-up try goes through R2's check of the known block.
#[test]
fn moh_r2_startup_connect_drops_custom_genesis() {
    // A custom signet: chain "signet", the same genesis block, another block 1.
    let sc = ScriptedCore::new().synced_but(
        SystemClock.now(),
        Method::GetBlockHash,
        serde_json::json!(OTHER_BLOCK_1),
    );
    let app = app_with(&sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert!(
        !app.global::<NodeBridge>().get_synced(),
        "a custom signet was connected by the start-up try"
    );
    // The same node with the public signet's block 1 is connected.
    let sc = ScriptedCore::new().synced(SystemClock.now());
    let app = app_with(&sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert!(app.global::<NodeBridge>().get_synced());
}

struct TwoNodes(Vec<PathBuf>);

impl Host for TwoNodes {
    fn processes(&self) -> Vec<Proc> {
        self.0
            .iter()
            .map(|d| Proc {
                own_user: true,
                cmdline: Some(vec![
                    "bitcoind".into(),
                    "-signet".into(),
                    format!("-datadir={}", d.display()),
                ]),
            })
            .collect()
    }
    fn read_to_string(&self, _: &std::path::Path) -> Option<String> {
        None
    }
}

// rw#323 fold, s1 I-1 and I-3: a synced start-up node does not hide a second node. R2 lists
// both, and the page has one "Connect".
#[test]
fn moh_r2_startup_synced_node_still_lists_several() {
    let root = std::env::temp_dir().join(format!("moh-r2-several-{}", std::process::id()));
    let dirs: Vec<PathBuf> = ["a", "b"].iter().map(|n| root.join(n)).collect();
    for d in &dirs {
        std::fs::create_dir_all(d.join("signet")).unwrap();
        std::fs::write(d.join("signet/.cookie"), "__cookie__:aaaa").unwrap();
    }
    let sc = ScriptedCore::new().synced(SystemClock.now());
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
    installed
        .node
        .set_discovery_host(Box::new(TwoNodes(dirs.clone())));
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    assert!(app.global::<NodeBridge>().get_synced());
    // The search tries each of the two nodes: one Connect's script each (they share one core).
    for _ in 0..2 {
        let _ = sc.clone().synced(SystemClock.now());
    }
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    settle_until(&app, |a| {
        slint::Model::row_count(&a.global::<RestoreBridge>().get_r2_rows()) >= 2
    });
    let b = app.global::<RestoreBridge>();
    assert_eq!(b.get_step(), 1, "the list is on step 1");
    let rows: Vec<String> = slint::Model::iter(&b.get_r2_rows())
        .map(|r| r.to_string())
        .collect();
    for d in &dirs {
        let label = format!("{} (port 38332)", d.display());
        assert!(rows.contains(&label), "{rows:?}");
    }
    assert_eq!(connects(&app), 1, "one Connect under the list");
    let _ = std::fs::remove_dir_all(&root);
}

// rw#323 fold, s1 I-3: with the list shown, R2's own form (and its Connect) is gone.
#[test]
fn moh_r2_list_has_one_connect() {
    let app = open_restore();
    let b = app.global::<RestoreBridge>();
    b.set_step(1);
    b.set_r2_rows(slint::ModelRc::new(slint::VecModel::from(vec![
        slint::SharedString::from("/a (port 38332)"),
        slint::SharedString::from("/b (port 38332)"),
    ])));
    settle(&app);
    assert_eq!(connects(&app), 1, "the form's Connect is under the list");
    // With no list the form's Connect shows.
    b.set_r2_rows(slint::ModelRc::default());
    settle(&app);
    assert_eq!(connects(&app), 1);
}

// ---- rw#327 I2: R5 binds the deposit epoch (architect-rw327-i2-epoch-1215) ----------------

/// A tip past epoch 0's receivable window: block 1,300,000, its median time on the signet
/// anchor's 10 minutes a block. There d(0) is 2 (lock 1,391,072) and epoch 0's lock 1,260,000 is past.
const LATE: u64 = 1_300_000;
const LATE_TIME: u64 = 1_598_918_400 + LATE * 600;

/// Member (e, 0)'s index-0 receive address, from the card's export at tip `blocks` / `time`.
fn member_address(e: u64, blocks: u64, time: u64) -> String {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo, SeatCheckRequest};
    use mr_codec::network::Network;
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(u32::try_from(blocks).unwrap()),
                time: Some(u32::try_from(time).unwrap()),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let d = mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1;
            let prefix = format!("member ({e}, 0) ");
            let w = d
                .iter()
                .find(|w| !w.change && w.label.starts_with(&prefix))
                .unwrap_or_else(|| panic!("the export lists no {prefix}"));
            mr_codec::export::addresses(&w.descriptor, [0, 0], Network::Signet).unwrap()[0].clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// rw#327 I2 (spec 5.3 R5, "the deposit epoch"): an heir who restores after epoch 0's lock is
/// past gets W3's lock of d(0) = 2, W4 shows member (2, 0)'s first address, and the seat counts.
#[test]
fn moh_r5_binds_the_deposit_epoch() {
    let r = rig_in("r327i2", watch_script_at(LATE, LATE_TIME));
    let app = &r.app;
    read_all_but_code_1(app);
    settle(app);
    press_button(app, "Watch this Refugium");
    settle(app);
    app.global::<SaveLoadBridge>().invoke_save_press();
    pump_saved(app);
    settle_read(app);
    assert!(common::has_label(app, "Watching"));
    assert!(shows_line(app, NO_SIGNER));
    press_button(app, SETUP);
    press_button(app, "A device that already holds my seed");
    type_fp(app, FP1);
    press_button(app, "Check");
    assert!(
        shows_line(app, "This device spends after block 1,391,072."),
        "W3 names the lock of d(0) = 2, not epoch 0's past 1,260,000"
    );
    let a2 = member_address(2, LATE, LATE_TIME);
    r.sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": LATE, "headers": LATE, "time": now(),
            "mediantime": LATE_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    r.sc.reply(Method::DeriveAddresses, json!([a2.clone()]));
    press_button(app, "Done");
    settle(app);
    assert!(
        common::dump(app).iter().any(|n| n.label.contains(&a2)),
        "W4 shows member (2, 0)'s first address"
    );
    press_button(app, "Yes, it matches");
    settle(app);
    assert!(r.restore.with_model(|m| m.device_counted('P')));
    assert!(
        !shows_line(app, NO_SIGNER),
        "the line goes once the seat counts"
    );
}

// ---- rw#327 fold: C1 (0x0012 through the setup path) and I-1 (A5's name from code 1) -------

/// The `.refugium` file this window saved (the one file under the scratch config folder).
fn saved_file(dir: &std::path::Path) -> PathBuf {
    fn walk(d: &std::path::Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "refugium") {
                out.push(p);
            }
        }
    }
    let mut found = Vec::new();
    walk(&dir.join("cfg"), &mut found);
    assert_eq!(found.len(), 1, "one saved file: {found:?}");
    found.remove(0)
}

/// The records of the file's finished-setup item, read from a copy of the file (the window holds
/// the file's lock), as `Open saved work` reads them.
fn setup_records(r: &Rig, tag: &str) -> Option<Vec<refugium_view::saveload::format::Record>> {
    use refugium_view::saveload::{file::OpenFile, format::Password};
    let copy = r.dir.join(format!("copy-{tag}.refugium"));
    std::fs::copy(saved_file(&r.dir), &copy).unwrap();
    let file = OpenFile::open(&services_in(&r.dir), &copy, Password::new("")).expect("opens");
    let item = file.body().items.iter().find(|i| i.kind == 3)?;
    Some(item.records.clone())
}

/// The wallet state a reopen through `from_setup` (the product's loader for a finished setup)
/// gives for the records.
fn reopened_state(
    records: &[refugium_view::saveload::format::Record],
) -> Option<refugium_view::restore::state::WalletState> {
    let mut m = refugium_view::restore::RestoreModel::new();
    assert!(m.from_setup(records));
    m.wallet_state().cloned()
}

/// rw#327 C1 (R-53, R-60, R-61): A5's Save and Watch make the file a finished setup; "Open saved
/// work" loads it with `from_setup`, which must give the saved 0x0012 state back.
#[test]
fn moh_r53_wallet_state_survives_reopen_through_setup() {
    let r = watched("r53reopen");
    let until = Instant::now() + Duration::from_secs(30);
    let state = loop {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        let s = setup_records(&r, "a").and_then(|recs| reopened_state(&recs));
        if s.is_some() || Instant::now() > until {
            break s;
        }
    }
    .expect("0x0012 is read on reopen");
    assert_eq!(state.scan_from, Some(300_000));
}

/// rw#327 C1 (R-54): a seat W4 counted is written to the finished setup's file and reads back
/// through `from_setup` (the setup item's later saves carry 0x0012).
#[test]
fn moh_r54_counted_seat_reaches_the_file() {
    let r = watched("r54reopen");
    let app = &r.app;
    walk_to_w4(&r, FP0);
    press_button(app, "Yes, it matches");
    settle(app);
    assert!(r.restore.with_model(|m| m.device_counted('B')));
    let until = Instant::now() + Duration::from_secs(30);
    let seats = loop {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        let seats = setup_records(&r, "b")
            .and_then(|recs| reopened_state(&recs))
            .map(|s| s.seats);
        let dated = |s: &Vec<serde_json::Value>| s.iter().any(|e| e["address_at"].is_string());
        if seats.as_ref().is_some_and(dated) || Instant::now() > until {
            break seats;
        }
    };
    let seats = seats.expect("0x0012 is read on reopen");
    assert!(
        seats
            .iter()
            .any(|s| s["letter"] == "B" && s["address_at"].is_string()),
        "the file holds seat B's W4 date: {seats:?}"
    );
}

/// rw#327 s2 I-1 (R-60, R-61): with code 1 read, A5 offers the code's name as the file name.
#[test]
fn moh_restore_watch_names_file_from_code_1() {
    let r = rig_in("r60b", watch_script());
    let (app, b) = (&r.app, r.app.global::<RestoreBridge>());
    button(app, "Scan or import public kit")
        .expect("the scan button")
        .invoke_accessible_default_action();
    b.invoke_scan_public_records("wallet birth: signet 301234 2026-12-14 Owner and Heir".into());
    read_all_but_code_1(app);
    settle(app);
    press_button(app, "Watch this Refugium");
    settle(app);
    let sl = app.global::<SaveLoadBridge>();
    assert!(sl.get_save_open());
    assert!(
        sl.get_save_to()
            .as_str()
            .ends_with("Owner and Heir.refugium"),
        "{}",
        sl.get_save_to()
    );
}
