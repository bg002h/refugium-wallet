//! Screens plan, window rows (the screens plan and its spec).
//! Each row's test is named exactly as the row.
//! The helpers are copied from `save_load_behaviour.rs`, whose file shape the
//! Open-saved-work row needs.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use crate::common;

use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use common::{by_label, has_label, press_id};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, mock_elapsed_time};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, BalanceBridge, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge,
    ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::fixtures;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{
    Clock, FileOps, LockError, LockGuard, OpenFile, OsRandom, SaveServices, StdOps, WriteFile,
};
use refugium_view::saveload::format::{Item, KdfParams, Password};
use serde_json::json;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

const TIP_TIME: u64 = 1_790_985_704;
const PW: &str = "correct horse";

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

/// Slint's testing backend with mock time, once per test binary.
fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
}

// ---- the file system the rows inject ------------------------------------------------

/// What a row can break or slow in the file system.
#[derive(Default)]
struct Knobs {
    fail_write: AtomicBool,
    delay_ms: AtomicU64,
    /// While set, a write waits (at most 30 s): a gate, not a clock.
    hold: AtomicBool,
}

struct NoLock;
impl LockGuard for NoLock {}

/// The real file system, with a write that can fail or take time, and a lock
/// that can be left out (the rows' reader opens a file a window holds).
struct TestOps {
    knobs: Arc<Knobs>,
    locks: bool,
}

impl FileOps for TestOps {
    fn len(&self, path: &Path) -> io::Result<u64> {
        StdOps.len(path)
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        StdOps.read(path)
    }
    fn create(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        if self.knobs.fail_write.load(Ordering::SeqCst) {
            return Err(io::Error::other("disk full"));
        }
        let gate = Instant::now();
        while self.knobs.hold.load(Ordering::SeqCst) && gate.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(2));
        }
        let ms = self.knobs.delay_ms.load(Ordering::SeqCst);
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
        StdOps.create(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        StdOps.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        StdOps.sync_dir(dir)
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        StdOps.remove(path)
    }
    fn lock(&self, path: &Path) -> Result<Box<dyn LockGuard>, LockError> {
        if self.locks {
            StdOps.lock(path)
        } else {
            Ok(Box::new(NoLock))
        }
    }
}

struct FixedClock;
impl Clock for FixedClock {
    fn now_secs(&self) -> u64 {
        1_000
    }
}

fn root(name: &str) -> PathBuf {
    // One folder per test (the harness names the test's thread): two tests
    // that share a `name` must not empty each other's folder.
    let test = std::thread::current()
        .name()
        .unwrap_or("main")
        .replace("::", "_");
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("screens_plan_behaviour")
        .join(test)
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("home")).unwrap();
    std::fs::create_dir_all(d.join("cfg")).unwrap();
    d
}

fn services(dir: &Path, knobs: &Arc<Knobs>, locks: bool) -> SaveServices {
    let home = dir.join("home").to_string_lossy().into_owned();
    let cfg = dir.join("cfg").to_string_lossy().into_owned();
    SaveServices {
        clock: Arc::new(FixedClock),
        ops: Arc::new(TestOps {
            knobs: knobs.clone(),
            locks,
        }),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(cfg.clone()),
            home: Some(home),
            appdata: Some(cfg),
        },
    }
}

// ---- the window -----------------------------------------------------------------------

/// The window over a scripted Core; `services` as the row gives them (none:
/// the app's own).
fn app_with(sc: &ScriptedCore, svc: Option<SaveServices>) -> AppWindow {
    init();
    if svc.is_none() {
        // The app's own services name the process's app-data folder.
        common::redirect_config_env();
    }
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
    if let Some(svc) = svc {
        installed.create.set_services(svc);
    }
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Process the window's queued events until `cond` holds (the testing
/// backend's mock time runs no timer by itself).
fn pump_until(app: &AppWindow, what: &str, cond: impl Fn(&AppWindow) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        if cond(app) {
            return;
        }
        assert!(Instant::now() < until, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn idle(a: &AppWindow) -> bool {
    !a.global::<NodeBridge>().get_job_running()
        && a.global::<RoundBridge>().get_mr_running() == 0
        && !a.global::<SaveLoadBridge>().get_running()
}

fn settle(app: &AppWindow) {
    pump_until(app, "a job did not end", idle);
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

fn field(app: &AppWindow, label: &str) -> ElementHandle {
    by_role(app, AccessibleRole::TextInput, label).unwrap_or_else(|| panic!("no field {label:?}"))
}

fn has_field(app: &AppWindow, label: &str) -> bool {
    by_role(app, AccessibleRole::TextInput, label).is_some()
}

fn request_close(app: &AppWindow) {
    app.window().dispatch_event(WindowEvent::CloseRequested);
}

fn first_save(app: &AppWindow, path: &Path) {
    press_id(app, "StartFlowHeader::header-save");
    field(app, "Save to").set_accessible_value(path.display().to_string());
    field(app, "Password, hidden").set_accessible_value(PW);
    field(app, "Password again, hidden").set_accessible_value(PW);
    press_id(app, "SlSaveDialog::save-button");
    settle(app);
    assert!(!has_field(app, "Save to"), "the Save dialog stays open");
}

/// A change to the first participant's name.
fn items_in(dir: &Path, path: &Path) -> Vec<Item> {
    let svc = services(dir, &Arc::new(Knobs::default()), false);
    OpenFile::open(&svc, path, Password::new(PW))
        .expect("the reader opens the file")
        .body()
        .items
        .clone()
}

/// The Open dialog on the start screen, through to its result.
fn open_saved_work(app: &AppWindow, path: &Path) {
    press(app, "Open saved work");
    field(app, "Open from").set_accessible_value(path.display().to_string());
    field(app, "Password, hidden").set_accessible_value(PW);
    press_id(app, "SlOpenDialog::open-button");
    settle(app);
}

/// A window on the start screen over `dir`'s services.
fn start_window(dir: &Path, knobs: &Arc<Knobs>) -> AppWindow {
    let app = app_with(&script(), Some(services(dir, knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    app
}
const CARD_TEXT: &str = "mr1qrestorecardtext";

/// Restore, opened from the start screen of a window over `dir`'s services.
fn open_restore(dir: &Path, knobs: &Arc<Knobs>) -> AppWindow {
    let app = start_window(dir, knobs);
    press(&app, "Open a Refugium from its plates");
    assert_eq!(route(&app), Route::Restore);
    app
}

const RCARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const RPLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const RPLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
const RSC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const RSC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const RN: &str = "watch-52f7710e";

fn r_usable() -> serde_json::Value {
    json!({ "walletname": RN, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": 0,
            "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } })
}

fn r_descriptors() -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![RCARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={RPLATE0}"), format!("@1={RPLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(RSC0).unwrap(),
                        mr_codec::seatcheck::parse(RSC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(1_790_985_704),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let o = mr_codec::api::export(req, Network::Signet, &mut io);
            o.result
                .unwrap()
                .1
                .into_iter()
                .map(|w| json!({ "desc": w.descriptor }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

// ---- the rows ---------------------------------------------------------------------------

/// The first edit shows the save status without moving the next click target.
#[test]
fn restore_digest_stays_put_after_first_card_entry() {
    let dir = root("restore_digest_geometry");
    let app = open_restore(&dir, &Arc::new(Knobs::default()));
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1000.0));
    let restore = app.global::<RestoreBridge>();
    assert!(restore.invoke_open_step(2));
    settle(&app);
    let digest = restore.get_digest_label();
    let before = field(&app, digest.as_str()).absolute_position();
    field(&app, restore.get_card_label().as_str()).set_accessible_value(RCARD);
    settle(&app);
    assert_eq!(restore.get_card_text().as_str(), RCARD);
    assert_eq!(before, field(&app, digest.as_str()).absolute_position());
}

/// Opening a saved finished setup online revalidates it: when its Check does not come out
/// Checked (here: no seat check ties the seats), the holder stays on Restore step 5 and no
/// watch starts (fold of codex s2 I-1).
#[test]
fn scpp_open_saved_work_refuses_failed_revalidation() {
    use refugium_view::balance::CHECK_AGAIN_TEXT;
    let dir = root("a1q1_revalidation_refused");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let app = app_with(&sc, Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open a Refugium from its plates");
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_card(RCARD.into());
    let i = rb.invoke_add_plate();
    rb.invoke_edit_plate(i, format!("@0={RPLATE0}").into());
    let j = rb.invoke_add_plate();
    rb.invoke_edit_plate(j, format!("@1={RPLATE1}").into());
    // No seat checks: the Check is "not every seat tied", which can still be watched.
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert!(rb.invoke_open_step(5));
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": r_descriptors() }),
    );
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    settle(&app);
    assert_eq!(items_in(&dir, &path)[0].kind, 3, "a finished setup");
    drop(rb);
    request_close(&app);
    drop(app);
    // Reopen it online: the Check does not tie every seat, so it is refused.
    let sc = script();
    let app = app_with(&sc, Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    open_saved_work(&app, &path);
    assert_eq!(route(&app), Route::Restore, "a failed Check holds Restore");
    let rb = app.global::<RestoreBridge>();
    assert_eq!(rb.get_step(), 5, "Restore stands at the Check step");
    assert!(!has_label(&app, refugium_view::restore::T_EN_05));
    assert_ne!(
        rb.get_finish_note().as_str(),
        refugium_view::restore::T_EN_05
    );
    assert!(!has_label(&app, "Confirmed"), "no dashboard on screen");
    assert!(!has_label(&app, CHECK_AGAIN_TEXT), "not a dashboard note");
    drop(rb);
    request_close(&app);
    drop(app);
}

/// SP-4 item 2: a finished setup Restore made lands on the dashboard; a draft keeps its step.
#[test]
fn scpp_open_saved_work_lands_on_dashboard() {
    use refugium_view::balance::{CHECK_AGAIN_TEXT, ENTER_RESTORE_LABEL};
    let dir = root("a1q1_setup_lands");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let app = app_with(&sc, Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open a Refugium from its plates");
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_card(RCARD.into());
    let i = rb.invoke_add_plate();
    rb.invoke_edit_plate(i, format!("@0={RPLATE0}").into());
    let j = rb.invoke_add_plate();
    rb.invoke_edit_plate(j, format!("@1={RPLATE1}").into());
    let k = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(k, RSC0.into());
    let l = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(l, RSC1.into());
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert!(rb.invoke_open_step(5));
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": r_descriptors() }),
    );
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    settle(&app);
    assert_eq!(items_in(&dir, &path)[0].kind, 3, "a finished setup");
    drop(rb);
    request_close(&app);
    assert!(!app.window().is_visible(), "the window closes");
    drop(app);
    // Open saved work: the finished setup lands on the dashboard, Restore holding its inputs.
    // Offline, the file still opens and retains all the inputs for a later check.
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    open_saved_work(&app, &path);
    assert_eq!(
        route(&app),
        Route::Dashboard,
        "a finished setup lands on the dashboard"
    );
    assert!(has_label(&app, CHECK_AGAIN_TEXT), "no check-again text");
    // T-EN-02 opens Restore at step 5 with the item's inputs.
    press(&app, ENTER_RESTORE_LABEL);
    settle(&app);
    assert_eq!(route(&app), Route::Restore);
    let rb = app.global::<RestoreBridge>();
    assert_eq!(rb.get_step(), 5);
    assert_eq!(rb.get_card_text().as_str(), RCARD, "the item's card");
    assert_eq!(
        slint::Model::row_count(&rb.get_plates()),
        2,
        "the item's plates"
    );
    drop(rb);
    request_close(&app);
    drop(app);

    // A Restore draft saved on step 3 reopens on step 3 with its typed input (SL-10).
    let dir = root("a1q1_draft_keeps_step");
    let app = open_restore(&dir, &knobs);
    let rb = app.global::<RestoreBridge>();
    assert!(rb.invoke_open_step(2));
    rb.invoke_edit_card(CARD_TEXT.into());
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert!(rb.invoke_open_step(3));
    let i = rb.invoke_add_plate();
    rb.invoke_edit_plate(i, "@0=mk1abc".into());
    mock_elapsed_time(Duration::from_millis(2000));
    settle(&app);
    drop(rb);
    request_close(&app);
    drop(app);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert_eq!(
        route(&app),
        Route::Restore,
        "a Restore draft opens in Restore"
    );
    let rb = app.global::<RestoreBridge>();
    assert_eq!(rb.get_step(), 3, "at its saved step");
    assert_eq!(rb.get_card_text().as_str(), CARD_TEXT, "its typed card");
}

// ---- the dashboard rows -----------------------------------------------------------------

/// The restore set's descriptors (receive first, change second).
fn set_descs() -> Vec<String> {
    r_descriptors()
        .into_iter()
        .map(|d| d["desc"].as_str().unwrap().to_owned())
        .collect()
}

/// The tip the balance read scripts (`tip()`): a test that moves a wallet forward sets one at which
/// mr hands the target epoch out (W-E6; mr's e_hi at the tip less 180 days).
static READ_BLOCKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(324_700);

fn tip() -> serde_json::Value {
    let b = READ_BLOCKS.load(std::sync::atomic::Ordering::SeqCst);
    json!({
        "chain": "signet", "blocks": b, "headers": b, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

/// Restore, over the script, through the inputs to step 5 (no save services).
fn restore_step5(sc: &ScriptedCore) -> AppWindow {
    let app = app_with(sc, None);
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open a Refugium from its plates");
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_card(RCARD.into());
    let i = rb.invoke_add_plate();
    rb.invoke_edit_plate(i, format!("@0={RPLATE0}").into());
    let j = rb.invoke_add_plate();
    rb.invoke_edit_plate(j, format!("@1={RPLATE1}").into());
    let k = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(k, RSC0.into());
    let l = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(l, RSC1.into());
    assert!(rb.invoke_open_step(5));
    app
}

/// The calls of a run that finds every descriptor present (Watching).
fn script_run(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": r_descriptors() }),
    );
}

/// One Balance read that finds `trusted` and `untrusted` sBTC (text amounts).
fn script_read(sc: &ScriptedCore, trusted: &str, untrusted: &str) {
    script_read_conf(sc, trusted, untrusted, 2);
}

/// `script_read` with the second output at `conf` confirmations.
fn script_read_conf(sc: &ScriptedCore, trusted: &str, untrusted: &str, conf: u64) {
    let d = set_descs();
    let utxo = |n: u64, amount: &str, parent: &str, conf: u64| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": {conf}, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{}, {}]",
            utxo(1, "0.00150000", &d[0], 2),
            utxo(2, "0.00050000", &d[1], conf)
        ),
    );
    sc.reply_text(
        Method::GetBalances,
        &format!(
            "{{\"mine\": {{\"trusted\": {trusted}, \"untrusted_pending\": {untrusted}, \"immature\": 0.00000000}}}}"
        ),
    );
}

/// The window at Watching on step 6, the script holding the Balance read `read`.
fn watching(sc: &ScriptedCore) -> AppWindow {
    script_run(sc);
    let app = restore_step5(sc);
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    app
}

fn rect_of(app: &AppWindow, text: &str) -> (f32, f32, f32, f32) {
    common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == text)
        .unwrap_or_else(|| panic!("no text {text:?}"))
        .rect
}

/// The picture's "What changes" heading: the stepper (G3-N1) carries the same words above it, so take the last.
fn picture_y(app: &AppWindow) -> f32 {
    common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == "What changes")
        .map(|t| t.rect.1)
        .fold(f32::MIN, f32::max)
}

fn enabled(app: &AppWindow, label: &str) -> bool {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .accessible_enabled()
        .unwrap_or(false)
}

/// SP-4 item 1: step 6's last button reads T-EN-01, is enabled once the run ended
/// at Watching, and opens the dashboard with a Recheck balance read started.
#[test]
fn scp_step6_opens_dashboard() {
    let sc = script();
    let release = { script_run_held(&sc) };
    let app = restore_step5(&sc);
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "step 6", |a| {
        a.global::<RestoreBridge>().get_step() == 6
    });
    assert!(
        by_role(&app, AccessibleRole::Button, "Continue").is_none(),
        "no Continue button"
    );
    assert!(!enabled(&app, "Open your Refugium"), "off before Watching");
    release.send(()).unwrap();
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    assert!(enabled(&app, "Open your Refugium"), "on at Watching");
    script_read(&sc, "0.00200000", "0.00000000");
    let before = sc.calls().len();
    press(&app, "Open your Refugium");
    assert_eq!(route(&app), Route::Dashboard);
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    assert!(
        sc.calls()[before..].contains(&Method::ListUnspent),
        "a read started: {:?}",
        sc.calls()
    );
}

/// `script_run` with a hold before its first call.
fn script_run_held(sc: &ScriptedCore) -> std::sync::mpsc::Sender<()> {
    let go = sc.hold();
    script_run(sc);
    go
}

/// SP-6: title left; right, top to bottom, the total line, the read line, the
/// Recheck balance button; "of which" only above zero unconfirmed.
#[test]
fn scpp_dashboard_header() {
    let sc = script();
    let app = watching(&sc);
    script_read(&sc, "0.00200000", "0.00000000");
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    let total = format!(
        "Total in this Refugium: {}",
        refugium_view::balance::sbtc(200_000)
    );
    assert!(has_label(&app, &total), "T-DB-02 without of-which: {total}");
    // B7: the amount stands under its words as a large figure.
    let figure = ElementHandle::find_by_element_id(&app, "BalanceHeader::total-figure")
        .next()
        .expect("the total's figure");
    assert!(figure.size().height >= 30.0, "{:?}", figure.size());
    let large = || {
        common::text_items(app.window())
            .into_iter()
            .filter(|i| i.size == Some(30.0))
            .map(|i| i.text)
            .collect::<Vec<_>>()
    };
    let amount = refugium_view::balance::sbtc(200_000);
    assert!(large().contains(&amount), "the figure drawn: {:?}", large());
    let t = rect_of(&app, "Where your bitcoin rests");
    // Drawn as the board's two pieces; the whole line is the accessible name above.
    let tl = rect_of(&app, "Total in this Refugium");
    rect_of(&app, &refugium_view::balance::sbtc(200_000));
    let read = common::text_items(app.window())
        .into_iter()
        .find(|i| i.text.starts_with("Read from Bitcoin Core at "))
        .expect("the read line")
        .rect;
    let b = by_label(&app, "Recheck balance");
    let (bp, bs) = (b.absolute_position(), b.size());
    assert!(t.0 < tl.0, "title left of the total line");
    assert!(
        tl.1 < read.1 && read.1 < bp.y,
        "total, read line, button top to bottom"
    );
    assert!(tl.0 > t.0 + t.2 / 2.0 || tl.0 >= t.0, "right column");
    assert!(
        (tl.0 - read.0).abs() < 1.0 && (read.0 - bp.x).abs() < 1.0,
        "one right column"
    );
    assert!(bs.width > 0.0);
    // Unconfirmed above zero: the of-which part.
    script_read_conf(&sc, "0.00150000", "0.00050000", 0);
    press(&app, "Recheck balance");
    pump_until(&app, "the second read", idle);
    let of = format!(
        "Total in this Refugium: {}, of which {} unconfirmed",
        refugium_view::balance::sbtc(200_000),
        refugium_view::balance::sbtc(50_000)
    );
    assert!(has_label(&app, &of), "T-DB-02 with of-which: {of}");
    assert!(large().contains(&amount), "the figure drawn: {:?}", large());
    let tail = format!(
        "of which {} unconfirmed",
        refugium_view::balance::sbtc(50_000)
    );
    assert!(
        common::text_items(app.window())
            .iter()
            .any(|i| i.text == tail),
        "the of-which part drawn: {tail}"
    );
}

/// SP-7: while its own read runs the button is dimmed with no other text; while
/// another job runs it is disabled with that job's line.
#[test]
fn scpp_recheck_dims_and_disabled() {
    use refugium_node::job::JobKind;
    let sc = script();
    let app = watching(&sc);
    script_read(&sc, "0.00200000", "0.00000000");
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    assert!(enabled(&app, "Recheck balance"));
    // Its own read, held.
    let go = sc.hold();
    script_read(&sc, "0.00200000", "0.00000000");
    press(&app, "Recheck balance");
    pump_until(&app, "the read runs", |a| {
        a.global::<NodeBridge>().get_job_running()
    });
    assert!(
        !enabled(&app, "Recheck balance"),
        "dimmed while its read runs"
    );
    assert!(
        !has_label(&app, JobKind::BalanceRead.line()),
        "no reading line"
    );
    go.send(()).unwrap();
    settle(&app);
    assert!(enabled(&app, "Recheck balance"));
    // Another job: a Receive read, held, then back to the dashboard.
    let go = sc.hold();
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([set_descs()[0].clone()]));
    press(&app, "Receive");
    pump_until(&app, "the Receive read runs", |a| {
        a.global::<NodeBridge>().get_job_running()
    });
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    assert!(
        !enabled(&app, "Recheck balance"),
        "disabled during another job"
    );
    assert!(
        has_label(&app, JobKind::ReceiveRead.line()),
        "that job's line shows"
    );
    go.send(()).unwrap();
    sc.clear();
    settle(&app);
}

/// SP-6: the real window with no read shows the panel text, T-EN-02, no sum.
#[test]
fn scpp_dashboard_no_sums_panel_screen() {
    use refugium_view::balance::{CHECK_AGAIN_TEXT, ENTER_RESTORE_LABEL, TOTAL_NOT_READ_TEXT};
    let sc = script();
    let app = watching(&sc);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    // Watching, nothing read: item 8, total line T-DB-03, no button, no sum.
    assert!(has_label(&app, TOTAL_NOT_READ_TEXT));
    assert!(has_label(
        &app,
        "Press Recheck balance to read this Refugium's amounts."
    ));
    assert!(!has_label(&app, ENTER_RESTORE_LABEL));
    assert!(!has_label(&app, "Confirmed"), "no grid, no sum");
    // No kept results: the check-again text and T-EN-02.
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_seat_check(1, "".into());
    drop(rb);
    app.global::<ShellBridge>().invoke_navigate(Route::Restore);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the panel", |a| has_label(a, CHECK_AGAIN_TEXT));
    assert!(has_label(&app, ENTER_RESTORE_LABEL), "T-EN-02");
    assert!(!has_label(&app, "Confirmed"), "no grid, no sum");
}

// ---- A2: the icon rail, the top bar, the window minimum ----------------------------

const CAPTIONS: [&str; 5] = ["Dashboard", "Plates", "Signers", "Node", "Settings"];

/// The window at the dashboard (Restore step 6's last button), at `width` by 1080.
fn dashboard_at(width: f32) -> AppWindow {
    dashboard_with(&script(), width)
}

fn dashboard_with(sc: &ScriptedCore, width: f32) -> AppWindow {
    let app = watching(sc);
    script_read(sc, "0.00200000", "0.00000000");
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    resize(&app, width);
    app
}

/// Step 1 now draws the picture and the Details table, so its buttons lie below a 1080 px
/// window's fold: the tests that look for them make the window tall first.
fn tall(app: &AppWindow) {
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 2200.0));
    pump_until(app, "the resize", |_| true);
}

fn resize(app: &AppWindow, width: f32) {
    app.window()
        .set_size(slint::LogicalSize::new(width, 1500.0));
    pump_until(app, "the resize", |_| true);
}

/// The rail's items, top to bottom then left to right.
fn rail_items(app: &AppWindow) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "RailItem").collect();
    v.sort_by(|a, b| {
        let (p, q) = (a.absolute_position(), b.absolute_position());
        (p.y, p.x).partial_cmp(&(q.y, q.x)).unwrap()
    });
    v
}

fn captions(app: &AppWindow) -> Vec<String> {
    rail_items(app)
        .iter()
        .map(|e| e.accessible_label().unwrap_or_default().to_string())
        .collect()
}

fn rail_item(app: &AppWindow, caption: &str) -> ElementHandle {
    rail_items(app)
        .into_iter()
        .find(|e| e.accessible_label().as_deref() == Some(caption))
        .unwrap_or_else(|| panic!("no rail item {caption:?}"))
}

fn checked(app: &AppWindow) -> Vec<String> {
    rail_items(app)
        .iter()
        .filter(|e| e.accessible_checked() == Some(true))
        .map(|e| e.accessible_label().unwrap_or_default().to_string())
        .collect()
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// SP-3 Width: the window's minimum is 960 px; at 1200 px the five items are in
/// the left rail (88 px wide, one under the other), at 1199 and at 960 px in a
/// top bar (side by side, the node mark at its right end), and never hidden.
#[test]
fn scp_window_min_and_top_bar() {
    let app = dashboard_at(1200.0);
    assert_eq!(app.get_window_min_width(), 960.0, "the window minimum");
    assert_eq!(captions(&app), names(&CAPTIONS), "five items at 1200");
    let items = rail_items(&app);
    for e in &items {
        let (p, s) = (e.absolute_position(), e.size());
        assert!(
            p.x >= 0.0 && p.x + s.width <= 88.5,
            "inside the 88 px rail: {p:?} {s:?}"
        );
    }
    assert!(
        items
            .windows(2)
            .all(|w| w[0].absolute_position().y < w[1].absolute_position().y)
    );
    for width in [1199.0, 960.0] {
        resize(&app, width);
        assert_eq!(captions(&app), names(&CAPTIONS), "five items at {width}");
        let items = rail_items(&app);
        let y0 = items[0].absolute_position().y;
        let mut right = 0.0;
        for e in &items {
            let (p, s) = (e.absolute_position(), e.size());
            assert!((p.y - y0).abs() < 1.0, "one row at {width}");
            assert!(p.x >= right - 0.5, "left to right at {width}");
            right = p.x + s.width;
            assert!(right <= width, "inside the window at {width}");
        }
        let mark = common::text_items(app.window())
            .into_iter()
            .find(|t| t.within("RailNodeMark") && t.text == "Synced")
            .expect("the node mark's state name");
        assert!(
            mark.rect.0 >= right - 0.5,
            "the mark at the right of the items at {width}"
        );
        assert!(
            mark.rect.0 + mark.rect.2 <= width,
            "the mark inside the window at {width}"
        );
    }
}

/// SP-3: the five captions in T-SH-01's order at 13 px, the rail 88 px wide;
/// each item opens its target; the selected item is `accessible-checked`.
#[test]
fn scpp_rail_captions_and_targets() {
    let app = dashboard_at(1440.0);
    assert_eq!(captions(&app), names(&CAPTIONS));
    assert_eq!(checked(&app), names(&["Dashboard"]));
    for c in CAPTIONS {
        let t = common::text_items(app.window())
            .into_iter()
            .find(|t| t.within("RailItem") && t.text == c)
            .unwrap_or_else(|| panic!("no caption text {c}"));
        assert_eq!(t.size, Some(13.0), "{c} at 13 px");
    }
    let widest = rail_items(&app)
        .iter()
        .map(|e| e.absolute_position().x + e.size().width)
        .fold(0.0, f32::max);
    assert!(widest <= 88.5, "rail 88 px wide: {widest}");
    for (c, r) in [
        ("Plates", Route::RailPlates),
        ("Signers", Route::RailSigners),
        ("Settings", Route::RailSettings),
        ("Node", Route::Node),
        ("Dashboard", Route::Dashboard),
    ] {
        rail_item(&app, c).invoke_accessible_default_action();
        pump_until(&app, c, |_| true);
        assert_eq!(route(&app), r, "{c}");
        assert_eq!(captions(&app), names(&CAPTIONS), "the rail stays on {c}");
        assert_eq!(checked(&app), names(&[c]), "{c} is the selected item");
    }
}

/// SP-3: Synced an ice dot, a state that needs the holder an amber X, Not
/// connected a dim dot, each beside the built state name.
#[test]
fn scpp_node_mark_states() {
    let app = dashboard_at(1440.0);
    assert_eq!(captions(&app), names(&CAPTIONS), "the rail");
    let state = |name: &str| {
        app.global::<NodeBridge>().set_state_name(name.into());
        pump_until(&app, name, |_| true);
        let texts = common::text_items(app.window());
        assert!(
            texts
                .iter()
                .any(|t| t.within("RailNodeMark") && t.text == name),
            "the state name {name} in the mark"
        );
        let discs: Vec<_> = common::boxes(app.window())
            .into_iter()
            .filter(|b| {
                b.within("RailNodeMark")
                    && (b.rect.2 - 8.0).abs() < 0.6
                    && (b.rect.2 - b.rect.3).abs() < 0.6
            })
            .collect();
        let xs: Vec<_> = common::paths(app.window())
            .into_iter()
            .filter(|p| p.within("RailNodeMark") && p.commands == "M5 5 L19 19 M19 5 L5 19")
            .collect();
        (discs, xs)
    };
    let (d, x) = state("Synced");
    assert_eq!(d.len(), 1, "a disc");
    assert!(x.is_empty());
    assert_eq!(
        d[0].background,
        slint::Color::from_rgb_u8(0x7C, 0xC4, 0xFF),
        "ice"
    );
    let (d, x) = state("Not connected");
    assert_eq!(d.len(), 1, "a disc");
    assert!(x.is_empty());
    assert_eq!(
        d[0].background,
        slint::Color::from_rgb_u8(0x5F, 0x80, 0xAE),
        "dim"
    );
    let (d, x) = state("Node not reachable");
    assert!(d.is_empty(), "no disc when the holder must act");
    assert_eq!(x.len(), 1, "an X");
    assert_eq!(
        x[0].stroke,
        slint::Color::from_rgb_u8(0xF2, 0xB3, 0x5B),
        "amber"
    );
}

/// SP-3 and ruling 1: Node reached from the rail returns, by "Continue to
/// <screen>", to the screen the rail left.
#[test]
fn scpp_node_continue_returns() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    assert_eq!(captions(&app), names(&CAPTIONS), "the rail");
    // The dashboard first: leaving a rail page for it would start a read.
    for (caption, r, label) in [
        ("Dashboard", Route::Dashboard, "Continue to Dashboard"),
        ("Plates", Route::RailPlates, "Continue to Plates"),
        ("Signers", Route::RailSigners, "Continue to Signers"),
        ("Settings", Route::RailSettings, "Continue to Settings"),
    ] {
        rail_item(&app, caption).invoke_accessible_default_action();
        pump_until(&app, caption, |_| true);
        assert_eq!(route(&app), r);
        rail_item(&app, "Node").invoke_accessible_default_action();
        pump_until(&app, "Node", |_| true);
        assert_eq!(route(&app), Route::Node);
        if r == Route::Dashboard {
            // Continue opens the dashboard, which starts its read.
            script_read(&sc, "0.00200000", "0.00000000");
        }
        press(&app, label);
        pump_until(&app, label, idle);
        assert_eq!(route(&app), r, "{label}");
    }
}

/// SP-3: Start, Create and Restore (and Node opened from Start) show no rail.
#[test]
fn scpp_no_rail_on_start_create_restore() {
    let sc = script();
    let app = app_with(&sc, None);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert_eq!(captions(&app), Vec::<String>::new(), "Start");
    app.global::<ShellBridge>().invoke_navigate(Route::Node);
    assert_eq!(captions(&app), Vec::<String>::new(), "Node from Start");
    app.global::<ShellBridge>().invoke_navigate(Route::Start);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    assert_eq!(captions(&app), Vec::<String>::new(), "Create");
    app.global::<ShellBridge>().invoke_navigate(Route::Start);
    press(&app, "Open a Refugium from its plates");
    assert_eq!(route(&app), Route::Restore);
    assert_eq!(captions(&app), Vec::<String>::new(), "Restore");
}

// ---- A3: the unbuilt pages, "How Refugium works", "Finding your way" ----------------

/// The text lines and the button labels of the unbuilt page, top to bottom.
fn page_texts(app: &AppWindow) -> Vec<String> {
    let mut v: Vec<_> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.within("ReferencePage"))
        .collect();
    v.sort_by(|a, b| a.rect.1.partial_cmp(&b.rect.1).unwrap());
    v.into_iter().map(|t| t.text).collect()
}

fn page_buttons(app: &AppWindow) -> Vec<String> {
    let mut v: Vec<_> = ElementHandle::find_by_element_type_name(app, "ReferencePage")
        .flat_map(|p| {
            let mut out = Vec::new();
            let (px, py, pw, ph) = (
                p.absolute_position().x,
                p.absolute_position().y,
                p.size().width,
                p.size().height,
            );
            for l in ["Recovery manual", "Glossary", "Finding your way", "Close"] {
                for e in ElementHandle::find_by_accessible_label(app, l) {
                    let q = e.absolute_position();
                    if e.accessible_role() == Some(AccessibleRole::Button)
                        && q.x >= px
                        && q.y >= py
                        && q.x <= px + pw
                        && q.y <= py + ph
                    {
                        out.push((q.y, l.to_string()));
                    }
                }
            }
            out
        })
        .collect();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    v.into_iter().map(|(_, l)| l).collect()
}

const NV: &str = "Not in this version yet.";

fn rail_to(app: &AppWindow, caption: &str, r: Route) {
    rail_item(app, caption).invoke_accessible_default_action();
    pump_until(app, caption, |_| true);
    assert_eq!(route(app), r, "{caption}");
}

fn esc(app: &AppWindow) {
    common::press(app.window(), slint::platform::Key::Escape);
    pump_until(app, "Esc", |_| true);
}

/// SP-13 (STOP-2 (a), STOP-5): each unbuilt target is a page of T-NV-01 and
/// the button T-NV-02, with only its entry points; Close and Esc return as the
/// spec says.
#[test]
fn reference_pages_show_session_and_return_to_the_opening_screen() {
    let app = dashboard_at(1440.0);
    rail_to(&app, "Signers", Route::RailSigners);
    assert_eq!(page_texts(&app), names(&[NV, "Close"]));
    press(&app, "Close");
    assert_eq!(route(&app), Route::Dashboard, "Close from a rail page");
    // Plates: a Recovery manual button at the top.
    rail_to(&app, "Plates", Route::RailPlates);
    assert_eq!(
        page_buttons(&app),
        names(&["Recovery manual", "Close"]),
        "Plates"
    );
    assert!(page_texts(&app).contains(&"Plate check".to_owned()));
    press(&app, "Show identifiers");
    assert!(
        page_texts(&app).contains(
            &app.global::<mr_gui::ui::RestoreBridge>()
                .get_set_id()
                .to_string()
        )
    );
    press(&app, "Recovery manual");
    assert_eq!(route(&app), Route::ManualPage);
    assert!(page_texts(&app).contains(&"Watch wallet".to_owned()));
    press(&app, "Close");
    assert_eq!(route(&app), Route::RailPlates, "Close returns to Plates");
    press(&app, "Recovery manual");
    esc(&app);
    assert_eq!(route(&app), Route::RailPlates, "Esc returns to Plates");
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard, "Esc from a rail page");
    // Settings (C9-10 item 5): its own page, with the rows Recovery manual and Glossary; its
    // rows open the pages, whose Close returns to Settings; Esc returns to the dashboard.
    rail_to(&app, "Settings", Route::RailSettings);
    assert!(
        has_label(&app, "Recovery manual") && has_label(&app, "Glossary"),
        "Settings rows"
    );
    assert!(!has_label(&app, NV), "no T-NV-01 on Settings");
    press(&app, "Glossary");
    assert_eq!(route(&app), Route::GlossaryPage);
    assert!(page_texts(&app).contains(&"Relative lock".to_owned()));
    press(&app, "Close");
    assert_eq!(route(&app), Route::RailSettings);
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard);
    // How Refugium works (C9-9): the explainer modal over the dashboard, no page.
    press(&app, "How Refugium works");
    assert_eq!(route(&app), Route::Dashboard, "a modal, not a page");
    for b in ["Close", "Finding your way", "Recovery manual", "Glossary"] {
        assert!(
            by_role(&app, AccessibleRole::Button, b).is_some(),
            "the modal's {b}"
        );
    }
    press(&app, "Glossary");
    assert_eq!(route(&app), Route::GlossaryPage);
    press(&app, "Close");
    assert_eq!(
        route(&app),
        Route::Dashboard,
        "Close returns to the dashboard"
    );
    assert!(
        by_role(&app, AccessibleRole::Button, "Finding your way").is_some(),
        "with the modal open again"
    );
    esc(&app);
    assert!(
        by_role(&app, AccessibleRole::Button, "Finding your way").is_none(),
        "Esc closes the modal"
    );
}

/// SP-13: "Finding your way": T-FW-01, T-FW-02, thirteen items each a bold name
/// and a line in the order T-FW-03 to T-FW-15, no crumb; Esc and Close return
/// to "How Refugium works".
#[test]
fn scpp_finding_your_way_page() {
    let app = dashboard_at(1440.0);
    // FIX file workflow D11: the header's file line ("Your work in Restore is not saved.", the
    // fixture's Restore work has no file) takes a line of the page's height, so the window is
    // taller for the page's last button to stay in view.
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1300.0));
    press(&app, "How Refugium works");
    press(&app, "Finding your way");
    assert_eq!(route(&app), Route::FindingYourWay);
    let mut v: Vec<_> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.within("FindingPage"))
        .collect();
    v.sort_by(|a, b| a.rect.1.partial_cmp(&b.rect.1).unwrap());
    let texts: Vec<String> = v.iter().map(|t| t.text.clone()).collect();
    let items = [
        (
            "Dashboard: home.",
            "Every time you open your Refugium you land here. It shows each refuge on one time line, and what needs you next.",
        ),
        (
            "Plates.",
            "Every plate of your Refugium and when it was last checked. The Recovery manual button is at the top of this page.",
        ),
        (
            "Signers.",
            "Which signer has each wallet's policy registered, as this app recorded it.",
        ),
        (
            "Node.",
            "Your Bitcoin Core node. The mark at the end of the rail says whether it is synced: amounts and addresses need it.",
        ),
        (
            "Settings.",
            "This computer's settings: Help while you learn, and rows for the Recovery manual and the glossary.",
        ),
        (
            "Any cell opens its wallet.",
            "Click a cell to open that wallet: its balance, its wait or its date, and what you can do with it. Empty cells open too.",
        ),
        (
            "Recheck balance.",
            "Reads this Refugium from your node again. The time of the last read is beside it.",
        ),
        (
            "Receive.",
            "Pick a wallet, and Refugium opens it. If one is marked Suggested, it suits a deposit today.",
        ),
        (
            "How Refugium works.",
            "The short tour of Refugium. The Recovery manual and the glossary open from it too.",
        ),
        (
            "The path: where you are.",
            "All refuges, then the refuge, then the epoch. Click All refuges to go back to the dashboard, or the refuge's name to go back with its row picked out.",
        ),
        (
            "Esc goes up one level.",
            "From an action to its wallet, from a wallet to the dashboard.",
        ),
        (
            "This wallet's actions.",
            "Refresh the wait and Move forward each open a screen of two steps: what changes, then save for signing. When you finish, you come back to this wallet.",
        ),
        (
            "Send.",
            "Sends from this wallet only, the same way: build, save for signing, then back here.",
        ),
    ];
    let mut want: Vec<String> = vec![
        "Finding your way in Refugium Wallet".into(),
        "Everything starts at the dashboard. The rail (on the left, or along the top in a narrow window) takes you to the five places of your Refugium. A click on a cell takes you into one wallet. The path at the top of a wallet screen, or the Esc key, takes you back up.".into(),
    ];
    for (n, l) in items {
        want.push(n.into());
        want.push(l.into());
    }
    want.push("Close".into());
    assert_eq!(texts, want);
    for t in &v {
        let is_name = items.iter().any(|(n, _)| *n == t.text);
        if is_name {
            assert!(t.weight.unwrap_or(400) >= 600, "{:?} is bold", t.text);
        }
    }
    // C9-9 item 5: Close and Esc return to the dashboard with the explainer open again.
    press(&app, "Close");
    assert_eq!(route(&app), Route::Dashboard, "Close");
    assert!(by_role(&app, AccessibleRole::Button, "Finding your way").is_some());
    press(&app, "Finding your way");
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard, "Esc");
    assert!(by_role(&app, AccessibleRole::Button, "Finding your way").is_some());
}

// ---- A4: the wallet frame, crumb, Esc, the stub grid, Send re-homed -------------------

use mr_gui::ui::CreateBridge;

/// The grid's cells, top to bottom, with their accessible names T-GR-56
/// (`<R>, <EPOCH A11Y>: <TAG>, <AMOUNT>`); the grid build's lookup in place of the stub's `<W>`.
fn stub_cells(app: &AppWindow) -> Vec<(String, ElementHandle)> {
    let mut v: Vec<(String, ElementHandle)> =
        ElementHandle::find_by_element_type_name(app, "GridCell")
            .map(|e| (e.accessible_label().unwrap_or_default().to_string(), e))
            .collect();
    v.sort_by(|a, b| {
        let (p, q) = (a.1.absolute_position(), b.1.absolute_position());
        (p.y, p.x).partial_cmp(&(q.y, q.x)).unwrap()
    });
    v
}

/// `<R>` and `<E>` of a cell name T-GR-56 (`<E>` is "Origin" or "Epoch <numeral>": the name
/// carries the spoken form "Origin epoch" or "Epoch 3").
fn split_cell(label: &str) -> (String, String) {
    let head = label
        .split(": ")
        .next()
        .expect("a cell name <R>, <EPOCH A11Y>: ...");
    let i = head.rfind(", ").expect("a cell name <R>, <EPOCH A11Y>");
    let spoken = &head[i + 2..];
    let e = match spoken.strip_prefix("Epoch ") {
        None => "Origin".to_string(),
        Some(n) => {
            let n: usize = n.parse().expect("an epoch number");
            let roman = [
                "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X",
            ];
            format!("Epoch {}", roman[n])
        }
    };
    (head[..i].to_string(), e)
}

/// `<GLOSS e>` of an `<E>`: "Origin (epoch 0 in mr)", "Epoch II (epoch 2 in mr)".
fn gloss(e: &str) -> String {
    let n = match e {
        "Origin" => 0,
        _ => {
            let numeral = e.strip_prefix("Epoch ").expect("Epoch <numeral>");
            ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"]
                .iter()
                .position(|r| *r == numeral)
                .expect("a numeral")
                + 1
        }
    };
    format!("{e} (epoch {n} in mr)")
}

fn focused(app: &AppWindow) -> Option<String> {
    let nodes = common::dump(app);
    let rings = common::focus_rings(app);
    let &(x, y, w, h) = rings.first()?;
    nodes
        .into_iter()
        .filter(|n| common::INTERACTIVE.contains(&n.role))
        .filter(|n| {
            n.x >= x - 1.0 && n.y >= y - 1.0 && n.x + n.w <= x + w + 1.0 && n.y + n.h <= y + h + 1.0
        })
        .min_by(|a, b| {
            let gap = |n: &common::Node| {
                (n.x - x).abs() + (n.y - y).abs() + (n.w - w).abs() + (n.h - h).abs()
            };
            gap(a).total_cmp(&gap(b))
        })
        .map(|n| n.label)
}

/// Tab until the focus is on the control labelled `label` (at most 80 presses).
fn tab_to(app: &AppWindow, label: &str) {
    for _ in 0..80 {
        if focused(app).as_deref() == Some(label) {
            return;
        }
        common::tab(app.window());
    }
    panic!("the focus never reached {label:?}");
}

/// Every text item of the wallet frame's own page, top to bottom.
fn frame_texts(app: &AppWindow) -> Vec<(String, bool)> {
    let mut v: Vec<_> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.within("WalletScreen"))
        .collect();
    v.sort_by(|a, b| {
        (a.rect.1, a.rect.0)
            .partial_cmp(&(b.rect.1, b.rect.0))
            .unwrap()
    });
    v.into_iter().map(|t| (t.text, t.input)).collect()
}

fn texts_of(app: &AppWindow) -> Vec<String> {
    frame_texts(app).into_iter().map(|(t, _)| t).collect()
}

/// SP-6: a click, Enter and Space each on a stub cell, empty or funded, open
/// wallet (k, e) of that cell.
#[test]
fn scpp_stub_grid_opens_wallet() {
    let app = dashboard_at(1440.0);
    let cells = stub_cells(&app);
    assert!(!cells.is_empty(), "a stub cell per wallet");
    for (label, _) in &cells {
        for how in ["click", "Enter", "Space"] {
            let cell = stub_cells(&app)
                .into_iter()
                .find(|c| &c.0 == label)
                .expect("the cell")
                .1;
            if how == "click" {
                cell.invoke_accessible_default_action();
            } else {
                tab_to(&app, label);
                common::press(app.window(), if how == "Enter" { "\n" } else { " " });
            }
            pump_until(&app, how, |_| true);
            assert_eq!(route(&app), Route::Wallet, "{how} on {label}");
            let (r, e) = split_cell(label);
            assert!(
                texts_of(&app).contains(&r),
                "the title {r} for {how} on {label}"
            );
            assert!(
                texts_of(&app)
                    .iter()
                    .any(|t| t.starts_with(&format!("{} · Main wallet", gloss(&e)))),
                "the subtitle for {how} on {label}: {:?}",
                texts_of(&app)
            );
            esc(&app);
            assert_eq!(route(&app), Route::Dashboard, "back after {how}");
        }
    }
}

/// SP-5: the frame shows "All refuges › <R> › <E>" (all but the last a button),
/// T-SH-03, the title <R>, "<GLOSS e> · Main wallet" and Dashboard marked in the rail.
#[test]
fn scpp_wallet_frame() {
    let app = dashboard_at(1440.0);
    let (label, cell) = stub_cells(&app).into_iter().next().expect("a cell");
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    let (r, e) = split_cell(&label);
    let want_first = ["All refuges", r.as_str(), e.as_str(), "Esc", "up one level"];
    let texts = texts_of(&app);
    for w in want_first {
        assert!(texts.contains(&w.to_string()), "{w:?} in {texts:?}");
    }
    assert!(
        by_role(&app, AccessibleRole::Button, "All refuges").is_some(),
        "All refuges is a button"
    );
    assert!(
        ElementHandle::find_by_accessible_label(&app, &r)
            .any(|x| x.accessible_role() == Some(AccessibleRole::Button)),
        "<R> is a button"
    );
    assert!(
        !ElementHandle::find_by_accessible_label(&app, &e).any(|x| x.accessible_role()
            == Some(AccessibleRole::Button)
            && x.accessible_label().as_deref() == Some(e.as_str())
            && !stub_cells(&app)
                .iter()
                .any(|c| c.1.absolute_position() == x.absolute_position())),
        "<E>, the last part, is no button"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.starts_with(&format!("{} · Main wallet", gloss(&e)))),
        "{texts:?}"
    );
    assert_eq!(
        checked(&app),
        names(&["Dashboard"]),
        "Dashboard marked in the rail"
    );
}

/// SP-5: Esc goes up one level (wallet to dashboard; on the dashboard nothing);
/// "All refuges" opens the dashboard, "<R>" the dashboard with that refuge's
/// first cell focused.
#[test]
fn scp_breadcrumb_and_esc() {
    let app = dashboard_at(1440.0);
    esc(&app);
    assert_eq!(
        route(&app),
        Route::Dashboard,
        "Esc on the dashboard does nothing"
    );
    let cells = stub_cells(&app);
    let (label, cell) = cells.last().cloned().expect("a cell");
    let (r, _) = split_cell(&label);
    let first_of_r = cells
        .iter()
        .find(|c| split_cell(&c.0).0 == r)
        .expect("first cell")
        .0
        .clone();
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard, "Esc from a wallet");
    stub_cells(&app)
        .last()
        .unwrap()
        .1
        .invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    press(&app, "All refuges");
    assert_eq!(route(&app), Route::Dashboard, "All refuges");
    stub_cells(&app)
        .last()
        .unwrap()
        .1
        .invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    ElementHandle::find_by_accessible_label(&app, &r)
        .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
        .expect("the <R> crumb")
        .invoke_accessible_default_action();
    pump_until(&app, "the dashboard", |_| true);
    assert_eq!(route(&app), Route::Dashboard, "<R> opens the dashboard");
    assert_eq!(
        focused(&app),
        Some(first_of_r),
        "the first cell of the refuge has the focus"
    );
}

/// SP-10 (A4): from wallet (k, e), Send shows a fourth crumb part T-SD-01; its
/// "<E>" part opens the wallet; Back is the one button and returns there.
#[test]
fn scpp_send_fourth_crumb_back() {
    let app = dashboard_at(1440.0);
    let (label, cell) = stub_cells(&app).into_iter().next().expect("a cell");
    let (r, e) = split_cell(&label);
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    assert_eq!(route(&app), Route::RoundSend);
    for part in ["All refuges", r.as_str(), e.as_str()] {
        assert!(
            ElementHandle::find_by_accessible_label(&app, part)
                .any(|x| x.accessible_role() == Some(AccessibleRole::Button)),
            "{part:?} is a crumb button"
        );
    }
    let sends: Vec<_> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == "Send" && t.within("Crumb"))
        .collect();
    assert_eq!(sends.len(), 1, "the fourth part T-SD-01");
    // Canvas Q10 (boards win, board R1): Send's leaving button reads Cancel.
    assert_eq!(
        ElementHandle::find_by_accessible_label(&app, "Cancel").count(),
        1,
        "Cancel is one button"
    );
    ElementHandle::find_by_accessible_label(&app, &e)
        .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
        .expect("the <E> crumb")
        .invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet, "<E> opens the wallet");
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    press(&app, "Cancel");
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet, "Cancel returns to the wallet");
    press(&app, "Send");
    esc(&app);
    assert_eq!(route(&app), Route::Wallet, "Esc on Send is Back");
}

/// SP-5: with a modal open, Esc closes that modal and the screen stays.
#[test]
fn scpp_modal_esc_closes_modal_only() {
    let app = dashboard_at(1440.0);
    stub_cells(&app)
        .into_iter()
        .next()
        .unwrap()
        .1
        .invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    app.global::<CreateBridge>().set_close_asking(true);
    pump_until(&app, "the question", |_| true);
    esc(&app);
    assert_eq!(
        route(&app),
        Route::Wallet,
        "the screen stays under the modal"
    );
}

/// SP-8: each T-WS text of the wallet's cases is found on the real wallet screen, verbatim:
/// the kind in the subtitle, the plain line, the date card (T-WS-09 on the restore set's
/// date wallet) and no note for an epoch that takes deposits.
#[test]
fn scpp_wallet_texts_on_screen() {
    let app = dashboard_at(1440.0);
    let (label, cell) = stub_cells(&app)
        .into_iter()
        .find(|(l, _)| split_cell(l).1 == "Origin")
        .expect("the Origin cell");
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    let (r, _) = split_cell(&label);
    let texts = texts_of(&app);
    assert!(texts.contains(&r), "the title {r} in {texts:?}");
    assert!(
        texts.contains(&"Origin (epoch 0 in mr) · Main wallet · opens on a date".to_string()),
        "T-WS-03 in {texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.starts_with("At block 1,260,000, about ")),
        "T-WS-09 in {texts:?}"
    );
    assert!(
        !texts
            .iter()
            .any(|t| t == "Your heirs can spend these coins now"),
        "no open note while the epoch takes deposits: {texts:?}"
    );
    // Canvas Q10 (boards win): no plain line and no Show details on the wallet screen.
    assert!(
        !texts.iter().any(|t| t == "Show details"),
        "no Show details in {texts:?}"
    );
}

// ---- B3b: the actions card -----------------------------------------------------------

/// The refuge's title on the fixture's wallet (0, 0).
const FIXTURE_R: &str = "Owner and heir or emergency key";

/// `api::address` is the real one; the epoch calls answer from the test: `d` at `min_lead` 180
/// and `o` at 0 (SP-7).
struct EpochFake {
    d: refugium_view::balance::FirstEpoch,
    o: refugium_view::balance::FirstEpoch,
    /// What `api::address` answers (with one warning line), else the real one.
    addr: Option<String>,
}

impl refugium_view::balance::AddressApi for EpochFake {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        if let Some(a) = &self.addr {
            let mut out = mr_codec::api::Outcome {
                report: Default::default(),
                result: Ok((0, Some(a.clone()))),
            };
            out.report.warnings.push(WALK_WARNING.to_owned());
            return out;
        }
        refugium_view::balance::RealAddressApi.address(req, network, io)
    }

    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> refugium_view::balance::FirstEpoch {
        if req.min_lead == 180 {
            self.d.clone()
        } else {
            self.o.clone()
        }
    }
}

/// The dashboard over the fake, then the fixture's only wallet opened.
fn wallet_with(
    d: refugium_view::balance::FirstEpoch,
    o: refugium_view::balance::FirstEpoch,
) -> AppWindow {
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochFake { d, o, addr: None })));
    let app = dashboard_at(1440.0);
    mr_gui::balance_round::set_test_api(None);
    open_first_wallet(&app);
    app
}

fn open_first_wallet(app: &AppWindow) {
    // The grid places a wait refuge's cell at its date (GR-5.1): when it lies past the panel the
    // right-edge marker (GR-3.7) scrolls it into view.
    if stub_cells(app).is_empty() {
        let marker = ElementHandle::find_by_element_type_name(app, "MoreMarker")
            .next()
            .expect("a cell or the marker");
        marker.invoke_accessible_default_action();
        pump_until(app, "the marker", |_| true);
        mock_elapsed_time(Duration::from_millis(1));
        pump_until(app, "the marker's focus", |_| true);
    }
    let (_, cell) = stub_cells(app).into_iter().next().expect("a cell");
    cell.invoke_accessible_default_action();
    pump_until(app, "the wallet", |_| true);
    assert_eq!(route(app), Route::Wallet);
}

fn button(app: &AppWindow, label: &str) -> ElementHandle {
    by_role(app, AccessibleRole::Button, label).unwrap_or_else(|| panic!("no button {label:?}"))
}

fn count_of(app: &AppWindow, text: &str) -> usize {
    texts_of(app).iter().filter(|t| t.as_str() == text).count()
}

const T_WS_15: &str = "Each shows you what changes and the fee, then saves the transaction for signing. Nothing moves until it is signed and sent.";

/// G2-W3: on a date wallet the card lists Move forward above Refresh the wait.
#[test]
fn canvas_c3b_g2_w3_card_order_and_presses() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wallet_with(Epoch(2), Epoch(1));
    assert!(
        !app.global::<ShellBridge>().get_wallet_is_wait(),
        "a date wallet"
    );
    let (mv, rf) = (
        button(&app, "Move forward").absolute_position(),
        button(&app, "Refresh the wait").absolute_position(),
    );
    assert!(
        mv.y < rf.y,
        "Move forward above Refresh the wait: {mv:?} {rf:?}"
    );
    // (Each button's press is pinned by scpp_action_buttons_open_step1 on the wait wallet, where both are on;
    // a date wallet's Refresh is off and the fixture's Move forward is off too, so no press opens there.)
}

/// SP-8 item 6 (C3f G2-C7: reason under the button): the four buttons in order, each with its line or reason, then T-WS-15;
/// an off control is disabled (drawn at 0.5).
#[test]
fn scpp_actions_card_layout() {
    let app = dashboard_at(1440.0);
    open_first_wallet(&app);
    let order = ["Receive", "Send", "Move forward", "Refresh the wait"];
    let pos: Vec<_> = order
        .iter()
        .map(|l| button(&app, l).absolute_position())
        .collect();
    // Canvas Q10 (boards win): Receive then Send in the header, on one row; the card's two below.
    assert!(
        pos[0].x < pos[1].x && (pos[0].y - pos[1].y).abs() < 1.0,
        "header row {pos:?}"
    );
    assert!(
        pos[1].y < pos[2].y && pos[2].y < pos[3].y,
        "buttons top to bottom {pos:?}"
    );
    for l in order {
        let n = ElementHandle::find_by_accessible_label(&app, l)
            .filter(|x| x.accessible_role() == Some(AccessibleRole::Button))
            .count();
        assert_eq!(n, 1, "one {l} button, not a copy in the card");
    }
    // The fixture's wallet: Receive and Send on; Refresh and Move forward off with a reason.
    let on = order.map(|l| enabled(&app, l));
    assert_eq!(on, [true, true, false, false], "the on and off states");
    // (G2-W3: the fixture is a date wallet, so Move forward stands above Refresh the wait.)
    let reasons = [
        (
            "Refresh the wait",
            format!(
                "{FIXTURE_R} opens by date, so there is no wait to start again."
            ),
        ),
        (
            "Move forward",
            "Epoch I (epoch 1 in mr) lies beyond what an heir's default recovery scan finds today, so these coins cannot move there yet.".to_owned(),
        ),
    ];
    for (label, reason) in reasons {
        let b = button(&app, label);
        let (p, s) = (b.absolute_position(), b.size());
        let t = common::text_items(app.window())
            .into_iter()
            .find(|t| t.text == reason)
            .unwrap_or_else(|| panic!("the reason of {label}: {reason}"));
        // C3f G2-C7 (board D4): the reason stands under its button, not beside it.
        assert!(
            t.rect.1 >= p.y + s.height - 1.0 && (t.rect.0 - p.x).abs() < 2.0,
            "{label}'s reason under it: {:?} vs {p:?} {s:?}",
            t.rect
        );
    }
    let foot = rect_of(&app, T_WS_15);
    let last = button(&app, "Move forward");
    assert!(
        foot.1 >= last.absolute_position().y + last.size().height,
        "the foot under the buttons"
    );
    assert_eq!(count_of(&app, T_WS_15), 1);
}

/// SP-8: with d = 2, Receive is off with T-WS-16, T-WS-17 opens wallet (k, 2).
#[test]
fn scp_receive_off_outside_deposit_epoch() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wallet_with(Epoch(2), Epoch(1));
    assert!(!enabled(&app, "Receive"), "Receive is off");
    let reason = format!("{FIXTURE_R} takes deposits in Epoch II now, not here.");
    assert_eq!(
        count_of(&app, &reason),
        1, // the Receive here section's (SP-9); the card no longer holds Receive (canvas Q10)
        "T-WS-16 in {:?}",
        texts_of(&app)
    );
    assert_eq!(
        count_of(
            &app,
            "Refugium hands out each refuge's addresses in one epoch at a time."
        ),
        1,
        "T-WS-18"
    );
    assert!(enabled(&app, "Open Epoch II"), "T-WS-17");
    button(&app, "Open Epoch II").invoke_accessible_default_action();
    pump_until(&app, "wallet (0, 2)", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    let sb = app.global::<ShellBridge>();
    assert_eq!(
        (sb.get_wallet_k(), sb.get_wallet_e()),
        (0, 2),
        "wallet (0, 2)"
    );
    assert!(
        texts_of(&app).iter().any(|t| t == "Epoch II"),
        "the crumb names Epoch II in {:?}",
        texts_of(&app)
    );
}

/// SP-2 (I-2): with d refused no kind note shows; Receive, Refresh the wait and Move forward are
/// off, each with T-WS-19; mr's panel shows once, under the buttons, above T-WS-15.
#[test]
fn scp_deposit_epoch_refused_kinds() {
    use refugium_view::balance::FirstEpoch::Refused;
    let failure = "mr: the tip is out of range for this card".to_owned();
    let app = wallet_with(Refused(failure.clone()), Refused(failure.clone()));
    let t_ws_19 = format!(
        "Refugium Wallet cannot tell which epoch of {FIXTURE_R} takes deposits: mr refused, as shown below."
    );
    assert_eq!(
        count_of(&app, &t_ws_19),
        3, // two buttons and the Receive here section (SP-9); Receive stands in the header
        "T-WS-19 on two buttons and the section: {:?}",
        texts_of(&app)
    );
    for l in ["Receive", "Refresh the wait", "Move forward"] {
        assert!(!enabled(&app, l), "{l} is off");
    }
    let texts = texts_of(&app);
    for kind_note in [
        "Your heirs can spend these coins now",
        "and it stays open: coins sent here later",
        "inside your lead time",
    ] {
        assert!(
            !texts.iter().any(|t| t.contains(kind_note)),
            "no kind note {kind_note}"
        );
    }
    assert_eq!(count_of(&app, &failure), 1, "mr's panel once");
    let last = button(&app, "Move forward");
    let panel = rect_of(&app, &failure);
    let foot = rect_of(&app, T_WS_15);
    assert!(
        panel.1 >= last.absolute_position().y + last.size().height && panel.1 < foot.1,
        "mr's panel under the buttons, above the foot"
    );
}

// ---- C1: the Receive picker and the header's Receive ---------------------------------------

use refugium_view::balance::FirstEpoch;

/// Two refuges on one card (shape 0 and shape 1, set 4bd0732aa9c679de; the card of
/// refugium-view's regtest_send fixture).
const TCARD: &str = "mr1pe7gqsgqy9pzyyzq8kcggqzpzrrz4hl27ejqyqpqqxpzstgy6dgjcqzqtfw9kw3m6hvps\nmr1pe7gqsg9qsqrqnyvzz9xd9ecqqqv65qhe3rr7y5qyzcdvwwja8zphva37wu5uy2e7dm";
const TPLATES: [&str; 4] = [
    "@0=mk1ppcrxspqpcqetcgxaxdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7tvup337vsaruz6e mk1ppcrxsppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5upngveqrnqfypy79z45mg5",
    "@1=mk1ppckrvpqpcq3fl4pfwx8ufgqlcpue0vssqygrqyqsqygrqyqsqyqgdv8eukzwm62nd2r29k222un0dak94cxl6zuarshqw6609tue63ux8xz mk1ppckrvpp3s3que6jsgd6caqx5adgy2grwy0ygr9gpfw0lecl2zmdnpd38hxqyw8yend63fjz09ly57q09ptvtpky35r64dw2j6u9hffn0",
    "@2=mk1ppu6nrpqpcq3fl4pfvzcdvwwlcpue0vssqygrqyqsqyg9qyqsqyqgdv8e77pvdfk4rsuk359lwfqvtwpzjas5zhe5frvzcpx62pkz98ycf4p mk1ppu6nrppfe9fjywmq6na6afpjwms7ucz5yj52qt52d0tfvnducdrqysl6ll5jw56rrj2y4cj5t792z0amm47df3mp5yae0kjh9vusw6zq",
    "@3=mk1pphfmypqpcq3fl4pfdwn3qmklcpue0vssqygrqyqsqyg8qyqsqyqgdv8eucqhdw0vvj3j2ljv7dte6f6aavymvad9aj05jucw7z48aj9vsa0 mk1pphfmyppx0mz2mdrsfk5symyyrwzxyqz6wsnrngmr323648juvc6ckhd4cdlk43xlc32cglsllsujt9jrj3t5ajgsv2j9ye5hqnz3auzr",
];
const TSC: [&str; 4] = [
    "4bd0732aa9c679de:@0=sc:d114-0f78-87b6-4013-1d10-348b-7ad7-8c49",
    "4bd0732aa9c679de:@1=sc:6398-17a1-303c-d58c-d8b7-1ab7-b046-99a2",
    "4bd0732aa9c679de:@2=sc:de2b-6ae4-3d17-fd61-0559-cf3a-1c28-c45a",
    "4bd0732aa9c679de:@3=sc:7215-771c-6e5a-13c6-43bc-649c-c937-bd27",
];
const TN: &str = "watch-4bd0732a";

/// The two-refuge card's watch descriptors, as mr exports them.
fn t_descriptors() -> Vec<mr_codec::api::WatchDescriptor> {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: TCARD.lines().map(str::to_owned).collect(),
                keys: KeyRequest {
                    keys: TPLATES.iter().map(|p| (*p).to_owned()).collect(),
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: TSC
                        .iter()
                        .map(|s| mr_codec::seatcheck::parse(s).unwrap())
                        .collect(),
                },
                height: Some(324_700),
                time: Some(1_790_985_704),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1
        })
        .unwrap()
        .join()
        .unwrap()
}

fn t_usable() -> serde_json::Value {
    json!({ "walletname": TN, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": 0,
            "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } })
}

/// The calls of a run that finds the two-refuge card's descriptors present (Watching).
fn script_run_two(sc: &ScriptedCore) {
    let descs: Vec<serde_json::Value> = t_descriptors()
        .into_iter()
        .map(|w| json!({ "desc": w.descriptor }))
        .collect();
    sc.reply(Method::ListWallets, json!([TN]));
    sc.reply(Method::GetWalletInfo, t_usable());
    sc.reply(Method::GetWalletInfo, t_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": TN, "descriptors": descs }),
    );
}

/// One Balance read of the two-refuge card: 0.0015 sBTC in wallet (0, 0), 0.0005 in (1, 0).
fn script_read_two(sc: &ScriptedCore) {
    let d = t_descriptors();
    let recv = |k: usize| {
        refugium_view::wallet::wallet_descriptor(&d, k, 0)
            .expect("a receive descriptor")
            .descriptor
            .clone()
    };
    let utxo = |n: u64, amount: &str, parent: &str| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, t_usable());
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{}, {}]",
            utxo(1, "0.00150000", &recv(0)),
            utxo(2, "0.00050000", &recv(1))
        ),
    );
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00200000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
}

/// d(k) from the test, o(k) always the origin.
struct ShapeFake {
    d: Vec<FirstEpoch>,
}

impl refugium_view::balance::AddressApi for ShapeFake {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        refugium_view::balance::RealAddressApi.address(req, network, io)
    }

    fn first_receivable_epoch(
        &self,
        req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> FirstEpoch {
        if req.min_lead == 180 {
            self.d[req.shape.unwrap_or(0)].clone()
        } else {
            FirstEpoch::Epoch(0)
        }
    }
}

/// The dashboard of the two-refuge card with its read made over `d` (d(0), d(1)), at 1440 px.
fn dashboard_two(d: Vec<FirstEpoch>) -> AppWindow {
    let sc = script();
    script_run_two(&sc);
    // The window takes the address API at its installation.
    mr_gui::balance_round::set_test_api(Some(Arc::new(ShapeFake { d })));
    let app = app_with(&sc, None);
    mr_gui::balance_round::set_test_api(None);
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open a Refugium from its plates");
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_card(TCARD.into());
    for p in TPLATES {
        let i = rb.invoke_add_plate();
        rb.invoke_edit_plate(i, p.into());
    }
    for s in TSC {
        let i = rb.invoke_add_seat_check();
        rb.invoke_edit_seat_check(i, s.into());
    }
    assert!(rb.invoke_open_step(5));
    drop(rb);
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    script_read_two(&sc);
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    resize(&app, 1440.0);
    app
}

/// The dashboard of the one-refuge fixture with its read made over `d` and `o`.
fn dashboard_over(d: FirstEpoch, o: FirstEpoch) -> AppWindow {
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochFake { d, o, addr: None })));
    let app = dashboard_at(1440.0);
    mr_gui::balance_round::set_test_api(None);
    app
}

const T_RC_01: &str = "Receive into which refuge?";
const T_RC_02: &str = "Refugium gives you the next address of the epoch that takes deposits now, on that epoch's screen.";

/// The picker's rows, top to bottom: (text, enabled).
fn picker_rows(app: &AppWindow) -> Vec<(String, bool)> {
    let mut v: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "PickerRowButton").collect();
    v.sort_by(|a, b| {
        a.absolute_position()
            .y
            .partial_cmp(&b.absolute_position().y)
            .unwrap()
    });
    v.into_iter()
        .map(|e| {
            (
                e.accessible_label().unwrap_or_default().to_string(),
                e.accessible_enabled().unwrap_or(false),
            )
        })
        .collect()
}

fn open_picker(app: &AppWindow) {
    press(app, "Receive");
    pump_until(app, "the picker", |a| !picker_rows(a).is_empty());
}

fn picker_closed(app: &AppWindow) {
    pump_until(app, "the picker closes", |a| picker_rows(a).is_empty());
    assert!(
        !common::text_items(app.window())
            .iter()
            .any(|t| t.text == T_RC_01),
        "no picker title"
    );
}

/// The wide dashboard toolbar, in reading order: Recheck balance, Receive, How
/// Refugium works, in one column; with no read with amounts Receive is disabled and its reason is
/// the panel's text. (The bright border of Recheck balance is the `primary` look, which the
/// accessibility tree does not carry: not observed here.)
#[test]
fn scpp_dashboard_header_buttons() {
    let app = dashboard_at(1440.0);
    let b: Vec<_> = ["Recheck balance", "Receive", "How Refugium works"]
        .iter()
        .map(|l| button(&app, l))
        .collect();
    let at: Vec<_> = b.iter().map(|e| e.absolute_position()).collect();
    assert!(
        at[0].x < at[1].x && at[1].x < at[2].x,
        "ordered toolbar: {at:?}"
    );
    assert!(
        (at[0].y - at[1].y).abs() < 1.0 && (at[1].y - at[2].y).abs() < 1.0,
        "one horizontal row at desktop width: {at:?}"
    );
    let total = rect_of(&app, "Where your bitcoin rests");
    assert!(at[1].x > total.0, "the right column");
    assert!(enabled(&app, "Receive"), "Receive is on with a read");
    // No read with amounts: Receive is disabled; its reason is the panel's text.
    let sc = script();
    let app = watching(&sc);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    let panel = "Press Recheck balance to read this Refugium's amounts.";
    assert!(!enabled(&app, "Receive"), "Receive is off with no read");
    assert_eq!(
        button(&app, "Receive")
            .accessible_description()
            .unwrap_or_default()
            .to_string(),
        panel,
        "its reason is the panel's text"
    );
}

/// SP-9: choosing a row opens wallet (k, d(k)) with Receive pressed set; Cancel and Esc close the
/// picker only. Two refuges, d(0) = 0, d(1) = 2.
#[test]
fn scpp_picker_choose() {
    let app = dashboard_two(vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(2)]);
    let cells = stub_cells(&app);
    let (r0, _) = split_cell(&cells[0].0);
    let (r1, _) = split_cell(&cells[1].0);
    open_picker(&app);
    let texts: Vec<String> = common::text_items(app.window())
        .into_iter()
        .map(|t| t.text)
        .collect();
    assert!(texts.iter().any(|t| t == T_RC_01), "T-RC-01 in {texts:?}");
    assert!(texts.iter().any(|t| t == T_RC_02), "T-RC-02");
    let rows = picker_rows(&app);
    assert_eq!(rows.len(), 2, "one row per refuge: {rows:?}");
    assert!(
        rows[0]
            .0
            .starts_with(&format!("{r0}: deposits go to Origin"))
            && rows[0].1,
        "row 0 {rows:?}"
    );
    assert!(
        rows[1]
            .0
            .starts_with(&format!("{r1}: deposits go to Epoch II"))
            && rows[1].1,
        "row 1 {rows:?}"
    );
    // Cancel closes the picker only.
    press(&app, "Cancel");
    picker_closed(&app);
    assert_eq!(route(&app), Route::Dashboard);
    // Esc closes the picker only.
    open_picker(&app);
    esc(&app);
    picker_closed(&app);
    assert_eq!(route(&app), Route::Dashboard, "Esc stays on the dashboard");
    // Choosing row 1 opens wallet (1, 2) with Receive pressed.
    open_picker(&app);
    let second = ElementHandle::find_by_element_type_name(&app, "PickerRowButton")
        .max_by(|a, b| {
            a.absolute_position()
                .y
                .partial_cmp(&b.absolute_position().y)
                .unwrap()
        })
        .expect("row 1");
    second.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    let sb = app.global::<ShellBridge>();
    assert_eq!(
        (sb.get_wallet_k(), sb.get_wallet_e()),
        (1, 2),
        "wallet (1, d(1))"
    );
    assert!(sb.get_receive_pressed(), "Receive pressed");
    picker_closed(&app);
    drop(sb);
    // A cell opens a wallet with Receive not pressed.
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    stub_cells(&app)[0].1.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    assert!(
        !app.global::<ShellBridge>().get_receive_pressed(),
        "a cell does not press Receive"
    );
}

/// D1 board (canvas C3b item 4, boards win): each picker row draws the refuge's name as its own heading line with
/// the sentence "Deposits go to <E>..." below it, inside the row; the row's accessible label stays the whole
/// sentence with the refuge's name.
#[test]
fn canvas_c3b_d1_picker_row_heading_and_sentence() {
    let app = dashboard_two(vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(2)]);
    let cells = stub_cells(&app);
    let (r0, _) = split_cell(&cells[0].0);
    open_picker(&app);
    let mut rows: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "PickerRowButton").collect();
    rows.sort_by(|a, b| {
        a.absolute_position()
            .y
            .partial_cmp(&b.absolute_position().y)
            .unwrap()
    });
    let (p, sz) = (rows[0].absolute_position(), rows[0].size());
    assert!(
        rows[0]
            .accessible_label()
            .unwrap_or_default()
            .starts_with(&format!("{r0}: deposits go to Origin")),
        "the label keeps the whole sentence with the refuge's name"
    );
    let items = common::text_items(app.window());
    let inside = |t: &common::TextItem| {
        t.rect.0 >= p.x - 0.5
            && t.rect.1 >= p.y - 0.5
            && t.rect.0 + t.rect.2 <= p.x + sz.width + 0.5
            && t.rect.1 + t.rect.3 <= p.y + sz.height + 0.5
    };
    let name = items
        .iter()
        .find(|t| t.text == r0 && inside(t))
        .unwrap_or_else(|| panic!("the refuge name as its own text in row 0: {items:?}"));
    let sentence = items
        .iter()
        .find(|t| t.text.starts_with("Deposits go to Origin") && inside(t))
        .expect("the sentence in row 0");
    assert!(
        name.rect.1 + name.rect.3 <= sentence.rect.1 + 0.5,
        "the name is the heading line, above the sentence"
    );
}

/// SP-2 (I-2), SP-9: one refuge whose d is none (or refused) opens the picker with its one row
/// greyed, reading T-SD-10 (T-WS-19); one refuge with an epoch skips the picker.
#[test]
fn scpp_picker_none_row() {
    let t_sd_10 = format!(
        "Every epoch of {FIXTURE_R} has opened to your heirs or opens within 180 days, so mr names none of them for deposits."
    );
    let t_ws_19 = format!(
        "Refugium Wallet cannot tell which epoch of {FIXTURE_R} takes deposits: mr refused, as shown below."
    );
    for (d, text) in [
        (FirstEpoch::None, t_sd_10),
        (FirstEpoch::Refused("mr: out of range".to_owned()), t_ws_19),
    ] {
        let app = dashboard_over(d, FirstEpoch::Epoch(1));
        open_picker(&app);
        assert_eq!(
            picker_rows(&app),
            vec![(text.clone(), false)],
            "one greyed row"
        );
        assert_eq!(route(&app), Route::Dashboard, "no wallet opened");
        // Pressing the greyed row does nothing.
        ElementHandle::find_by_element_type_name(&app, "PickerRowButton")
            .next()
            .unwrap()
            .invoke_accessible_default_action();
        pump_until(&app, "nothing", |_| true);
        assert_eq!(route(&app), Route::Dashboard);
        press(&app, "Cancel");
        picker_closed(&app);
    }
    // One refuge with an epoch: no picker, wallet (0, d) with Receive pressed.
    let app = dashboard_over(FirstEpoch::Epoch(2), FirstEpoch::Epoch(1));
    press(&app, "Receive");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    assert!(picker_rows(&app).is_empty(), "no picker");
    let sb = app.global::<ShellBridge>();
    assert_eq!(
        (sb.get_wallet_k(), sb.get_wallet_e()),
        (0, 2),
        "wallet (0, d(0))"
    );
    assert!(sb.get_receive_pressed());
}

// ---- C2: Receive here and the hand-out ----------------------------------------------------

const T_RH_01: &str = "Receive here";
// G2-W5: the section has no button; the actions card's Receive starts the read.
const T_RH_02: &str = "Receive";
const T_RH_03: &str = "Press Receive to get this wallet's next address.";
const T_RB_06: &str = "Shown until a payment to it arrives. Before you give it to a second payer, press Recheck balance: once Bitcoin Core sees the first payment, Recheck balance gives a new address.";

/// Core's and mr's address of index `i` of wallet (0, 0) of the restore set (signet).
fn a_of(i: u32) -> String {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            mr_codec::export::addresses(
                &set_descs()[0],
                [u64::from(i), u64::from(i)],
                mr_codec::api::Network::Signet,
            )
            .unwrap()[0]
                .clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// A Receive read that finds index 0 unused on wallet (0, 0).
fn add_receive_read(sc: &ScriptedCore) {
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([a_of(0)]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
}

/// SP-9: two refuges, the picker lists both with T-RC rows; one refuge, Receive opens wallet
/// (0, d) with the hand-out started (the address shows on that wallet's screen).
#[test]
fn scp_header_receive_picker() {
    let app = dashboard_two(vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(0)]);
    open_picker(&app);
    let rows = picker_rows(&app);
    assert_eq!(rows.len(), 2, "both refuges: {rows:?}");
    assert!(
        rows.iter()
            .all(|(t, on)| *on && t.contains(": deposits go to Origin")),
        "T-RC rows: {rows:?}"
    );
    press(&app, "Cancel");
    picker_closed(&app);
    // One refuge: the hand-out starts with the click.
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    add_receive_read(&sc);
    press(&app, "Receive");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    assert_eq!(route(&app), Route::Wallet);
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        a_of(0),
        "wallet (0, 0)'s first address"
    );
}

/// SP-9: the section's order is heading, button, box, Copy, the amber lines, T-RB-06, mr's panel;
/// at rest the box holds T-RH-03; off, the section shows the off reason instead of button and box.
#[test]
fn scpp_receive_section() {
    use refugium_view::balance::{NO_SIGNER_TEXT, SIGNER_TRAILER};
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    let y = |t: &str| rect_of(&app, t).1;
    let at_rest = [T_RH_01, T_RH_03];
    assert!(y(at_rest[0]) < y(at_rest[1]), "heading above the empty box");
    assert_eq!(count_of(&app, T_RB_06), 0, "T-RB-06 only with an address");
    add_receive_read(&sc);
    press(&app, T_RH_02);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    let address = a_of(0);
    let order = [
        y(T_RH_01),
        y(&address),
        button(&app, "Copy").absolute_position().y,
        y(SIGNER_TRAILER),
        y(NO_SIGNER_TEXT),
        y(T_RB_06),
        y("What mr printed"),
    ];
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "heading, box, Copy, amber lines, T-RB-06, mr's panel: {order:?}"
    );
    assert_eq!(count_of(&app, T_RH_03), 0, "the empty-box text is gone");
    // Off (e is not d(k)): the reason instead of button and box.
    let app = wallet_with(FirstEpoch::Epoch(2), FirstEpoch::Epoch(1));
    assert!(
        by_role(&app, AccessibleRole::Button, "Show the next address").is_none(),
        "no button while off"
    );
    assert_eq!(count_of(&app, T_RH_03), 0, "no box while off");
    let reason = format!("{FIXTURE_R} takes deposits in Epoch II now, not here.");
    assert_eq!(
        count_of(&app, &reason),
        1,
        "the section's only (canvas Q10)"
    );
}

/// G2-W5 (canvas C3b, boards win): the Receive here section has no "Show the next address" button, at
/// rest or with an address; the sentence T-RH-03 stands alone, and the actions card's Receive starts the read.
#[test]
fn canvas_c3b_g2_w5_receive_no_next_button() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    assert!(
        by_role(&app, AccessibleRole::Button, "Show the next address").is_none(),
        "no Show the next address button at rest"
    );
    assert_eq!(count_of(&app, T_RH_03), 1, "the sentence is shown");
    add_receive_read(&sc);
    press(&app, "Receive");
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    assert!(
        by_role(&app, AccessibleRole::Button, "Show the next address").is_none(),
        "no Show the next address button with an address"
    );
}

/// SP-9: the actions card's Receive scrolls to the section, focuses its button and presses it only
/// when no address shows.
#[test]
fn scpp_receive_scroll_focus_press() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    // A window that ends just under the Receive here heading (boards D3, D4: the column stands
    // beside the actions card, so both start at the same height): the section's body is cut off.
    let card = rect_of(&app, T_RH_01).1 + 90.0;
    app.window().set_size(slint::LogicalSize::new(1440.0, card));
    pump_until(&app, "the resize", |_| true);
    let before = rect_of(&app, T_RH_01);
    add_receive_read(&sc);
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    button(&app, "Receive").invoke_accessible_default_action();
    pump_until(&app, "the click", |_| true);
    let early = focused(&app);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    let h = rect_of(&app, T_RH_01);
    assert!(
        h.1 < before.1 - 100.0,
        "the page scrolled the section up: {before:?} -> {h:?}"
    );
    assert!(h.1 >= 0.0 && h.1 + h.3 <= card, "scrolled into view: {h:?}");
    let _ = early;
    // With an address showing, the card's Receive scrolls and focuses but does not press.
    add_receive_read(&sc);
    resize(&app, 1440.0);
    // (C3f: the page is taller now, so the scroll the first press left is not clamped away by the resize;
    // back to the top, where the header's Receive stands.)
    for _ in 0..50 {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: slint::LogicalPosition::new(720.0, 400.0),
            delta_x: 0.0,
            delta_y: 200.0,
        });
    }
    pump_until(&app, "the scroll", |_| true);
    app.window().set_size(slint::LogicalSize::new(1440.0, card));
    pump_until(&app, "the second resize", |_| true);
    let second_before = rect_of(&app, T_RH_01);
    let events = sc.events().len();
    button(&app, "Receive").invoke_accessible_default_action();
    pump_until(&app, "nothing runs", |_| true);
    let second = rect_of(&app, T_RH_01);
    assert!(
        second.1 < second_before.1 - 100.0,
        "{second_before:?} -> {second:?}"
    );
    assert!(second.1 >= 0.0 && second.1 + second.3 <= card, "{second:?}");
    assert_eq!(sc.events().len(), events, "no second hand-out");
    assert!(!app.global::<NodeBridge>().get_job_running());
}

/// SP-7, SP-8 item 7: a wallet screen has its own Recheck balance button (T-RB-06 tells the holder
/// to press it); with an address showing, one press runs the Balance read and then the Receive read
/// for the same wallet (one press, two jobs).
#[test]
fn scpp_recheck_reruns_receive_on_screen() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    add_receive_read(&sc);
    press(&app, T_RH_02);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    assert!(
        count_of(&app, T_RB_06) > 0,
        "T-RB-06 shows with the address"
    );
    // The Balance read, then the Receive read the press chains behind it.
    script_read(&sc, "0.00200000", "0.00000000");
    add_receive_read(&sc);
    press(&app, "Recheck balance");
    pump_until(&app, "both reads", |a| {
        idle(a) && sc.calls().last() == Some(&Method::GetReceivedByAddress)
    });
    let methods = sc.calls();
    assert_eq!(
        methods.last(),
        Some(&Method::GetReceivedByAddress),
        "the Receive read ran after the Balance read: {methods:?}"
    );
    assert!(
        methods.contains(&Method::GetBalances),
        "the Balance read ran: {methods:?}"
    );
}

// ---- Phase D: Send in the new shell --------------------------------------------------------

const SEND_PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
/// mr's receive and change addresses at index 0 of the restore set (descriptors 0 and 1): the
/// sweep and the Send PSBTs pay them, so the scripted Builds assert `addr_of` gives them.
const RECEIVE0: &str = "tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n";
const CHANGE0: &str = "tb1q5nr3sedf2y56hzvylf9kcrgdnyg0hzgtgeqel2nl3ttvn4qxa77saxhleq";
/// Send's PSBT from `walletcreatefundedpsbt`, in base64 (bug hunt fix review r3 F1: Build checks
/// the bytes): a real BIP 174 PSBT spending (txid 1, vout 0) and (txid 2, vout 0) with
/// `witness_utxo` 150,000 and 50,000 sat, paying [`SEND_PAY`] 150,000 sat and [`CHANGE0`] 49,859
/// sat. Generated once with `bitcoin` 0.32 (the shape of refugium-view's
/// `send_support::psbt_bytes`).
const SEND_PSBT: &str = "cHNidP8BAKYCAAAAAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD9////AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP3///8C8EkCAAAAAAAWABR1HnboGZGW1FSUHEXRs6Mj8UM71sPCAAAAAAAAIgAgpMcYZalRKauJhPpLbA0NmRD7iQtGQZ+qf4rWydQG770AAAAAAAEBK/BJAgAAAAAAIgAgBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcAAQErUMMAAAAAAAAiACAHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwAAAA==";
/// Refresh the wait's and Move forward's PSBT: the same inputs, all 199,859 sat to [`RECEIVE0`]
/// (the target, `addr_of(0, 0)`), no change.
const SWEEP_PSBT: &str = "cHNidP8BAIcCAAAAAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD9////AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP3///8BswwDAAAAAAAiACAPSrRLcnf7xw5zI/FEU7spkG3gU7VCghqB6xSOs3+K/wAAAAAAAQEr8EkCAAAAAAAiACAHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwABAStQwwAAAAAAACIAIAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHAAA=";

/// The address of the restore set's descriptor `d` at index `i`.
fn addr_of(d: usize, i: u32) -> String {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            mr_codec::export::addresses(
                &set_descs()[d],
                [u64::from(i), u64::from(i)],
                mr_codec::api::Network::Signet,
            )
            .unwrap()[0]
                .clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// One Build over the restore set's two funded chains: the tip, Pay to, the change address (the
/// first unused index of the change chain), the coins, the funded PSBT and its decoding.
fn script_send_build(sc: &ScriptedCore) {
    let d = set_descs();
    let change = addr_of(1, 0);
    assert_eq!(change, CHANGE0, "the change address SEND_PSBT pays");
    let utxo = |n: u64, amount: &str, parent: &str| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(
        Method::ValidateAddress,
        json!({ "isvalid": true, "address": SEND_PAY }),
    );
    sc.reply(
        Method::GetAddressInfo,
        json!({ "address": SEND_PAY, "ismine": false }),
    );
    sc.reply(Method::DeriveAddresses, json!([change]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{}, {}]",
            utxo(1, "0.00150000", &d[0]),
            utxo(2, "0.00050000", &d[1])
        ),
    );
    sc.reply_text(
        Method::WalletCreateFundedPsbt,
        &format!("{{\"psbt\": \"{SEND_PSBT}\", \"fee\": 0.00000141, \"changepos\": 1}}"),
    );
    sc.reply_text(
        Method::DecodePsbt,
        &format!(
            "{{\"tx\": {{\"vin\": [{{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000001\", \"vout\": 0}}, {{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000002\", \"vout\": 0}}], \"vout\": [\
             {{\"value\": 0.00150000, \"n\": 0, \"scriptPubKey\": {{\"address\": \"{SEND_PAY}\"}}}}, \
             {{\"value\": 0.00049859, \"n\": 1, \"scriptPubKey\": {{\"address\": \"{change}\"}}}}]}}, \
             \"inputs\": [{{\"witness_utxo\": {{\"amount\": 0.00150000}}}}, \
             {{\"witness_utxo\": {{\"amount\": 0.00050000}}}}], \"fee\": 0.00000141}}"
        ),
    );
}

/// SP-10 (erratum E7): the lead T-SD-02 heads the screen, the From card and T-SD-04 show, the
/// everything choice reads T-SD-06 and, after a save, T-SD-07 shows.
#[test]
fn scpp_send_texts_on_screen() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    // FIX file workflow D11: the header's file line takes a line of the page's height, so the
    // window is taller for the page's last lines to stay in view.
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1300.0));
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    assert_eq!(route(&app), Route::RoundSend);
    let t_sd_02 = "Refugium builds the transaction and saves it as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.";
    assert!(
        common::shows_line(&app, t_sd_02),
        "T-SD-02 is on the screen"
    );
    assert!(
        common::shows_line(
            &app,
            "Send spends only from this wallet. To send from another one, open it from the dashboard."
        ),
        "T-SD-04"
    );
    assert!(
        by_role(
            &app,
            AccessibleRole::Checkbox,
            "Send everything from this wallet"
        )
        .is_some(),
        "T-SD-06 is the everything choice"
    );
    assert!(
        by_role(
            &app,
            AccessibleRole::Checkbox,
            "Send everything from this epoch"
        )
        .is_none(),
        "the old label is gone"
    );

    // Build and save: T-SD-07 shows under "Saved to <path>.".
    let s = app.global::<mr_gui::ui::SendBridge>();
    s.invoke_pay_to_edited(SEND_PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    script_send_build(&sc);
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<mr_gui::ui::SendBridge>().get_has_review()
    });
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the save dialog", |a| {
        a.global::<mr_gui::ui::SendBridge>().get_save_open()
    });
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mr-gui-scpp-send")
        .join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("unsigned.psbt");
    s.set_save_path(path.display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |a| {
        !a.global::<mr_gui::ui::SendBridge>().get_save_open()
    });
    let t_sd_07 = "A PSBT you build before this one confirms spends the same coins: only one of them can confirm.";
    assert!(common::shows_line(&app, t_sd_07), "T-SD-07 after a save");
}

/// R1 board (canvas C3b item 9, boards win): after a save on Send the foot button reads "Back to <E>" as a primary
/// button, not the outlined "Cancel"; it returns to the wallet.
#[test]
fn canvas_c3b_g4_r1_11_back_to_after_save() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1300.0));
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    assert_eq!(route(&app), Route::RoundSend);
    assert!(
        by_role(&app, AccessibleRole::Button, "Cancel").is_some(),
        "Cancel before a save"
    );
    assert!(by_role(&app, AccessibleRole::Button, "Back to Origin").is_none());
    let s = app.global::<mr_gui::ui::SendBridge>();
    s.invoke_pay_to_edited(SEND_PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    script_send_build(&sc);
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<mr_gui::ui::SendBridge>().get_has_review()
    });
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the save dialog", |a| {
        a.global::<mr_gui::ui::SendBridge>().get_save_open()
    });
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mr-gui-c3b-back")
        .join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    s.set_save_path(dir.join("unsigned.psbt").display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |a| {
        !a.global::<mr_gui::ui::SendBridge>().get_save_open()
    });
    assert!(
        by_role(&app, AccessibleRole::Button, "Cancel").is_none(),
        "no Cancel button after a save"
    );
    let back = button(&app, "Back to Origin");
    // A primary button: the same fill as Build PSBT.
    let fill = |e: &ElementHandle| {
        let (p, z) = (e.absolute_position(), e.size());
        common::boxes(app.window())
            .into_iter()
            .find(|b| {
                b.within("WizButton")
                    && (b.rect.0 - p.x).abs() < 1.0
                    && (b.rect.1 - p.y).abs() < 1.0
                    && (b.rect.2 - z.width).abs() < 1.0
            })
            .map(|b| b.background)
    };
    assert_eq!(fill(&back), fill(&button(&app, "Build PSBT")), "primary");
    press(&app, "Back to Origin");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
}

/// Send opened from the first wallet at `width` px, a PSBT built (Review shown).
fn send_built_at(width: f32) -> AppWindow {
    let sc = script();
    let app = dashboard_with(&sc, width);
    app.window()
        .set_size(slint::LogicalSize::new(width, 3000.0));
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    assert_eq!(route(&app), Route::RoundSend);
    let s = app.global::<mr_gui::ui::SendBridge>();
    s.invoke_pay_to_edited(SEND_PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    script_send_build(&sc);
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<mr_gui::ui::SendBridge>().get_has_review()
    });
    for _ in 0..3 {
        pump_until(&app, "settled", |_| true);
    }
    app
}

/// R1 board (canvas C3b item 10, boards win): two cards at the left (From; then Pay to, Amount, Fee rate, Build) and
/// "The PSBT" card at the right holding the Review, its top level with the From card's; Send everything stands beside
/// Amount. At 960 px and under they stack in one column.
#[test]
fn canvas_c3b_g4_r1_2_send_cards() {
    let boxes_of = |app: &AppWindow, t: &str| {
        common::boxes(app.window())
            .into_iter()
            .filter(|b| b.within(t) && b.border_width == 1.0 && b.radius == 12.0)
            .map(|b| b.rect)
            .collect::<Vec<_>>()
    };
    let app = send_built_at(1440.0);
    let (from, form, psbt) = (
        boxes_of(&app, "SendFromCard"),
        boxes_of(&app, "SendFormCard"),
        boxes_of(&app, "SendPsbtCard"),
    );
    assert_eq!(
        (from.len(), form.len(), psbt.len()),
        (1, 1, 1),
        "three cards"
    );
    let (from, form, psbt) = (from[0], form[0], psbt[0]);
    assert!(
        psbt.0 >= form.0 + form.2,
        "The PSBT stands to the right of the form: {psbt:?} {form:?}"
    );
    assert!(
        (psbt.1 - from.1).abs() < 1.5,
        "level with the From card: {psbt:?} {from:?}"
    );
    assert!(
        form.1 >= from.1 + from.3,
        "the form card is under the From card"
    );
    assert!(
        common::text_items(app.window())
            .iter()
            .any(|t| t.text == "The PSBT"),
        "the card's heading"
    );
    let review = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text.starts_with("Inputs: "))
        .expect("the Review");
    assert!(
        review.rect.0 >= psbt.0 && review.rect.0 + review.rect.2 <= psbt.0 + psbt.2 + 0.5,
        "the Review is in the card"
    );
    // Send everything beside Amount: its centre inside the Amount field's rows.
    let field = ElementHandle::find_by_accessible_label(&app, "Amount")
        .find(|e| e.accessible_role() != Some(AccessibleRole::Text))
        .expect("the Amount field");
    let tick = by_role(
        &app,
        AccessibleRole::Checkbox,
        "Send everything from this wallet",
    )
    .expect("the tick");
    let (fp, fs) = (field.absolute_position(), field.size());
    let (tp, ts) = (tick.absolute_position(), tick.size());
    let mid = tp.y + ts.height / 2.0;
    assert!(
        tp.x >= fp.x + fs.width && mid >= fp.y && mid <= fp.y + fs.height,
        "Send everything beside Amount: tick {tp:?} {ts:?}, field {fp:?} {fs:?}"
    );
    // At 960 px the cards stack: The PSBT under the form, at the form's left.
    let app = send_built_at(960.0);
    let (form, psbt) = (
        boxes_of(&app, "SendFormCard"),
        boxes_of(&app, "SendPsbtCard"),
    );
    assert_eq!((form.len(), psbt.len()), (1, 1));
    assert!(
        psbt[0].1 >= form[0].1 + form[0].3 && (psbt[0].0 - form[0].0).abs() < 1.5,
        "stacked: {:?} {:?}",
        psbt[0],
        form[0]
    );
}

/// Send over the open epoch of the fixture's wallet at tip `blocks`, a Build pressed: the Change
/// fallback block is on the screen.
fn send_fallback_block(blocks: u64) -> AppWindow {
    use refugium_view::balance::FirstEpoch;
    READ_BLOCKS.store(blocks, std::sync::atomic::Ordering::SeqCst);
    let sc = script();
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochFake {
        d: FirstEpoch::None,
        o: FirstEpoch::Epoch(1),
        addr: None,
    })));
    let app = dashboard_with(&sc, 1440.0);
    // FIX file workflow D11: the header's file line takes a line of the page's height, so the
    // window is taller for the page's last lines to stay in view.
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1300.0));
    mr_gui::balance_round::set_test_api(None);
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    assert_eq!(route(&app), Route::RoundSend);
    let s = app.global::<mr_gui::ui::SendBridge>();
    s.invoke_pay_to_edited(SEND_PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    assert!(!s.get_has_fallback(), "no block before a Build");
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(
        Method::ValidateAddress,
        json!({ "isvalid": true, "address": SEND_PAY }),
    );
    sc.reply(
        Method::GetAddressInfo,
        json!({ "address": SEND_PAY, "ismine": false }),
    );
    press(&app, "Build PSBT");
    pump_until(&app, "the block", |a| {
        idle(a) && a.global::<mr_gui::ui::SendBridge>().get_has_fallback()
    });
    app
}

/// SP-10 Change fallback (D3), on the real screen: with d none and an open epoch the first Build
/// stops and the block shows between Fee rate and Build (T-SD-09, T-SD-10, T-SD-13, T-AC-22,
/// T-AC-23, T-SD-14 beside the off Build); the typed sentence turns Build on (T-AC-24).
/// The sentence is asked only once the heirs' date is reached: while it is ahead the block names
/// it and asks for a tick (rw-open-kind-claims-anchor-only).
#[test]
fn scpp_send_fallback_on_screen() {
    // The heirs' date ahead: the date and a tick, never the sentence.
    let app = send_fallback_block(324_700);
    let has = |t: &str| common::shows_line(&app, t);
    let s = app.global::<mr_gui::ui::SendBridge>();
    assert!(
        has(
            "Origin opens to your heirs at block 1,260,000, estimated between 2043-08-25 and 2045-06-04, 935,300 blocks (5,845 to 7,145 days) from now: from block 1,260,000 your heirs can spend this payment's change."
        ),
        "the date is named"
    );
    assert!(
        has(
            "I know my heir can spend this from block 1,260,000, 935,300 blocks (5,845 to 7,145 days) from now."
        ),
        "the tick"
    );
    for never in [
        "To build with this change, type this sentence:",
        "I know my heir can spend this immediately",
        "Type the sentence above. Letter case and extra spaces do not matter.",
        "Build turns on when the sentence matches.",
    ] {
        assert!(!has(never), "{never}");
    }
    assert_eq!(
        s.get_build_reason().as_str(),
        "Build turns on when the box is ticked."
    );
    assert!(!s.get_build_enabled(), "Build is off");
    s.invoke_tick_toggled();
    pump_until(&app, "the tick", |_| true);
    assert!(s.get_build_enabled(), "Build is on");

    // The date reached: the sentence.
    let app = send_fallback_block(1_260_000);
    let has = |t: &str| common::shows_line(&app, t);
    let s = app.global::<mr_gui::ui::SendBridge>();
    assert!(
        has(&format!(
            "No epoch of {FIXTURE_R} takes deposits now, so the change goes back to Origin"
        )),
        "T-SD-09"
    );
    assert!(
        has("To build with this change, type this sentence:"),
        "T-SD-13"
    );
    assert!(has("I know my heir can spend this immediately"), "T-AC-22");
    assert!(
        has("Type the sentence above. Letter case and extra spaces do not matter."),
        "T-AC-23"
    );
    assert_eq!(
        s.get_build_reason().as_str(),
        "Build turns on when the sentence matches.",
        "T-SD-14 beside Build"
    );
    assert!(!s.get_build_enabled(), "Build is off");
    s.invoke_sentence_edited("i know my heir can spend this immediately".into());
    pump_until(&app, "the match", |_| true);
    assert!(has("The sentence matches."), "T-AC-24");
    assert!(s.get_build_enabled(), "Build is on");
}

// ---- E1: step 1 of Refresh the wait and Move forward ------------------------------------------

/// The one-refuge fixture card exported with a wait wallet at epochs 0, 1 and 2: the real
/// descriptors, member (0, 0)'s paths replaced by a wait with an epoch date, and the members
/// (1, 0) and (2, 0) added (so Move forward has a later epoch to go to).
const WAIT_PATHS: &str = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height 1,260,000 (estimated between 2034-11-27 and 2035-05-26)";

fn wait_descs(real: Vec<mr_codec::api::WatchDescriptor>) -> Vec<mr_codec::api::WatchDescriptor> {
    let relabel = |label: &str, e: u64| {
        let parts: Vec<&str> = label.split("; ").collect();
        let head = parts[0].replacen("member (0, 0)", &format!("member ({e}, 0)"), 1);
        // Later epochs have later deadlines, including when Origin has just opened.
        let paths = if e == 0 {
            WAIT_PATHS.to_owned()
        } else {
            let height = 1_260_000 + e * 10_000;
            format!(
                "@0 any time; @1 each UTXO's confirmation + 52,560 blocks; @1 from height {height}"
            )
        };
        format!("{head}; {paths}; {}", parts[parts.len() - 1])
    };
    let mut out = real.clone();
    out[0].label = relabel(&real[0].label, 0);
    for e in [1_u64, 2] {
        for (i, w) in real.iter().take(2).enumerate() {
            let mut n = w.clone();
            if i == 0 {
                n.label = relabel(&real[0].label, e);
            }
            n.descriptor = n.descriptor.replacen("wsh(", &format!("wsh(x{e}"), 1);
            out.push(n);
        }
    }
    out
}

/// `RealApi`, with the export relabelled by [`wait_descs`].
struct WaitApi;

impl refugium_view::restore::RestoreApi for WaitApi {
    fn verify(
        &self,
        req: mr_codec::api::VerifyRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<()> {
        refugium_view::restore::RealApi.verify(req, network, io)
    }

    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        let mut o = refugium_view::restore::RealApi.export(req, network, io);
        if let Ok((_, d)) = &mut o.result {
            *d = wait_descs(std::mem::take(d));
        }
        o
    }
}

/// The descriptors the node lists for [`WaitApi`]'s export.
fn wait_listed() -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![RCARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={RPLATE0}"), format!("@1={RPLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(RSC0).unwrap(),
                        mr_codec::seatcheck::parse(RSC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(1_790_985_704),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let real = mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1;
            wait_descs(real)
                .into_iter()
                .map(|w| json!({ "desc": w.descriptor }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// The dashboard of the wait card read over `d` and `o`, then wallet (0, 0) opened.
fn wait_wallet(d: FirstEpoch, o: FirstEpoch) -> AppWindow {
    wait_wallet_at(d, o, None).0
}

/// [`wait_wallet`] with `api::address` answering `addr`; the script is given back.
fn wait_wallet_at(d: FirstEpoch, o: FirstEpoch, addr: Option<String>) -> (AppWindow, ScriptedCore) {
    wait_wallet_at_height(d, o, addr, 800_000)
}

/// Exercise the same wallet before and after its independent height path opens.
fn wait_wallet_at_height(
    d: FirstEpoch,
    o: FirstEpoch,
    addr: Option<String>,
    blocks: u64,
) -> (AppWindow, ScriptedCore) {
    READ_BLOCKS.store(blocks, std::sync::atomic::Ordering::SeqCst);
    let sc = script();
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": wait_listed() }),
    );
    mr_gui::restore_round::set_test_api(Some(Arc::new(WaitApi)));
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochFake { d, o, addr })));
    let app = restore_step5(&sc);
    mr_gui::restore_round::set_test_api(None);
    mr_gui::balance_round::set_test_api(None);
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    script_read(&sc, "0.00200000", "0.00000000");
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    resize(&app, 1440.0);
    open_first_wallet(&app);
    (app, sc)
}

/// H1 (Brian 2026-11-24, canvas C3b item 3): the Activity list's OPENS cell reads "block H, about Mon YYYY" and
/// carries mr's full `estimated between` form as its hover text (the cell text's accessible description, which
/// the pointer shows in a card).
#[test]
fn canvas_c3b_h1_activity_opens_about_with_hover() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    let cell = texts_of(&app)
        .into_iter()
        .find(|t| t.starts_with("block ") && t.contains(", about "))
        .unwrap_or_else(|| panic!("an OPENS cell in the about form: {:?}", texts_of(&app)));
    let el = ElementHandle::find_by_accessible_label(&app, &cell)
        .next()
        .expect("the cell");
    let hover = el.accessible_description().unwrap_or_default().to_string();
    assert!(
        hover.starts_with("block ") && hover.contains(", estimated between "),
        "the hover text is mr's full form: {hover:?}"
    );
}

/// SP-11: the wallet's Refresh the wait and Move forward open step 1 of their action; T-AC-20
/// opens Move forward's step 1 for this wallet.
#[test]
fn scpp_action_buttons_open_step1() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet_at_height(Epoch(2), Epoch(1), None, 1_260_001).0;
    assert!(enabled(&app, "Refresh the wait"), "Refresh is on");
    assert!(enabled(&app, "Move forward"), "Move forward is on");
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    use slint::Model as _;
    let a = app.global::<mr_gui::ui::ActionBridge>();
    assert_eq!(a.get_title().as_str(), "Refresh the wait");
    let crumb: Vec<String> = app
        .global::<ShellBridge>()
        .get_crumb()
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(crumb.last().map(String::as_str), Some("Refresh the wait"));
    // T-AC-20 opens Move forward's step 1, not Refresh's.
    press(&app, "Move forward to Epoch II instead");
    pump_until(&app, "Move forward's step 1", |a| {
        route(a) == Route::RoundMoveForward
    });
    assert_eq!(a.get_title().as_str(), "Move forward");
    assert!(!a.get_has_block(), "Move forward never has a block");
    // Cancel returns to the wallet; its Move forward opens step 1 too. The page, with its
    // Details table, is taller than the default window, so the window is made tall first.
    tall(&app);
    press(&app, "Cancel");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    press(&app, "Move forward");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundMoveForward);
}

/// SP-11 step 1, top to bottom: the lead, the acknowledgement block (refresh only), Fee rate, the
/// box, Cancel and Continue; Cancel returns to wallet (k, e).
#[test]
fn scpp_action_step1_layout() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet_at_height(Epoch(2), Epoch(1), None, 1_260_001).0;
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    tall(&app);
    let y = |t: &str| rect_of(&app, t).1;
    let lead = "All 0.00200000 sBTC of confirmed coins in this wallet go to a new address of Origin, so every coin starts its wait again: 52,560 blocks (328 to 402 days).";
    let heading = "Your heirs can spend these coins now, and this refresh does not change that";
    let fee = rect_of(&app, "Fee rate").1;
    let boxed = y("Signing and sending");
    let cancel = button(&app, "Cancel").absolute_position().y;
    let cont = button(&app, "Continue").absolute_position().y;
    let order = [y(lead), picture_y(&app), y(heading), fee, boxed, cancel];
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "lead, picture, block, Fee rate, box, buttons: {order:?}"
    );
    assert!(
        (cancel - cont).abs() < 2.0,
        "Cancel and Continue share a row"
    );
    assert!(
        !enabled(&app, "Continue"),
        "Continue is off until the sentence"
    );
    // Move forward: no block.
    press(&app, "Cancel");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    press(&app, "Move forward");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundMoveForward);
    assert!(
        !common::shows_line(&app, heading),
        "Move forward shows no block"
    );
    // Esc does what Cancel does.
    app.global::<ShellBridge>().invoke_close_page();
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
}

/// R5 board (canvas C3b item 6, boards win): the older-epoch refresh warning is one amber-bordered card holding the
/// heading, the body, the Move forward button, the sentence, its field, the hint, and it stands after the picture
/// ("What changes").
#[test]
fn canvas_c3b_r5_block_is_one_amber_card_after_the_picture() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet_at_height(Epoch(2), Epoch(1), None, 1_260_001).0;
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    tall(&app);
    let y = |t: &str| rect_of(&app, t).1;
    let heading = "Your heirs can spend these coins now, and this refresh does not change that";
    assert!(
        picture_y(&app) < y(heading),
        "the picture comes before the warning card"
    );
    let card = common::boxes(app.window())
        .into_iter()
        .find(|b| b.within("BlockCard") && b.border_width == 1.0 && b.radius == 12.0)
        .expect("the warning card");
    let c = card.border_color;
    assert_eq!(
        [c.red(), c.green(), c.blue()],
        [0xF2, 0xB3, 0x5B],
        "an amber border"
    );
    let inside = |t: &str| {
        let r = rect_of(&app, t);
        r.0 >= card.rect.0 - 0.5
            && r.1 >= card.rect.1 - 0.5
            && r.0 + r.2 <= card.rect.0 + card.rect.2 + 0.5
            && r.1 + r.3 <= card.rect.1 + card.rect.3 + 0.5
    };
    for t in [heading, "To refresh anyway, type this sentence:"] {
        assert!(inside(t), "{t:?} stands inside the card {:?}", card.rect);
    }
    let b = button(&app, "Move forward to Epoch II instead");
    let (p, sz) = (b.absolute_position(), b.size());
    assert!(
        p.x >= card.rect.0 && p.y >= card.rect.1 && p.y + sz.height <= card.rect.1 + card.rect.3,
        "the Move forward button is inside the card"
    );
    let sentence = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == "I know my heir can spend this immediately")
        .expect("the sentence");
    assert_eq!(
        sentence.family.as_deref(),
        Some("Refugium Mono"),
        "in the monospace chip"
    );
}

/// SP-2 (I-2): with d none and o = 1, wallet (0, 0) and wallet (0, 1) show their notes without
/// the last sentence; Receive and Move forward are off with T-SD-10; Refresh of (0, 0) shows
/// T-AC-17, T-AC-18 and the field, and neither T-AC-19 nor T-AC-20.
#[test]
fn scp_no_deposit_epoch_kinds() {
    use refugium_view::balance::FirstEpoch::{Epoch, None as NoEpoch};
    let app = wait_wallet_at_height(NoEpoch, Epoch(1), None, 1_260_001).0;
    let t_sd_10 = format!(
        "Every epoch of {FIXTURE_R} has opened to your heirs or opens within 180 days, so mr names none of them for deposits."
    );
    let t_ws_05 = "Origin opened to your heirs at block 1,260,000, and it stays open: coins sent here later are open to your heirs at once.";
    assert!(
        common::shows_line(&app, t_ws_05),
        "T-WS-05 without its last sentence"
    );
    assert!(!enabled(&app, "Receive") && !enabled(&app, "Move forward"));
    assert!(
        count_of(&app, &t_sd_10) >= 1,
        "T-SD-10 in {:?}",
        texts_of(&app)
    );
    // Refresh of (0, 0): the open block with the field, no Move forward offer.
    assert!(
        enabled(&app, "Refresh the wait"),
        "Refresh stays on with d none"
    );
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    assert!(common::shows_line(
        &app,
        "Your heirs can spend these coins now, and this refresh does not change that"
    ));
    assert!(common::shows_line(
        &app,
        "To refresh anyway, type this sentence:"
    ));
    assert!(common::shows_line(
        &app,
        "I know my heir can spend this immediately"
    ));
    assert!(
        !texts_of_all(&app).iter().any(
            |t| t.starts_with("To keep these coins closed") || t.starts_with("Move forward to")
        ),
        "neither T-AC-19 nor T-AC-20"
    );
    // Wallet (0, 1): T-WS-06 without its last sentence, Receive and Move forward off.
    app.global::<ShellBridge>().invoke_close_page();
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 1, FIXTURE_R.into());
    pump_until(&app, "wallet (0, 1)", |a| {
        a.global::<ShellBridge>().get_wallet_e() == 1
    });
    assert!(
        texts_of(&app)
            .iter()
            .any(|t| t.starts_with("Epoch II opens") || t.starts_with("Epoch I opens")),
        "T-WS-06 in {:?}",
        texts_of(&app)
    );
    assert!(
        !texts_of(&app)
            .iter()
            .any(|t| t.contains("Move these coins forward before then."))
    );
    assert!(!enabled(&app, "Receive") && !enabled(&app, "Move forward"));
}

/// Every text on the window, wherever it is.
fn texts_of_all(app: &AppWindow) -> Vec<String> {
    common::text_items(app.window())
        .into_iter()
        .map(|t| t.text.to_string())
        .collect()
}

const WALK_WARNING: &str = "the deadline is near";

/// SP-11, GRID WALK Q7: dashboard, wallet, Refresh the wait, the typed sentence, Continue, the
/// Save, T-AC-31, the wallet, with the scripted core; mr's panel shows the hand-out's line, the
/// back button reads T-AC-32 before the save and T-AC-31 after, and Esc before a save returns to
/// step 1 with the sentence kept.
#[test]
fn scpp_walk_refresh() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let target = addr_of(0, 0);
    assert_eq!(target, RECEIVE0, "the target SWEEP_PSBT pays");
    let (app, sc) = wait_wallet_at_height(Epoch(2), Epoch(1), Some(target.clone()), 1_260_001);
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    tall(&app);
    let a = app.global::<mr_gui::ui::ActionBridge>();
    assert!(!enabled(&app, "Continue"), "off until the sentence");
    a.invoke_fee_edited("1.5".into());
    a.invoke_sentence_edited("I know my heir can spend this immediately".into());
    pump_until(&app, "Continue on", |a| enabled(a, "Continue"));
    let d = set_descs();
    let utxo = |n: u64, amount: &str, parent: &str| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    let script_continue = || {
        sc.reply(Method::GetBlockchainInfo, tip());
        sc.reply(Method::DeriveAddresses, json!([target]));
        sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
        sc.reply_text(
            Method::ListUnspent,
            &format!(
                "[{}, {}]",
                utxo(1, "0.00150000", &d[0]),
                utxo(2, "0.00050000", &d[1])
            ),
        );
        sc.reply_text(
            Method::WalletCreateFundedPsbt,
            &format!("{{\"psbt\": \"{SWEEP_PSBT}\", \"fee\": 0.00000141, \"changepos\": -1}}"),
        );
        sc.reply_text(
            Method::DecodePsbt,
            &format!(
                "{{\"tx\": {{\"vin\": [{{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000001\", \"vout\": 0}}, {{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000002\", \"vout\": 0}}], \"vout\": [\
                 {{\"value\": 0.00199859, \"n\": 0, \"scriptPubKey\": {{\"address\": \"{target}\"}}}}]}}, \
                 \"inputs\": [{{\"witness_utxo\": {{\"amount\": 0.00150000}}}}, \
                 {{\"witness_utxo\": {{\"amount\": 0.00050000}}}}], \"fee\": 0.00000141}}"
            ),
        );
    };
    script_continue();
    press(&app, "Continue");
    pump_until(&app, "step 2", |a| {
        idle(a) && a.global::<mr_gui::ui::ActionBridge>().get_has_step2()
    });
    assert!(
        texts_of_all(&app).iter().any(|t| t.contains(WALK_WARNING)),
        "mr's line in {:?}",
        texts_of_all(&app)
    );
    assert_eq!(a.get_review_fee(), "0.00000141 sBTC");
    assert_eq!(a.get_review_inputs(), "0.00200000 sBTC");
    assert_eq!(a.get_review_output(), "0.00199859 sBTC");
    assert!(
        a.get_step2_text()
            .as_str()
            .contains(&format!("{target}: 0.00199859 sBTC (")),
        "the output with T-AC-30: {}",
        a.get_step2_text()
    );
    assert_eq!(
        a.get_back_label().as_str(),
        "Back to What changes",
        "T-AC-32"
    );
    // Canvas Q11 (board D6): step 2's lead, footer, Cancel and the save dialog's heading.
    assert!(
        a.get_step2_lead()
            .starts_with("Save this transaction as an unsigned PSBT file")
    );
    assert_eq!(
        a.get_step2_footer(),
        "Nothing moves until the signed transaction is sent and confirms."
    );
    assert_eq!(a.get_step2_cancel_label(), "Cancel");
    assert_eq!(a.get_save_heading(), "Save unsigned PSBT");
    // Esc before a save: step 1 again, the sentence kept.
    a.invoke_escaped();
    pump_until(&app, "step 1", |a| {
        !a.global::<mr_gui::ui::ActionBridge>().get_has_step2()
    });
    assert_eq!(route(&app), Route::RoundRefresh);
    assert_eq!(
        a.get_sentence_text().as_str(),
        "I know my heir can spend this immediately"
    );
    // Continue again, then Save.
    script_continue();
    press(&app, "Continue");
    pump_until(&app, "step 2", |a| {
        idle(a) && a.global::<mr_gui::ui::ActionBridge>().get_has_step2()
    });
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the dialog", |a| {
        a.global::<mr_gui::ui::ActionBridge>().get_save_open()
    });
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("walk-refresh-{}.psbt", std::process::id()));
    let _ = std::fs::remove_file(&path);
    a.set_save_path(path.display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |a| {
        !a.global::<mr_gui::ui::ActionBridge>().get_save_open()
            && !a
                .global::<mr_gui::ui::ActionBridge>()
                .get_saved_text()
                .is_empty()
    });
    assert!(path.exists(), "the file is written");
    assert!(
        a.get_saved_text()
            .as_str()
            .starts_with(&format!("Saved to {}.", path.display())),
        "Saved to <path>."
    );
    assert!(
        a.get_saved_text()
            .as_str()
            .contains("spends the same coins"),
        "T-SD-07"
    );
    assert_eq!(a.get_back_label().as_str(), "Back to Origin", "T-AC-31");
    press(&app, "Back to Origin");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    assert!(enabled(&app, "Refresh the wait"), "wallet (0, 0)");
}

/// SP-4 item 4, from the wallet screen (build-journey-closure row 1): the header's "Back to
/// start" shows Start; the dashboard and the wallet are gone from the window.
#[test]
fn journey_back_to_start_from_wallet() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    assert_eq!(route(&app), Route::Wallet);
    press(&app, "Back to start");
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert!(has_label(&app, "Create a Refugium"), "Start's entries");
    assert!(!has_label(&app, "Refresh the wait"), "the wallet is gone");
    assert!(!has_label(&app, "Confirmed"), "the dashboard is gone");
}

/// SP-11, Move forward past step 1 (build-journey-closure row 3): the wallet, Move forward, its
/// step 1 (no block, no sentence), Fee rate, Continue, step 2 ("Save for signing") with the
/// target output marked T-AC-30, Save, then T-AC-31 returns to the wallet.
#[test]
fn scpp_walk_move_forward() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let target = addr_of(0, 0);
    assert_eq!(target, RECEIVE0, "the target SWEEP_PSBT pays");
    let (app, sc) = wait_wallet_at(Epoch(2), Epoch(1), Some(target.clone()));
    press(&app, "Move forward");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundMoveForward);
    let a = app.global::<mr_gui::ui::ActionBridge>();
    assert_eq!(a.get_title().as_str(), "Move forward");
    assert!(!a.get_has_block(), "Move forward never has a block");
    // The page, with its Details table, is taller than the default window.
    tall(&app);
    a.invoke_fee_edited("1.5".into());
    pump_until(&app, "Continue on", |a| enabled(a, "Continue"));
    let d = set_descs();
    let utxo = |n: u64, amount: &str, parent: &str| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([target]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{}, {}]",
            utxo(1, "0.00150000", &d[0]),
            utxo(2, "0.00050000", &d[1])
        ),
    );
    sc.reply_text(
        Method::WalletCreateFundedPsbt,
        &format!("{{\"psbt\": \"{SWEEP_PSBT}\", \"fee\": 0.00000141, \"changepos\": -1}}"),
    );
    sc.reply_text(
        Method::DecodePsbt,
        &format!(
            "{{\"tx\": {{\"vin\": [{{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000001\", \"vout\": 0}}, {{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000002\", \"vout\": 0}}], \"vout\": [\
             {{\"value\": 0.00199859, \"n\": 0, \"scriptPubKey\": {{\"address\": \"{target}\"}}}}]}}, \
             \"inputs\": [{{\"witness_utxo\": {{\"amount\": 0.00150000}}}}, \
             {{\"witness_utxo\": {{\"amount\": 0.00050000}}}}], \"fee\": 0.00000141}}"
        ),
    );
    press(&app, "Continue");
    pump_until(&app, "step 2", |a| {
        idle(a) && a.global::<mr_gui::ui::ActionBridge>().get_has_step2()
    });
    assert!(
        a.get_step2_text()
            .as_str()
            .contains(&format!("{target}: 0.00199859 sBTC (")),
        "the output with T-AC-30: {}",
        a.get_step2_text()
    );
    assert_eq!(
        a.get_back_label().as_str(),
        "Back to What changes",
        "T-AC-32"
    );
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the dialog", |a| {
        a.global::<mr_gui::ui::ActionBridge>().get_save_open()
    });
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("walk-move-{}.psbt", std::process::id()));
    let _ = std::fs::remove_file(&path);
    a.set_save_path(path.display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |a| {
        !a.global::<mr_gui::ui::ActionBridge>().get_save_open()
            && !a
                .global::<mr_gui::ui::ActionBridge>()
                .get_saved_text()
                .is_empty()
    });
    assert!(path.exists(), "the file is written");
    assert!(
        a.get_saved_text()
            .as_str()
            .starts_with(&format!("Saved to {}.", path.display())),
        "Saved to <path>."
    );
    assert_eq!(a.get_back_label().as_str(), "Back to Origin", "T-AC-31");
    press(&app, "Back to Origin");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
}

/// Keep the dashboard shortcut to a different deposit epoch as a separate routing check.
#[test]
fn scpp_header_receive_later_epoch() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let (app, sc) = wait_wallet_at(Epoch(2), Epoch(1), Some(a_of(0)));
    assert_eq!(
        route(&app),
        Route::Wallet,
        "the wallet, opened from its cell"
    );
    // Back to the dashboard, then its header Receive: the deposit epoch's wallet (0, 2) with the
    // hand-out started.
    app.global::<ShellBridge>().invoke_close_page();
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    add_receive_read(&sc);
    press(&app, "Receive");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        a_of(0),
        "the hand-out of wallet (0, 2)"
    );
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 2);
}

/// Plan G1, rw143-s2-m1: from the open wallet to Receive, Send and Refresh the wait
/// without reopening the wallet. Use Origin's real address and change derivations.
#[test]
fn scpp_walk_start_to_finish() {
    use refugium_view::balance::FirstEpoch::Epoch;
    use sha2::{Digest, Sha256};

    let (app, sc) = wait_wallet_at(Epoch(0), Epoch(0), None);
    assert_eq!(route(&app), Route::Wallet);
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 0);
    assert_eq!(count_of(&app, T_RH_01), 1);
    add_receive_read(&sc);
    press(&app, T_RH_02);
    pump_until(&app, "Origin's first address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    assert_eq!(
        app.global::<BalanceBridge>().get_address().as_str(),
        RECEIVE0
    );
    assert!(common::shows_line(&app, RECEIVE0));

    press(&app, "Send");
    pump_until(&app, "Send", |a| route(a) == Route::RoundSend);
    let send = app.global::<mr_gui::ui::SendBridge>();
    send.invoke_pay_to_edited(SEND_PAY.into());
    send.invoke_amount_edited("0.0015".into());
    send.invoke_fee_edited("1.5".into());
    script_send_build(&sc);
    press(&app, "Build PSBT");
    pump_until(&app, "payment review", |a| idle(a) && send.get_has_review());
    // Build asked Core to fund exactly this payment: both of Origin's coins, the payee and
    // amount typed, locktime 0 and the typed rate (the scripted reply does not depend on it).
    let funded: Vec<serde_json::Map<String, serde_json::Value>> = sc
        .events()
        .into_iter()
        .filter_map(|e| match e {
            refugium_node::fake::Event::NamedCall {
                method: Method::WalletCreateFundedPsbt,
                params,
                ..
            } => Some(params),
            _ => None,
        })
        .collect();
    assert_eq!(funded.len(), 1, "one Build request");
    let req = &funded[0];
    assert_eq!(req["locktime"], json!(0));
    assert_eq!(req["outputs"], json!([{ SEND_PAY: "0.00150000" }]));
    assert_eq!(req["options"]["fee_rate"], json!("1.500"));
    assert_eq!(
        req["inputs"],
        json!([
            { "txid": format!("{:064x}", 1), "vout": 0 },
            { "txid": format!("{:064x}", 2), "vout": 0 },
        ])
    );
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the save dialog", |_| send.get_save_open());
    let path = root("send").join("unsigned.psbt");
    send.set_save_path(path.display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |_| !send.get_save_open());
    // SHA-256 of the decoded public SEND_PSBT fixture, including payee and change.
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&bytes)),
        "e4960555ad62983fc83aef47fa9b538003949f71e09be4637731ff62c98a99b1"
    );
    press(&app, "Back to Origin");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 0);
    // Refresh the wait: step 1, titled T-AC-01.
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    assert_eq!(
        app.global::<mr_gui::ui::ActionBridge>()
            .get_title()
            .as_str(),
        "Refresh the wait"
    );
    assert!(common::shows_line(&app, "Refresh the wait"), "its title");
    app.global::<ShellBridge>().invoke_close_page();
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
}

// ---- wallet visuals (boards D3, DarkWait): total, stopwatch, lanes, Activity ---------------

/// A wait wallet opens with its total, the stopwatch ring and its state, one deposit lane and one
/// Activity row (with its Opens column) per coin, and the actions card still works.
#[test]
fn wv_gui_wait_wallet_shows_total_ring_lanes_activity() {
    use refugium_view::balance::FirstEpoch::Epoch;
    use slint::Model as _;
    // Past the label's height, so the epoch has opened to the heir.
    let app = wait_wallet_at_height(Epoch(2), Epoch(1), None, 1_260_001).0;
    let sb = app.global::<ShellBridge>();
    assert!(
        sb.get_wallet_total().ends_with("sBTC"),
        "{}",
        sb.get_wallet_total()
    );
    assert!(
        sb.get_wallet_visual() && sb.get_wallet_is_wait(),
        "a stopwatch, not a tile"
    );
    assert_eq!(sb.get_wallet_state(), "Open to heir", "the state word");
    assert_eq!(
        sb.get_wallet_tag(),
        "Open to heir",
        "the tag beside the title"
    );
    // Open to heir: no arc and no blocks left (architect rw169 Q1, s2 M-2).
    assert_eq!(sb.get_wallet_left(), "", "no blocks left once open");
    assert_eq!(sb.get_wallet_arc_path(), "", "no arc once open");
    // Canvas Q10: the title is "<R>, <E>".
    assert_eq!(
        sb.get_wallet_heading().as_str(),
        format!(
            "{}, {}",
            sb.get_wallet_title(),
            refugium_view::dashboard::format::epoch_title(
                u64::try_from(sb.get_wallet_e()).unwrap()
            )
        )
    );
    // Canvas Q14: an amber ring with a solid centre dot, no figure.
    assert!(sb.get_wallet_dot(), "the open glyph's dot");
    assert_eq!(sb.get_wallet_ring_n(), "", "no figure once open");
    assert_eq!(sb.get_wallet_ring_of(), "", "no months line once open");
    assert!(sb.get_wallet_lanes().row_count() >= 1);
    assert_eq!(
        sb.get_wallet_lanes().row_count(),
        sb.get_wallet_activity().row_count()
    );
    let a = sb.get_wallet_activity().row_data(0).expect("a row");
    assert!(a.block.starts_with("block "), "{}", a.block);
    assert!(!a.opens.is_empty(), "the Opens column");
    assert!(
        enabled(&app, "Move forward"),
        "the actions card still works"
    );
}

/// W-A2-2: the wallet's list card is headed as a coin list, and no row says "Received".
#[test]
fn w_a2_2_gui_coin_list_heading_and_rows() {
    use refugium_view::balance::FirstEpoch::Epoch;
    use slint::Model as _;
    let app = wait_wallet(Epoch(2), Epoch(1));
    let sb = app.global::<ShellBridge>();
    assert_eq!(sb.get_wallet_activity_heading(), "Activity");
    assert!(sb.get_wallet_activity_note().contains("not listed"));
    let a = sb.get_wallet_activity().row_data(0).expect("a row");
    assert_eq!(a.what, "Coin");
    assert!(common::shows_line(&app, "Activity"));
    assert!(!common::shows_line(&app, "Received"));
}

// ---- canvas-cmp-1122 fixes, PR A (wallet): S-7, S-10, G2-N3 ----------------------------------------------

/// S-7: the date wallet's calendar tile is amber only when the holder must act (Open to heir, Move soon, an amber
/// ring); a Funded wallet's tile is not the act-now colour.
#[test]
fn canvas_s7_date_tile_amber_only_when_acting() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wallet_with(Epoch(2), Epoch(1));
    let sb = app.global::<ShellBridge>();
    assert!(!sb.get_wallet_is_wait(), "a date wallet");
    let amber_line = [0x6B, 0x4A, 0x1A, 255];
    let tile = |app: &AppWindow| {
        common::boxes(app.window())
            .into_iter()
            .find(|b| b.within("DateTile") && b.border_width == 2.0 && b.radius == 8.0)
            .expect("the calendar tile")
    };
    let rgba = |c: slint::Color| [c.red(), c.green(), c.blue(), c.alpha()];
    sb.set_wallet_ring_amber(false);
    sb.set_wallet_tag_kind(5);
    pump_until(&app, "funded", |_| true);
    assert_ne!(
        rgba(tile(&app).border_color),
        amber_line,
        "Funded: not amber"
    );
    sb.set_wallet_tag_kind(2);
    pump_until(&app, "open to heir", |_| true);
    assert_eq!(
        rgba(tile(&app).border_color),
        amber_line,
        "Open to heir: amber"
    );
}

/// S-10 (labels) and G2-N3: after the first Receive the action labels stand clear of their reasons. (mr's panel inside its card is not covered: see the report.)
#[test]
fn canvas_s10_lower_row_after_receive() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    add_receive_read(&sc);
    press(&app, T_RH_02);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    let items = common::text_items(app.window());
    for label in ["Receive", "Send", "Refresh the wait", "Move forward"] {
        let b = button(&app, label);
        let (bp, bs) = (b.absolute_position(), b.size());
        let own = items
            .iter()
            .find(|t| t.text == label && t.within("WizButton"))
            .expect("the button's label");
        assert!(
            bs.width + 0.5 >= own.rect.2 + 36.0,
            "{label}: the button is {} wide, its label {}",
            bs.width,
            own.rect.2
        );
        for t in items.iter().filter(|t| !std::ptr::eq(*t, own)) {
            let across = t.rect.0 < own.rect.0 + own.rect.2 && t.rect.0 + t.rect.2 > own.rect.0;
            let down = t.rect.1 < own.rect.1 + own.rect.3 && t.rect.1 + t.rect.3 > own.rect.1;
            assert!(
                !(across && down),
                "{label} ({bp:?} {bs:?}) is overprinted by {:?} {:?}",
                t.text,
                t.rect
            );
        }
    }
}

/// S-10 (panel and off buttons): after the first Receive, at 1440, 1100, 1000, 800 and 360 px (wide, medium, narrow
/// and the narrowest), mr's panel ends inside its card (a grid measured the card before the wrapped text settled),
/// and an off Refresh / Move forward button keeps its natural height, 44 px (Theme.min-target), beside a reason of
/// any length; every action button stands inside the actions card. Not every width in between holds: see the report (a rounding residual at a few wide widths).
#[test]
fn canvas_s10_panel_inside_card_buttons_natural() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    add_receive_read(&sc);
    press(&app, T_RH_02);
    pump_until(&app, "the address", |a| {
        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
    });
    for w in [1440.0, 1100.0, 1000.0, 800.0, 360.0] {
        // Tall, so no button of a stacked page lies below the window (an element past the edge is not found).
        app.window().set_size(slint::LogicalSize::new(w, 4000.0));
        pump_until(&app, "the resize", |_| true);
        for _ in 0..3 {
            pump_until(&app, "settled", |_| true);
        }
        let bx = common::boxes(app.window());
        let pan = bx
            .iter()
            .find(|b| b.types.iter().any(|t| t == "Panel"))
            .expect("mr's panel")
            .rect;
        let card = bx
            .iter()
            .rfind(|b| {
                b.types.iter().any(|t| t == "Card")
                    && b.rect.0 <= pan.0
                    && b.rect.1 <= pan.1
                    && b.rect.0 + b.rect.2 >= pan.0 + pan.2
            })
            .expect("the card holding the panel")
            .rect;
        assert!(
            pan.1 + pan.3 <= card.1 + card.3 + 0.5,
            "{w} px: the panel ends at {}, its card at {}",
            pan.1 + pan.3,
            card.1 + card.3
        );
        for label in ["Refresh the wait", "Move forward"] {
            let h = button(&app, label).size().height;
            assert!(h <= 44.5, "{w} px: {label} is {h} tall, natural 44");
            // Every action row stands inside the actions card, whatever its reason's wrapped height.
            let b = button(&app, label);
            let (bp, bs) = (b.absolute_position(), b.size());
            let actions = bx
                .iter()
                .find(|c| c.types.iter().any(|t| t == "ActionsCard"))
                .expect("the actions card")
                .rect;
            assert!(
                bp.y + bs.height <= actions.1 + actions.3,
                "{w} px: {label} ends at {}, the actions card at {}",
                bp.y + bs.height,
                actions.1 + actions.3
            );
        }
    }
}
/// G3-N15: the After caption of "What changes" takes the After tile's colour: amber when the tile is amber.
#[test]
fn canvas_n15_after_caption_colour() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    tall(&app);
    let a = app.global::<mr_gui::ui::ActionBridge>();
    a.set_has_picture(true);
    a.set_pic_after_caption("After caption probe".into());
    let colour = |app: &AppWindow| {
        let c = common::text_items(app.window())
            .into_iter()
            .find(|t| t.text == "After caption probe")
            .expect("the After caption")
            .color;
        [c.red(), c.green(), c.blue()]
    };
    a.set_pic_after(mr_gui::ui::PicTile {
        amber: true,
        ..Default::default()
    });
    pump_until(&app, "amber", |_| true);
    assert_eq!(
        colour(&app),
        [0xF2, 0xB3, 0x5B],
        "amber tile, amber caption"
    );
    a.set_pic_after(mr_gui::ui::PicTile::default());
    pump_until(&app, "ice", |_| true);
    assert_eq!(colour(&app), [0x7C, 0xC4, 0xFF], "ice tile, ice caption");
}

/// W-I3: Send of wallet (k, e) reached again by Node's Continue keeps its wallet in the shell AND in
/// Send's model (the fixed From card, SP-10).
#[test]
fn walk_i3_node_continue_send_keeps_from_card() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    let s = app.global::<mr_gui::ui::SendBridge>();
    assert!(s.get_has_card(), "before: the fixed From card");
    app.invoke_rail_picked(3);
    pump_until(&app, "Node", |a| route(a) == Route::Node);
    app.global::<mr_gui::ui::NodeBridge>()
        .invoke_continue_pressed();
    pump_until(&app, "Send again", |a| route(a) == Route::RoundSend);
    let crumb_send = common::text_items(app.window())
        .into_iter()
        .any(|t| t.text == "Send" && t.within("Crumb"));
    assert!(crumb_send, "the shell: Send of the wallet");
    assert!(
        s.get_has_card(),
        "the model: Send of the wallet (fixed From card)"
    );
}

/// W-I6: a rail press away from Send drops what was typed too; the next Send opens empty.
#[test]
fn walk_i6_rail_away_from_send_drops_typed() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    let s = app.global::<mr_gui::ui::SendBridge>();
    s.invoke_pay_to_edited(SEND_PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    app.invoke_rail_picked(0);
    pump_until(&app, "dashboard", |a| route(a) == Route::Dashboard);
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |a| route(a) == Route::RoundSend);
    assert_eq!(s.get_pay_to(), "", "Pay to kept after a rail press away");
    assert_eq!(s.get_amount(), "", "Amount kept after a rail press away");
    assert_eq!(s.get_fee(), "", "Fee rate kept after a rail press away");
}

// ---- canvas fix PR C2 (architect-canvas-q12-27.md; Brian 11-22: the boards win) ----------------

/// Q20: the footer status bar is gone: no `Footer` element and no tagline on the dashboard.
#[test]
fn canvas_q20_no_status_bar() {
    let app = dashboard_at(1440.0);
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "Footer").count(),
        0,
        "no status bar"
    );
    assert!(
        !texts_of_all(&app).contains(&refugium_view::texts::FOOTER_TAGLINE.to_string()),
        "no tagline"
    );
}

/// Q20: no round screen carries the status bar, whichever route shows.
#[test]
fn canvas_q20_no_status_bar_on_any_round_screen() {
    use mr_gui::ui::Route;
    let app = dashboard_at(1440.0);
    let shell = app.global::<ShellBridge>();
    for r in [
        Route::Start,
        Route::Node,
        Route::CreateSetup,
        Route::Restore,
        Route::Dashboard,
        Route::RoundSend,
        Route::RoundRefresh,
        Route::RoundMoveForward,
        Route::Wallet,
        Route::RailSettings,
        Route::RailKits,
        Route::RailPlates,
        Route::RailSigners,
        Route::Tour,
        Route::FindingYourWay,
        Route::ManualPage,
        Route::GlossaryPage,
    ] {
        shell.set_route(r);
        pump_until(&app, "the route", |_| true);
        assert_eq!(
            ElementHandle::find_by_element_type_name(&app, "Footer").count(),
            0,
            "no status bar on {r:?}"
        );
    }
}

/// Q20: the rail's node mark carries "Block <height>" under the state's name (board R2, D1).
#[test]
fn canvas_q20_rail_mark_block_line() {
    let app = dashboard_at(1440.0);
    let n = app.global::<NodeBridge>();
    n.set_state_name("Synced".into());
    n.set_block_line("Block 324,700".into());
    pump_until(&app, "the mark", |_| true);
    let texts = common::text_items(app.window());
    let name = texts
        .iter()
        .find(|t| t.within("RailNodeMark") && t.text == "Synced")
        .expect("the state name");
    let block = texts
        .iter()
        .find(|t| t.within("RailNodeMark") && t.text == "Block 324,700")
        .expect("the Block line in the mark");
    assert!(
        block.rect.1 >= name.rect.1 + name.rect.3 - 0.5,
        "under the name"
    );
    n.set_block_line("".into());
    pump_until(&app, "no line", |_| true);
    assert!(
        !common::text_items(app.window())
            .iter()
            .any(|t| t.within("RailNodeMark") && t.text.starts_with("Block")),
        "no Block line without a height"
    );
}

/// Esc hint (board R2 frame 2, D5): at the top right of the wallet screen as a keycap "Esc" then
/// "up one level" (SPEC_screens_plan SP-5 erratum: the board wins).
#[test]
fn canvas_esc_hint_top_right_keycap() {
    let app = dashboard_at(1440.0);
    let (_, cell) = stub_cells(&app).into_iter().next().expect("a cell");
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    let texts = common::text_items(app.window());
    let key = texts
        .iter()
        .find(|t| t.text == "Esc")
        .expect("the Esc keycap");
    let rest = texts
        .iter()
        .find(|t| t.text == "up one level")
        .expect("the words after it");
    assert!(
        key.rect.0 + key.rect.2 <= rest.rect.0 + 0.5,
        "keycap, then the words"
    );
    assert!(
        rest.rect.0 + rest.rect.2 >= 1440.0 - 80.0,
        "at the right edge: {:?}",
        rest.rect
    );
    let crumb_end = texts
        .iter()
        .filter(|t| t.within("Crumb") && t.text != "Esc" && t.text != "up one level")
        .map(|t| t.rect.0 + t.rect.2)
        .fold(0.0, f32::max);
    assert!(crumb_end < key.rect.0 - 100.0, "well apart from the crumb");
}

/// Q25: the dashboard's eyebrow above the title reads what Rust sets (the open file's name).
#[test]
fn canvas_q25_eyebrow_shown_above_title() {
    let app = dashboard_at(1440.0);
    app.global::<SaveLoadBridge>()
        .set_dashboard_eyebrow("Dashboard \u{b7} Probe".into());
    pump_until(&app, "the eyebrow", |_| true);
    let texts = common::text_items(app.window());
    let e = texts
        .iter()
        .find(|t| t.text == "Dashboard \u{b7} Probe")
        .expect("the eyebrow");
    let title = texts
        .iter()
        .find(|t| t.text == "Where your bitcoin rests")
        .expect("the title");
    assert!(e.rect.1 + e.rect.3 <= title.rect.1 + 0.5, "above the title");
}

/// G5-N1 (cmp-G5, architect Q20): the Create and Restore step rails end in the node mark
/// (dot, state word, "Block <height>"), at every width the step rails render (board D7).
#[test]
fn canvas_g5_n1_wizard_rails_node_mark() {
    let app = dashboard_at(1440.0);
    let n = app.global::<NodeBridge>();
    n.set_state_name("Synced".into());
    n.set_block_line("Block 324,700".into());
    for r in [Route::CreateSetup, Route::Restore] {
        for width in [1440.0, 1000.0, 960.0] {
            app.global::<ShellBridge>().set_route(r);
            resize(&app, width);
            let texts = common::text_items(app.window());
            let name = texts
                .iter()
                .find(|t| t.within("RailNodeMark") && t.text == "Synced")
                .unwrap_or_else(|| panic!("no node state word on {r:?} at {width}"));
            let block = texts
                .iter()
                .find(|t| t.within("RailNodeMark") && t.text == "Block 324,700")
                .unwrap_or_else(|| panic!("no Block line on {r:?} at {width}"));
            assert!(
                block.rect.1 >= name.rect.1 + name.rect.3 - 0.5,
                "Block under the name on {r:?} at {width}"
            );
            assert_eq!(
                ElementHandle::find_by_element_type_name(&app, "Footer").count(),
                0,
                "no footer bar on {r:?}"
            );
        }
    }
}

/// G5-N1 / rw194 I-1 (board D7): the node mark sits at the foot of the rail pane, the dot BESIDE
/// the word (left of it, in its line), the word left-aligned, the Block line under it.
#[test]
fn canvas_g5_n1_rail_mark_at_foot_board_form() {
    let app = dashboard_at(1440.0);
    let n = app.global::<NodeBridge>();
    n.set_state_name("Synced".into());
    n.set_block_line("Block 324,700".into());
    for r in [Route::CreateSetup, Route::Restore] {
        for (width, height) in [(1440.0, 1500.0), (960.0, 1500.0), (960.0, 800.0)] {
            app.global::<ShellBridge>().set_route(r);
            app.window()
                .set_size(slint::LogicalSize::new(width, height));
            pump_until(&app, "the resize", |_| true);
            let at = format!("{r:?} at {width}x{height}");
            let pane = ElementHandle::find_by_element_type_name(&app, "Flickable")
                .find(|f| (f.size().width - 279.0).abs() < 1.5)
                .unwrap_or_else(|| panic!("no rail pane on {at}"));
            let pane_bottom = pane.absolute_position().y + pane.size().height;
            let pane_left = pane.absolute_position().x;
            let mark = ElementHandle::find_by_element_type_name(&app, "RailNodeMark")
                .next()
                .unwrap_or_else(|| panic!("no mark on {at}"));
            let mark_bottom = mark.absolute_position().y + mark.size().height;
            assert!(
                (pane_bottom - mark_bottom).abs() <= 8.0,
                "mark bottom {mark_bottom} within 8 of the pane foot {pane_bottom} on {at}"
            );
            let texts = common::text_items(app.window());
            let name = texts
                .iter()
                .find(|t| t.within("RailNodeMark") && t.text == "Synced")
                .unwrap_or_else(|| panic!("no state word on {at}"));
            let dots: Vec<_> = common::boxes(app.window())
                .into_iter()
                .filter(|b| b.within("PulseDot") && b.within("RailNodeMark"))
                .collect();
            assert!(!dots.is_empty(), "no dot in the mark on {at}");
            let dot = &dots[0];
            let dot_mid = dot.rect.1 + dot.rect.3 / 2.0;
            assert!(
                dot_mid >= name.rect.1 && dot_mid <= name.rect.1 + name.rect.3,
                "dot centre {dot_mid} in the word's line {:?} on {at}",
                name.rect
            );
            assert!(
                dot.rect.0 + dot.rect.2 <= name.rect.0 + 0.5,
                "dot {:?} left of the word {:?} on {at}",
                dot.rect,
                name.rect
            );
            assert!(
                dot.rect.0 - pane_left <= 40.0,
                "dot left-aligned in the rail on {at}: {:?}",
                dot.rect
            );
            // Left-aligned: the word's box is no wider than its text needs, so it does not centre.
            assert!(
                name.rect.0 - pane_left <= 80.0,
                "word left-aligned on {at}: {:?}",
                name.rect
            );
        }
    }
}

/// G5-N7 (board HoverDefsRuledV2 part 02, ruling 2026-11-24): on Settings the two entries under
/// "Help while you learn" are plain list rows (a chevron at the right, a separator between them)
/// in a card at most about half the page wide, not two IceButtons; each is still a button by
/// accessible label and navigates.
#[test]
fn g5_n7_settings_rows_are_list_rows() {
    let app = dashboard_at(1440.0);
    rail_to(&app, "Settings", Route::RailSettings);
    let rows = |app: &AppWindow| -> Vec<ElementHandle> {
        ["Recovery manual", "Glossary"]
            .iter()
            .map(|l| {
                ElementHandle::find_by_accessible_label(app, l)
                    .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
                    .unwrap_or_else(|| panic!("no button {l:?}"))
            })
            .collect()
    };
    let r = rows(&app);
    for e in &r {
        assert_ne!(
            e.type_name().as_deref(),
            Some("IceButton"),
            "{:?} is still an IceButton",
            e.accessible_label()
        );
    }
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "ListRow").count(),
        2,
        "the two list rows"
    );
    let (a, b) = (r[0].absolute_position(), r[1].absolute_position());
    let h = r[0].size().height;
    assert!(
        (b.y - a.y - h).abs() <= 2.0 && (b.x - a.x).abs() < 0.5,
        "the second row sits under the first, one row height apart (rows {a:?} {b:?}, height {h})"
    );
    // The Help card occupies the second column on a wide display. Its rows
    // keep the card's 20 px side padding and the 560 px maximum width.
    let card_width = r[0].size().width + 40.0;
    assert!(card_width <= 561.0, "the Help card is {card_width} px wide");
    assert!(a.x > 720.0 && a.x + r[0].size().width <= 1440.0);
    // Both still navigate.
    r[0].invoke_accessible_default_action();
    pump_until(&app, "manual", |_| true);
    assert_eq!(route(&app), Route::ManualPage);
    press(&app, "Close");
    assert_eq!(route(&app), Route::RailSettings);
    rows(&app)[1].invoke_accessible_default_action();
    pump_until(&app, "glossary", |_| true);
    assert_eq!(route(&app), Route::GlossaryPage);
}

/// Canvas C3d item 2 (G4-N1): with The PSBT card shown (the left column narrow and its lines wrapped),
/// the From card's height follows its content: the "Send spends only ..." note stands inside the card.
#[test]
fn c3d_item2_g4_n1_from_card_holds_its_note() {
    let app = send_built_at(1440.0);
    let from: Vec<_> = common::boxes(app.window())
        .into_iter()
        .filter(|b| b.within("SendFromCard") && b.border_width == 1.0 && b.radius == 12.0)
        .map(|b| b.rect)
        .collect();
    assert_eq!(from.len(), 1, "the From card");
    let from = from[0];
    let note = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text.starts_with("Send spends only"))
        .expect("the From note");
    assert!(
        note.rect.1 + note.rect.3 <= from.1 + from.3,
        "the note ends at {}, the From card at {}",
        note.rect.1 + note.rect.3,
        from.1 + from.3
    );
}

/// Canvas C3d item 2 (G4-N2, board R1 frame 2): the footer line stands directly under the cards, on a
/// rule, with Cancel level with it at the right edge, not on a row of its own at the left.
#[test]
fn c3d_item2_g4_n2_footer_row_under_cards() {
    let app = send_built_at(1440.0);
    let boxes_of = |t: &str| {
        common::boxes(app.window())
            .into_iter()
            .filter(|b| b.within(t) && b.border_width == 1.0 && b.radius == 12.0)
            .map(|b| b.rect)
            .collect::<Vec<_>>()
    };
    let (from, form, psbt) = (
        boxes_of("SendFromCard")[0],
        boxes_of("SendFormCard")[0],
        boxes_of("SendPsbtCard")[0],
    );
    let cards_bottom = (from.1 + from.3).max(form.1 + form.3).max(psbt.1 + psbt.3);
    let footer = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text.starts_with("Nothing moves until"))
        .expect("the footer line");
    assert!(
        footer.rect.1 >= cards_bottom && footer.rect.1 - cards_bottom < 60.0,
        "the footer starts {} px under the cards",
        footer.rect.1 - cards_bottom
    );
    let cancel = by_role(&app, AccessibleRole::Button, "Cancel").expect("Cancel");
    let (p, z) = (cancel.absolute_position(), cancel.size());
    let mid = p.y + z.height / 2.0;
    assert!(
        mid >= footer.rect.1
            && mid <= footer.rect.1 + footer.rect.3 + 1.0 + z.height / 2.0
            && p.x > footer.rect.0 + footer.rect.2 - 1.0,
        "Cancel level with the footer, at its right: {p:?} {z:?} {:?}",
        footer.rect
    );
    // The rule: a 1 px line between the cards and the footer row.
    let rule = common::boxes(app.window())
        .into_iter()
        .find(|b| b.rect.3 == 1.0 && b.rect.1 >= cards_bottom && b.rect.1 <= footer.rect.1)
        .expect("a rule above the footer row");
    assert!(
        rule.rect.1 - cards_bottom < 24.0,
        "the rule is the page's gap under the cards"
    );
}

/// Canvas C3d item 2 (G4-N3, board R1 frame 2): the left card is at least the board's 361 px wide, so the Pay to
/// address and the Amount field have room (it was 332 px with The PSBT shown).
#[test]
fn c3d_item2_g4_n3_left_column_width() {
    let app = send_built_at(1440.0);
    let form: Vec<_> = common::boxes(app.window())
        .into_iter()
        .filter(|b| b.within("SendFormCard") && b.border_width == 1.0 && b.radius == 12.0)
        .map(|b| b.rect)
        .collect();
    assert!(form[0].2 >= 361.0, "the left card is {} px wide", form[0].2);
}

/// Canvas C3d item 9 (G4-R1-10, board R1 frame 4): after a save, the same-coins line in The PSBT card is amber
/// (the board's notice colour); the "Saved to <path>." line stays plain text.
#[test]
fn c3d_item9_g4_r1_10_same_coins_line_amber() {
    let sc = script();
    let app = dashboard_with(&sc, 1440.0);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1300.0));
    open_first_wallet(&app);
    press(&app, "Send");
    pump_until(&app, "Send", |_| true);
    let s = app.global::<mr_gui::ui::SendBridge>();
    s.invoke_pay_to_edited(SEND_PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    script_send_build(&sc);
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<mr_gui::ui::SendBridge>().get_has_review()
    });
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the save dialog", |a| {
        a.global::<mr_gui::ui::SendBridge>().get_save_open()
    });
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mr-gui-c3d-amber")
        .join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    s.set_save_path(dir.join("unsigned.psbt").display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |a| {
        !a.global::<mr_gui::ui::SendBridge>().get_save_open()
    });
    let items = common::text_items(app.window());
    let same = items
        .iter()
        .find(|t| {
            t.text
                .starts_with("A PSBT you build before this one confirms")
        })
        .expect("the same-coins line");
    assert_eq!(
        same.color,
        slint::Color::from_rgb_u8(0xF2, 0xB3, 0x5B),
        "amber"
    );
    let saved = items
        .iter()
        .find(|t| t.text.starts_with("Saved to "))
        .expect("the Saved to line");
    assert_ne!(saved.color, same.color, "the Saved to line is plain");
}

/// Canvas C3d item 9 (G4-R2-1, board R2): the crumb's earlier parts are underlined ice links, not boxed buttons:
/// still buttons (44 px target, UI 5.5) but no outlined box, and the text is ice.
#[test]
fn c3d_item9_g4_r2_1_crumb_parts_are_links() {
    let app = dashboard_at(1440.0);
    let (label, cell) = stub_cells(&app).into_iter().next().expect("a cell");
    let (r, _e) = split_cell(&label);
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    for part in ["All refuges", r.as_str()] {
        let b = ElementHandle::find_by_accessible_label(&app, part)
            .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("{part:?} crumb button"));
        let (p, sz) = (b.absolute_position(), b.size());
        let boxed = common::boxes(app.window()).into_iter().any(|x| {
            x.border_width > 0.0
                && x.rect.0 >= p.x - 1.0
                && x.rect.0 + x.rect.2 <= p.x + sz.width + 1.0
                && x.rect.1 >= p.y - 1.0
                && x.rect.1 + x.rect.3 <= p.y + sz.height + 1.0
        });
        assert!(!boxed, "{part:?} is a link, not an outlined box");
        let t = common::text_items(app.window())
            .into_iter()
            .find(|t| t.text == part && t.within("Crumb"))
            .expect("the crumb text");
        assert_eq!(t.color, slint::Color::from_rgb_u8(0x7C, 0xC4, 0xFF), "ice");
    }
}

/// Canvas C3d item 9 (G4-R3-1, board R3): on the wallet screen Recheck balance, Receive and Send each carry a
/// glyph, and Recheck balance is the outlined button (no frost fill).
#[test]
fn c3d_item9_g4_r3_1_wallet_buttons_glyphs_and_recheck_outlined() {
    let app = dashboard_at(1440.0);
    open_first_wallet(&app);
    for label in ["Recheck balance", "Receive", "Send"] {
        let b = ElementHandle::find_by_accessible_label(&app, label)
            .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("{label:?} button"));
        assert!(
            b.query_descendants()
                .match_type_name("Icon")
                .find_all()
                .len()
                == 1,
            "{label:?} carries one glyph"
        );
        if label == "Recheck balance" {
            let (p, s) = (b.absolute_position(), b.size());
            let frost = slint::Color::from_rgb_u8(0xCF, 0xE9, 0xFF);
            let filled = common::boxes(app.window()).into_iter().any(|x| {
                x.background == frost
                    && (x.rect.0 - p.x).abs() < 2.0
                    && (x.rect.1 - p.y).abs() < 2.0
                    && (x.rect.2 - s.width).abs() < 2.0
            });
            assert!(!filled, "Recheck balance is outlined, not frost-filled");
        }
    }
}

/// Canvas C3e (item 6, board D1 frame 3): the Receive picker's title has the Receive arrow icon
/// before it, on the title's line.
#[test]
fn c3e_item6_d1_picker_title_icon() {
    let app = dashboard_two(vec![FirstEpoch::Epoch(0), FirstEpoch::Epoch(2)]);
    open_picker(&app);
    let items = common::text_items(app.window());
    let title = items
        .iter()
        .find(|t| t.text == "Receive into which refuge?")
        .expect("the picker's title");
    let icon = common::paths(app.window()).into_iter().find(|p| {
        p.within("ReceivePicker")
            && p.commands.contains("M18 6 6 18")
            && p.rect.0 + p.rect.2 <= title.rect.0 + 1.0
            && p.rect.1 < title.rect.1 + title.rect.3
            && p.rect.1 + p.rect.3 > title.rect.1
    });
    assert!(icon.is_some(), "no Receive icon before the title {title:?}");
}

/// Canvas C3f (G2-W8, board D4): the date card is the narrow left card (tile caption, its line and the
/// card's sentence); "Who can spend, and from when" is the wide card with its lead above the rows.
#[test]
fn c3f_g2_w8_date_card_narrow_and_who_lead() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wallet_with(Epoch(2), Epoch(1));
    let sb = app.global::<ShellBridge>();
    assert!(!sb.get_wallet_is_wait(), "a date wallet");
    assert!(
        !sb.get_wallet_tile_caption().is_empty() && !sb.get_wallet_who_lead().is_empty(),
        "the view fills the caption and the lead from the wallet's label"
    );
    let caption = sb.get_wallet_tile_caption().to_string();
    let state = sb.get_wallet_tile_state().to_string();
    let lead = sb.get_wallet_who_lead().to_string();
    pump_until(&app, "the card", |_| true);
    let texts = texts_of(&app);
    for want in [&caption, &state, &lead] {
        assert!(texts.iter().any(|t| t == want), "no {want:?} in {texts:?}");
    }
    let who_head = rect_of(&app, "Who can spend, and from when");
    let date_head = rect_of(&app, "The date");
    assert!(date_head.0 < who_head.0, "date card left of the who card");
    // Board D4: the date card is about a third of the row, so the who card starts left of 640 px at 1440.
    assert!(
        who_head.0 < 640.0,
        "the who-can-spend card starts at x={} (date card too wide)",
        who_head.0
    );
    let cap = rect_of(&app, &caption);
    let st = rect_of(&app, &state);
    assert!(
        st.1 >= cap.1 + cap.3 - 1.0,
        "the state line under the caption"
    );
}

/// Canvas C3f (G2-W10, board D3): the lanes' caption, and each lane's own line to the right of its bar.
#[test]
fn c3f_g2_w10_lane_note_right_of_bar_and_caption() {
    // Past the label's height, so the epoch has opened to the heir.
    let app = wait_wallet_at_height(FirstEpoch::Epoch(2), FirstEpoch::Epoch(1), None, 1_260_001).0;
    let sb = app.global::<ShellBridge>();
    let cap = sb.get_wallet_lanes_caption().to_string();
    // Open to heir: no arc, so no lane and no caption is the ring's (architect rw169 Q2).
    assert_eq!(cap, "", "no ring caption on an Open to heir wallet");
    use slint::Model;
    let note = sb
        .get_wallet_lanes()
        .row_data(0)
        .expect("a lane")
        .note
        .to_string();
    pump_until(&app, "the lanes", |_| true);
    let texts = texts_of(&app);
    assert!(
        !texts
            .iter()
            .any(|t| t == "The ring follows the oldest coins here."),
        "{texts:?}"
    );
    sb.set_wallet_lanes_caption("The ring follows the oldest coins here.".into());
    pump_until(&app, "the caption", |_| true);
    assert!(
        texts_of(&app)
            .iter()
            .any(|t| t == "The ring follows the oldest coins here."),
        "caption drawn when set"
    );
    let axis_end = rect_of(&app, "in 12 months");
    let n = rect_of(&app, &note);
    assert!(
        n.0 >= axis_end.0 + axis_end.2 - 1.0,
        "lane note {n:?} not right of the axis end {axis_end:?}"
    );
}

/// Canvas C3f (G2-C3, architect ruling 2): the Activity row of a coin received from outside has the Receive arrow
/// before WHAT; a moved coin's row has none.
#[test]
fn c3f_g2_c3_gui_received_row_has_glyph() {
    use refugium_view::balance::FirstEpoch::Epoch;
    use slint::{ModelRc, VecModel};
    let app = wallet_with(Epoch(2), Epoch(1));
    let row = |what: &str, amount: &str, received: bool| mr_gui::ui::WalletActivity {
        what: what.into(),
        when: "2023-11-14".into(),
        block: "block 324,698".into(),
        amount: amount.into(),
        received,
        opens: "".into(),
        opens_hover: "".into(),
    };
    let arrow = |app: &AppWindow| {
        common::paths(app.window())
            .into_iter()
            .filter(|p| p.within("ActivityCard") && p.commands.contains("M18 6 6 18"))
            .collect::<Vec<_>>()
    };
    assert!(
        arrow(&app).is_empty(),
        "no arrow before any row is a receipt"
    );
    app.global::<ShellBridge>()
        .set_wallet_activity(ModelRc::new(VecModel::from(vec![
            row("Received", "+0.00150000 sBTC", true),
            row("Moved", "0.00050000 sBTC", false),
        ])));
    pump_until(&app, "the rows", |_| true);
    let arrows = arrow(&app);
    assert_eq!(
        arrows.len(),
        1,
        "one arrow, on the received row: {arrows:?}"
    );
    let a = &arrows[0];
    let received = rect_of(&app, "Received");
    let moved = rect_of(&app, "Moved");
    assert!(
        a.rect.0 + a.rect.2 <= received.0 + 1.0,
        "arrow before the text"
    );
    assert!(a.rect.1 < received.1 + received.3 && a.rect.1 + a.rect.3 > received.1);
    assert!(
        (received.0 - moved.0).abs() < 1.0,
        "the slot keeps every row's text aligned: {received:?} {moved:?}"
    );
}

/// Canvas C3f (G2-C5, board D3/D4): the state pill stands after the subtitle, on its line.
#[test]
fn c3f_g2_c5_pill_after_subtitle() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wallet_with(Epoch(2), Epoch(1));
    let sb = app.global::<ShellBridge>();
    let tag = sb.get_wallet_tag().to_string();
    assert!(!tag.is_empty(), "the fixture's wallet has a state");
    let sub = rect_of(&app, sb.get_wallet_subtitle_full().as_str());
    let pill = rect_of(&app, &tag);
    assert!(
        pill.1 + pill.3 / 2.0 >= sub.1 && pill.1 + pill.3 / 2.0 <= sub.1 + sub.3,
        "pill {pill:?} not on the subtitle's line {sub:?}"
    );
    assert!(pill.0 > sub.0, "after the subtitle's start");
}

/// Canvas C3f (G2-C6, board D4): "AMOUNT" and "OPENS" do not run together; a gap of at least 16 px.
#[test]
fn c3f_g2_c6_activity_headings_gap() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wallet_with(Epoch(2), Epoch(1));
    let amount = rect_of(&app, "AMOUNT");
    let opens = rect_of(&app, "OPENS");
    assert!(
        opens.0 - (amount.0 + amount.2) >= 16.0,
        "AMOUNT {amount:?} and OPENS {opens:?} run together"
    );
}

/// Canvas C3f (G2-C7, board D4): each action's reason is stacked under its button, with a rule between actions.
#[test]
fn c3f_g2_c7_reason_stacked_under_button() {
    use refugium_view::balance::FirstEpoch::Epoch;
    use slint::Model;
    let app = wallet_with(Epoch(2), Epoch(1));
    let sb = app.global::<ShellBridge>();
    let c = sb
        .get_wallet_action_controls()
        .row_data(0)
        .expect("an action");
    let btn = button(&app, c.label.as_str()).absolute_position();
    let size = button(&app, c.label.as_str()).size();
    let reason = rect_of(&app, c.line.as_str());
    assert!(
        reason.1 >= btn.y + size.height - 1.0,
        "reason {reason:?} not under its button {btn:?} {size:?}"
    );
    assert!(
        (reason.0 - btn.x).abs() < 2.0,
        "reason aligned with its button"
    );
}

/// Canvas C3d item 9 (G4-R3-1, board R3 frame 1): on the dashboard header Recheck balance, Receive and How Refugium
/// works each carry a glyph, and Recheck balance is the outlined button (no frost fill).
#[test]
fn c3d_item9_g4_r3_1_dashboard_header_glyphs_and_recheck_outlined() {
    let app = dashboard_at(1440.0);
    for label in ["Recheck balance", "Receive", "How Refugium works"] {
        let b = ElementHandle::find_by_accessible_label(&app, label)
            .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("{label:?} button"));
        assert!(
            b.query_descendants()
                .match_type_name("Icon")
                .find_all()
                .len()
                == 1,
            "{label:?} carries one glyph"
        );
        if label == "Recheck balance" {
            let (p, s) = (b.absolute_position(), b.size());
            let frost = slint::Color::from_rgb_u8(0xCF, 0xE9, 0xFF);
            let filled = common::boxes(app.window()).into_iter().any(|x| {
                x.background == frost
                    && (x.rect.0 - p.x).abs() < 2.0
                    && (x.rect.1 - p.y).abs() < 2.0
                    && (x.rect.2 - s.width).abs() < 2.0
            });
            assert!(!filled, "Recheck balance is outlined, not frost-filled");
        }
    }
}

/// Canvas C3f (G3-N1, board D6): the action screens' stepper is two numbered steps, the first ticked once step 2 shows.
#[test]
fn c3f_g3_n1_numbered_stepper() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    press(&app, "Move forward");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundMoveForward);
    tall(&app);
    let texts = texts_of_all(&app);
    for want in ["1", "2", "Save for signing"] {
        assert!(texts.iter().any(|t| t == want), "no {want:?} in {texts:?}");
    }
    let (two, save) = (rect_of(&app, "2"), rect_of(&app, "Save for signing"));
    assert!(two.0 + two.2 <= save.0 + 1.0, "the 2 before its label");
    assert!(
        (two.1 + two.3 / 2.0 - (save.1 + save.3 / 2.0)).abs() < 6.0,
        "one row"
    );
    // Step 2: the first step carries the tick, no "1".
    let a = app.global::<mr_gui::ui::ActionBridge>();
    a.set_has_step2(true);
    a.set_step2_text("Review".into());
    pump_until(&app, "step 2", |_| true);
    assert!(
        !texts_of_all(&app).iter().any(|t| t == "1"),
        "step 1 is ticked, not numbered"
    );
    let tick = common::paths(app.window())
        .into_iter()
        .any(|p| p.within("ActionStepper") && p.commands.contains("M5 12l5 5"));
    assert!(tick, "a tick before What changes");
}

/// Canvas C3f (G3-N2, board D5/R5): "Signing and sending" is a card beside the Details card, level with it.
#[test]
fn c3f_g3_n2_signing_card_beside_details() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    press(&app, "Move forward");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundMoveForward);
    tall(&app);
    let a = app.global::<mr_gui::ui::ActionBridge>();
    let details = rect_of(&app, a.get_details_heading().as_str());
    let signing = rect_of(&app, "Signing and sending");
    assert!(
        (details.1 - signing.1).abs() < 4.0 && signing.0 > details.0 + 100.0,
        "Details {details:?} and Signing and sending {signing:?} side by side"
    );
}

/// Canvas C3f (G3-N10, board D6 frame 1): step 2's review and Save button are one card headed "The transaction".
#[test]
fn c3f_g3_n10_transaction_card() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    press(&app, "Move forward");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundMoveForward);
    tall(&app);
    let a = app.global::<mr_gui::ui::ActionBridge>();
    a.set_has_step2(true);
    a.set_step2_text("Inputs: 1, 0.05000000 sBTC".into());
    a.set_save_label("Save unsigned PSBT…".into());
    pump_until(&app, "step 2", |_| true);
    let head = rect_of(&app, "The transaction");
    let review = rect_of(&app, "Inputs: 1, 0.05000000 sBTC");
    let save = button(&app, a.get_save_label().as_str());
    let (sp, ss) = (save.absolute_position(), save.size());
    let card = common::boxes(app.window()).into_iter().find(|b| {
        b.border_width == 1.0
            && b.radius == 12.0
            && b.rect.0 <= head.0
            && b.rect.1 <= head.1
            && b.rect.0 + b.rect.2 >= review.0 + review.2
            && b.rect.1 + b.rect.3 >= sp.y + ss.height
    });
    assert!(
        card.is_some(),
        "no card holding {head:?}, {review:?} and the Save button {sp:?}"
    );
    assert!(
        head.1 < review.1 && review.1 < sp.y,
        "heading, review, Save in order"
    );
}

/// architect rw218 RULING 3 (M-2): the action stepper is spoken once per step, its step named.
#[test]
fn arc218_m2_stepper_one_label_per_step() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let target = addr_of(0, 0);
    let (app, sc) = wait_wallet_at_height(Epoch(2), Epoch(1), Some(target.clone()), 1_260_001);
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    tall(&app);
    // M-2: one spoken label per step; the badge numerals and step words are not read again.
    let spoken = |app: &AppWindow, label: &str| -> Vec<(Option<AccessibleRole>, f32)> {
        ElementHandle::find_by_accessible_label(app, label)
            .map(|e| (e.accessible_role(), e.absolute_position().y))
            .collect()
    };
    let stepper_y = |app: &AppWindow, label: &str| {
        let hits = spoken(app, label);
        assert_eq!(hits.len(), 1, "{label:?}: {hits:?}");
        assert_eq!(hits[0].0, Some(AccessibleRole::Text), "{label:?}");
        hits[0].1
    };
    let y1 = stepper_y(&app, "Step 1 of 2: What changes");
    for label in [
        "What changes · Save for signing",
        "Save for signing",
        "1",
        "2",
        "Step 2 of 2: Save for signing",
    ] {
        assert!(
            spoken(&app, label).is_empty(),
            "step 1 reads {label:?}: {:?}",
            spoken(&app, label)
        );
    }
    assert!(
        spoken(&app, "What changes")
            .iter()
            .all(|(_, y)| *y > y1 + 30.0),
        "the stepper's own \"What changes\" is read: {:?}",
        spoken(&app, "What changes")
    );
    let a = app.global::<mr_gui::ui::ActionBridge>();
    assert!(!enabled(&app, "Continue"), "off until the sentence");
    a.invoke_fee_edited("1.5".into());
    a.invoke_sentence_edited("I know my heir can spend this immediately".into());
    pump_until(&app, "Continue on", |a| enabled(a, "Continue"));
    let d = set_descs();
    let utxo = |n: u64, amount: &str, parent: &str| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    let script_continue = || {
        sc.reply(Method::GetBlockchainInfo, tip());
        sc.reply(Method::DeriveAddresses, json!([target]));
        sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
        sc.reply_text(
            Method::ListUnspent,
            &format!(
                "[{}, {}]",
                utxo(1, "0.00150000", &d[0]),
                utxo(2, "0.00050000", &d[1])
            ),
        );
        sc.reply_text(
            Method::WalletCreateFundedPsbt,
            &format!("{{\"psbt\": \"{SWEEP_PSBT}\", \"fee\": 0.00000141, \"changepos\": -1}}"),
        );
        sc.reply_text(
            Method::DecodePsbt,
            &format!(
                "{{\"tx\": {{\"vin\": [{{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000001\", \"vout\": 0}}, {{\"txid\": \"0000000000000000000000000000000000000000000000000000000000000002\", \"vout\": 0}}], \"vout\": [\
                 {{\"value\": 0.00199859, \"n\": 0, \"scriptPubKey\": {{\"address\": \"{target}\"}}}}]}}, \
                 \"inputs\": [{{\"witness_utxo\": {{\"amount\": 0.00150000}}}}, \
                 {{\"witness_utxo\": {{\"amount\": 0.00050000}}}}], \"fee\": 0.00000141}}"
            ),
        );
    };
    script_continue();
    press(&app, "Continue");
    pump_until(&app, "step 2", |a| {
        idle(a) && a.global::<mr_gui::ui::ActionBridge>().get_has_step2()
    });
    stepper_y(&app, "Step 2 of 2: Save for signing");
    for label in [
        "What changes · Save for signing",
        "Step 1 of 2: What changes",
        "What changes",
        "1",
        "2",
    ] {
        assert!(
            spoken(&app, label).is_empty(),
            "step 2 reads {label:?}: {:?}",
            spoken(&app, label)
        );
    }
}

// ---- Brian 2026-11-25: the confirm picture's "Same wallet" kicker, time line and stopwatch rings.
// No TRACE rows exist for these; the names are the builder's (build-rw-confirm-timeline-1125).

fn refresh_step1() -> AppWindow {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet_at_height(Epoch(2), Epoch(1), None, 1_260_001).0;
    press(&app, "Refresh the wait");
    pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
    tall(&app);
    app
}

fn by_id(app: &AppWindow, id: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_element_id(app, id).collect()
}

/// Refresh keeps the same-wallet kicker. A move shows an unsigned transaction and its destination.
#[test]
fn confirm_timeline_kicker_text_per_action() {
    let app = refresh_step1();
    let t = texts_of_all(&app);
    assert!(t.iter().any(|x| x == "Same wallet"), "Refresh: {t:?}");
    assert!(!t.iter().any(|x| x == "Into"), "Refresh keeps no Into");
    press(&app, "Move forward to Epoch II instead");
    pump_until(&app, "Move forward", |a| {
        route(a) == Route::RoundMoveForward
    });
    tall(&app);
    let t = texts_of_all(&app);
    assert!(
        t.iter().any(|x| x == "Proposed transaction"),
        "Move forward: {t:?}"
    );
    assert!(t.iter().any(|x| x == "Unsigned PSBT"));
    assert!(
        t.iter()
            .any(|x| x.starts_with("Into ") && x.contains("minus"))
    );
    assert!(!t.iter().any(|x| x == "Same wallet"));
    assert!(
        by_id(&app, "TimeLineView::tl-curve").is_empty(),
        "Move forward draws no time line (board D5)"
    );
}

/// The date words of a Details row value: the text after ", about ".
fn about_of(v: &str) -> String {
    let i = v.find("about ").expect("an about date");
    v[i..].lines().next().unwrap().to_owned()
}

/// The time line's one accessible text carries the true dates, coins open now (the fixture's Origin).
#[test]
fn confirm_timeline_accessible_text_open() {
    use slint::Model as _;
    let app = refresh_step1();
    let a = app.global::<mr_gui::ui::ActionBridge>();
    let rows: Vec<(String, String)> = a
        .get_details()
        .iter()
        .map(|r| (r.label.to_string(), r.value.to_string()))
        .collect();
    let val = |l: &str| {
        rows.iter()
            .find(|r| r.0 == l)
            .unwrap_or_else(|| panic!("{l}: {rows:?}"))
            .1
            .clone()
    };
    let want = format!(
        "Today; ended {}; will end {}",
        about_of(&val("Your heirs can spend them")),
        about_of(&val("Their new wait ends"))
    );
    let el = ElementHandle::find_by_accessible_label(&app, &want).next();
    assert!(
        el.is_some(),
        "no accessible {want:?}; texts {:?}",
        texts_of_all(&app)
    );
}

/// The time line's one accessible text, a wait running (the bridge given the model's texts).
#[test]
fn confirm_timeline_accessible_text_running() {
    let app = refresh_step1();
    let a = app.global::<mr_gui::ui::ActionBridge>();
    a.set_pic_now_ends("now ends about Feb 2036".into());
    a.set_pic_will_end("will end about Feb 2037".into());
    pump_until(&app, "the line", |_| true);
    let el = ElementHandle::find_by_accessible_label(
        &app,
        "Today; now ends about Feb 2036; will end about Feb 2037",
    )
    .next()
    .expect("the time line's accessible text");
    assert_eq!(el.accessible_role(), Some(AccessibleRole::Text));
    // The drawing is not read: the curve and the dots carry no accessible role.
    for id in ["tl-curve", "tl-arrow", "tl-before-dot", "tl-after-dot"] {
        let d = by_id(&app, &format!("TimeLineView::{id}"));
        assert_eq!(d.len(), 1, "{id}");
        assert_ne!(d[0].accessible_role(), Some(AccessibleRole::Text), "{id}");
    }
}

/// The drawing: the curve runs from the Before dot to the After dot (its end x within 2 px of the
/// After dot's centre), the arrowhead sits on that end, and the dashes are drawn.
#[test]
fn confirm_timeline_curve_between_the_dots() {
    let app = refresh_step1();
    let one = |id: &str| {
        by_id(&app, &format!("TimeLineView::{id}"))
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("no {id}"))
    };
    let centre = |e: &ElementHandle| e.absolute_position().x + e.size().width / 2.0;
    let (bd, ad) = (one("tl-before-dot"), one("tl-after-dot"));
    let (curve, arrow) = (one("tl-curve"), one("tl-arrow"));
    assert!(centre(&bd) < centre(&ad), "Before is left of After");
    assert!(
        (curve.absolute_position().x - centre(&bd)).abs() <= 2.0,
        "the curve starts at the Before dot"
    );
    let end = curve.absolute_position().x + curve.size().width;
    assert!(
        (end - centre(&ad)).abs() <= 2.0,
        "end {end} vs After dot {}",
        centre(&ad)
    );
    assert!(
        (centre(&arrow) - centre(&ad)).abs() <= 2.0,
        "the arrowhead is on the After dot"
    );
    assert!(
        arrow.absolute_position().y < ad.absolute_position().y,
        "above the dot"
    );
    // The path scales uniformly to its box: the box has the path's 600 x 12 shape, so the dashes reach both dots.
    let sz = curve.size();
    assert!(
        (sz.height - sz.width * 12.0 / 600.0).abs() <= 1.0,
        "the curve's box is {} x {}",
        sz.width,
        sz.height
    );
    let path = app
        .global::<mr_gui::ui::ActionBridge>()
        .get_pic_curve_path();
    assert!(path.matches('M').count() >= 20, "a dashed curve: {path}");
}

/// The wait ring is a stopwatch: an outline circle round the track (a double line) and a crown
/// centred on top.
#[test]
fn confirm_ring_outline_and_stem() {
    let app = refresh_step1();
    let a = app.global::<mr_gui::ui::ActionBridge>();
    let mut t = a.get_pic_before();
    t.ring = true;
    t.dot = false;
    t.big = "1".into();
    t.small = "of 12 months".into();
    t.left = "left".into();
    a.set_pic_before(t);
    pump_until(&app, "the ring", |_| true);
    let one = |id: &str| {
        by_id(&app, &format!("PicTileView::{id}"))
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("no {id}"))
    };
    let (crown, outline, track) = (one("ring-crown"), one("ring-outline"), one("ring-track"));
    let (cs, os, ts) = (crown.size(), outline.size(), track.size());
    assert_eq!((os.width, os.height), (122.0, 122.0), "the outline circle");
    assert!(
        ts.width < os.width && ts.width == 106.0,
        "the track is inside the outline"
    );
    let mid = |e: &ElementHandle| e.absolute_position().x + e.size().width / 2.0;
    assert!(
        (mid(&crown) - mid(&outline)).abs() <= 0.5,
        "the stem is centred"
    );
    assert!((cs.width, cs.height) == (22.0, 10.0), "the stem's size");
    assert!(
        (crown.absolute_position().y + cs.height - outline.absolute_position().y).abs() <= 1.0,
        "the stem sits on top of the outline"
    );
    assert!(
        (mid(&track) - mid(&outline)).abs() <= 0.5
            && track.absolute_position().y > outline.absolute_position().y,
        "the track is inside, centred"
    );
}

/// A waiting ring's centre is three lines at the board's sizes: "N" (20 px), "of 12 months" and "left" (13 px),
/// stacked inside the outline; the model's "of 12 months left" is split into the two small lines.
#[test]
fn confirm_ring_centre_text_three_lines() {
    let app = refresh_step1();
    let a = app.global::<mr_gui::ui::ActionBridge>();
    let mut t = a.get_pic_before();
    t.ring = true;
    t.dot = false;
    t.big = "1".into();
    t.small = "of 12 months".into();
    t.left = "left".into();
    a.set_pic_before(t);
    pump_until(&app, "the ring", |_| true);
    let items = common::text_items(app.window());
    let find = |s: &str| {
        items
            .iter()
            .find(|i| i.text == s && i.within("PicTileView"))
            .unwrap_or_else(|| panic!("no ring text {s:?}"))
    };
    let (n, of, left) = (find("1"), find("of 12 months"), find("left"));
    assert_eq!(n.size, Some(20.0));
    assert_eq!(of.size, Some(13.0));
    assert_eq!(left.size, Some(13.0));
    assert!(
        n.rect.1 < of.rect.1 && of.rect.1 < left.rect.1,
        "three lines, top to bottom"
    );
    let outline = by_id(&app, "PicTileView::ring-outline")
        .into_iter()
        .next()
        .unwrap();
    let (oy, oh) = (outline.absolute_position().y, outline.size().height);
    assert!(
        n.rect.1 >= oy && left.rect.1 + left.rect.3 <= oy + oh,
        "inside the outline"
    );
}

#[test]
fn wallet_return_keeps_the_complete_cell_visible() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    app.window().set_size(slint::LogicalSize::new(960.0, 560.0));
    for _ in 0..100 {
        common::tab(app.window());
        pump_until(&app, "wallet layout", |_| true);
        if focused(&app).as_deref() == Some("Receive") {
            break;
        }
    }
    assert_eq!(focused(&app).as_deref(), Some("Receive"));
    esc(&app);
    pump_until(&app, "returned to the dashboard", |app| {
        route(app) == Route::Dashboard
    });
    for _ in 0..4 {
        let _ = common::focus_rings(&app);
        mock_elapsed_time(Duration::from_millis(16));
        pump_until(&app, "settled return geometry", |_| true);
    }
    let rings = common::focus_rings(&app);
    assert!(focused(&app).is_some_and(|n| n.contains("Origin epoch")));
    assert_eq!(rings.len(), 1);
    let (x, y, w, h) = rings[0];
    assert!(
        x >= 0.0 && x + w <= 960.0 && y >= 0.0 && y + h <= 560.0,
        "{rings:?}"
    );
}

#[test]
fn wallet_heading_and_wait_caption_at_minimum_width() {
    use refugium_view::balance::FirstEpoch::Epoch;
    let app = wait_wallet(Epoch(2), Epoch(1));
    app.window().set_size(slint::LogicalSize::new(960.0, 560.0));
    let shell = app.global::<ShellBridge>();
    shell.set_wallet_heading("Family reserve · Epoch I".into());
    shell.set_wallet_dot(false);
    shell.set_wallet_ring_n("6".into());
    shell.set_wallet_ring_of("of 12 months left".into());
    pump_until(&app, "wallet layout", |_| true);
    let items = common::text_items(app.window());
    let find = |text: &str| items.iter().find(|item| item.text == text).unwrap();
    let heading = find("Family reserve · Epoch I");
    let balance = find("This wallet");
    assert!(heading.rect.1 + heading.rect.3 <= balance.rect.1 + 1.0);
    let number = items
        .iter()
        .find(|item| item.text == "6" && item.within("WaitRing"))
        .unwrap();
    let unit = find("of 12 months left");
    assert!(unit.size.unwrap() >= 13.0);
    assert!(number.rect.1 + number.rect.3 <= unit.rect.1);
}
