//! Save and load v0, group P1c (`design/PLAN_gui_save_load_v0.md`): the start
//! screen's fourth button, the header Save and its line, the Save and Open
//! dialogs, the saves on a worker thread, the autosave timer and the close
//! request, on Slint's testing backend with its mock time (a timer runs only
//! when a test moves the clock). Every file goes under CARGO_TARGET_TMPDIR,
//! with the services' folder environment pointing there too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::collections::BTreeSet;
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
    AppWindow, CreateBridge, GridBridge, NodeBridge, OverviewBridge, RestoreBridge, RoundBridge,
    Route, SaveLoadBridge, ShellBridge, Theme,
};
use refugium_node::core::Method;
use refugium_node::fake::{FakeEvent, ScriptedCore};
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::create;
use refugium_view::fixtures;
use refugium_view::restore::config_dir::{ConfigEnv, ConfigOs, config_dir};
use refugium_view::saveload::file::{
    Clock, FileOps, LockError, LockGuard, OpenFile, OsRandom, SaveServices, StdOps, WriteFile,
    lock_path,
};
use refugium_view::saveload::format::{
    self, BODY0_OFFSET, Body, Item, KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_CHAIN_READ,
    KIND_CREATE_DRAFT, KIND_GRID_SETTINGS, KIND_NAME, KIND_PLATE, KIND_SEAT_CHECK, KdfParams,
    PART_BODY, PART_WRAP, Password, Record, SALT_LEN, SLOT0_OFFSET, WRAP_LEN,
};
use refugium_view::saveload::texts;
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
    /// While set, a read of the file waits (at most 30 s): the Open dialog's slow part.
    hold_read: AtomicBool,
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
        let gate = Instant::now();
        while self.knobs.hold_read.load(Ordering::SeqCst)
            && gate.elapsed() < Duration::from_secs(30)
        {
            std::thread::sleep(Duration::from_millis(2));
        }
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

/// A test root (emptied first): `home` and `cfg` are the services' folders.
fn root(name: &str) -> PathBuf {
    // One folder per test (the harness names the test's thread): two tests
    // that share a `name` must not empty each other's folder.
    let test = std::thread::current()
        .name()
        .unwrap_or("main")
        .replace("::", "_");
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("save_load_behaviour")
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

/// The draft text a file holds, read by a window-less reader that takes no lock.
fn file_draft(dir: &Path, path: &Path) -> String {
    let svc = services(dir, &Arc::new(Knobs::default()), false);
    let file = OpenFile::open(&svc, path, Password::new(PW)).expect("the reader opens the file");
    let data = file
        .body()
        .items
        .iter()
        .flat_map(|i| i.records.iter())
        .find(|r| r.kind == KIND_CREATE_DRAFT)
        .map(|r| r.data.clone())
        .expect("a Create draft");
    String::from_utf8_lossy(&data).into_owned()
}

// ---- the window -----------------------------------------------------------------------

/// The window over a scripted Core; `services` as the row gives them (none:
/// the app's own).
fn app_with(sc: &ScriptedCore, svc: Option<SaveServices>) -> AppWindow {
    app_with_api(sc, svc, None)
}

fn app_with_api(
    sc: &ScriptedCore,
    svc: Option<SaveServices>,
    api: Option<Arc<dyn create::CreateApi>>,
) -> AppWindow {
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
    if let Some(svc) = svc {
        installed.create.set_services(svc);
    }
    if let Some(api) = api {
        installed.create.set_api(api);
    }
    common::keep_create(&installed.create);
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

/// Start up (a Connect that gives Synced), then open the round's Create.
fn open_create(sc: &ScriptedCore, svc: SaveServices) -> AppWindow {
    let app = app_with(sc, Some(svc));
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(app.global::<NodeBridge>().get_state_name(), "Synced");
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    app
}

/// UI §8.3's example on the plane (RW-1, SH-1a): the `owner-heir` preset, Ann and Ben named, the
/// heir's seed plate "P", the keys typed by hand (REC0, REC1) and the other-cards tick set.
fn fill_steps_1_and_2(app: &AppWindow) {
    common::plane_preset_example_kept(app);
    assert!(app.global::<CreateBridge>().invoke_open_step(2));
}

/// The example, minted (Mint is step 5 on the plane).
fn minted(app: &AppWindow) {
    fill_steps_1_and_2(app);
    let b = app.global::<CreateBridge>();
    settle(app);
    assert!(b.invoke_open_step(5));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    press(app, "Mint");
    settle(app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
}

/// The first Save through the header Save and the dialog.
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
fn rename(app: &AppWindow, name: &str) {
    common::kept_create().with_model(app, |m| {
        let a = m.people()[0];
        m.set_person_name(a, name);
    });
}

/// A window with Create filled to step 2 and saved to `<dir>/home/work.dat`.
fn saved_window(name: &str, locks: bool) -> (AppWindow, PathBuf, PathBuf, Arc<Knobs>) {
    let dir = root(name);
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, locks));
    fill_steps_1_and_2(&app);
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    (app, dir, path, knobs)
}

// ---- the rows ---------------------------------------------------------------------------

#[test]
fn sl1_open_button() {
    // The app's own services: the button is on the start screen before any
    // file is touched.
    let app = app_with(&script(), None);
    assert_eq!(route(&app), Route::Start);
    let buttons: Vec<String> = common::dump(&app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| n.label)
        .collect();
    assert_eq!(
        buttons,
        [
            "Create a Refugium",
            "Open a Refugium from its plates",
            "Open saved work",
            "Connect to your node",
            "How Refugium works",
            "Settings",
            "Open Testnet4 window"
        ]
    );
}

#[test]
fn sl1_autosave() {
    let (app, dir, path, _knobs) = saved_window("autosave", true);
    // One change: in the file 2 s later with no prompt.
    rename(&app, "Ann1");
    mock_elapsed_time(Duration::from_millis(2000));
    settle(&app);
    assert!(
        file_draft(&dir, &path).contains("Ann1"),
        "the change is not in the file"
    );
    assert!(!has_field(&app, "Save to"), "autosave asked");
    assert!(!has_field(&app, "Password, hidden"), "autosave asked");
    // A change every 0.5 s for 10 s: none out of the file for more than 2 s.
    let mut oldest_unsaved: Option<u64> = None;
    let mut clock_ms = 0u64;
    for i in 0..20u64 {
        let name = format!("Ann{}", 100 + i);
        rename(&app, &name);
        oldest_unsaved.get_or_insert(clock_ms);
        mock_elapsed_time(Duration::from_millis(500));
        clock_ms += 500;
        settle(&app);
        let held = file_draft(&dir, &path);
        let newest_in_file = (0..=i)
            .rev()
            .find(|k| held.contains(&format!("Ann{}", 100 + k)));
        if newest_in_file == Some(i) {
            oldest_unsaved = None;
        }
        if let Some(since) = oldest_unsaved {
            assert!(
                clock_ms - since <= 2000,
                "a change was out of the file for {} ms",
                clock_ms - since
            );
        }
    }
}

#[test]
fn sl1_close_due_save() {
    // A change 0.5 s before close is in the file after close.
    let (app, dir, path, _knobs) = saved_window("close_due", true);
    rename(&app, "Ann7");
    mock_elapsed_time(Duration::from_millis(500));
    request_close(&app);
    pump_until(&app, "the window did not close", |a| {
        !a.window().is_visible()
    });
    assert!(
        file_draft(&dir, &path).contains("Ann7"),
        "the due save was skipped"
    );

    // The write made to fail: close asks T15 and the window stays until Close.
    let (app, dir, path, knobs) = saved_window("close_fails", true);
    rename(&app, "Ann8");
    knobs.fail_write.store(true, Ordering::SeqCst);
    request_close(&app);
    pump_until(&app, "no close question", |a| has_label(a, texts::T15));
    assert!(app.window().is_visible(), "closed after a failed save");
    assert!(!file_draft(&dir, &path).contains("Ann8"));
    press_id(&app, "CloseQuestion::close-now");
    assert!(!app.window().is_visible(), "Close did not close");

    // A failed autosave, no further change, the write fixed: close writes
    // the change and asks nothing.
    let (app, dir, path, knobs) = saved_window("close_fixed", true);
    rename(&app, "Ann9");
    knobs.fail_write.store(true, Ordering::SeqCst);
    mock_elapsed_time(Duration::from_millis(1000));
    settle(&app);
    assert!(!file_draft(&dir, &path).contains("Ann9"));
    knobs.fail_write.store(false, Ordering::SeqCst);
    request_close(&app);
    pump_until(&app, "the window did not close", |a| {
        !a.window().is_visible()
    });
    assert!(!has_label(&app, texts::T15));
    assert!(
        file_draft(&dir, &path).contains("Ann9"),
        "the change was not written"
    );
}

#[test]
fn sl1_close_question() {
    // T15: work, no file, no card.
    let dir = root("question_t15");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    request_close(&app);
    assert!(app.window().is_visible());
    assert!(has_label(&app, texts::T15));
    assert!(!has_label(&app, texts::T16));
    press(&app, "Go back");

    // T16: work and a card, no file.
    let dir = root("question_t16");
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    request_close(&app);
    assert!(has_label(&app, texts::T16));
    press(&app, "Go back");

    // None: an open file whose saves succeed.
    let (app, _dir, _path, _knobs) = saved_window("question_none", true);
    request_close(&app);
    assert!(!app.window().is_visible(), "asked with a healthy open file");
}

#[test]
fn slp1_gui_save_flow() {
    let dir = root("save_flow");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    // The save line before any save.
    assert!(has_label(&app, texts::T1));
    press_id(&app, "StartFlowHeader::header-save");
    // The accessible names, and no value in the password fields.
    let pw = field(&app, "Password, hidden");
    let again = field(&app, "Password again, hidden");
    assert!(has_label(&app, texts::T3));
    let path = dir.join("home").join("work.dat");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    pw.set_accessible_value("different");
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(has_label(&app, texts::T5));
    pw.set_accessible_value("hunter2 hunter2");
    settle(&app);
    assert!(!has_label(&app, texts::T5));
    again.set_accessible_value("hunter2 hunter2");
    assert_eq!(pw.accessible_value().unwrap_or_default(), "");
    assert_eq!(again.accessible_value().unwrap_or_default(), "");
    let leaked = common::dump(&app)
        .into_iter()
        .any(|n| n.value.contains("hunter2") || n.label.contains("hunter2"));
    assert!(!leaked, "the password reached the accessibility tree");
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(!has_field(&app, "Save to"), "the dialog stays open");
    assert!(path.is_file(), "no file");
    let line = texts::fill(texts::T2, &[("file name", "work.dat")]);
    assert!(has_label(&app, &line), "no save line {line:?}");
}

#[test]
fn slp1_gui_open_flow() {
    let (first, dir, path, knobs) = saved_window("open_flow", true);
    request_close(&first);
    assert!(!first.window().is_visible());
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    // A wrong password: T13, the field clears and keeps its position for the retry.
    let password_y = field(&app, "Password, hidden").absolute_position().y;
    field(&app, "Password, hidden").set_accessible_value("not the password");
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert!(has_label(&app, texts::T13), "no T13");
    assert!(has_field(&app, "Open from"), "the dialog closed on T13");
    assert_eq!(
        field(&app, "Password, hidden").absolute_position().y,
        password_y
    );
    assert_eq!(app.global::<SaveLoadBridge>().get_open_password(), "");
    // The right one: Create, on its saved step.
    field(&app, "Password, hidden").set_accessible_value(PW);
    settle(&app);
    assert!(!has_label(&app, texts::T13));
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert!(!has_field(&app, "Open from"));
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(app.global::<CreateBridge>().get_step(), 2);
}

#[test]
fn slp1_gui_save_off_ui_thread() {
    let (app, _dir, _path, knobs) = saved_window("off_thread", true);
    knobs.hold.store(true, Ordering::SeqCst);
    rename(&app, "Ann1");
    mock_elapsed_time(Duration::from_millis(1000));
    // The save runs on a worker: the event loop is free at once.
    assert!(
        app.global::<SaveLoadBridge>().get_running(),
        "no save running"
    );
    let name = field(&app, "Name");
    name.set_accessible_value("Ann2");
    pump_until(&app, "the key did not reach the field", |a| {
        by_role(a, AccessibleRole::TextInput, "Name")
            .and_then(|f| f.accessible_value())
            .is_some_and(|v| v.as_str() == "Ann2")
    });
    // The save is held shut, so the field changed while it was still running.
    assert!(
        app.global::<SaveLoadBridge>().get_running(),
        "the save ended first"
    );
    knobs.hold.store(false, Ordering::SeqCst);
    settle(&app);
}

/// Two tests that pass `root` the same name get different folders.
#[test]
fn root_is_one_folder_per_test() {
    let here = root("shared");
    let there = std::thread::Builder::new()
        .name("another_test".into())
        .spawn(|| root("shared"))
        .unwrap()
        .join()
        .unwrap();
    assert_ne!(here, there, "two tests share a folder");
}

#[test]
fn slp1_gui_save_label_disambiguated() {
    let dir = root("label");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    // Two buttons share the label Save once the kit-notes dialog is open.
    press(&app, "Save as text file…");
    let saves = ElementHandle::find_by_accessible_label(&app, "Save")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .count();
    assert!(
        saves >= 2,
        "the header Save and the kit-notes Save: {saves}"
    );
    let path = dir.join("home").join("kit-notes.txt");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    press_id(&app, "CreateScreen::kit-notes-save");
    assert!(path.is_file(), "the kit-notes Save did not save the notes");
    assert!(
        !has_field(&app, "Password, hidden"),
        "the header Save opened its dialog"
    );
    // The header Save is the other button.
    press_id(&app, "StartFlowHeader::header-save");
    assert!(has_field(&app, "Password, hidden"), "no Save dialog");
}

#[test]
fn slp1_residual_writes_named() {
    let (first, dir, path, knobs) = saved_window("residual", true);
    assert_eq!(path.parent().unwrap(), dir.join("home"));
    request_close(&first);
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value("work.dat");
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    let mut files = BTreeSet::new();
    let mut stack = vec![dir.clone()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let e = e.unwrap();
            if e.file_type().unwrap().is_dir() {
                stack.push(e.path());
            } else {
                files.insert(e.path().strip_prefix(&dir).unwrap().to_path_buf());
            }
        }
    }
    let want: BTreeSet<PathBuf> = [
        PathBuf::from("home/work.dat"),
        PathBuf::from("home/work.dat.lock"),
    ]
    .into_iter()
    .collect();
    assert_eq!(files, want, "files under the root");
}

// SL-4 / SL-5: the password fields are empty whenever a dialog is left, at
// success and at "Go back" (the bridge holds no password after the dialog).
#[test]
fn slp1_gui_password_fields_cleared() {
    let dir = root("fields_cleared");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    let b = app.global::<SaveLoadBridge>();
    let path = dir.join("home").join("work.dat");
    // Save dialog, "Go back".
    press_id(&app, "StartFlowHeader::header-save");
    field(&app, "Password, hidden").set_accessible_value("hunter2");
    field(&app, "Password again, hidden").set_accessible_value("hunter2");
    assert_eq!(
        (b.get_save_password(), b.get_save_again()),
        ("hunter2".into(), "hunter2".into())
    );
    b.invoke_save_cancel();
    settle(&app);
    assert_eq!(b.get_save_password(), "", "Go back clears Password");
    assert_eq!(b.get_save_again(), "", "Go back clears Password again");
    // Save dialog, success.
    press_id(&app, "StartFlowHeader::header-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(path.is_file());
    assert_eq!(b.get_save_password(), "", "a saved file clears Password");
    assert_eq!(b.get_save_again(), "", "a saved file clears Password again");
    request_close(&app);
    // Open dialog, "Go back", then success.
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    let b = app.global::<SaveLoadBridge>();
    press(&app, "Open saved work");
    field(&app, "Password, hidden").set_accessible_value("hunter2");
    assert_eq!(b.get_open_password(), "hunter2");
    b.invoke_open_cancel();
    settle(&app);
    assert_eq!(b.get_open_password(), "", "Go back clears Password");
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert!(!has_field(&app, "Open from"));
    assert_eq!(b.get_open_password(), "", "an opened file clears Password");
}

// SL-5 "What opens": reopening on the seat step runs step 3's path line call again.
#[test]
fn slp1_gui_reopen_runs_calls() {
    let dir = root("s1_reopen_seat");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert_eq!(b.get_path_state(), 1, "before save: {}", b.get_path_text());
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    request_close(&app);
    settle(&app);
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 4);
    assert_eq!(
        b.get_path_state(),
        1,
        "after reopen the path line is: {:?}",
        b.get_path_text()
    );
}

/// A saved draft whose seeds the sitting still has to make reopens as it was: step 4 offers the
/// sitting, step 5 stays closed and Mint is off.
#[test]
fn sl_gui_reopened_draft_still_offers_the_sitting() {
    let dir = root("reopen_planned_sitting");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    // A new Create opens with the owner-heir preset picked, every seed made in the sitting.
    common::kept_create().with_model(&app, |m| assert!(m.owner_heir_picked()));
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    let seen = |app: &AppWindow| {
        let b = app.global::<CreateBridge>();
        (
            b.get_step(),
            b.get_wallet_sitting(),
            by_role(
                app,
                AccessibleRole::Button,
                "Export the plan and start the sitting",
            )
            .is_some(),
            b.get_mint_enabled(),
        )
    };
    assert_eq!(seen(&app), (4, true, true, false), "before the save");
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    request_close(&app);
    settle(&app);
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert_eq!(seen(&app), (4, true, true, false), "after the reopen");
    assert!(!app.global::<CreateBridge>().invoke_open_step(5));
}

// SL-E48: after the window is closed and a new one started, the Open dialog's field starts as the
// Save dialog's does (SL-3), not at the last file.
#[test]
fn slp2_gui_open_field() {
    let (first, dir, _path, knobs) = saved_window("last_file", true);
    request_close(&first);
    let svc = services(&dir, &knobs, true);
    let start = config_dir(ConfigOs::this(), &svc.env)
        .expect("the test environment gives an app-data folder")
        .join("")
        .display()
        .to_string();
    let app = app_with(&script(), Some(svc));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open saved work");
    let shown = field(&app, "Open from").accessible_value();
    assert_eq!(shown.as_ref().map(|v| v.as_str()), Some(start.as_str()));
}

#[test]
fn slp1_gui_export_refuses_open_file() {
    // SL-6 "Exports" (SL-E23): "Save as text file…" at a save file a window has open, under any
    // spelling that names it, is refused before the Replace question; the file and the close
    // question are as they were.
    const REFUSED: &str = "This is the open save file. Choose another name.";
    let dir = root("export_open_file");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let home = dir.join("home");
    let path = home.join("work.dat");
    first_save(&app, &path);
    // The file holds the finished setup the Mint made (SL-11), so the bytes are compared.
    let before = std::fs::read(&path).unwrap();
    // Another window's open file: its lock held.
    let other = home.join("other.dat");
    std::fs::write(&other, b"another window's save file").unwrap();
    let held = std::fs::File::create(home.join("other.dat.lock")).unwrap();
    held.try_lock().unwrap();
    let mut names = vec![
        path.clone(),
        home.join("..").join("home").join("work.dat"),
        other.clone(),
    ];
    // Windows drops a trailing dot and compares names without case: both name the open file there.
    #[cfg(windows)]
    names.extend([home.join("work.dat."), home.join("WORK.DAT")]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&path, home.join("link.dat")).unwrap();
        names.push(home.join("link.dat"));
    }
    let b = app.global::<CreateBridge>();
    press(&app, "Save as text file…");
    assert!(b.get_save_open(), "the dialog did not open");
    for name in &names {
        let shown = name.display().to_string();
        b.set_save_path(shown.as_str().into());
        b.invoke_save();
        assert!(
            !b.get_save_ask_replace(),
            "{shown}: the Replace question was asked for an open save file"
        );
        assert!(b.get_save_open(), "{shown}: the dialog closed");
        assert_eq!(b.get_save_message(), REFUSED, "{shown}");
        b.invoke_replace();
        assert_eq!(b.get_save_message(), REFUSED, "{shown}: Replace");
    }
    settle(&app);
    // A refused export is no text-file save. With the card held in the file (SL-11) the close
    // question cannot show that, so the Minted page's "Saved to" line is read instead.
    assert_eq!(b.get_saved_to(), "", "a refused export counted as a save");
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 4_194_336);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the open save file was written"
    );
    assert_eq!(
        std::fs::read(&other).unwrap(),
        b"another window's save file"
    );
    assert!(
        !home.join("work.dat..lock").exists(),
        "a lock file was made"
    );
    drop(held);
    // With the other window closed, the export asks as before.
    b.set_save_path(other.display().to_string().into());
    b.invoke_save();
    assert!(b.get_save_ask_replace(), "a closed save file is not open");
    // The probe left the free lock free, and made no lock file beside a plain file.
    let probe = std::fs::File::open(home.join("other.dat.lock")).unwrap();
    assert!(
        probe.try_lock().is_ok(),
        "the export kept the closed file's lock"
    );
    drop(probe);
    let plain = home.join("notes.txt");
    std::fs::write(&plain, b"notes").unwrap();
    b.set_save_path(plain.display().to_string().into());
    b.invoke_save();
    assert!(b.get_save_ask_replace(), "a plain file asks Replace");
    assert!(
        !home.join("notes.txt.lock").exists(),
        "the export made a lock file"
    );
    press(&app, "Go back");
    request_close(&app);
    settle(&app);
    // The file holds the Minted card (SL-11), so Close asks nothing and the window closes.
    assert!(
        !app.window().is_visible()
            && !has_label(&app, create::CLOSE_QUESTION)
            && !has_label(&app, texts::T15)
            && !has_label(&app, texts::T16),
        "the close question changed"
    );
}

/// The shared setup of the export-by-identity rows: a window with `work.dat` saved and open
/// (`.lock` held, the file's own lock held), its bytes read, and Create's "Save as text file…"
/// dialog open. Returns the window, the home folder, the open file's path and its bytes.
fn export_fixture(name: &str) -> (AppWindow, PathBuf, PathBuf, Vec<u8>) {
    let dir = root(name);
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let home = dir.join("home");
    let path = home.join("work.dat");
    first_save(&app, &path);
    let before = std::fs::read(&path).unwrap();
    press(&app, "Save as text file…");
    assert!(
        app.global::<CreateBridge>().get_save_open(),
        "the dialog did not open"
    );
    (app, home, path, before)
}

/// Save and then Replace at each of `names`: the dialog stays open on T29, no Replace question.
fn assert_names_refused(app: &AppWindow, names: &[PathBuf]) {
    const REFUSED: &str = "This is the open save file. Choose another name.";
    let b = app.global::<CreateBridge>();
    for name in names {
        let shown = name.display().to_string();
        b.set_save_path(shown.as_str().into());
        b.invoke_save();
        assert!(
            !b.get_save_ask_replace(),
            "{shown}: the Replace question was asked for an alias of the open save file"
        );
        assert!(b.get_save_open(), "{shown}: the dialog closed");
        assert_eq!(b.get_save_message(), REFUSED, "{shown}");
        b.invoke_replace();
        assert_eq!(b.get_save_message(), REFUSED, "{shown}: Replace");
    }
}

#[test]
fn sl1_export_refuses_hard_link() {
    // SL-6 "Exports and the open file" (SL-E39): a hard link to the open save file, and a
    // symbolic link to that hard link, are the open file under another name.
    let (app, home, path, before) = export_fixture("export_hard_link");
    let alias = home.join("alias.dat");
    std::fs::hard_link(&path, &alias).unwrap();
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut names = vec![alias.clone()];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&alias, home.join("via-alias.dat")).unwrap();
        names.push(home.join("via-alias.dat"));
    }
    assert_names_refused(&app, &names);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the open save file was written"
    );
    assert!(
        !home.join("alias.dat.lock").exists(),
        "a lock file was made"
    );
    // A different file still asks Replace and is written.
    let b = app.global::<CreateBridge>();
    let notes = home.join("notes.txt");
    std::fs::write(&notes, b"notes").unwrap();
    b.set_save_path(notes.display().to_string().into());
    b.invoke_save();
    assert!(b.get_save_ask_replace(), "a different file asks Replace");
    b.invoke_replace();
    assert!(
        !b.get_save_open(),
        "Replace of a different file closes the dialog"
    );
    assert_ne!(
        std::fs::read(&notes).unwrap(),
        b"notes",
        "the export was not written"
    );
}

#[cfg(unix)]
#[test]
fn sl1_export_refuses_open_file_lock_gone() {
    // SL-6 "Exports and the open file" (SL-E39): the open file with its `.lock` deleted.
    let (app, home, path, before) = export_fixture("export_lock_gone");
    std::fs::remove_file(home.join("work.dat.lock")).unwrap();
    assert_names_refused(&app, std::slice::from_ref(&path));
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the open save file was written"
    );
}

#[cfg(windows)]
#[test]
fn sl1_export_refuses_stream_name_windows() {
    // SL-6 "Exports and the open file" (SL-E39): a stream name and a hard link of the open file.
    let (app, home, path, before) = export_fixture("export_stream_name");
    let alias = home.join("alias.dat");
    std::fs::hard_link(&path, &alias).unwrap();
    let stream = PathBuf::from(format!("{}::$DATA", path.display()));
    assert_names_refused(&app, &[stream, alias]);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the open save file was written"
    );
}

// ---- P6: the synced-folder warning (SL-12) ----------------------------------------------

/// The text item `text` (as drawn), if the window shows one.
fn item(app: &AppWindow, text: &str) -> Option<common::TextItem> {
    common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == text)
}

#[test]
fn slp6_gui_t25_on_screen() {
    let dir = root("p6-t25");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    press_id(&app, "StartFlowHeader::header-save");
    let confirmation_y = field(&app, "Password again, hidden").absolute_position().y;
    let line = texts::fill(texts::T25, &[("component", "Dropbox")]);
    // The start path names no service: no line.
    assert!(item(&app, &line).is_none());
    assert!(
        common::text_items(app.window())
            .iter()
            .all(|t| !t.text.starts_with("This folder looks synced")),
        "T25 shows for the start path"
    );
    std::fs::create_dir_all(dir.join("home").join("Dropbox")).unwrap();
    let path = dir.join("home").join("Dropbox").join("work.dat");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    // Feedback follows the form. Typing must not move the next pointer target.
    let t25 = item(&app, &line).expect("T25 is on screen");
    assert_eq!(t25.color, app.global::<Theme>().get_amber());
    assert_eq!(
        confirmation_y,
        field(&app, "Password again, hidden").absolute_position().y
    );
    assert!(t25.rect.1 > confirmation_y);
    // The component is the typed one, and a long line wraps inside the dialog.
    let long = "OneDrive - Contoso International Holdings Incorporated Worldwide Division";
    let long_path = dir.join("home").join(long).join("work.dat");
    field(&app, "Save to").set_accessible_value(long_path.display().to_string());
    let wrapped = item(&app, &texts::fill(texts::T25, &[("component", long)]))
        .expect("T25 names the typed component");
    assert!(
        wrapped.rect.3 > t25.rect.3,
        "T25 did not wrap: {:?}",
        wrapped.rect
    );
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    // Save stays enabled and writes the file.
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(path.exists(), "Save did not write the file");
    assert!(!has_field(&app, "Save to"), "the Save dialog closed");
}

// ---- P7: the weak-password warning (SL-13) ----------------------------------------------

#[test]
fn slp7_gui_t26_on_screen() {
    let dir = root("p7-t26");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    press_id(&app, "StartFlowHeader::header-save");
    // MOH A5 (T18): the empty Password at the opening shows T51, not T26.
    let t26 = item(&app, texts::T51).expect("T51 is on screen at the dialog's opening");
    assert!(
        item(&app, texts::T26).is_none(),
        "T26 shows at an empty password"
    );
    assert_eq!(t26.color, app.global::<Theme>().get_amber());
    let again = field(&app, "Password again, hidden").absolute_position().y;
    assert!(t26.rect.1 > again);
    assert!(item(&app, texts::T27).is_none(), "T27 shows on Signet");
    // A strong password hides it.
    field(&app, "Password, hidden").set_accessible_value("QQ7#vK9!pZ2x");
    assert!(
        item(&app, texts::T26).is_none(),
        "T26 shows for a strong password"
    );
    assert_eq!(
        field(&app, "Password again, hidden").absolute_position().y,
        again
    );
    // A weak one shows it, and Save stays enabled and writes the file.
    field(&app, "Password, hidden").set_accessible_value("abcd1234");
    field(&app, "Password again, hidden").set_accessible_value("abcd1234");
    assert!(
        item(&app, texts::T26).is_some(),
        "T26 is hidden for a weak password"
    );
    // "Password again" is not checked: a strong one beside a weak "Password" keeps T26.
    field(&app, "Password again, hidden").set_accessible_value("QQ7#vK9!pZ2x");
    assert!(
        item(&app, texts::T26).is_some(),
        "T26 follows Password again"
    );
    field(&app, "Password again, hidden").set_accessible_value("abcd1234");
    let path = dir.join("home").join("weak.dat");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(path.exists(), "Save did not write the file");
    assert!(!has_field(&app, "Save to"), "the Save dialog closed");
}

// ---- P3 rows: the item list, Close, Delete (SL-9) ------------------------------------------

/// The draft of `preset` on step 2.
fn draft_of(preset: &str) -> Vec<u8> {
    let mut m = create::CreateModel::new();
    assert!(m.start_toggle_preset(preset).is_ok());
    assert!(m.open_step(2));
    m.to_draft()
}

/// A Create draft item's records: the draft, then its name.
fn recs(preset: &str, name: &str) -> Vec<Record> {
    vec![
        Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: draft_of(preset),
        },
        Record {
            kind: KIND_NAME,
            tier: 1,
            data: name.as_bytes().to_vec(),
        },
    ]
}

/// A file `<dir>/home/<file>` (password `PW`) of Create drafts, made with no window.
fn file_with(dir: &Path, file: &str, items: &[(&str, &str)]) -> PathBuf {
    let svc = services(dir, &Arc::new(Knobs::default()), true);
    let path = dir.join("home").join(file);
    let ((preset, name), rest) = items.split_first().unwrap();
    let mut f = OpenFile::create(&svc, &path, Password::new(PW), 1, recs(preset, name)).unwrap();
    for (preset, name) in rest {
        f.add_item(1, &recs(preset, name)).unwrap();
    }
    path
}

/// The items a file holds, read by a window-less reader that takes no lock.
fn items_in(dir: &Path, path: &Path) -> Vec<Item> {
    let svc = services(dir, &Arc::new(Knobs::default()), false);
    OpenFile::open(&svc, path, Password::new(PW))
        .expect("the reader opens the file")
        .body()
        .items
        .clone()
}

const TWO: [(&str, &str); 2] = [
    ("owner-heir", "Owner and heir, started 2026-11-07"),
    ("2of3-heir", "Two of three, started 2026-11-08"),
];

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

fn handles(app: &AppWindow, id: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_element_id(app, id).collect()
}

fn list_rows(app: &AppWindow) -> usize {
    slint::Model::row_count(&app.global::<SaveLoadBridge>().get_list_rows())
}

fn lock_held(dir: &Path, path: &Path) -> bool {
    let svc = services(dir, &Arc::new(Knobs::default()), true);
    matches!(svc.ops.lock(&lock_path(path)), Err(LockError::Held))
}

#[test]
fn slp3_gui_list_screen() {
    let dir = root("p3_list");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    let b = app.global::<SaveLoadBridge>();
    assert!(b.get_list_open(), "no list");
    assert!(!has_field(&app, "Open from"), "the dialog stayed");
    assert_eq!(route(&app), Route::Start);
    assert_eq!(list_rows(&app), 2);
    for (_, name) in TWO {
        assert!(has_label(&app, name), "no row {name:?}");
    }
    // Each row has Open and, as both are drafts, Delete: buttons the keyboard reaches.
    let opens = handles(&app, "SlItemList::item-open");
    let deletes = handles(&app, "SlItemList::item-delete");
    assert_eq!((opens.len(), deletes.len()), (2, 2));
    for e in opens.iter().chain(&deletes) {
        assert_eq!(e.accessible_role(), Some(AccessibleRole::Button));
    }
    // Delete asks T22; Go back leaves the row.
    deletes[0].invoke_accessible_default_action();
    let want = texts::fill(texts::T22, &[("name", TWO[0].1)]);
    assert!(has_label(&app, &want), "no T22");
    press_id(&app, "SlDeleteQuestion::delete-go-back");
    assert!(!has_label(&app, &want));
    assert_eq!(list_rows(&app), 2);
    // Delete removes the row and its item; the list stays.
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    settle(&app);
    assert!(b.get_list_open());
    assert_eq!(list_rows(&app), 1);
    assert!(!has_label(&app, TWO[0].1));
    // Open on the remaining row shows its draft.
    handles(&app, "SlItemList::item-open")[0].invoke_accessible_default_action();
    assert!(!b.get_list_open());
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(app.global::<CreateBridge>().get_step(), 2);
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "the deleted item is gone from the file");
    assert_eq!(items[0].records[1].data, TWO[1].1.as_bytes());
    // Go back closes the file: its lock is free and the next press asks for a password.
    let other = file_with(&dir, "other.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &other);
    assert!(lock_held(&dir, &other));
    press_id(&app, "SlItemList::list-go-back");
    assert!(!app.global::<SaveLoadBridge>().get_list_open());
    assert!(!lock_held(&dir, &other), "Go back left the file open");
    press(&app, "Open saved work");
    assert!(has_field(&app, "Open from"), "the dialog did not come back");
}

#[test]
fn slp3_gui_close_button() {
    let dir = root("p3_close_button");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    assert!(
        handles(&app, "StartFlowHeader::header-close").is_empty(),
        "Close shown with no file open"
    );
    first_save(&app, &dir.join("home").join("work.dat"));
    let close = handles(&app, "StartFlowHeader::header-close");
    assert_eq!(close.len(), 1, "no Close with a file open");
    assert_eq!(close[0].accessible_label().as_deref(), Some("Close"));
    let save = handles(&app, "StartFlowHeader::header-save");
    assert!(
        close[0].absolute_position().x >= save[0].absolute_position().x + save[0].size().width,
        "Close is not right of Save"
    );
    assert!(app.global::<SaveLoadBridge>().get_file_open());
}

#[test]
fn slp3_gui_close_holds_file_while_saving() {
    // Close with a due save: the file stays open and its key held while the
    // save runs; after it the file is closed (FIX D3: Close closes the file).
    let (app, dir, path, _knobs) = saved_window("p3_close_holds", true);
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    assert!(
        app.global::<SaveLoadBridge>().get_file_open(),
        "the file was let go while the save ran"
    );
    assert!(app.global::<SaveLoadBridge>().get_running(), "no job runs");
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert!(!app.global::<SaveLoadBridge>().get_file_open());
    assert!(!lock_held(&dir, &path), "the lock was kept");
    assert!(
        file_draft(&dir, &path).contains("Ann1"),
        "the save was lost"
    );
}

#[test]
fn slp3_gui_delete_holds_file_while_running() {
    // The Delete job runs with the file; the session keeps it (its key held)
    // until the job ends, and the list is still there after it.
    let dir = root("p3_delete_holds");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    assert!(
        app.global::<SaveLoadBridge>().get_file_open(),
        "the file was let go while the delete ran"
    );
    assert!(app.global::<SaveLoadBridge>().get_running(), "no job runs");
    settle(&app);
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    assert!(lock_held(&dir, &path), "the lock was let go");
}

#[test]
fn slp3_gui_close_waits_for_running_save() {
    // A Close pressed while an autosave runs waits for it, then goes on.
    let (app, dir, path, _knobs) = saved_window("p3_close_waits", true);
    rename(&app, "Ann1");
    mock_elapsed_time(Duration::from_millis(2000));
    assert!(app.global::<SaveLoadBridge>().get_running(), "no save runs");
    press_id(&app, "StartFlowHeader::header-close");
    assert_eq!(route(&app), Route::CreateSetup, "Close did not wait");
    settle(&app);
    assert_eq!(route(&app), Route::Start, "the waiting Close never went on");
    assert!(!lock_held(&dir, &path), "FIX D3: Close closed the file");
}

#[test]
fn sl3_close_card_question() {
    // Phase 5 (SL-E19): Mint, a file open, then Close asks nothing.
    let dir = root("p3_card");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    first_save(&app, &dir.join("home").join("work.dat"));
    press_id(&app, "StartFlowHeader::header-close");
    assert!(!has_label(&app, texts::T28), "T28 asked");
    assert_eq!(route(&app), Route::Start);
    assert!(
        !app.global::<SaveLoadBridge>().get_file_open(),
        "FIX D3: Close closes the file"
    );
    // After Save as text file…, Close asks nothing.
    let dir = root("p3_card_saved");
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    first_save(&app, &dir.join("home").join("work.dat"));
    press(&app, "Save as text file…");
    field(&app, "Save to")
        .set_accessible_value(dir.join("home").join("kit.txt").display().to_string());
    press_id(&app, "CreateScreen::kit-notes-save");
    press_id(&app, "StartFlowHeader::header-close");
    assert!(
        !has_label(&app, texts::T28),
        "T28 after the notes were saved"
    );
    assert_eq!(route(&app), Route::Start);
}

#[test]
fn s1_red_delete_question_not_moved() {
    // I-3: a Delete pressed while another Delete runs never asks about, or removes, another row.
    let dir = root("s1_red_delete_moves");
    let knobs = Arc::new(Knobs::default());
    let three = [
        ("owner-heir", "A, started 2026-11-07"),
        ("2of3-heir", "B, started 2026-11-08"),
        ("owner-heir", "C, started 2026-11-09"),
    ];
    let path = file_with(&dir, "three.dat", &three);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    knobs.delay_ms.store(400, Ordering::SeqCst);
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    handles(&app, "SlItemList::item-delete")[1].invoke_accessible_default_action();
    settle(&app);
    let asked_c = has_label(&app, &texts::fill(texts::T22, &[("name", three[2].1)]));
    assert!(
        !asked_c,
        "the question now names C, a row the holder did not press"
    );
}

#[test]
fn s1_red_close_keeps_edit_during_save() {
    // I-4: a change made while the Close's save runs is saved before the item ends.
    let (app, dir, path, knobs) = saved_window("s1_red_close_edit", true);
    knobs.delay_ms.store(400, Ordering::SeqCst);
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    rename(&app, "Ann2");
    settle(&app);
    knobs.delay_ms.store(0, Ordering::SeqCst);
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    let d = String::from_utf8_lossy(&items_in(&dir, &path)[0].records[0].data).into_owned();
    assert!(
        d.contains("Ann2"),
        "the change made during the Close's save was dropped"
    );
}

#[test]
fn s1_red_go_back_waits_for_delete() {
    // M-1: Go back during a running Delete does not hide the list only to bring it back.
    let dir = root("s1_red_back_delete");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    knobs.delay_ms.store(400, Ordering::SeqCst);
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    press_id(&app, "SlItemList::list-go-back");
    assert!(
        app.global::<SaveLoadBridge>().get_list_open(),
        "the list went while the Delete ran"
    );
    settle(&app);
    knobs.delay_ms.store(0, Ordering::SeqCst);
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    assert!(lock_held(&dir, &path));
}

#[test]
fn slp3_gui_failed_delete() {
    // SL-9 / SL-E24a: a failed Delete keeps its row and shows its text above the list; when
    // the file changed underneath, the list closes and T20b shows on the start screen (SL-E28).
    let dir = root("p3_failed_delete");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    let b = app.global::<SaveLoadBridge>();
    knobs.fail_write.store(true, Ordering::SeqCst);
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    settle(&app);
    assert!(b.get_list_open());
    assert_eq!(list_rows(&app), 2, "the row stays");
    let shown = b.get_list_message().to_string();
    assert!(
        shown.starts_with("Refugium Wallet could not write "),
        "{shown:?}"
    );
    assert!(
        has_label(&app, &shown),
        "the failure is not shown above the list"
    );
    knobs.fail_write.store(false, Ordering::SeqCst);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[0] ^= 0xff;
    std::fs::write(&path, &bytes).unwrap();
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    press_id(&app, "SlDeleteQuestion::delete-confirm");
    settle(&app);
    assert!(!b.get_list_open(), "the list stayed over a changed file");
    let t20b = texts::fill(texts::T20B, &[("file name", "two.dat")]);
    assert!(has_label(&app, &t20b), "no T20b on the start screen");
    assert!(!lock_held(&dir, &path), "the lock is held");
}

/// Q11 (board D7 frame 2): the list opens under the heading "Open saved work" (a heading the built
/// list lacked), above its first row.
#[test]
fn canvas_q11_open_saved_work_heading() {
    let dir = root("c2_list_heading");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(app.global::<SaveLoadBridge>().get_list_open(), "no list");
    let texts = common::text_items(app.window());
    let head = texts
        .iter()
        .find(|t| t.within("SlItemList") && t.text == "Open saved work")
        .expect("the list's heading");
    let first_row = texts
        .iter()
        .filter(|t| t.within("SlItemList") && t.text.starts_with("Create draft"))
        .map(|t| t.rect.1)
        .fold(f32::INFINITY, f32::min);
    assert!(head.rect.1 < first_row, "the heading stands above the rows");
}

#[test]
fn slp3_gui_list_row_lines() {
    // SL-9: each row shows its name, kind, saved step and "Last saved <date> <time>" on the screen.
    use slint::Model;
    let dir = root("p3_list_lines");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    let b = app.global::<SaveLoadBridge>();
    assert!(b.get_list_open(), "no list");
    let rows = b.get_list_rows();
    assert_eq!(rows.row_count(), 2);
    for i in 0..rows.row_count() {
        let row = rows.row_data(i).unwrap();
        assert!(row.step.starts_with("Step "), "{:?}", row.step);
        // C3e (G5-7): one muted line, "<kind> · <step> · <last saved>".
        let line = format!("{} · {} · {}", row.kind, row.step, row.last_saved);
        assert!(has_label(&app, &line), "no one-line {line:?}");
    }
    // The test clock reads 1000 s past the epoch, and the services' offset is 0.
    assert!(has_label(
        &app,
        "Create draft · Step 2: People and roles · Last saved 1970-01-01 00:16"
    ));
    // The buttons are named as the spec names them (SL-9).
    for label in ["Open", "Delete", "Go back"] {
        assert!(has_label(&app, label), "no {label:?} button");
    }
}

// ---- P4 rows: the Restore draft (SL-10) ------------------------------------------------

const T15_RESTORE_TEXT: &str = "Close Refugium Wallet? Your work in Restore is not saved.";
const CARD_TEXT: &str = "mr1qrestorecardtext";

/// Restore, opened from the start screen of a window over `dir`'s services.
fn open_restore(dir: &Path, knobs: &Arc<Knobs>) -> AppWindow {
    let app = start_window(dir, knobs);
    press(&app, "Open a Refugium from its plates");
    assert_eq!(route(&app), Route::Restore);
    app
}

fn t2(file: &str) -> String {
    texts::fill(texts::T2, &[("file name", file)])
}

#[test]
fn slp4_gui_restore_save() {
    let dir = root("p4_restore_save");
    let knobs = Arc::new(Knobs::default());
    let app = open_restore(&dir, &knobs);
    let rb = app.global::<RestoreBridge>();
    // The header Save is on every step of Restore, the save line only with input.
    for n in 2..=6 {
        assert!(rb.invoke_open_step(n));
        assert_eq!(
            handles(&app, "StartFlowHeader::header-save").len(),
            1,
            "no header Save on step {n}"
        );
        assert!(!has_label(&app, texts::T1), "T1 without input, step {n}");
    }
    assert!(rb.invoke_open_step(2));
    rb.invoke_edit_card(CARD_TEXT.into());
    assert!(has_label(&app, texts::T1), "no T1 with Restore input");
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 2, "a Restore draft");
    let card = items[0].records.iter().find(|r| r.kind == 4).unwrap();
    assert_eq!(card.data, CARD_TEXT.as_bytes());
    assert_eq!(card.tier, 2);
    let name = items[0]
        .records
        .iter()
        .find(|r| r.kind == KIND_NAME)
        .unwrap();
    assert_eq!(name.data, b"Restore, started 1970-01-01");
    assert!(!has_label(&app, texts::T1));
    // The save line reads T2 on every step; an edit on step 3 is in the file 2 s later.
    for n in 2..=6 {
        assert!(rb.invoke_open_step(n));
        assert!(has_label(&app, &t2("work.dat")), "no T2 on step {n}");
    }
    assert!(rb.invoke_open_step(3));
    let i = rb.invoke_add_plate();
    rb.invoke_edit_plate(i, "@0=mk1abc".into());
    mock_elapsed_time(Duration::from_millis(2000));
    settle(&app);
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "an edit is no new item");
    let plates: Vec<_> = items[0].records.iter().filter(|r| r.kind == 6).collect();
    assert_eq!(plates.len(), 1);
    assert_eq!(plates[0].data, b"@0=mk1abc");
    let step = items[0].records.iter().find(|r| r.kind == 8).unwrap();
    assert_eq!(step.data, [3u8], "the step shown");
    // Close beside Save ends the item and closes the file (FIX D3).
    press_id(&app, "StartFlowHeader::header-close");
    assert_eq!(route(&app), Route::Start);
    assert!(!app.global::<SaveLoadBridge>().get_file_open());
}

#[test]
fn sl4_one_open_item() {
    // A Create draft is the open item: "Open a Refugium from its plates" asks the New question
    // (FIX D4, T42); Go back ends nothing, and the file is untouched.
    let (app, dir, path, _knobs) = saved_window("p4_one_item_create", true);
    press(&app, "Back to start");
    press(&app, "Open a Refugium from its plates");
    assert_eq!(
        route(&app),
        Route::Start,
        "the question holds the start screen"
    );
    assert!(
        has_label(&app, &texts::fill(texts::T42, &[("file name", "work.dat")])),
        "no T42"
    );
    press_id(&app, OQS_BACK);
    assert!(lock_held(&dir, &path), "Go back closed the file");
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, 1);

    // A Restore draft is the open item and saved: Open saved work shows T32.
    let dir = root("p4_one_item_restore");
    let knobs = Arc::new(Knobs::default());
    let app = open_restore(&dir, &knobs);
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    first_save(&app, &dir.join("home").join("work.dat"));
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(
        has_label(&app, &texts::fill(texts::T32, &[("file name", "work.dat")])),
        "no T32 for a saved Restore draft"
    );
    assert!(!has_label(&app, texts::T33_RESTORE));
    assert!(!has_field(&app, "Open from"), "a dialog over an open item");
    assert!(!app.global::<SaveLoadBridge>().get_list_open());
}

#[test]
fn sl4_other_screen_unsaved() {
    // FIX D2, D4: the window holds one work. "Open a Refugium from its plates" with a Create
    // draft open asks T42; "Close and start" closes the file and shows Restore's step 1; the
    // file is never given Restore's input.
    let (app, dir, path, _knobs) = saved_window("p4_other_screen", true);
    press(&app, "Back to start");
    press(&app, "Open a Refugium from its plates");
    press_id(&app, OQS_CLOSE);
    assert_eq!(route(&app), Route::Restore);
    assert!(!lock_held(&dir, &path), "the file closed");
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    assert!(has_label(&app, texts::T1), "Restore's save line reads T1");
    mock_elapsed_time(Duration::from_millis(2000));
    settle(&app);
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "the file gained no item");
    assert_eq!(items[0].kind, 1);
    request_close(&app);
    assert!(app.window().is_visible());
    assert!(has_label(&app, T15_RESTORE_TEXT), "no T15, Restore form");
    assert!(!has_label(&app, texts::T15));
}

#[test]
fn sl4_open_refused_restore_input() {
    let dir = root("p4_open_refused");
    let knobs = Arc::new(Knobs::default());
    let app = open_restore(&dir, &knobs);
    // Control: no input, the dialog opens.
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(has_field(&app, "Open from"), "no Open dialog");
    press(&app, "Go back");
    // Restore input: T33 in its Restore form, no dialog.
    press(&app, "Open a Refugium from its plates");
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(
        has_label(&app, texts::T33_RESTORE),
        "no T33, Restore form, with Restore input"
    );
    assert!(!has_field(&app, "Open from"), "a dialog over work");
    request_close(&app);
    assert!(app.window().is_visible());
    assert!(has_label(&app, T15_RESTORE_TEXT), "no T15, Restore form");
}

// ---- P5: Mint replaces the draft ---------------------------------------------------------

/// From steps 1 and 2 filled: the keys on step 3, then step 4 (Check and mint).
fn reach_mint(app: &AppWindow) {
    // RW-1: the plane's keys are typed with the example (`fill_steps_1_and_2`); Mint is step 5.
    let b = app.global::<CreateBridge>();
    settle(app);
    assert!(b.invoke_open_step(5));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
}

/// Press Mint and wait for the card (and for the save a Mint starts).
fn press_mint(app: &AppWindow) {
    press(app, "Mint");
    settle(app);
    let b = app.global::<CreateBridge>();
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
}

/// The text of the one record of `kind` in `item`.
fn text_of(item: &Item, kind: u16) -> String {
    let all: Vec<_> = item.records.iter().filter(|r| r.kind == kind).collect();
    assert_eq!(all.len(), 1, "one record of kind {kind}");
    String::from_utf8(all[0].data.clone()).unwrap()
}

/// The finished setup `item` is: kind 3, the card, digest and kit notes, no Create draft.
fn assert_finished_setup(item: &Item) {
    assert_eq!(item.kind, 3, "a finished setup");
    assert_eq!(
        item.records.iter().filter(|r| r.kind == 2).count(),
        1,
        "exactly one Create draft record"
    );
    let replay: Vec<_> = item.records.iter().filter(|r| r.kind == 0x000A).collect();
    assert_eq!(replay.len(), 1, "exactly one Mint replay record");
    assert_eq!(replay[0].data.len(), 25, "a replay record of 25 bytes");
    for kind in [4u16, 5, 9] {
        assert!(!text_of(item, kind).is_empty(), "kind {kind} is empty");
    }
    assert!(text_of(item, KIND_NAME).starts_with("Refugium "));
}

#[test]
fn sl5_mint_warning() {
    // No file: T23 above Mint, and Mint stays enabled (a warning, not a refusal).
    let dir = root("p5_warning");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    reach_mint(&app);
    assert!(has_label(&app, texts::T23), "no T23 with no file open");
    assert!(app.global::<CreateBridge>().get_mint_enabled());
    // A file open: no warning.
    let (app, _dir, _path, _knobs) = saved_window("p5_warning_file", true);
    reach_mint(&app);
    assert!(!has_label(&app, texts::T23), "T23 with a file open");
    assert!(app.global::<CreateBridge>().get_mint_enabled());
}

#[test]
fn sl5_after_mint_question() {
    let dir = root("p5_question");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    assert!(has_label(&app, texts::T24), "no T24 after a Mint");
    assert_eq!(handles(&app, "SlMintQuestion::mint-save").len(), 1);
    // Not now closes the question; the close question stays armed (T16).
    press_id(&app, "SlMintQuestion::mint-not-now");
    assert!(!has_label(&app, texts::T24), "T24 stays after Not now");
    request_close(&app);
    assert!(app.window().is_visible());
    assert!(
        has_label(&app, texts::T16),
        "the close question is not armed"
    );
    press(&app, "Go back");
    assert!(!has_label(&app, texts::T24), "T24 comes back");
}

#[test]
fn sl5_card_saved_in_file() {
    // A Mint with a file open: the notes are in the file; the window closes asking nothing.
    let (app, dir, path, _knobs) = saved_window("p5_saved", true);
    reach_mint(&app);
    press_mint(&app);
    assert!(!has_label(&app, texts::T24), "T24 with a file open");
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1);
    assert_finished_setup(&items[0]);
    assert!(has_label(&app, &t2("work.dat")), "the save line reads T2");
    request_close(&app);
    assert!(!app.window().is_visible(), "asked a card question");

    // Close asks no T28.
    let (app, _dir, _path, _knobs) = saved_window("p5_saved_close", true);
    reach_mint(&app);
    press_mint(&app);
    press_id(&app, "StartFlowHeader::header-close");
    assert!(!has_label(&app, texts::T28), "T28 asked");
    assert_eq!(route(&app), Route::Start);
}

#[test]
fn slp5_gui_t24_save() {
    let dir = root("p5_t24_save");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let path = dir.join("home").join("work.dat");
    // T24's Save is the first-save flow.
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(!has_field(&app, "Save to"), "the Save dialog stays open");
    assert!(!has_label(&app, texts::T24), "T24 after Save");
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "one item");
    assert_finished_setup(&items[0]);
    // The kit notes are the text "Save as text file…" writes.
    press(&app, "Save as text file…");
    let kit = dir.join("home").join("kit.txt");
    field(&app, "Save to").set_accessible_value(kit.display().to_string());
    press_id(&app, "CreateScreen::kit-notes-save");
    assert_eq!(
        text_of(&items[0], 9).as_bytes(),
        std::fs::read(&kit).unwrap()
    );
}

#[test]
fn slp5_gui_mint_with_restore_open() {
    let dir = root("p5_restore_open");
    let knobs = Arc::new(Knobs::default());
    let app = open_restore(&dir, &knobs);
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    press(&app, "Back to start");
    // FIX D4: "Create a Refugium" with Restore's draft open asks T42; "Close and start" closes
    // the file and starts Create; the Mint is then in no file (T23, T24).
    press(&app, "Create a Refugium");
    press_id(&app, OQS_CLOSE);
    assert_eq!(route(&app), Route::CreateSetup);
    assert!(!lock_held(&dir, &path), "the file closed");
    fill_steps_1_and_2(&app);
    reach_mint(&app);
    assert!(has_label(&app, texts::T23), "no T23 with no file open");
    press_mint(&app);
    assert!(has_label(&app, texts::T24), "no T24 with no file open");
    // The file still holds only Restore's draft.
    assert_eq!(items_in(&dir, &path).len(), 1);
    assert_eq!(items_in(&dir, &path)[0].kind, 2);
}

#[test]
fn slp5_gui_header_save_after_not_now() {
    let dir = root("p5_not_now");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    press_id(&app, "SlMintQuestion::mint-not-now");
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "one item");
    assert_finished_setup(&items[0]);
    assert!(has_label(&app, &t2("work.dat")), "the save line reads T2");
    request_close(&app);
    assert!(!app.window().is_visible(), "asked a card question");
}

#[test]
fn slp5_gui_t24_save_on_any_screen() {
    // A Mint that ends after the holder went to the start screen: T24 shows there; its Save
    // saves the setup (FIX D4: the start screen's New would ask, so T24 is answered here).
    let dir = root("p5_t24_restore");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    reach_mint(&app);
    press(&app, "Mint");
    press(&app, "Back to start");
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert!(has_label(&app, texts::T24), "no T24 after the Mint");
    press_id(&app, "SlMintQuestion::mint-save");
    let path = dir.join("home").join("work.dat");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "one item");
    assert_finished_setup(&items[0]);
}

#[test]
fn mut_p5_gui_t23_on_the_mint_page_only() {
    // SL-11: T23 shows above Mint on Check and mint, and on no other step of Create.
    let dir = root("p5_t23_page");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    assert!(!has_label(&app, texts::T23), "T23 on step 2");
    reach_mint(&app);
    assert!(has_label(&app, texts::T23), "no T23 on Check and mint");
    assert!(app.global::<CreateBridge>().invoke_open_step(1));
    settle(&app);
    assert!(!has_label(&app, texts::T23), "T23 on step 1");
}

#[test]
fn mut_p5_gui_t24_buttons_and_go_back() {
    // SL-11: T24's buttons read Save and Not now; its Save opens the Save dialog and the
    // question closes, so after Go back in the dialog T24 is gone.
    let dir = root("p5_t24_go_back");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let label = |id: &str| {
        handles(&app, id)[0]
            .accessible_label()
            .map(|l| l.to_string())
    };
    assert_eq!(label("SlMintQuestion::mint-save").as_deref(), Some("Save"));
    assert_eq!(
        label("SlMintQuestion::mint-not-now").as_deref(),
        Some("Not now")
    );
    press_id(&app, "SlMintQuestion::mint-save");
    assert!(has_field(&app, "Save to"), "no Save dialog");
    press(&app, "Go back");
    assert!(!has_field(&app, "Save to"), "the Save dialog stays open");
    assert!(
        !has_label(&app, texts::T24),
        "T24 after its Save and Go back"
    );
}

// ---- SL-10 Finishing through the window (whole-diff P4+P5 s2 I-2) ------------------

const RCARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const RPLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const RPLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
const RSC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const RSC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";

#[test]
fn slp4_gui_restore_finish() {
    let dir = root("p4_restore_finish");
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
    assert_eq!(items_in(&dir, &path)[0].kind, 2, "a Restore draft first");
    // Check, then Watch this Refugium: step 6 at Watching.
    assert!(rb.invoke_open_step(5));
    common::empty_chain(&sc);
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    settle(&app);
    assert_eq!(rb.get_step(), 6);
    assert!(has_label(&app, "Watching"), "the state Watching");
    // SL-10: the draft is now the finished setup (kind 3), written at once.
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "no second item");
    assert_eq!(items[0].kind, 3, "the Restore draft was not finished");
}

#[test]
fn mut_p4_gui_route_change_refreshes_the_save_line() {
    // FIX D2: one work per window. A Restore draft is the open item; the save line reads T2
    // there, the start screen shows the file line instead, and "Return to your work" shows T2
    // at once, without an edit.
    let dir = root("p4_route_line");
    let knobs = Arc::new(Knobs::default());
    let app = open_restore(&dir, &knobs);
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    first_save(&app, &dir.join("home").join("work.dat"));
    assert!(has_label(&app, &t2("work.dat")), "no T2 on Restore");
    press(&app, "Back to start");
    assert!(
        !has_label(&app, &t2("work.dat")),
        "T2 left on the start screen"
    );
    assert!(has_label(
        &app,
        &texts::fill(texts::T48A, &[("file name", "work.dat")])
    ));
    press(&app, "Return to your work");
    assert_eq!(route(&app), Route::Restore);
    assert!(
        has_label(&app, &t2("work.dat")),
        "no T2 on returning to Restore"
    );
}

#[test]
fn slp4_gui_failed_close_other_screen_save_again() {
    // SL-E32: Create's item open; Close hits a `.tmp` in the way. T17b shows in the save line,
    // and its "save again" works: Save writes the open item. (FIX D2: the window holds one work,
    // so Restore's input is not part of this row any more.)
    let (app, _dir, path, _knobs) = saved_window("other_save_again", true);
    rename(&app, "Ann1");
    let tmp = std::path::PathBuf::from(format!("{}.tmp", path.display()));
    std::fs::create_dir_all(&tmp).unwrap();
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    // SL-E36: the failed Close asks the close question; Go back leaves the failure in the save line.
    assert!(has_label(&app, texts::T36));
    press_id(&app, CQ_BACK);
    let b = app.global::<SaveLoadBridge>();
    assert!(
        b.get_save_line().contains("then save again"),
        "T17b not shown"
    );
    std::fs::remove_dir(&tmp).unwrap();
    let before = std::fs::read(&path).unwrap();
    press_id(&app, "StartFlowHeader::header-save");
    settle(&app);
    assert!(
        std::fs::read(&path).unwrap() != before,
        "Save (as the text says) wrote nothing"
    );
    // The save wrote: the save line reads T2 again.
    assert_eq!(b.get_save_line().as_str(), t2("work.dat"));
}

#[test]
fn slp1_gui_window_close_keeps_edit_during_save() {
    // A change made while the window close's save runs is in the file after
    // the window closes (the close saves again before it lets the file go).
    let (app, dir, path, knobs) = saved_window("p1_close_edit", true);
    knobs.delay_ms.store(400, Ordering::SeqCst);
    rename(&app, "Ann1");
    request_close(&app);
    assert!(
        app.window().is_visible(),
        "the window did not wait for its save"
    );
    rename(&app, "Ann2");
    pump_until(&app, "the window did not close", |a| {
        !a.window().is_visible()
    });
    assert!(
        file_draft(&dir, &path).contains("Ann2"),
        "the change made during the close's save was dropped"
    );
}

#[test]
fn slp1_gui_change_during_autosave_is_saved() {
    // SL-4: "a change made while a save runs is written by the next save",
    // with no further change and no Save press.
    let (app, dir, path, knobs) = saved_window("p1_change_during_save", true);
    knobs.delay_ms.store(400, Ordering::SeqCst);
    rename(&app, "Ann1");
    mock_elapsed_time(Duration::from_millis(1000));
    assert!(app.global::<SaveLoadBridge>().get_running(), "no save runs");
    rename(&app, "Ann2");
    settle(&app);
    knobs.delay_ms.store(0, Ordering::SeqCst);
    assert!(
        file_draft(&dir, &path).contains("Ann1"),
        "the first save did not write"
    );
    mock_elapsed_time(Duration::from_millis(1000));
    settle(&app);
    assert!(
        file_draft(&dir, &path).contains("Ann2"),
        "the change made while the save ran was never written"
    );
}

// ---- Replace writes only the file the question named (Create) ----
/// The replace question names one file. When the holder edits "Save to" while it
/// shows, "Replace" must not overwrite the newly named file without a question
/// naming it, so file B would be overwritten.
#[test]
fn create_replace_writes_only_the_file_asked() {
    let dir = root("create_replace_writes_only_the_file_asked");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let home = dir.join("home");
    let a = home.join("a.txt");
    let other = home.join("b.txt");
    std::fs::write(&a, b"file A").unwrap();
    std::fs::write(&other, b"file B: keep me").unwrap();
    let b = app.global::<CreateBridge>();
    press(&app, "Save as text file\u{2026}");
    assert!(b.get_save_open(), "the dialog did not open");
    field(&app, "Save to").set_accessible_value(a.display().to_string());
    b.invoke_save();
    settle(&app);
    assert!(b.get_save_ask_replace(), "no replace question for A");
    // The holder edits the path while the question about A shows.
    field(&app, "Save to").set_accessible_value(other.display().to_string());
    settle(&app);
    let shown = b.get_save_question().to_string();
    let field_now = b.get_save_path().to_string();
    // The only primary button now is "Replace".
    b.invoke_replace();
    settle(&app);
    assert_eq!(
        std::fs::read(&other).unwrap(),
        b"file B: keep me",
        "Replace overwrote {field_now} while the question on screen said: {shown}"
    );
    // The file the field now names is asked about before anything is written.
    assert!(
        b.get_save_ask_replace(),
        "the edited path was not asked about"
    );
    assert_eq!(
        b.get_save_question().to_string(),
        format!("A file already exists at {}. Replace it?", other.display())
    );
    // Back on the file the question named, Replace writes it once.
    field(&app, "Save to").set_accessible_value(a.display().to_string());
    b.invoke_replace();
    settle(&app);
    assert!(b.get_save_ask_replace(), "no replace question for A again");
    b.invoke_replace();
    settle(&app);
    assert!(
        !b.get_save_ask_replace(),
        "Replace on the asked file wrote nothing"
    );
    assert_ne!(std::fs::read(&a).unwrap(), b"file A", "A was not replaced");
    assert_eq!(std::fs::read(&other).unwrap(), b"file B: keep me");
}

// monkey F2, FOLLOWUPS `monkey-f2-secret-field-length`: a password field
// takes at most 100 characters (Unicode scalar values), refuses and clears a
// longer text with the length rule's text, and says so.
const PW_LONG_TEXT: &str = "This is longer than this field takes: at most 100 characters. \
The field was cleared; nothing of it was kept.";

/// 100 characters are kept (also 100 two-byte ones), 101 are refused,
/// cleared, and the rule's text is shown.
fn password_takes_100(app: &AppWindow, label: &str, held: impl Fn() -> String) {
    // A refusal under an earlier field stays shown: count the text.
    let shown = || ElementHandle::find_by_accessible_label(app, PW_LONG_TEXT).count();
    let before = shown();
    field(app, label).set_accessible_value("a".repeat(100));
    assert_eq!(held().chars().count(), 100, "{label}: 100 characters kept");
    assert_eq!(shown(), before, "{label}: no refusal at 100");
    field(app, label).set_accessible_value("é".repeat(100));
    assert_eq!(held(), "é".repeat(100), "{label}: 100 x é kept (not bytes)");
    assert_eq!(shown(), before, "{label}: no refusal at 100 é");
    field(app, label).set_accessible_value("a".repeat(101));
    assert_eq!(held(), "", "{label}: 101 characters cleared");
    assert_eq!(shown(), before + 1, "{label}: the rule's text is shown");
}

#[test]
fn password_length_save_dialog_fields_take_100() {
    let dir = root("pw_len_save");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    let b = app.global::<SaveLoadBridge>();
    press_id(&app, "StartFlowHeader::header-save");
    password_takes_100(&app, "Password, hidden", || b.get_save_password().into());
    password_takes_100(&app, "Password again, hidden", || b.get_save_again().into());
}

#[test]
fn password_length_open_dialog_field_takes_100() {
    let dir = root("pw_len_open");
    let knobs = Arc::new(Knobs::default());
    let app = app_with(&script(), Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open saved work");
    let b = app.global::<SaveLoadBridge>();
    password_takes_100(&app, "Password, hidden", || b.get_open_password().into());
}

// ---- FIX_gui_reopen_unengraved: the question on open ------------------------------------

/// Whether the one visible focus ring surrounds the element with this id.
fn ring_on_id(app: &AppWindow, id: &str) -> bool {
    let rings = common::focus_rings(app);
    let e = &handles(app, id)[0];
    let (p, s) = (e.absolute_position(), e.size());
    rings.len() == 1
        && rings[0].0 >= p.x - 8.0
        && rings[0].1 >= p.y - 8.0
        && rings[0].0 + rings[0].2 <= p.x + s.width + 8.0
        && rings[0].1 + rings[0].3 <= p.y + s.height + 8.0
}

#[test]
fn sl5_gui_reopen_question() {
    // A Mint, T24's Save, the window closed: then the file is opened in a new window.
    let dir = root("p5_reopen_question");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let path = dir.join("home").join("work.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    request_close(&app);
    assert!(!app.window().is_visible(), "the window closes");
    drop(app);
    let items = items_in(&dir, &path);
    let name = text_of(&items[0], KIND_NAME);
    let _ = &name;
    let t30 = texts::fill(texts::FH_02, &[("file name", "work.dat")]);

    let fresh = || {
        let app = start_window(&dir, &knobs);
        open_saved_work(&app, &path);
        app
    };
    // T30 shows over the start screen, with the three buttons in order, the focus on Continue.
    let app = fresh();
    assert!(
        has_label(&app, &t30),
        "no question T30; route {:?}",
        route(&app)
    );
    assert_eq!(route(&app), Route::Start, "the route stays Start");
    let ids = [
        "SlReopenQuestion::reopen-continue",
        "SlReopenQuestion::reopen-restore",
        "OverviewBody::reopen-back",
    ];
    let labels: Vec<_> = ids
        .iter()
        .map(|id| {
            handles(&app, id)[0]
                .accessible_label()
                .map(|l| l.to_string())
        })
        .collect();
    assert_eq!(
        labels,
        [
            Some("Continue at Open".to_owned()),
            Some("Open wallet".to_owned()),
            Some("Close".to_owned())
        ]
    );
    assert!(ring_on_id(&app, ids[1]), "the focus is on Open wallet");
    common::tab(app.window());
    assert!(ring_on_id(&app, ids[0]), "Tab reaches Continue");
    // Save as… sits between Open in Restore and Close on the overview.
    common::tab(app.window());
    common::tab(app.window());
    assert!(ring_on_id(&app, ids[2]), "Tab reaches Close");
    // Closing the window while the question shows asks no close question.
    request_close(&app);
    assert!(
        !app.window().is_visible(),
        "the window closes with no question"
    );
    assert!(!lock_held(&dir, &path), "the lock is released");
    drop(app);

    // Continue: Create on the Open step (step 6; the rail ends there).
    let app = fresh();
    press_id(&app, ids[0]);
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 6);
    drop(b);
    request_close(&app);
    assert!(
        !app.window().is_visible(),
        "the card counts as saved: no close question"
    );
    drop(app);

    // Open in Restore: Restore on step 3.
    let app = fresh();
    press_id(&app, ids[1]);
    settle(&app);
    assert_eq!(route(&app), Route::Restore);
    assert_eq!(app.global::<RestoreBridge>().get_step(), 3);
    // An older setup without saved plates can reconstruct the public data
    // from its original kit notes. Opening it never checks a physical copy.
    press(&app, "Get public records from this wallet");
    settle(&app);
    let restore = app.global::<RestoreBridge>();
    assert!(slint::Model::row_count(&restore.get_saved_kit_titles()) > 0);
    restore.invoke_view_saved_kit(0);
    assert!(app.global::<CreateBridge>().get_public_kit_open());
    assert!(!app.global::<mr_gui::ui::KitReadbackBridge>().get_active());
    {
        let has = |l: &str| {
            ElementHandle::find_by_accessible_label(&app, l)
                .next()
                .is_some()
        };
        let hint = "Scan the paper or steel copy, not this screen.";
        let read = app.global::<mr_gui::ui::KitReadbackBridge>();
        let first = slint::Model::iter(&read.get_kit_records())
            .next()
            .unwrap()
            .label;
        let (qr, image) = (
            format!("Show QR \u{b7} {first}"),
            format!("{first} QR code"),
        );
        press(&app, &qr);
        settle(&app);
        assert!(has(&image), "QR image shown before readback");
        assert!(!has(hint), "hint shown before the readback");
        press(&app, "Check physical copies");
        settle(&app);
        assert!(read.get_active());
        assert!(has(hint), "hint missing during the readback");
        assert!(
            !has(&image),
            "an open screen QR stays on screen during the readback"
        );
        assert!(
            !has(&qr) && !has(&format!("Hide QR \u{b7} {first}")),
            "a screen QR can be scanned"
        );
        // The scanner takes the keystrokes itself and counts only what matches a record.
        assert!(
            read.get_summary().starts_with("0 of "),
            "{}",
            read.get_summary()
        );
        let row = slint::Model::iter(&read.get_kit_records())
            .find(|r| r.value.starts_with("mk1"))
            .unwrap();
        let send = |text: slint::SharedString| {
            app.window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
            app.window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
        };
        let scan = |text: &str| {
            for c in text.chars() {
                send(c.to_string().into());
            }
            send(slint::platform::Key::Return.into());
        };
        scan("different-public-code");
        assert!(
            !read.get_ok() && read.get_notice().contains("No match"),
            "{}",
            read.get_notice()
        );
        scan(&format!("{}\u{e9}", row.value));
        assert!(!read.get_ok(), "a trailing non-ASCII character was ignored");
        scan(row.value.as_str());
        assert!(
            read.get_notice().contains(row.label.as_str()),
            "{}",
            read.get_notice()
        );
        assert!(
            read.get_summary().starts_with("1 of "),
            "{}",
            read.get_summary()
        );
        scan(row.value.as_str());
        assert!(
            read.get_notice().starts_with("Already scanned"),
            "{}",
            read.get_notice()
        );
        send(slint::platform::Key::Return.into());
        assert!(
            read.get_summary().starts_with("1 of "),
            "a bare Return counted: {}",
            read.get_summary()
        );
        // A count does not outlive the viewer it was made in.
        press(&app, "Close public kit");
        restore.invoke_view_saved_kit(0);
        settle(&app);
        assert!(
            !read.get_active(),
            "the reopened viewer is still reading back"
        );
        assert!(
            read.get_summary().starts_with("0 of "),
            "a stale count: {}",
            read.get_summary()
        );
    }
    press(&app, "Close public kit");
    request_close(&app);
    assert!(!app.window().is_visible());
    drop(app);

    // Go back: the start screen, the lock released.
    let app = fresh();
    press_id(&app, ids[2]);
    settle(&app);
    assert_eq!(route(&app), Route::Start);
    assert!(!lock_held(&dir, &path), "the lock is released");
}

// ---- close-and-open and the Word gaps G1, G2, G3, G8 (architect-close-and-open, -word-gap-audit) ----

const T33_TEXT: &str = "Close your work and open another file? Your work in Create is not saved.";
const T34_TEXT: &str = "Close your work and open another file? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both.";
const OQ_SAVE: &str = "SlOpenQuestionUnsaved::oq-save";
const OQ_CLOSE: &str = "SlOpenQuestionUnsaved::oq-close";
const OQ_BACK: &str = "SlOpenQuestionUnsaved::oq-back";
const OQS_CLOSE: &str = "SlOpenQuestionSaved::oq-close";
const OQS_BACK: &str = "SlOpenQuestionSaved::oq-back";
const CQ_SAVE: &str = "CloseQuestion::close-save";
const CQ_NOW: &str = "CloseQuestion::close-now";
const CQ_BACK: &str = "CloseQuestion::close-back";

fn label_of(app: &AppWindow, id: &str) -> Option<String> {
    handles(app, id)
        .first()
        .and_then(|e| e.accessible_label().map(|l| l.to_string()))
}

/// The labels of `ids` in order; the test fails when one is missing.
fn labels_of(app: &AppWindow, ids: &[&str]) -> Vec<String> {
    ids.iter()
        .map(|id| label_of(app, id).unwrap_or_else(|| panic!("no element {id}")))
        .collect()
}

/// The label of the interactive element the one visible focus ring surrounds.
fn focus_label(app: &AppWindow) -> Option<String> {
    // The dump first: it brings the layout up to date (a modal just shown takes the focus then).
    let nodes = common::dump(app);
    let rings = common::focus_rings(app);
    let &(x, y, w, h) = rings.first()?;
    nodes
        .into_iter()
        .filter(|n| common::INTERACTIVE.contains(&n.role))
        .filter(|n| {
            n.x >= x - 1.0 && n.y >= y - 1.0 && n.x + n.w <= x + w + 1.0 && n.y + n.h <= y + h + 1.0
        })
        // The control the ring hugs: another control under a modal may fit inside it too.
        .min_by(|a, b| {
            let gap = |n: &common::Node| {
                (n.x - x).abs() + (n.y - y).abs() + (n.w - w).abs() + (n.h - h).abs()
            };
            gap(a).total_cmp(&gap(b))
        })
        .map(|n| n.label)
}

/// G2: Tab and Shift+Tab, round and round, never leave the modal's controls.
fn assert_trapped(app: &AppWindow, allowed: &[&str]) {
    for key in [slint::platform::Key::Tab, slint::platform::Key::Backtab] {
        for i in 0..allowed.len() + 3 {
            common::press(app.window(), key);
            let at = focus_label(app);
            assert!(
                at.as_deref().is_some_and(|l| allowed.contains(&l)),
                "{key:?} press {i} left the modal: focus on {at:?}, allowed {allowed:?}"
            );
        }
    }
}

/// A window whose Create has input (steps 1 and 2), on the start screen.
fn create_work_on_start() -> (AppWindow, PathBuf, Arc<Knobs>) {
    let dir = root("co_work");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    press(&app, "Back to start");
    (app, dir, knobs)
}

#[test]
fn sl1_close_and_open() {
    let dir = root("co_sl1");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    // Control: nothing open and no input: the dialog, no question.
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(has_field(&app, "Open from"), "no Open dialog");
    assert_eq!(app.global::<SaveLoadBridge>().get_open_question(), "");
    press(&app, "Go back");
    // Create has input, no file: T33 with Save, Close without saving, Go back; Save is the default.
    press(&app, "Create a Refugium");
    fill_steps_1_and_2(&app);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(has_label(&app, T33_TEXT), "no T33");
    assert!(!has_label(&app, texts::T33_RESTORE) && !has_field(&app, "Open from"));
    assert_eq!(
        labels_of(&app, &[OQ_SAVE, OQ_CLOSE, OQ_BACK]),
        ["Save", "Close without saving", "Go back"]
    );
    assert!(ring_on_id(&app, OQ_SAVE), "Save is not the default (G3)");
    assert_trapped(&app, &["Save", "Close without saving", "Go back"]);
    // Go back: nothing changes, the work is still there.
    press_id(&app, OQ_BACK);
    assert!(!has_label(&app, T33_TEXT) && !has_field(&app, "Open from"));
    // FIX D12: the work is reached by "Return to your work" ("Create a Refugium" asks T43).
    press(&app, "Return to your work");
    assert_eq!(app.global::<CreateBridge>().get_step(), 2, "the work went");
    // Close without saving: the work ends and the Open dialog shows.
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQ_CLOSE);
    assert!(has_field(&app, "Open from"), "no Open dialog");
    assert!(!has_label(&app, T33_TEXT));
    press(&app, "Go back");
    press(&app, "Create a Refugium");
    assert_eq!(
        app.global::<CreateBridge>().get_step(),
        1,
        "the work stayed"
    );
    // A saved file with an open item: T32, Close and open (default) and Go back.
    let path = dir.join("home").join("work.dat");
    fill_steps_1_and_2(&app);
    first_save(&app, &path);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(
        has_label(&app, &texts::fill(texts::T32, &[("file name", "work.dat")])),
        "no T32"
    );
    assert_eq!(
        labels_of(&app, &[OQS_CLOSE, OQS_BACK]),
        ["Close and open", "Go back"]
    );
    assert!(handles(&app, OQ_SAVE).is_empty(), "Save in the saved form");
    assert!(
        ring_on_id(&app, OQS_CLOSE),
        "Close and open is not the default"
    );
    press_id(&app, OQS_CLOSE);
    assert!(has_field(&app, "Open from"), "no Open dialog");
    assert!(!lock_held(&dir, &path), "the file stayed locked");
}

/// The Open walk's own buttons: every answer is in the wallet's file at the next autosave, with
/// no word of a new Refugium, and the save line stays the saved one.
#[test]
fn walk_answers_reach_the_file() {
    use refugium_view::saveload::format::{KIND_CARD_TEXT, KIND_WALK_INPUT, KIND_WALK_RECORD};
    use slint::Model;
    let dir = root("walk_answers");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    let create = common::kept_create();
    // The finish run would take the scripted replies; this row is about the walk's answers.
    create.hold_finish(&app, true);
    minted(&app);
    let (input, record) = common::walk_bytes(&refugium_view::create::walk::Walk::new(
        common::walk_test_input(),
    ));
    create.with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);

    let in_file = || -> Vec<Vec<u8>> {
        let svc = services(&dir, &Arc::new(Knobs::default()), false);
        let file = OpenFile::open(&svc, &path, Password::new(PW)).expect("the file opens");
        assert_eq!(file.body().items.len(), 1, "one Refugium in the file");
        [KIND_CARD_TEXT, KIND_WALK_INPUT, KIND_WALK_RECORD]
            .iter()
            .map(|k| {
                let r = file.body().items[0].records.iter().find(|r| r.kind == *k);
                r.expect("the record is in the file").data.clone()
            })
            .collect()
    };
    let held = || -> Vec<Vec<u8>> {
        create.with_model(&app, |m| {
            let (_, records) = refugium_view::saveload::items::setup_records(m).unwrap();
            [KIND_CARD_TEXT, KIND_WALK_INPUT, KIND_WALK_RECORD]
                .iter()
                .map(|k| {
                    let r = records.iter().find(|r| r.kind == *k);
                    r.expect("the model has the record").data.clone()
                })
                .collect()
        })
    };
    let b = app.global::<CreateBridge>();
    let press_walk = |label: &str| {
        let row = Model::iter(&b.get_walk_buttons()).position(|l| l == label);
        if let Some(i) = row {
            b.invoke_walk_press(-1, i32::try_from(i).unwrap());
        } else {
            let first = Model::iter(&b.get_walk_rows()).next().expect("a row");
            let i = Model::iter(&first.buttons).position(|l| l == label);
            let i = i.unwrap_or_else(|| panic!("no {label} in the walk"));
            b.invoke_walk_press(0, i32::try_from(i).unwrap());
        }
    };
    let mut last = in_file();
    let mut changed = 0;
    for label in ["Load and register", "Skip", "Skip", "Skip"] {
        press_walk(label);
        mock_elapsed_time(Duration::from_millis(2000));
        settle(&app);
        let line = app.global::<SaveLoadBridge>().get_save_line();
        assert_eq!(line.as_str(), t2("work.dat"), "after {label}");
        let now = in_file();
        assert_eq!(now, held(), "{label}: the walk in the file");
        changed += usize::from(now != last);
        last = now;
    }
    assert!(changed > 0, "no button of the walk changed its record");
}

/// A Mint runs while another file is opened: the question says that this stops it; Go back lets
/// it run; "Close and open" frees the node at once, and the card the stopped Mint gives later is
/// nowhere, not in the window and not in either file.
#[test]
fn left_wallet_mint_question_and_stop() {
    let dir = root("mint_question");
    let knobs = Arc::new(Knobs::default());
    let sc = ScriptedCore::new().synced(now());
    let release = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc, services(&dir, &knobs, true));
    let second = dir.join("home").join("other.dat");
    fill_steps_1_and_2(&app);
    rename(&app, "Dan");
    first_save(&app, &second);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQS_CLOSE);
    press(&app, "Go back");
    press(&app, "Create a Refugium");

    fill_steps_1_and_2(&app);
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    assert!(app.global::<NodeBridge>().get_job_running());
    press(&app, "Back to start");
    press(&app, "Open saved work");
    // A save that is due is written first, then it asks.
    let asked = |a: &AppWindow| !a.global::<SaveLoadBridge>().get_open_question().is_empty();
    pump_until(&app, "the question", asked);
    let question = app.global::<SaveLoadBridge>().get_open_question();
    let says = "A Mint is running for work.dat. Opening another wallet stops it. ";
    assert!(question.starts_with(says), "{question}");
    assert!(has_label(&app, &question), "the question is not shown");
    let saved = app.global::<SaveLoadBridge>().get_open_question_saved();
    press_id(&app, if saved { OQS_BACK } else { OQ_BACK });
    assert!(app.global::<NodeBridge>().get_job_running(), "Go back");

    press(&app, "Open saved work");
    pump_until(&app, "the question", asked);
    press_id(&app, if saved { OQS_CLOSE } else { OQ_CLOSE });
    assert!(
        !app.global::<NodeBridge>().get_job_running(),
        "the node is still held by the stopped Mint"
    );
    field(&app, "Open from").set_accessible_value(second.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    let before = file_draft(&dir, &second);
    release.send(()).unwrap();
    // The stopped Mint's own thread ends within this; its end is taken from the queue.
    let until = Instant::now() + Duration::from_secs(5);
    pump_until(&app, "the stopped Mint's end", |_| Instant::now() > until);
    assert_eq!(sc.calls().last(), Some(&Method::GetBlockchainInfo));
    assert!(!b.get_minted(), "a card of the wallet that was left");
    assert_eq!(b.get_job_text(), "");
    assert_eq!(file_draft(&dir, &second), before);
    common::kept_create().with_model(&app, |m| {
        let a = m.people()[0];
        assert_eq!(m.person_name(a), "Dan");
    });
}

/// A window with saved work in `work.dat` and a Mint of it that waits for its node.
fn window_with_a_running_mint(
    name: &str,
) -> (
    AppWindow,
    PathBuf,
    PathBuf,
    ScriptedCore,
    std::sync::mpsc::Sender<()>,
) {
    let dir = root(name);
    let knobs = Arc::new(Knobs::default());
    let sc = ScriptedCore::new().synced(now());
    let release = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc, services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert!(app.global::<CreateBridge>().invoke_open_step(5));
    press(&app, "Mint");
    assert!(app.global::<NodeBridge>().get_job_running());
    (app, dir, path, sc, release)
}

/// The header Close of work a Mint runs for says that it stops the Mint; "Go back" ends nothing,
/// "Close" writes the work and frees the node.
#[test]
fn deep_read_header_close_names_the_running_mint() {
    let (app, dir, path, _sc, _release) = window_with_a_running_mint("mint_header_close");
    let b = app.global::<CreateBridge>();
    app.global::<SaveLoadBridge>().invoke_header_close();
    pump_until(&app, "the question", |a| {
        a.global::<CreateBridge>().get_close_asking()
    });
    let asks = "A Mint is running for work.dat. Closing it stops it. Close work.dat? Your work is saved in it first.";
    assert_eq!(b.get_close_question(), asks);
    assert!(has_label(&app, asks), "the question is not shown");
    assert!(handles(&app, CQ_NOW).is_empty(), "nothing is lost");
    assert!(app.global::<NodeBridge>().get_job_running());
    press_id(&app, "CloseQuestion::close-back");
    assert!(!b.get_close_asking());
    assert!(app.global::<NodeBridge>().get_job_running(), "Go back");
    assert!(lock_held(&dir, &path));

    app.global::<SaveLoadBridge>().invoke_header_close();
    pump_until(&app, "the question", |a| {
        a.global::<CreateBridge>().get_close_asking()
    });
    press_id(&app, "CloseQuestion::close-save");
    pump_until(&app, "the close", |a| {
        !a.global::<NodeBridge>().get_job_running()
    });
    settle(&app);
    assert!(!b.get_close_asking(), "asked once");
    assert!(!lock_held(&dir, &path), "the file is closed");
    file_draft(&dir, &path);
}

/// "Create a Refugium" beside a running Mint says that a new one stops it.
#[test]
fn deep_read_new_question_names_the_running_mint() {
    let (app, _dir, _path, _sc, _release) = window_with_a_running_mint("mint_new_question");
    press(&app, "Back to start");
    press(&app, "Create a Refugium");
    let q = |a: &AppWindow| a.global::<SaveLoadBridge>().get_open_question();
    pump_until(&app, "the question", |a| !q(a).is_empty());
    let says = "A Mint is running for work.dat. Starting a new one stops it. ";
    assert!(q(&app).starts_with(says), "{}", q(&app));
    let saved = app.global::<SaveLoadBridge>().get_open_question_saved();
    press_id(&app, if saved { OQS_BACK } else { OQ_BACK });
    assert!(app.global::<NodeBridge>().get_job_running(), "Go back");
}

/// Save as while a Mint runs: the work is the same wallet under another name, so the card lands in
/// it and in the new file, and the first file keeps what it held.
#[test]
fn deep_read_save_as_during_a_mint_keeps_its_card() {
    let (app, dir, path, _sc, release) = window_with_a_running_mint("mint_save_as");
    let second = dir.join("home").join("second.dat");
    let before = file_draft(&dir, &path);
    press_id(&app, "StartFlowHeader::header-save-as");
    field(&app, "Save to").set_accessible_value(second.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    pump_until(&app, "the second file", |a| {
        second.exists() && !a.global::<SaveLoadBridge>().get_save_open()
    });
    release.send(()).unwrap();
    pump_until(&app, "the card", |a| {
        a.global::<CreateBridge>().get_minted()
    });
    mock_elapsed_time(Duration::from_millis(2500));
    settle(&app);
    pump_until(&app, "the card in the second file", |_| {
        file_draft(&dir, &second) != before
    });
    assert_eq!(file_draft(&dir, &path), before, "the first file");
    assert!(lock_held(&dir, &second) && !lock_held(&dir, &path));
}

/// Work that no file holds: the Mint ends under the question, which spoke of the draft alone. The
/// first press tells of the card and ends nothing; the second is the person's word.
#[test]
fn deep_read_a_card_minted_under_a_question_is_told_before_close_without_saving() {
    let dir = root("mint_under_question_no_file");
    let knobs = Arc::new(Knobs::default());
    let sc = ScriptedCore::new().synced(now());
    let release = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc, services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    assert!(app.global::<CreateBridge>().invoke_open_step(5));
    press(&app, "Mint");
    press(&app, "Back to start");
    press(&app, "Open saved work");
    let q = |a: &AppWindow| a.global::<SaveLoadBridge>().get_open_question();
    pump_until(&app, "the question", |a| !q(a).is_empty());
    assert!(!q(&app).contains("the Refugium you minted"), "{}", q(&app));
    release.send(()).unwrap();
    pump_until(&app, "the card", |a| {
        a.global::<CreateBridge>().get_minted()
    });
    settle(&app);
    press_id(&app, OQ_CLOSE);
    assert!(
        app.global::<CreateBridge>().get_minted(),
        "the card is lost"
    );
    assert!(
        q(&app).contains("the Refugium you minted is not saved anywhere"),
        "{}",
        q(&app)
    );
    press_id(&app, OQ_CLOSE);
    assert!(!app.global::<CreateBridge>().get_minted());
}

/// The Mint ends while a question stands: a button that spoke of no loss does not lose its card.
#[test]
fn deep_read_a_mint_that_ends_under_a_question_is_told_before_it_is_lost() {
    let (app, dir, path, _sc, release) = window_with_a_running_mint("mint_ends_under_question");
    let b = app.global::<CreateBridge>();
    press(&app, "Back to start");
    press(&app, "Open saved work");
    let q = |a: &AppWindow| a.global::<SaveLoadBridge>().get_open_question();
    pump_until(&app, "the question", |a| !q(a).is_empty());
    assert!(app.global::<SaveLoadBridge>().get_open_question_saved());
    let on_disk = file_draft(&dir, &path);
    release.send(()).unwrap();
    pump_until(&app, "the card", |a| {
        a.global::<CreateBridge>().get_minted()
    });
    assert!(!q(&app).contains("A Mint is running"), "{}", q(&app));
    // While the file still takes the card the press ends nothing; then either the question tells
    // of the card, or the card is in the file and the press closes it.
    for _ in 0..200 {
        if !b.get_minted() || q(&app).contains("not saved") {
            break;
        }
        press_id(&app, OQS_CLOSE);
        settle(&app);
    }
    if b.get_minted() {
        assert!(q(&app).contains("not saved"), "{}", q(&app));
        assert!(lock_held(&dir, &path));
    } else {
        assert_ne!(file_draft(&dir, &path), on_disk, "the card is in no file");
    }
}

#[test]
fn sl3_close_and_open_open_item() {
    let dir = root("co_sl3");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    handles(&app, "SlItemList::item-open")[0].invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(
        has_label(&app, &texts::fill(texts::T32, &[("file name", "two.dat")])),
        "no T32"
    );
    assert!(!has_field(&app, "Open from") && !app.global::<SaveLoadBridge>().get_list_open());
    // Go back ends nothing: Return to your work shows that draft with Close beside Save.
    press_id(&app, OQS_BACK);
    assert!(lock_held(&dir, &path));
    press(&app, "Return to your work");
    assert_eq!(app.global::<CreateBridge>().get_step(), 2, "not that draft");
    // FIX D3: Close closes the file, so Open saved work shows the Open dialog, no list.
    // The open item lands on its overview: its footer Close ends it.
    press(&app, "Close");
    assert!(!lock_held(&dir, &path));
    press(&app, "Open saved work");
    assert!(has_field(&app, "Open from"), "no Open dialog");
    assert!(!app.global::<SaveLoadBridge>().get_list_open());
    assert_eq!(app.global::<SaveLoadBridge>().get_open_question(), "");
}

#[test]
fn co_save_then_open() {
    let (app, dir, _knobs) = create_work_on_start();
    let path = dir.join("home").join("work.dat");
    press(&app, "Open saved work");
    press_id(&app, OQ_SAVE);
    // The Save dialog; the question is out of the way.
    assert!(has_field(&app, "Save to"), "no Save dialog");
    assert!(
        handles(&app, OQ_SAVE).is_empty(),
        "the question shows over the dialog"
    );
    // Go back in the dialog: the question shows again, Save the default.
    press(&app, "Go back");
    assert!(has_label(&app, T33_TEXT), "the question did not come back");
    assert!(ring_on_id(&app, OQ_SAVE), "Save is not the default again");
    // Save through the dialog: the file is written, the Open dialog shows.
    press_id(&app, OQ_SAVE);
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert_eq!(items_in(&dir, &path).len(), 1, "the work was not saved");
    assert!(
        has_field(&app, "Open from"),
        "no Open dialog after the save"
    );
    assert!(!has_label(&app, T33_TEXT));
    assert!(!lock_held(&dir, &path), "the file stayed open");
}

#[test]
fn co_save_fails() {
    let (app, dir, path, knobs) = saved_window("co_fails", true);
    knobs.fail_write.store(true, Ordering::SeqCst);
    rename(&app, "Ann1");
    press(&app, "Back to start");
    press(&app, "Open saved work");
    settle(&app);
    // The due save failed: nothing closed, the question keeps T33 and shows the failure.
    let b = app.global::<SaveLoadBridge>();
    assert!(has_label(&app, T33_TEXT), "no T33 after a failed save");
    assert!(
        b.get_open_question_message()
            .starts_with("Refugium Wallet could not write "),
        "no failure text"
    );
    assert!(
        lock_held(&dir, &path),
        "the file closed after a failed save"
    );
    assert!(!has_field(&app, "Open from"));
    // Save again, with the folder writable: written, then the Open dialog.
    knobs.fail_write.store(false, Ordering::SeqCst);
    press_id(&app, OQ_SAVE);
    settle(&app);
    assert!(
        has_field(&app, "Open from"),
        "no Open dialog after the retry"
    );
    assert!(!lock_held(&dir, &path));
    let before = items_in(&dir, &path);
    assert_eq!(before.len(), 1);
}

#[test]
fn co_minted_card_asks_t34() {
    // Create input and a Minted card, no file: T34 (and Save is still the default).
    let dir = root("co_t34");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    press(&app, "Not now");
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert!(has_label(&app, T34_TEXT), "no T34");
    assert!(ring_on_id(&app, OQ_SAVE), "Save is not the default");
    press_id(&app, OQ_BACK);
    assert!(!has_field(&app, "Open from"));
}

#[test]
fn co_cancel_open_dialog() {
    let (app, dir, path, _knobs) = saved_window("co_cancel", true);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQS_CLOSE);
    assert!(has_field(&app, "Open from"));
    press(&app, "Go back");
    // The old work is closed: the start screen, no file open, nothing asked.
    assert_eq!(route(&app), Route::Start);
    assert!(!app.global::<SaveLoadBridge>().get_file_open());
    assert!(!lock_held(&dir, &path));
    assert_eq!(app.global::<SaveLoadBridge>().get_open_question(), "");
    request_close(&app);
    assert!(!app.window().is_visible(), "a close question over nothing");
}

#[test]
fn g1_close_question_save() {
    // T15: buttons Save (default), Close without saving, Go back.
    let dir = root("g1_t15");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    request_close(&app);
    assert!(has_label(&app, texts::T15));
    assert_eq!(
        labels_of(&app, &[CQ_SAVE, CQ_NOW, CQ_BACK]),
        ["Save", "Close without saving", "Go back"]
    );
    assert!(ring_on_id(&app, CQ_SAVE), "Save is not the default (G3)");
    assert_trapped(&app, &["Save", "Close without saving", "Go back"]);
    // Save, then Go back in the dialog: the question again.
    press_id(&app, CQ_SAVE);
    assert!(has_field(&app, "Save to"), "no Save dialog");
    press(&app, "Go back");
    assert!(has_label(&app, texts::T15) && app.window().is_visible());
    // Save through the dialog: written, the window closes.
    let path = dir.join("home").join("work.dat");
    press_id(&app, CQ_SAVE);
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert_eq!(items_in(&dir, &path).len(), 1);
    assert!(
        !app.window().is_visible(),
        "the window did not close after Save"
    );
    // T16 with a card: same buttons; Close without saving closes the window.
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    request_close(&app);
    assert!(has_label(&app, texts::T16));
    assert_eq!(
        labels_of(&app, &[CQ_SAVE, CQ_NOW, CQ_BACK]),
        ["Save", "Close without saving", "Go back"]
    );
    press_id(&app, CQ_NOW);
    assert!(!app.window().is_visible());
}

#[test]
fn g1_close_question_save_fails() {
    let (app, dir, path, knobs) = saved_window("g1_fails", true);
    knobs.fail_write.store(true, Ordering::SeqCst);
    rename(&app, "Ann1");
    request_close(&app);
    settle(&app);
    assert!(
        app.window().is_visible(),
        "the window closed over a failed save"
    );
    assert!(has_label(&app, texts::T15), "no T15");
    assert!(
        app.global::<CreateBridge>()
            .get_close_message()
            .starts_with("Refugium Wallet could not write ")
    );
    press_id(&app, CQ_SAVE);
    settle(&app);
    assert!(
        app.window().is_visible(),
        "the window closed after a failed Save"
    );
    assert!(has_label(&app, texts::T15));
    assert!(lock_held(&dir, &path));
    knobs.fail_write.store(false, Ordering::SeqCst);
    press_id(&app, CQ_SAVE);
    settle(&app);
    assert!(!app.window().is_visible(), "no close after the Save worked");
}

#[test]
fn g8_close_failure_asks_the_close_question() {
    let (app, dir, path, knobs) = saved_window("g8", true);
    knobs.fail_write.store(true, Ordering::SeqCst);
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    // The question asks, its message line holds the failure; no inline button beside the save line.
    assert!(
        has_label(&app, texts::T36),
        "no close question after a failed Close"
    );
    assert!(
        app.global::<CreateBridge>()
            .get_close_message()
            .starts_with("Refugium Wallet could not write ")
    );
    assert!(
        handles(&app, "StartFlowHeader::close-without-saving").is_empty(),
        "the inline button"
    );
    assert!(app.window().is_visible());
    // Go back ends nothing: Create stays with the failure in the save line.
    press_id(&app, CQ_BACK);
    assert!(!has_label(&app, texts::T36));
    assert_eq!(route(&app), Route::CreateSetup);
    assert!(
        app.global::<SaveLoadBridge>()
            .get_save_line()
            .starts_with("Refugium Wallet could not write ")
    );
    assert!(handles(&app, "StartFlowHeader::close-without-saving").is_empty());
    // Save again, with the folder writable: written, the item ends, the window stays.
    knobs.fail_write.store(false, Ordering::SeqCst);
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    assert_eq!(route(&app), Route::Start, "the Close did not end the item");
    assert!(app.window().is_visible());
    assert!(!lock_held(&dir, &path), "FIX D3: Close closes the file");
}

/// A header Close whose save failed: the question is up, Create stays.
fn failed_header_close(name: &str) -> (AppWindow, PathBuf, PathBuf, Arc<Knobs>) {
    let (app, dir, path, knobs) = saved_window(name, true);
    knobs.fail_write.store(true, Ordering::SeqCst);
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    assert!(has_label(&app, texts::T36), "no close question");
    (app, dir, path, knobs)
}

#[test]
fn g8_header_close_without_saving_ends_the_item() {
    // SL-6 (G8, coordinator ruling): the question after a failed header Close ends the item
    // as a successful header Close does; it never closes the window.
    let (app, dir, path, _knobs) = failed_header_close("g8c_cws");
    press_id(&app, CQ_NOW);
    settle(&app);
    assert!(app.window().is_visible(), "the window closed");
    assert!(!has_label(&app, texts::T36), "the question stayed");
    assert_eq!(route(&app), Route::Start, "the item did not end");
    assert!(!app.global::<SaveLoadBridge>().get_file_open());
    assert!(!lock_held(&dir, &path), "FIX D3: Close closes the file");
}

#[test]
fn g8_header_close_save_retries_and_ends_the_item() {
    let (app, dir, path, knobs) = failed_header_close("g8c_save");
    // Save fails again: the question stays, the item stays.
    press_id(&app, CQ_SAVE);
    settle(&app);
    assert!(has_label(&app, texts::T36), "the question went");
    assert_eq!(route(&app), Route::CreateSetup);
    assert!(app.window().is_visible());
    // Save with the folder writable: written, the item ends, the window stays.
    knobs.fail_write.store(false, Ordering::SeqCst);
    press_id(&app, CQ_SAVE);
    settle(&app);
    assert!(app.window().is_visible(), "the window closed");
    assert!(!has_label(&app, texts::T36));
    assert_eq!(route(&app), Route::Start, "the item did not end");
    assert!(!lock_held(&dir, &path), "FIX D3: Close closes the file");
}

#[test]
fn g8_header_close_without_saving_after_a_failed_retry() {
    let (app, dir, path, _knobs) = failed_header_close("g8c_retry");
    press_id(&app, CQ_SAVE);
    settle(&app);
    assert!(has_label(&app, texts::T36));
    press_id(&app, CQ_NOW);
    settle(&app);
    assert!(app.window().is_visible(), "the window closed");
    assert_eq!(route(&app), Route::Start, "the item did not end");
    assert!(!lock_held(&dir, &path), "FIX D3: Close closes the file");
}

#[test]
fn g8_window_close_still_closes_the_window() {
    // The window's own close (title-bar X) keeps closing the window, also after a failed header Close.
    let (app, dir, path, _knobs) = failed_header_close("g8c_x");
    request_close(&app);
    settle(&app);
    assert!(has_label(&app, texts::T15));
    press_id(&app, CQ_NOW);
    settle(&app);
    assert!(!app.window().is_visible(), "the window stayed");
    assert!(!lock_held(&dir, &path), "the file stayed open");
}

/// G2, the architect's probe as a real test: a real close request puts the question up; focus
/// starts on its default, Tab never reaches the screen under it, and Return changes no route.
#[test]
fn g2_probe_close_request_modal_keyboard() {
    let dir = root("g2_probe");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    press(&app, "Back to start");
    request_close(&app);
    assert!(has_label(&app, texts::T15));
    assert_eq!(focus_label(&app).as_deref(), Some("Save"), "initial focus");
    let route0 = route(&app);
    assert_trapped(&app, &["Save", "Close without saving", "Go back"]);
    // Esc is Go back.
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(!has_label(&app, texts::T15), "Esc did not go back");
    assert_eq!(
        route(&app),
        route0,
        "a key under the modal changed the screen"
    );
    assert!(app.window().is_visible());
}

#[test]
fn g2_modal_keyboard_save_open_dialogs() {
    let (app, dir, _knobs) = create_work_on_start();
    // Save dialog (no file open): default Save. (FIX D12: back to the work by "Return to your work".)
    press(&app, "Return to your work");
    press_id(&app, "StartFlowHeader::header-save");
    assert_eq!(focus_label(&app).as_deref(), Some("Save"));
    assert_trapped(
        &app,
        &[
            "Save to",
            "Password, hidden",
            "Password again, hidden",
            "Save",
            "Go back",
        ],
    );
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(
        !has_field(&app, "Save to"),
        "Esc did not cancel the Save dialog"
    );
    // Open dialog: default Open.
    let _ = dir;
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQ_CLOSE);
    assert!(has_field(&app, "Open from"));
    assert_eq!(focus_label(&app).as_deref(), Some("Open"));
    assert_trapped(&app, &["Open from", "Password, hidden", "Open", "Go back"]);
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(
        !has_field(&app, "Open from"),
        "Esc did not cancel the Open dialog"
    );
}

#[test]
fn g2_modal_keyboard_question_t33_and_t32() {
    let (app, _dir, _knobs) = create_work_on_start();
    press(&app, "Open saved work");
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(!has_label(&app, T33_TEXT), "Esc did not go back");
    assert_eq!(route(&app), Route::Start);
    let (app, _dir, _path, _knobs) = saved_window("g2_t32", true);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    assert_eq!(focus_label(&app).as_deref(), Some("Close and open"));
    assert_trapped(&app, &["Close and open", "Go back"]);
    common::press(app.window(), slint::platform::Key::Escape);
    assert_eq!(app.global::<SaveLoadBridge>().get_open_question(), "");
    assert!(app.global::<SaveLoadBridge>().get_file_open());
}

#[test]
fn g2_modal_keyboard_list_and_delete() {
    let dir = root("g2_list");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    press_id(&app, "SlOpenDialog::open-button");
    settle(&app);
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    assert!(focus_label(&app).is_some(), "no focus in the list");
    assert_trapped(&app, &["Open", "Delete", "Open another file", "Go back"]);
    // T22: Go back is the default; Esc is Go back.
    handles(&app, "SlItemList::item-delete")[0].invoke_accessible_default_action();
    settle(&app);
    assert_eq!(focus_label(&app).as_deref(), Some("Go back"));
    assert_trapped(&app, &["Delete", "Go back"]);
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(
        app.global::<SaveLoadBridge>()
            .get_delete_question()
            .is_empty(),
        "Esc did not go back"
    );
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(
        !app.global::<SaveLoadBridge>().get_list_open(),
        "Esc did not close the list"
    );
}

#[test]
fn g2_modal_keyboard_t24_and_export() {
    let dir = root("g2_t24");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    // T24: default Save; Esc is Not now.
    assert!(
        !app.global::<SaveLoadBridge>()
            .get_mint_question()
            .is_empty()
    );
    assert_eq!(focus_label(&app).as_deref(), Some("Save"));
    assert_trapped(&app, &["Save", "Not now"]);
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(
        app.global::<SaveLoadBridge>()
            .get_mint_question()
            .is_empty(),
        "Esc did not say Not now"
    );
    // The kit-notes export dialog: default Save; Esc is Go back.
    press(&app, "Save as text file…");
    assert_eq!(focus_label(&app).as_deref(), Some("Save"));
    assert_trapped(&app, &["Save to", "Save", "Go back"]);
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(!has_field(&app, "Save to"), "Esc did not go back");
}

#[test]
fn g2_modal_keyboard_t30() {
    let dir = root("g2_t30");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let path = dir.join("home").join("work.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    request_close(&app);
    drop(app);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(
        !app.global::<SaveLoadBridge>()
            .get_reopen_question()
            .is_empty()
    );
    assert_eq!(focus_label(&app).as_deref(), Some("Open wallet"));
    assert_trapped(
        &app,
        &[
            "Add a refuge (addendum)",
            "Check",
            "Continue at Open",
            "Open wallet",
            "Save as…",
            "Close",
            "Create a Refugium",
            // Disabled buttons keep their place in the Tab order (IceButton's own rule).
            "Edit The Refugium itself",
            "Edit Owner and heir",
            "Rename Owner and heir",
            "Delete Owner and heir",
        ],
    );
    common::press(app.window(), slint::platform::Key::Escape);
    assert_eq!(route(&app), Route::Start);
    assert!(
        app.global::<SaveLoadBridge>()
            .get_reopen_question()
            .is_empty(),
        "Esc did not go back"
    );
}

#[test]
fn fold_a_open_another_file_from_list() {
    // SL-9 (Brian walk item 19): the list's "Open another file" closes the file (lock released)
    // and shows the Open dialog; it asks nothing, as no item is open.
    let dir = root("fold_a_list");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    assert!(lock_held(&dir, &path));
    press(&app, "Open another file");
    let b = app.global::<SaveLoadBridge>();
    assert!(!b.get_list_open(), "the list stayed");
    assert!(!b.get_file_open(), "the file stayed open");
    assert!(!lock_held(&dir, &path), "the lock was not released");
    assert!(has_field(&app, "Open from"), "no Open dialog");
    assert_eq!(b.get_open_question(), "", "a question was asked");
    // Its Go back leaves the start screen with nothing open.
    press(&app, "Go back");
    assert!(!has_field(&app, "Open from"));
    assert!(!app.global::<SaveLoadBridge>().get_file_open());
}

#[test]
fn fold_d_list_default_and_tab_order() {
    // SL-9 (coordinator ruling): the list shows with the focus on the first row's "Open";
    // Tab goes Open, Delete (each row), "Open another file", "Go back", then wraps.
    let dir = root("fold_d_list");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    assert_eq!(focus_label(&app).as_deref(), Some("Open"));
    let first_y = common::dump(&app)
        .into_iter()
        .filter(|n| n.label == "Open")
        .map(|n| n.y)
        .fold(f32::MAX, f32::min);
    let ring_y = common::focus_rings(&app).first().expect("a focus ring").1;
    assert!(
        (ring_y - first_y).abs() < 20.0,
        "focus is not on the first row's Open"
    );
    let mut seen = Vec::new();
    for _ in 0..7 {
        common::press(app.window(), slint::platform::Key::Tab);
        seen.push(focus_label(&app).unwrap_or_default());
    }
    assert_eq!(
        seen,
        [
            "Delete",
            "Open",
            "Delete",
            "Open another file",
            "Go back",
            "Open",
            "Delete"
        ]
    );
    // Enter on the first row's Open opens the most recent item.
    press_id(&app, "SlItemList::list-go-back");
    open_saved_work(&app, &path);
    common::press(app.window(), slint::platform::Key::Return);
    assert!(!app.global::<SaveLoadBridge>().get_list_open());
}

fn corrupt(path: &Path) {
    let mut bytes = std::fs::read(path).unwrap();
    bytes[0] ^= 0xff;
    std::fs::write(path, &bytes).unwrap();
}

#[test]
fn s1_header_close_question_names_the_work() {
    // SL-9 (G8): after a failed header Close the question ends the item, never the window, so it
    // must not ask "Close Refugium Wallet?".
    let (app, _dir, _path, knobs) = saved_window("s1_hc_words", true);
    knobs.fail_write.store(true, Ordering::SeqCst);
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    let q = app
        .global::<CreateBridge>()
        .get_close_question()
        .to_string();
    assert_eq!(
        q, "Close this work? Your work in Create is not saved.",
        "header Close question"
    );
    // The window's own close still asks the window form.
    press_id(&app, CQ_BACK);
    request_close(&app);
    settle(&app);
    let q = app
        .global::<CreateBridge>()
        .get_close_question()
        .to_string();
    assert_eq!(q, texts::T15, "window close question");
}

#[test]
fn s1_t20_in_the_window_close_question() {
    // SL-4: a due save that fails at the window's close, T20 included, asks T15 with the
    // failure's text in the question's message line.
    let (app, _dir, path, _k) = saved_window("s1_t20_wc", true);
    rename(&app, "Ann1");
    corrupt(&path);
    request_close(&app);
    settle(&app);
    assert!(has_label(&app, texts::T15), "no T15");
    let t20 = texts::fill(texts::T20, &[("file name", "work.dat")]);
    assert_eq!(
        app.global::<CreateBridge>().get_close_message().as_str(),
        t20,
        "no T20 in the question"
    );
}

#[test]
fn s1_t20_in_the_open_question() {
    // SL-5: Open saved work writes the due save first; when it fails with T20 the question's
    // message line says so.
    let (app, _dir, path, _k) = saved_window("s1_t20_oq", true);
    rename(&app, "Ann1");
    corrupt(&path);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    settle(&app);
    assert!(has_label(&app, T33_TEXT), "no T33");
    let t20 = texts::fill(texts::T20, &[("file name", "work.dat")]);
    assert_eq!(
        app.global::<SaveLoadBridge>()
            .get_open_question_message()
            .as_str(),
        t20,
        "no T20 in the question"
    );
}

#[test]
fn s1_t20_header_close_asks_nothing() {
    // SL-9 (T20): the Close's save found the file changed; the file is no longer open, Close
    // ends nothing and asks nothing; the save line's T20 says what to do.
    let (app, dir, path, _k) = saved_window("s1_t20_hc", true);
    rename(&app, "Ann1");
    corrupt(&path);
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    assert!(
        !app.global::<CreateBridge>().get_close_asking(),
        "a question asked"
    );
    assert_eq!(route(&app), Route::CreateSetup, "the work went");
    let t20 = texts::fill(texts::T20, &[("file name", "work.dat")]);
    assert_eq!(app.global::<SaveLoadBridge>().get_save_line().as_str(), t20);
    assert!(!lock_held(&dir, &path), "the lock is held");
}

// ---- FIX file workflow (the file-workflow FIX in design/): one Refugium per file ---------------

/// Brian's walk H-9: a finished setup in a file, opened in Restore, Back to start, "Create a
/// Refugium": the New question, then Create is fresh, the file is closed and unchanged.
#[test]
fn sl3_h9_walk() {
    let (app, dir, path, _knobs) = saved_window("fw_h9", true);
    reach_mint(&app);
    press_mint(&app);
    let bytes = std::fs::read(&path).unwrap();
    press_id(&app, "StartFlowHeader::header-close");
    assert_eq!(route(&app), Route::Start);
    assert!(!lock_held(&dir, &path), "Close closed the file");
    open_saved_work(&app, &path);
    if !app
        .global::<SaveLoadBridge>()
        .get_reopen_question()
        .is_empty()
    {
        press(&app, "Open wallet");
    }
    assert_eq!(route(&app), Route::Restore);
    press(&app, "Back to start");
    press(&app, "Create a Refugium");
    assert!(
        has_label(&app, &texts::fill(texts::T42, &[("file name", "work.dat")])),
        "no T42"
    );
    assert_eq!(
        route(&app),
        Route::Start,
        "the question holds the start screen"
    );
    assert_eq!(
        labels_of(&app, &[OQS_CLOSE, OQS_BACK]),
        ["Close and start", "Go back"]
    );
    press_id(&app, OQS_CLOSE);
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(app.global::<CreateBridge>().get_step(), 1);
    let b = app.global::<SaveLoadBridge>();
    assert_eq!(b.get_window_title().as_str(), "Refugium Wallet");
    assert!(!b.get_file_open(), "the file closed");
    assert!(
        !has_label(&app, &t2("work.dat")),
        "autosave names the old file"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        bytes,
        "the file is unchanged"
    );
}

/// D12: with work held, the start screen's first button returns to it.
#[test]
fn sl3_return_to_your_work() {
    let dir = root("fw_return");
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    assert!(
        by_role(&app, AccessibleRole::Button, "Return to your work").is_none(),
        "no work held"
    );
    press(&app, "Create a Refugium");
    fill_steps_1_and_2(&app);
    press(&app, "Back to start");
    assert!(app.global::<SaveLoadBridge>().get_work_held());
    let buttons: Vec<String> = common::dump(&app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| n.label)
        .collect();
    assert_eq!(
        buttons.first().map(String::as_str),
        Some("Return to your work")
    );
    press(&app, "Return to your work");
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(
        app.global::<CreateBridge>().get_step(),
        2,
        "the work is there"
    );
}

/// D3: the header Close closes the file: the lock is free and Open shows its dialog.
#[test]
fn sl3_header_close_closes_file() {
    let (app, dir, path, _knobs) = saved_window("fw_close", true);
    assert!(lock_held(&dir, &path));
    press_id(&app, "StartFlowHeader::header-close");
    assert_eq!(route(&app), Route::Start);
    assert!(!lock_held(&dir, &path), "the lock is held");
    assert!(!app.global::<SaveLoadBridge>().get_file_open());
    press(&app, "Open saved work");
    assert!(has_field(&app, "Open from"), "no Open dialog");
}

/// D5: "Save as…" shows while a file is open, between Save and Close; its dialog has T38.
#[test]
fn sl3_save_as_button() {
    let dir = root("fw_saveas");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    fill_steps_1_and_2(&app);
    assert!(
        handles(&app, "StartFlowHeader::header-save-as").is_empty(),
        "Save as with no file open"
    );
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    let save_as = handles(&app, "StartFlowHeader::header-save-as");
    assert_eq!(save_as.len(), 1);
    assert_eq!(save_as[0].accessible_label().as_deref(), Some("Save as…"));
    let save = handles(&app, "StartFlowHeader::header-save");
    let close = handles(&app, "StartFlowHeader::header-close");
    assert!(
        save_as[0].absolute_position().x >= save[0].absolute_position().x + save[0].size().width
            && close[0].absolute_position().x
                >= save_as[0].absolute_position().x + save_as[0].size().width,
        "not between Save and Close"
    );
    press_id(&app, "StartFlowHeader::header-save-as");
    assert!(has_field(&app, "Save to"));
    assert!(
        has_label(&app, &texts::fill(texts::T38, &[("file name", "work.dat")])),
        "no T38"
    );
    // Save as a second file: the new file is open, the old one closed and unchanged.
    let old = std::fs::read(&path).unwrap();
    let new = dir.join("home").join("second.dat");
    field(&app, "Save to").set_accessible_value(new.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(!has_field(&app, "Save to"));
    assert!(new.exists());
    assert_eq!(std::fs::read(&path).unwrap(), old);
    assert!(!lock_held(&dir, &path), "the old file is still locked");
    assert!(has_label(&app, &t2("second.dat")));
    assert_eq!(
        app.global::<SaveLoadBridge>().get_window_title().as_str(),
        "second.dat - Refugium Wallet"
    );
}

/// While Save as makes its new file, a change nobody typed waits: it goes into the new file at the
/// next autosave, and the old file stays as it was.
#[test]
fn sl3_save_as_holds_the_autosave_back() {
    let (app, dir, path, knobs) = saved_window("fw_saveas_race", true);
    let old = std::fs::read(&path).unwrap();
    let new = dir.join("home").join("second.dat");
    press_id(&app, "StartFlowHeader::header-save-as");
    field(&app, "Save to").set_accessible_value(new.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    knobs.hold.store(true, Ordering::SeqCst);
    press_id(&app, "SlSaveDialog::save-button");
    assert!(app.global::<SaveLoadBridge>().get_save_busy());
    rename(&app, "Later");
    mock_elapsed_time(Duration::from_millis(2500));
    knobs.hold.store(false, Ordering::SeqCst);
    settle(&app);
    assert_eq!(std::fs::read(&path).unwrap(), old, "the old file");
    assert!(!lock_held(&dir, &path), "the old file is still locked");
    mock_elapsed_time(Duration::from_millis(2500));
    settle(&app);
    assert!(file_draft(&dir, &new).contains("Later"), "the new file");
    assert_eq!(std::fs::read(&path).unwrap(), old, "the old file");
    assert!(has_label(&app, &t2("second.dat")));
}

/// D11: the file line shows on a screen with no save line (the Node screen).
#[test]
fn sl3_file_line_off_create() {
    let (app, _dir, _path, _knobs) = saved_window("fw_fileline", true);
    press(&app, "Back to start");
    let line = texts::fill(texts::T48A, &[("file name", "work.dat")]);
    assert!(has_label(&app, &line), "no file line on the start screen");
    press(&app, "Connect to your node");
    assert_eq!(route(&app), Route::Node);
    assert!(has_label(&app, &line), "no file line on the Node screen");
}

/// D8: a file with several items opens read only: T41, then T46, then T40; nothing is written.
#[test]
fn sl3_several_read_only() {
    let dir = root("fw_several");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let before = std::fs::read(&path).unwrap();
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(app.global::<SaveLoadBridge>().get_list_open());
    assert_eq!(
        app.global::<SaveLoadBridge>().get_list_intro().as_str(),
        texts::fill(texts::T41, &[("file name", "two.dat")])
    );
    handles(&app, "SlItemList::item-open")[0].invoke_accessible_default_action();
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(
        app.global::<SaveLoadBridge>().get_save_line().as_str(),
        texts::fill(texts::T46, &[("file name", "two.dat")])
    );
    // The holder's Edit enters every step of a preset draft.
    press(&app, "Edit The Refugium itself");
    rename(&app, "Ann1");
    assert_eq!(
        app.global::<SaveLoadBridge>().get_save_line().as_str(),
        texts::fill(texts::T40, &[("file name", "two.dat")])
    );
    mock_elapsed_time(Duration::from_millis(2500));
    settle(&app);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the file was written"
    );
    assert_eq!(
        app.global::<SaveLoadBridge>().get_window_title().as_str(),
        "Not saved - Refugium Wallet"
    );
}

/// D4: the New question's keyboard: "Save" is the default for unsaved work; Esc is Go back.
#[test]
fn sl3_new_question_keyboard() {
    let (app, _dir, _knobs) = create_work_on_start();
    press(&app, "Create a Refugium");
    assert!(has_label(&app, texts::T43), "no T43");
    assert_eq!(route(&app), Route::Start);
    assert_eq!(
        labels_of(&app, &[OQ_SAVE, OQ_CLOSE, OQ_BACK]),
        ["Save", "Close without saving", "Go back"]
    );
    assert!(ring_on_id(&app, OQ_SAVE), "Save is not the default");
    common::press(app.window(), slint::platform::Key::Escape);
    assert!(!has_label(&app, texts::T43), "Esc did not go back");
    assert_eq!(route(&app), Route::Start);
    // The work is still there.
    press(&app, "Return to your work");
    assert_eq!(app.global::<CreateBridge>().get_step(), 2);
}

/// Review rw#149 I-2 (plant 1): in a several-item file the header "Save" opens the Save as dialog
/// (T38), and saving there puts the opened row in a file of its own; the several-item file is not
/// written.
#[test]
fn sl3_split_several_item_file_via_save() {
    let dir = root("fw_split");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let before = std::fs::read(&path).unwrap();
    let old_items = items_in(&dir, &path);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    handles(&app, "SlItemList::item-open")[0].invoke_accessible_default_action();
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    // The overview's footer "Save as…" (the header shows only Back to start there).
    press(&app, "Save as…");
    assert!(has_field(&app, "Save to"), "Save did not open Save as");
    assert!(
        has_label(&app, &texts::fill(texts::T38, &[("file name", "two.dat")])),
        "no T38"
    );
    let new = dir.join("home").join("split.dat");
    field(&app, "Save to").set_accessible_value(new.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(!has_field(&app, "Save to"));
    assert_eq!(std::fs::read(&path).unwrap(), before, "two.dat was written");
    assert!(new.exists(), "no new file");
    let items = items_in(&dir, &new);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, old_items[0].kind);
    assert_eq!(
        items[0].records, old_items[0].records,
        "the opened row's records"
    );
    assert_eq!(
        app.global::<SaveLoadBridge>().get_window_title().as_str(),
        "split.dat - Refugium Wallet"
    );
}

/// Review rw#149 I-2 (plant 2): Save as of a finished setup writes the setup (kind 3, kit notes
/// and Mint replay), not a first-save draft.
#[test]
fn sl3_save_as_of_a_finished_setup() {
    let (app, dir, path, _knobs) = saved_window("fw_saveas_setup", true);
    reach_mint(&app);
    press_mint(&app);
    let old = items_in(&dir, &path);
    assert_eq!(old.len(), 1);
    assert_finished_setup(&old[0]);
    // Reopen the finished setup and continue it: the setup is the open item, not a minted
    // Create, so only Save as's item path (not a first save of Create) can write it whole.
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    open_saved_work(&app, &path);
    press_id(&app, "SlReopenQuestion::reopen-continue");
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    press_id(&app, "StartFlowHeader::header-save-as");
    assert!(has_field(&app, "Save to"));
    let new = dir.join("home").join("second.dat");
    field(&app, "Save to").set_accessible_value(new.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    assert!(!has_field(&app, "Save to"));
    let items = items_in(&dir, &new);
    assert_eq!(items.len(), 1);
    assert_finished_setup(&items[0]);
    assert_eq!(items[0].kind, 3);
    assert_eq!(items[0].records, old[0].records, "the setup's records");
}

/// Review rw#149 I-2 (plant 3): a header Close with work the open file cannot take (a minted
/// file whose card was changed) asks T36 with T39 in its message line; the file stays open and
/// "Save" opens Save as.
#[test]
fn sl3_header_close_with_detached_work_asks() {
    let (app, dir, path, _knobs) = saved_window("fw_detached_close", true);
    reach_mint(&app);
    press_mint(&app);
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    assert!(has_label(&app, texts::T36), "no T36");
    let message = app.global::<CreateBridge>().get_close_message();
    assert!(
        message
            .as_str()
            .contains(&texts::fill(texts::T39, &[("file name", "work.dat")])),
        "no T39 in the message line: {message}"
    );
    assert!(app.window().is_visible());
    assert!(lock_held(&dir, &path), "the file closed");
    press_id(&app, CQ_SAVE);
    settle(&app);
    assert!(has_field(&app, "Save to"), "Save did not open Save as");
}

// ---- review rw#149 r2 I-1: every end of a Restore item stops its run ------------------------

/// A Restore item saved to `<dir>/home/work.dat`, its run held at the second batch of blocks.
fn reading_restore(name: &str) -> Reading {
    let dir = root(name);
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
    assert_eq!(items_in(&dir, &path)[0].kind, 2, "a Restore draft");
    assert!(rb.invoke_open_step(5));
    sc.chain(common::chain_with(Vec::new()));
    let go = common::held_run(&sc);
    common::check_unless_auto(&app);
    settle(&app);
    common::watch_screen(&app);
    let s2 = sc.clone();
    pump_until(&app, "the held batch", move |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 1
            && (s2.calls().iter())
                .filter(|m| **m == Method::GetDescriptorActivity)
                .count()
                == 2
    });
    // The autosave of the steps taken: only what was read is due afterwards, at a closing. (The
    // node job is held while the run reads, so `settle` would never return here.)
    mock_elapsed_time(Duration::from_millis(2000));
    pump_until(&app, "the autosave", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
    let items = items_in(&dir, &path);
    let step = items[0].records.iter().find(|r| r.kind == 8).unwrap();
    assert_eq!(step.data, [6u8], "the step shown is saved");
    Reading {
        app,
        dir,
        path,
        sc,
        go,
    }
}

/// A window whose Restore item's run reads the chain.
struct Reading {
    app: AppWindow,
    dir: PathBuf,
    path: PathBuf,
    sc: ScriptedCore,
    go: std::sync::mpsc::Sender<()>,
}

/// A closing first saves what the run has read.
fn saves_end(app: &AppWindow) {
    pump_until(app, "the saves", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
}

/// The item is closed: its run stops at the end of the batch it reads, gives the node back, and
/// asks for no block after it.
fn assert_run_stops(r: &Reading, when: &str) {
    let batches = |sc: &ScriptedCore| {
        let calls = sc.calls();
        let of = |m: &&Method| **m == Method::GetDescriptorActivity;
        calls.iter().filter(of).count()
    };
    let before = batches(&r.sc);
    r.go.send(()).unwrap();
    pump_until(&r.app, "the run's end", |a| {
        !a.global::<NodeBridge>().get_job_running()
    });
    assert_eq!(batches(&r.sc), before, "the run reads on {when}");
    assert_eq!(r.app.global::<NodeBridge>().get_job_line(), "", "{when}");
}

/// Review rw#149 r2 I-1 (item_ended): header Close with nothing to save ends the Restore item
/// and stops its run.
#[test]
fn sl3_header_close_stops_its_run() {
    let r = reading_restore("fw_wait_header_close");
    let (app, dir, path) = (&r.app, &r.dir, &r.path);
    press_id(app, "StartFlowHeader::header-close");
    saves_end(app);
    assert_eq!(route(app), Route::Start);
    assert!(!lock_held(dir, path), "the file closed");
    assert_run_stops(&r, "after the header Close");
}

/// Review rw#149 r2 I-1 (close_and_open): the Open question's "Close and open" ends the Restore
/// item and stops its run.
#[test]
fn sl3_close_and_open_stops_its_run() {
    let r = reading_restore("fw_wait_close_and_open");
    let (app, dir, path) = (&r.app, &r.dir, &r.path);
    press(app, "Back to start");
    press(app, "Open saved work");
    saves_end(app);
    press_id(app, OQS_CLOSE);
    saves_end(app);
    assert!(has_field(app, "Open from"), "no Open dialog");
    assert!(!lock_held(dir, path), "the file closed");
    assert_run_stops(&r, "after Close and open");
}

/// Review rw#149 r2 I-1 (jobs_ended): a header Close whose save runs ends the Restore item when
/// the save finishes, and stops its run.
#[test]
fn sl3_close_after_save_stops_its_run() {
    let r = reading_restore("fw_wait_close_save");
    let (app, dir, path) = (&r.app, &r.dir, &r.path);
    // A change the file does not hold: the step shown (the fields are disabled while the run reads).
    assert!(app.global::<RestoreBridge>().invoke_open_step(2));
    press_id(app, "StartFlowHeader::header-close");
    assert!(
        app.global::<SaveLoadBridge>().get_running(),
        "no save ran before the Close ended"
    );
    saves_end(app);
    assert_eq!(route(app), Route::Start);
    assert!(!lock_held(dir, path), "the file closed");
    assert_run_stops(&r, "after the Close's save");
}

// ---- H-2 (host walk 2026-11-20): a working pulse while Open or Continue runs -------------

/// A `CreateApi` that waits while `hold` is set (at most 30 s), then passes to the real one.
struct HoldApi(Arc<AtomicBool>);

impl create::CreateApi for HoldApi {
    fn create(
        &self,
        req: mr_codec::api::CreateRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<mr_codec::api::MintedCard>> {
        let gate = Instant::now();
        while self.0.load(Ordering::SeqCst) && gate.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(2));
        }
        create::RealApi.create(req, network, io)
    }
}

/// The rail's node mark (rw194 fold I-1, board D7 form) is a PulseDot drawn on every route that
/// shows the rail; Start has none. After Open or Continue the route is Create's, so it adds one.
const RAIL_NODE_DOT: usize = 1;

fn pulse_dots(app: &AppWindow) -> usize {
    ElementHandle::find_by_element_type_name(app, "PulseDot").count()
}

#[test]
fn h2_continue_shows_working_pulse() {
    let dir = root("h2_continue_pulse");
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let path = dir.join("home").join("work.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    request_close(&app);
    drop(app);

    let hold = Arc::new(AtomicBool::new(false));
    let app = app_with_api(
        &script(),
        Some(services(&dir, &knobs, true)),
        Some(Arc::new(HoldApi(hold.clone()))),
    );
    shell::start_up_connect(&app);
    settle(&app);
    open_saved_work(&app, &path);
    assert!(!handles(&app, "SlReopenQuestion::reopen-continue").is_empty());
    let idle_dots = pulse_dots(&app);
    assert!(
        !has_label(&app, refugium_view::mr_panel::WORKING),
        "the line shows idle"
    );
    hold.store(true, Ordering::SeqCst);
    press_id(&app, "SlReopenQuestion::reopen-continue");
    pump_until(&app, "Continue did not start", |a| {
        a.global::<SaveLoadBridge>().get_running()
    });
    assert_eq!(
        pulse_dots(&app),
        idle_dots + 1,
        "no pulse while Continue runs"
    );
    assert!(
        has_label(&app, refugium_view::mr_panel::WORKING),
        "no working line while Continue runs"
    );
    hold.store(false, Ordering::SeqCst);
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(
        pulse_dots(&app),
        idle_dots + RAIL_NODE_DOT,
        "the pulse stays after Continue"
    );
    assert!(
        !has_label(&app, refugium_view::mr_panel::WORKING),
        "the working line stays after Continue"
    );
}

#[test]
fn h2_open_shows_working_pulse() {
    let (first, dir, path, knobs) = saved_window("h2_open_pulse", true);
    request_close(&first);
    drop(first);
    let app = start_window(&dir, &knobs);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    let idle_dots = pulse_dots(&app);
    assert!(
        !has_label(&app, refugium_view::mr_panel::WORKING),
        "the line shows idle"
    );
    knobs.hold_read.store(true, Ordering::SeqCst);
    press_id(&app, "SlOpenDialog::open-button");
    pump_until(&app, "Open did not start", |a| {
        a.global::<SaveLoadBridge>().get_open_busy()
    });
    assert_eq!(pulse_dots(&app), idle_dots + 1, "no pulse while Open runs");
    assert!(
        has_label(&app, refugium_view::mr_panel::WORKING),
        "no working line while Open runs"
    );
    knobs.hold_read.store(false, Ordering::SeqCst);
    settle(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(
        pulse_dots(&app),
        idle_dots + RAIL_NODE_DOT,
        "the pulse stays after Open"
    );
    assert!(
        !has_label(&app, refugium_view::mr_panel::WORKING),
        "the working line stays after Open"
    );
}

/// A chooser that stays open until the test answers it.
#[derive(Default)]
struct HoldPicker {
    reply: std::cell::RefCell<Option<mr_gui::picker::PickReply>>,
}

impl mr_gui::picker::Picker for HoldPicker {
    fn pick_folder(&self, _start: Option<&Path>, reply: mr_gui::picker::PickReply) {
        *self.reply.borrow_mut() = Some(reply);
    }
    fn pick_file(&self, _start: Option<&Path>, reply: mr_gui::picker::PickReply) {
        *self.reply.borrow_mut() = Some(reply);
    }
}

/// H-4 (rw#160 review I2): a chooser opened on Create's screen, then Open saved work
/// replaces the session; the chooser's old answer changes nothing.
#[test]
fn h4_chooser_answer_after_open_saved_work_does_nothing() {
    let dir = root("h4_replaced");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let sc = script();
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
    common::keep_create(&installed.create);
    installed.create.set_services(services(&dir, &knobs, true));
    let held = Rc::new(HoldPicker::default());
    installed.create.set_picker(held.clone());
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    // The chooser opens on Create's screen, and the holder leaves for the start screen.
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    app.global::<CreateBridge>().invoke_choose_sitting_folder();
    let reply = held.reply.borrow_mut().take().expect("the chooser opened");
    app.global::<ShellBridge>().invoke_navigate(Route::Start);
    settle(&app);
    // Open saved work replaces the session.
    open_saved_work(&app, &path);
    handles(&app, "SlItemList::item-open")[0].invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    // The old answer arrives.
    reply(Some(dir.clone()));
    settle(&app);
    let chosen = installed
        .create
        .with_model(&app, |m| m.sitting_folder().map(Path::to_path_buf));
    assert_eq!(chosen, None, "an answer acted on the replaced session");
    std::mem::forget(installed);
}

#[test]
fn rr_chooser_answer_after_close_and_open_does_nothing() {
    let dir = root("rr_cao");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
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
    common::keep_create(&installed.create);
    installed.create.set_services(services(&dir, &knobs, true));
    let held = Rc::new(HoldPicker::default());
    installed.create.set_picker(held.clone());
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    fill_steps_1_and_2(&app);
    app.global::<CreateBridge>().invoke_choose_sitting_folder();
    let reply = held.reply.borrow_mut().take().expect("the chooser opened");
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQ_CLOSE);
    assert!(has_field(&app, "Open from"), "no Open dialog");
    reply(Some(dir.clone()));
    settle(&app);
    let chosen = installed
        .create
        .with_model(&app, |m| m.sitting_folder().map(Path::to_path_buf));
    assert_eq!(
        chosen, None,
        "an answer acted on the fresh model after close-and-open"
    );
    std::mem::forget(installed);
}

/// A window on Create's step 2, filled and saved to `<dir>/home/work.dat`, with a chooser
/// that stays open (rw#160 re-review I1).
fn held_saved_window(name: &str) -> (AppWindow, shell::Installed, Rc<HoldPicker>, PathBuf) {
    let dir = root(name);
    let knobs = Arc::new(Knobs::default());
    let sc = script();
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
    common::keep_create(&installed.create);
    installed.create.set_services(services(&dir, &knobs, true));
    let held = Rc::new(HoldPicker::default());
    installed.create.set_picker(held.clone());
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    fill_steps_1_and_2(&app);
    first_save(&app, &dir.join("home").join("work.dat"));
    (app, installed, held, dir)
}

#[test]
fn rr_chooser_answer_after_close_with_save_does_nothing() {
    let (app, installed, held, dir) = held_saved_window("rr_cws");
    app.global::<CreateBridge>().invoke_choose_sitting_folder();
    let reply = held.reply.borrow_mut().take().expect("the chooser opened");
    rename(&app, "Ann1");
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    assert_eq!(route(&app), Route::Start, "the Close did not end the item");
    reply(Some(dir.clone()));
    settle(&app);
    let chosen = installed
        .create
        .with_model(&app, |m| m.sitting_folder().map(Path::to_path_buf));
    assert_eq!(
        chosen, None,
        "an answer acted on the fresh model after Close with save"
    );
    std::mem::forget(installed);
}

#[test]
fn rr_chooser_answer_after_header_close_does_nothing() {
    let (app, installed, held, dir) = held_saved_window("rr_hc");
    app.global::<CreateBridge>().invoke_choose_sitting_folder();
    let reply = held.reply.borrow_mut().take().expect("the chooser opened");
    press_id(&app, "StartFlowHeader::header-close");
    assert_eq!(route(&app), Route::Start, "the Close did not end the item");
    reply(Some(dir.clone()));
    settle(&app);
    let chosen = installed
        .create
        .with_model(&app, |m| m.sitting_folder().map(Path::to_path_buf));
    assert_eq!(
        chosen, None,
        "an answer acted on the fresh model after header Close"
    );
    std::mem::forget(installed);
}

// ---- mr-gui file handling (design note architect-mrgui-file-handling, section 9, GUI rows) ----

/// A Build my own draft with two refuges, Everyday and Vault, one path each.
fn fh_bmo_draft() -> Vec<u8> {
    use create::menu::Band;
    use create::menu::path::PathKind;
    let mut m = create::CreateModel::new();
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    for band in [Band::Everyday, Band::Vault] {
        let r = m.add_refuge(band).unwrap();
        m.open_picker(r);
        m.picker_tick(alice, true);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().unwrap();
    }
    m.to_draft()
}

/// `<dir>/home/fh.dat` (password `PW`) holding that draft, made with no window.
fn fh_bmo_file(dir: &Path) -> PathBuf {
    let svc = services(dir, &Arc::new(Knobs::default()), true);
    let path = dir.join("home").join("fh.dat");
    let records = vec![
        Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: fh_bmo_draft(),
        },
        Record {
            kind: KIND_NAME,
            tier: 1,
            data: b"Two refuges".to_vec(),
        },
    ];
    OpenFile::create(&svc, &path, Password::new(PW), 1, records).unwrap();
    path
}

/// A minted preset saved to `<dir>/home/work.dat` and the window dropped: opening it asks the
/// minted overview.
fn fh_minted_file(dir: &Path, knobs: &Arc<Knobs>) -> PathBuf {
    let app = open_create(&script(), services(dir, knobs, true));
    minted(&app);
    let path = dir.join("home").join("work.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    request_close(&app);
    assert!(!app.window().is_visible(), "the window closes");
    drop(app);
    path
}

/// Every element of the roles the note lists that does not report itself disabled, by label.
fn fh_enabled_controls(app: &AppWindow) -> Vec<String> {
    use AccessibleRole as R;
    use i_slint_backend_testing::ElementRoot;
    let mut out = Vec::new();
    app.root_element().visit_descendants(|e| {
        let listed = matches!(
            e.accessible_role(),
            Some(R::Button | R::Checkbox | R::RadioButton | R::Tab | R::Switch | R::TextInput)
        );
        if listed && e.accessible_enabled() != Some(false) {
            out.push(e.accessible_label().unwrap_or_default().to_string());
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// G5-N5 (board D7-entry-links): the new-work button reads FH-09 "Create a Refugium", on the
/// start screen and on the reopen overview (the .slint literals are kept; this test ties them to
/// the single source), and the old label is gone from both.
#[test]
fn g5_n5_create_a_refugium_label() {
    assert_eq!(texts::FH_09, "Create a Refugium");
    let old = format!("Create a New {}", "Refugium");
    let dir = root("g5_n5");
    let path = fh_bmo_file(&dir);
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    assert_eq!(route(&app), Route::Start);
    assert!(has_label(&app, texts::FH_09), "no start button with FH-09");
    assert!(!has_label(&app, &old), "the old start label stays");
    open_saved_work(&app, &path);
    assert!(app.global::<OverviewBridge>().get_open(), "no overview");
    assert!(
        has_label(&app, texts::FH_09),
        "no overview button with FH-09"
    );
    assert!(!has_label(&app, &old), "the old overview label stays");
}

#[test]
fn fh_overview_disables() {
    let allowed_always = [
        "Back to start",
        "Check",
        "Save as…",
        "Close",
        "Create a Refugium",
    ];
    // An unminted overview with no target chosen yet.
    let dir = root("fh_disables");
    let path = fh_bmo_file(&dir);
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(app.global::<OverviewBridge>().get_open(), "no overview");
    for label in fh_enabled_controls(&app) {
        let ok = allowed_always.contains(&label.as_str())
            || label == "Mint…"
            || label == "+ Add a refuge"
            || label.starts_with("Edit ")
            || label.starts_with("Rename ")
            || label.starts_with("Delete ");
        assert!(ok, "enabled under the overview: {label:?}");
    }
    drop(app);
    // A minted overview.
    let dir = root("fh_disables_minted");
    let knobs = Arc::new(Knobs::default());
    let path = fh_minted_file(&dir, &knobs);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert!(
        app.global::<OverviewBridge>().get_minted_open(),
        "no minted overview"
    );
    for label in fh_enabled_controls(&app) {
        let ok = allowed_always.contains(&label.as_str())
            || label.starts_with("Continue at ")
            || label == "Open wallet"
            || label == "Add a refuge (addendum)";
        assert!(ok, "enabled under the minted overview: {label:?}");
    }
}

#[test]
fn fh_header_by_focus() {
    fn header(app: &AppWindow) -> Vec<String> {
        [
            "StartFlowHeader::header-done",
            "StartFlowHeader::header-save",
            "StartFlowHeader::header-save-as",
            "StartFlowHeader::header-close",
        ]
        .iter()
        .filter_map(|id| handles(app, id).first().and_then(|h| h.accessible_label()))
        .map(|l| l.to_string())
        .chain(
            by_role(app, AccessibleRole::Button, "Back to start")
                .map(|_| "Back to start".to_owned()),
        )
        .collect()
    }
    let dir = root("fh_header");
    let path = fh_bmo_file(&dir);
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    // The overview: only Back to start.
    assert_eq!(header(&app), ["Back to start"]);
    // A refuge's target: Done, Save, Save as…, Close, Back to start.
    press(&app, "Edit Vault");
    settle(&app);
    let all = ["Done", "Save", "Save as…", "Close", "Back to start"];
    assert_eq!(header(&app), all);
    press(&app, "Done");
    settle(&app);
    assert_eq!(header(&app), ["Back to start"]);
    // The Refugium row's target.
    press(&app, "Edit The Refugium itself");
    settle(&app);
    assert_eq!(header(&app), all);
    press(&app, "Done");
    settle(&app);
    // New work with no file open: no Done.
    drop(app);
    let dir = root("fh_header_new");
    let app = open_create(&script(), services(&dir, &Arc::new(Knobs::default()), true));
    assert_eq!(header(&app), ["Save", "Back to start"]);
    // The first Save keeps focus All: Done shows.
    fill_steps_1_and_2(&app);
    first_save(&app, &dir.join("home").join("n.dat"));
    assert_eq!(header(&app), all);
}

#[test]
fn fh_step1_locked_in_targets() {
    for target in ["Edit Vault", "Edit The Refugium itself"] {
        let dir = root(&format!("fh_step1_{}", target.len()));
        let path = fh_bmo_file(&dir);
        let knobs = Arc::new(Knobs::default());
        let app = start_window(&dir, &knobs);
        open_saved_work(&app, &path);
        press(&app, target);
        settle(&app);
        // The holder opens step 1 through the rail.
        app.global::<CreateBridge>().invoke_open_step(1);
        mock_elapsed_time(Duration::from_millis(2500));
        settle(&app);
        let before = std::fs::read(&path).unwrap();
        // A preset card under the lock: nothing changes.
        let title = {
            let b = app.global::<CreateBridge>();
            slint::Model::row_data(&b.get_presets(), 0).unwrap().title
        };
        let card = common::by_label(&app, title.as_str());
        card.invoke_accessible_default_action();
        mock_elapsed_time(Duration::from_millis(2500));
        settle(&app);
        assert!(
            app.global::<CreateBridge>().get_bmo(),
            "{target}: the draft changed entry"
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            before,
            "{target}: the file changed"
        );
        drop(app);
    }
}

/// FH-21 at the window: while one refuge is edited, every other refuge's controls are off (the UI
/// is their only guard), and under the Refugium's own target all of them are.
#[test]
fn fh_other_refuge_controls_locked() {
    fn enabled(app: &AppWindow, label: &str) -> Vec<Option<bool>> {
        ElementHandle::find_by_accessible_label(app, label)
            .map(|h| h.accessible_enabled())
            .collect()
    }
    let dir = root("fh_other_lock");
    let path = fh_bmo_file(&dir);
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    press(&app, "Edit Vault");
    settle(&app);
    assert_eq!(
        enabled(&app, "Remove Everyday"),
        [Some(false)],
        "Everyday is locked"
    );
    assert_eq!(
        enabled(&app, "Remove Vault"),
        [Some(true)],
        "Vault is being edited"
    );
    assert_eq!(
        enabled(&app, "Refuge name"),
        [Some(false), Some(true)],
        "plane order: Everyday, then Vault"
    );
    press(&app, "Done");
    settle(&app);
    press(&app, "Edit The Refugium itself");
    settle(&app);
    app.global::<CreateBridge>().invoke_open_step(3);
    settle(&app);
    for label in ["Remove Everyday", "Remove Vault"] {
        assert_eq!(
            enabled(&app, label),
            [Some(false)],
            "{label} under the Refugium target"
        );
    }
    assert_eq!(enabled(&app, "Refuge name"), [Some(false), Some(false)]);
}

/// Design section 4: "Remove refuge" on the refuge being edited returns to the overview after
/// the save, and on the last refuge it is off with FH-18 (the last refuge cannot be deleted).
#[test]
fn fh_remove_target_refuge_returns_to_overview() {
    fn enabled(app: &AppWindow, label: &str) -> Vec<Option<bool>> {
        ElementHandle::find_by_accessible_label(app, label)
            .map(|h| h.accessible_enabled())
            .collect()
    }
    let dir = root("fh_remove_target");
    let path = fh_bmo_file(&dir);
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    press(&app, "Edit Vault");
    settle(&app);
    assert_eq!(
        enabled(&app, "Remove Vault"),
        [Some(true)],
        "two refuges: Remove works"
    );
    press(&app, "Remove Vault");
    settle(&app);
    assert!(
        app.global::<OverviewBridge>().get_open(),
        "back on the overview"
    );
    assert_eq!(
        ElementHandle::find_by_accessible_label(&app, "Edit Vault").count(),
        0,
        "Vault is gone"
    );
    // The last refuge: its Remove is off.
    press(&app, "Edit Everyday");
    settle(&app);
    assert_eq!(
        enabled(&app, "Remove Everyday"),
        [Some(false)],
        "FH-18: the last refuge stays"
    );
}

use crate::menu_records;

/// A Build my own draft: Everyday (Alice) and Vault (Bob), both key records pasted.
fn fh_keys_draft() -> Vec<u8> {
    use create::Role;
    use create::menu::Band;
    use create::menu::path::PathKind;
    let mut m = create::CreateModel::new();
    let alice = m.people()[0];
    m.set_person_name(alice, "Alice");
    let bob = m.add_person();
    m.set_person_name(bob, "Bob");
    m.tick_role(bob, Role::Cosigner, true);
    for (band, who) in [(Band::Everyday, alice), (Band::Vault, bob)] {
        let r = m.add_refuge(band).unwrap();
        m.open_picker(r);
        m.picker_tick(who, true);
        m.picker_choose(PathKind::Multisig);
        m.picker_add().unwrap();
    }
    m.type_keys_by_hand();
    let seeds = m.build_seeds();
    m.set_seed_letter(seeds[0], 'H');
    m.set_seed_letter(seeds[1], 'I');
    assert!(m.set_seed_letter(seeds[0], 'B'));
    assert!(m.set_seed_letter(seeds[1], 'G'));
    for (s, word) in ["bacon", "gas"].iter().enumerate() {
        assert!(!m.edit_key(s, menu_records::record(word, s as u32)));
    }
    m.to_draft()
}

/// I-7 at the window (a funds path): the Delete question names the key record the Delete also
/// clears, and the overview shows the notice after it, so no cleared record is lost unseen.
#[test]
fn fh_delete_names_and_shows_cleared_keys() {
    let dir = root("fh_delete_keys");
    let svc = services(&dir, &Arc::new(Knobs::default()), true);
    let path = dir.join("home").join("fh.dat");
    let records = vec![
        Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: fh_keys_draft(),
        },
        Record {
            kind: KIND_NAME,
            tier: 1,
            data: b"Keys".to_vec(),
        },
    ];
    OpenFile::create(&svc, &path, Password::new(PW), 1, records).unwrap();
    let knobs = Arc::new(Knobs::default());
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert_eq!(app.global::<OverviewBridge>().get_notice(), "");
    press(&app, "Delete Everyday");
    settle(&app);
    let q = app
        .global::<OverviewBridge>()
        .get_delete_question()
        .to_string();
    assert!(
        q.contains("Deleting it also clears the key record of Bob"),
        "{q}"
    );
    press_id(&app, "SlRefugeDelete::delete-confirm");
    settle(&app);
    let notice = app.global::<OverviewBridge>().get_notice().to_string();
    assert!(
        notice.contains("Bob"),
        "the overview shows the cleared record: {notice:?}"
    );
}

/// Canvas C3e (G5-7, board D7 frame 2): a row of "Open saved work" is the name over one muted
/// line "<kind> · <step> · <last saved>", with Open and Delete at the right of the row.
#[test]
fn c3e_g5_7_open_saved_work_row_layout() {
    use slint::Model;
    let dir = root("c3e_row_layout");
    let knobs = Arc::new(Knobs::default());
    let path = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    let b = app.global::<SaveLoadBridge>();
    let rows = b.get_list_rows();
    assert_eq!(rows.row_count(), 2);
    let r0 = rows.row_data(0).unwrap();
    let line = format!("{} · {} · {}", r0.kind, r0.step, r0.last_saved);
    assert!(has_label(&app, &line), "no one-line {line:?}");
    assert!(has_label(&app, r0.name.as_str()), "no name line");
    let nodes = common::dump(&app);
    let name = nodes
        .iter()
        .find(|n| n.label == r0.name.as_str())
        .expect("name");
    let one = nodes.iter().find(|n| n.label == line).expect("line");
    let open: Vec<_> = nodes.iter().filter(|n| n.label == "Open").collect();
    let del: Vec<_> = nodes.iter().filter(|n| n.label == "Delete").collect();
    // The first row's Open and Delete stand right of its texts, within the two text lines' height.
    let o = open[0];
    let d = del[0];
    assert!(
        o.x > name.x + name.w.min(200.0),
        "Open at x {} is not at the right of the row",
        o.x
    );
    assert!(d.x > o.x, "Delete right of Open");
    assert!(
        o.y >= name.y - 20.0 && o.y + o.h <= one.y + one.h + 20.0,
        "Open y {}..{} beside the name {} and line {}..{}",
        o.y,
        o.y + o.h,
        name.y,
        one.y,
        one.y + one.h
    );
}

// ---- rw#248 review s2 I4, I5: the saved public kits follow the open wallet ----

/// The restore set of mnemonic-refugium `design/SPEC_mr_codec_api.md` section 8.3, as an older
/// setup file holds it (no notes of its mint).
const OLDER_CARD: &str =
    "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const OLDER_DIGEST: &str = "0af3092ecc3e776c";
const OLDER_PLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const OLDER_PLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
const OLDER_SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const OLDER_SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";

/// A window whose Restore holds the wallet minted in Create and saved to a file: the
/// notes of its mint are in the file, so its public kits are rebuilt per recipient.
fn saved_wallet_in_restore(name: &str) -> AppWindow {
    let dir = root(name);
    let knobs = Arc::new(Knobs::default());
    let app = open_create(&script(), services(&dir, &knobs, true));
    minted(&app);
    let path = dir.join("home").join("work.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    request_close(&app);
    drop(app);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    press_id(&app, "SlReopenQuestion::reopen-restore");
    settle(&app);
    assert_eq!(route(&app), Route::Restore);
    app
}

#[test]
fn s2_red_saved_kits_and_their_viewer_go_when_the_saved_wallet_changes() {
    let app = saved_wallet_in_restore("s2_kits_change");
    press(&app, "Get public records from this wallet");
    settle(&app);
    let restore = app.global::<RestoreBridge>();
    let create = app.global::<CreateBridge>();
    assert!(slint::Model::row_count(&restore.get_saved_kit_titles()) > 0);
    restore.invoke_view_saved_kit(0);
    assert!(create.get_public_kit_open());
    assert!(restore.get_saved_view_open());
    // The saved reference no longer holds (the digest differs from the file's).
    restore.invoke_edit_digest("0000000000000000".into());
    settle(&app);
    assert_eq!(slint::Model::row_count(&restore.get_saved_kit_titles()), 0);
    assert!(!restore.get_saved_view_open(), "saved viewer stayed open");
    assert!(!create.get_public_kit_open(), "kit viewer stayed open");
    // The old wallet's kits cannot be opened from a stale list either.
    restore.invoke_view_saved_kit(0);
    settle(&app);
    assert!(
        !create.get_public_kit_open(),
        "a kit of the old wallet opened"
    );
}

#[test]
fn s2_red_a_saved_kits_result_for_a_wallet_no_longer_open_is_dropped() {
    let app = saved_wallet_in_restore("s2_kits_stale");
    let restore = app.global::<RestoreBridge>();
    press(&app, "Get public records from this wallet");
    // The reference changes before the worker's result is delivered.
    restore.invoke_edit_digest("0000000000000000".into());
    settle(&app);
    assert_eq!(
        slint::Model::row_count(&restore.get_saved_kit_titles()),
        0,
        "kits of the old wallet were accepted"
    );
    assert!(!restore.get_saved_kits_busy());
}

const FALLBACK_TITLE: &str = "Saved wallet records (all available seats)";

#[test]
fn s2_red_saved_kits_show_the_all_seats_fallback_only_without_mint_notes() {
    // With the mint's notes in the file, every kit is one recipient's: no all-seats kit.
    let app = saved_wallet_in_restore("s2_fallback_with_notes");
    press(&app, "Get public records from this wallet");
    settle(&app);
    let restore = app.global::<RestoreBridge>();
    let titles = restore.get_saved_kit_titles();
    assert!(slint::Model::row_count(&titles) > 1);
    assert!(
        slint::Model::iter(&titles).all(|t| t != FALLBACK_TITLE),
        "the all-seats kit is shown beside the recipients' kits"
    );
    drop(app);

    // An older setup: the card, digest, plates and seat checks, but no notes of its mint.
    let dir = root("s2_fallback_no_notes");
    let knobs = Arc::new(Knobs::default());
    let path = dir.join("home").join("older.dat");
    let plate = |text: &str| Record {
        kind: KIND_PLATE,
        tier: 1,
        data: text.as_bytes().to_vec(),
    };
    let record = |kind, text: &str| Record {
        kind,
        tier: 2,
        data: text.as_bytes().to_vec(),
    };
    let records = vec![
        record(KIND_CARD_TEXT, OLDER_CARD),
        record(KIND_CARD_DIGEST, OLDER_DIGEST),
        record(KIND_NAME, "Older wallet"),
        plate(&format!("@0={OLDER_PLATE0}")),
        plate(&format!("@1={OLDER_PLATE1}")),
        Record {
            kind: KIND_SEAT_CHECK,
            tier: 1,
            data: OLDER_SC0.as_bytes().to_vec(),
        },
        Record {
            kind: KIND_SEAT_CHECK,
            tier: 1,
            data: OLDER_SC1.as_bytes().to_vec(),
        },
    ];
    drop(
        OpenFile::create(
            &services(&dir, &knobs, true),
            &path,
            Password::new(PW),
            3,
            records,
        )
        .unwrap(),
    );
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &path);
    assert_eq!(route(&app), Route::Restore);
    let restore = app.global::<RestoreBridge>();
    // The setup opens on its result (step 6); the picker is on steps 2 to 5.
    assert!(restore.invoke_open_step(5));
    settle(&app);
    press(&app, "Get public records from this wallet");
    settle(&app);
    let titles: Vec<_> = slint::Model::iter(&restore.get_saved_kit_titles()).collect();
    assert_eq!(titles, [FALLBACK_TITLE]);
    restore.invoke_view_saved_kit(0);
    settle(&app);
    let create = app.global::<CreateBridge>();
    assert!(create.get_public_kit_open());
    // Every record is one of the saved inputs (the two parts of each plate apart).
    let mut want: Vec<String> = vec![
        OLDER_CARD.to_owned(),
        format!("card digest: {OLDER_DIGEST}"),
        format!("--seat-check {OLDER_SC0}"),
        format!("--seat-check {OLDER_SC1}"),
    ];
    want.extend(
        OLDER_PLATE0
            .split_whitespace()
            .chain(OLDER_PLATE1.split_whitespace())
            .map(str::to_owned),
    );
    let mut got: Vec<String> = slint::Model::iter(&create.get_public_kit_rows())
        .map(|r| r.value.to_string())
        .collect();
    want.sort();
    got.sort();
    assert_eq!(got, want);
}

/// Pw15 (SH-0): the RF-G9 dialog has the button "Start a new Refugium", which opens Create at Start
/// and leaves the file unchanged.
#[test]
fn sl_old_draft_dialog_start_new_refugium_button() {
    let dir = root("pw15");
    let knobs = Arc::new(Knobs::default());
    let svc = services(&dir, &knobs, true);
    let path = dir.join("home").join("old.dat");
    let mut v: serde_json::Value = serde_json::from_slice(&draft_of("owner-heir")).unwrap();
    v["schema"] = json!(3);
    let rec = Record {
        kind: KIND_CREATE_DRAFT,
        tier: 2,
        data: v.to_string().into_bytes(),
    };
    drop(OpenFile::create(&svc, &path, Password::new(PW), 1, vec![rec]).unwrap());
    let before = std::fs::read(&path).unwrap();
    let app = start_window(&dir, &knobs);
    assert!(!has_field(&app, "Open from"));
    open_saved_work(&app, &path);
    assert!(has_field(&app, "Open from"), "the dialog stays open");
    assert_eq!(
        app.global::<SaveLoadBridge>().get_open_message().as_str(),
        texts::RF_G9
    );
    press(&app, "Start a new Refugium");
    settle(&app);
    assert!(!has_field(&app, "Open from"), "the dialog goes");
    assert_eq!(route(&app), Route::CreateSetup);
    assert_eq!(std::fs::read(&path).unwrap(), before, "the file changed");
}

/// The two texts of a file that holds a private key, word for word (both PROPOSED).
const HOLDS_KEY: &str = "This file holds a private key. Refugium Wallet never takes one, so it does not open this file, and nothing in it has changed. Whoever has the file and its password can read the key. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
const SAVE_HOLDS_KEY: &str = "Not saved: your work holds a private key, and Refugium Wallet never writes one to a file. Take the key out and save again. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";

/// Seal `body` into the file at `path`, whose first body is the current one.
fn reseal(path: &Path, body: &Body) {
    let mut bytes = std::fs::read(path).unwrap();
    let salt: [u8; SALT_LEN] = bytes[..SALT_LEN].try_into().unwrap();
    let derived = format::derive(&KdfParams::TEST, &Password::new(PW), &salt).unwrap();
    let p: [u8; 32] = derived.p.as_slice().try_into().unwrap();
    let wrap = &bytes[SLOT0_OFFSET..SLOT0_OFFSET + WRAP_LEN];
    let plain = format::open_block(&p, &format::aad(0, PART_WRAP, &salt), wrap).unwrap();
    let k1: [u8; 32] = plain.as_slice()[..32].try_into().unwrap();
    let block = format::seal(
        &k1,
        &OsRandom,
        &format::aad(0, PART_BODY, &salt),
        &body.encode().unwrap(),
    );
    bytes[BODY0_OFFSET..BODY0_OFFSET + block.len()].copy_from_slice(&block);
    std::fs::write(path, bytes).unwrap();
}

/// A file of one Create draft whose name is a private key, as no version's writer makes it now:
/// a clean file whose body is sealed again.
fn key_file(dir: &Path) -> PathBuf {
    let path = file_with(dir, "key.dat", &TWO[..1]);
    let mut records = recs("owner-heir", "x");
    records[1].data = common::keys::tprv().into_bytes();
    let item = Item {
        id: [1; 16],
        kind: 1,
        saved_at: 5,
        records,
    };
    reseal(&path, &Body { items: vec![item] });
    path
}

/// A finished setup whose kept draft is of an earlier schema: Open answers RF-G9b.
fn old_setup_file(dir: &Path) -> PathBuf {
    let app = open_create(&script(), services(dir, &Arc::new(Knobs::default()), true));
    minted(&app);
    let saved = dir.join("home").join("minted.dat");
    press_id(&app, "SlMintQuestion::mint-save");
    field(&app, "Save to").set_accessible_value(saved.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    field(&app, "Password again, hidden").set_accessible_value(PW);
    press_id(&app, "SlSaveDialog::save-button");
    settle(&app);
    let mut items = items_in(dir, &saved);
    for r in &mut items[0].records {
        if r.kind == KIND_CREATE_DRAFT {
            let mut v: serde_json::Value = serde_json::from_slice(&r.data).unwrap();
            v["schema"] = json!(3);
            r.data = v.to_string().into_bytes();
        }
    }
    let path = file_with(dir, "old-setup.dat", &TWO[..1]);
    reseal(&path, &Body { items });
    path
}

/// The Open dialog showing, fill it for `path` and press its button (`in_restore`: "Open in
/// Restore"), then: the sentence is on the screen, the dialog stays, the file is as it was.
fn refused_here(app: &AppWindow, dir: &Path, path: &Path, in_restore: bool, way: &str) {
    let before = std::fs::read(path).unwrap();
    field(app, "Open from").set_accessible_value(path.display().to_string());
    field(app, "Password, hidden").set_accessible_value(PW);
    if in_restore {
        app.global::<SaveLoadBridge>().invoke_open_in_restore();
    } else {
        press_id(app, "SlOpenDialog::open-button");
    }
    settle(app);
    assert!(has_label(app, HOLDS_KEY), "{way}: the sentence");
    assert!(has_field(app, "Open from"), "{way}: the dialog stays");
    assert!(
        !app.global::<SaveLoadBridge>().get_file_open(),
        "{way}: open"
    );
    assert!(std::fs::read(path).unwrap() == before, "{way}: written");
    assert!(!lock_held(dir, path), "{way}: the lock");
}

#[test]
fn gui_a_file_with_a_private_key_is_refused_every_way() {
    assert_eq!(texts::HOLDS_KEY, HOLDS_KEY);
    assert_eq!(texts::SAVE_HOLDS_KEY, SAVE_HOLDS_KEY);
    let knobs = Arc::new(Knobs::default());

    // The start screen's "Open saved work".
    let dir = root("key_start");
    let path = key_file(&dir);
    let app = start_window(&dir, &knobs);
    press(&app, "Open saved work");
    refused_here(&app, &dir, &path, false, "start");

    // "Open in Restore", offered for an old setup, with the path then naming a file with a key.
    let dir = root("key_ir");
    let path = key_file(&dir);
    let old = old_setup_file(&dir);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &old);
    assert!(has_label(&app, texts::RF_G9B), "open in restore: offered");
    refused_here(&app, &dir, &path, true, "open in restore");

    // A list's "Open another file".
    let dir = root("key_list");
    let path = key_file(&dir);
    let two = file_with(&dir, "two.dat", &TWO);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &two);
    press(&app, "Open another file");
    refused_here(&app, &dir, &path, false, "another file");

    // "Close and open", with a file and its item open.
    let dir = root("key_close");
    let path = key_file(&dir);
    let one = file_with(&dir, "one.dat", &TWO[..1]);
    let app = start_window(&dir, &knobs);
    open_saved_work(&app, &one);
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQS_CLOSE);
    refused_here(&app, &dir, &path, false, "close and open");
}

// ---- SPEC_no_trace 4.7: the app's own save of what was read ------------------------------------

/// A finished setup at Watching, its file `<dir>/home/work.dat`; nothing of the reading is in the
/// file yet (the save timer has not fired).
struct Watched {
    app: AppWindow,
    dir: PathBuf,
    path: PathBuf,
    knobs: Arc<Knobs>,
    sc: ScriptedCore,
}

fn watched(name: &str) -> Watched {
    let dir = root(name);
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let app = app_with(&sc, Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open a Refugium from its plates");
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_card(RCARD.into());
    for (at, plate) in [("@0", RPLATE0), ("@1", RPLATE1)] {
        let i = rb.invoke_add_plate();
        rb.invoke_edit_plate(i, format!("{at}={plate}").into());
    }
    for check in [RSC0, RSC1] {
        let i = rb.invoke_add_seat_check();
        rb.invoke_edit_seat_check(i, check.into());
    }
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert!(rb.invoke_open_step(5));
    common::empty_chain(&sc);
    common::check_unless_auto(&app);
    settle(&app);
    press(&app, "Watch this Refugium");
    settle(&app);
    assert!(has_label(&app, "Watching"), "the state Watching");
    let w = Watched {
        app,
        dir,
        path,
        knobs,
        sc,
    };
    assert_eq!(w.item().kind, 3, "the finished setup");
    assert!(w.chain_read().is_none(), "saved before the timer fired");
    w
}

impl Watched {
    fn item(&self) -> Item {
        items_in(&self.dir, &self.path).remove(0)
    }

    /// The item's record of what was read, as the file holds it.
    fn chain_read(&self) -> Option<Vec<u8>> {
        chain_read_in(&self.item())
    }

    /// The save timer's two seconds, then the end of what it started.
    fn timer(&self) {
        mock_elapsed_time(Duration::from_millis(2000));
        settle(&self.app);
    }

    /// A change of the item's own that the file does not hold: one more key plate.
    fn change(&self) {
        let rb = self.app.global::<RestoreBridge>();
        let i = rb.invoke_add_plate();
        rb.invoke_edit_plate(i, "@1=mk1abc".into());
    }
}

/// The key plates of `item`.
fn plates(item: &Item) -> usize {
    let of = |r: &&Record| r.kind == KIND_PLATE;
    item.records.iter().filter(of).count()
}

fn t20(file: &str) -> String {
    texts::fill(texts::T20, &[("file name", file)])
}

fn chain_read_in(item: &Item) -> Option<Vec<u8>> {
    let mut of_kind = (item.records.iter()).filter(|r| r.kind == KIND_CHAIN_READ);
    let found = of_kind.next().map(|r| r.data.clone());
    assert!(of_kind.next().is_none(), "two records of what was read");
    found
}

/// The records of `item` but the app's own of what was read.
fn others(item: &Item) -> Vec<(u16, u8, Vec<u8>)> {
    (item.records.iter())
        .filter(|r| r.kind != KIND_CHAIN_READ)
        .map(|r| (r.kind, r.tier, r.data.clone()))
        .collect()
}

/// The timer writes what a run read into the open item; the other records stay as they are, and
/// each later save keeps it. An item of another Refugium does not get it.
#[test]
fn nt_record_saved() {
    let w = watched("nt_record_saved");
    let before = w.item();
    w.timer();
    let read = w.chain_read().expect("the timer saved what was read");
    let text = String::from_utf8(read.clone()).unwrap();
    assert!(
        text.contains(&format!("\"top\":[{}", common::TIP)),
        "{text}"
    );
    assert_eq!(others(&w.item()), others(&before), "another record changed");
    // Nothing changed: the timer writes nothing, and none of it asks Core anything.
    let asked = w.sc.calls().len();
    let bytes = std::fs::read(&w.path).unwrap();
    w.timer();
    assert_eq!(std::fs::read(&w.path).unwrap(), bytes, "written again");
    // A save of the item's own keeps it.
    w.change();
    w.timer();
    assert_ne!(
        std::fs::read(&w.path).unwrap(),
        bytes,
        "no ordinary save ran"
    );
    assert_eq!(w.chain_read(), Some(read), "lost by an ordinary save");
    assert_eq!(w.sc.calls().len(), asked, "Core was asked");
    // Another item in this window: nothing of the first is in it.
    press_id(&w.app, "StartFlowHeader::header-close");
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Start);
    let other = file_with(&w.dir, "other.dat", &TWO[..1]);
    open_saved_work(&w.app, &other);
    w.timer();
    for item in items_in(&w.dir, &other) {
        assert!(chain_read_in(&item).is_none(), "in another item");
    }
}

/// No own save starts while "Save as…" makes its file; afterwards the record goes to the new
/// file, and the old one keeps its bytes.
#[test]
fn nt_own_save_waits_for_save_as() {
    let w = watched("nt_save_as");
    let old = std::fs::read(&w.path).unwrap();
    let new = w.dir.join("home").join("new.dat");
    press_id(&w.app, "StartFlowHeader::header-save-as");
    field(&w.app, "Save to").set_accessible_value(new.display().to_string());
    field(&w.app, "Password, hidden").set_accessible_value(PW);
    field(&w.app, "Password again, hidden").set_accessible_value(PW);
    w.knobs.hold.store(true, Ordering::SeqCst);
    press_id(&w.app, "SlSaveDialog::save-button");
    mock_elapsed_time(Duration::from_millis(2000));
    for _ in 0..20 {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(std::fs::read(&w.path).unwrap(), old, "an own save started");
    w.knobs.hold.store(false, Ordering::SeqCst);
    settle(&w.app);
    w.timer();
    let read = |path: &Path| chain_read_in(&items_in(&w.dir, path)[0]);
    assert!(read(&new).is_some(), "not in the new file");
    assert_eq!(std::fs::read(&w.path).unwrap(), old, "the old file changed");
    let bytes = std::fs::read(&new).unwrap();
    w.change();
    w.timer();
    assert_ne!(
        std::fs::read(&new).unwrap(),
        bytes,
        "the next save is not in it"
    );
    assert_eq!(std::fs::read(&w.path).unwrap(), old, "the old file changed");
    assert!(!has_label(&w.app, &t20("new.dat")) && !has_label(&w.app, &t20("work.dat")));
}

/// Close the item with the header's button, from whatever page an opening led to.
fn close_item(w: &Watched) {
    (w.app.global::<ShellBridge>()).invoke_navigate(Route::Restore);
    settle(&w.app);
    press_id(&w.app, "StartFlowHeader::header-close");
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Start);
}

/// Close the item, put `record` in place of the file's of that kind, and open the file again; the
/// chain has `events` from then on.
fn reopened_with(w: &Watched, record: Option<(u16, &str)>, events: Vec<FakeEvent>) {
    close_item(w);
    if let Some((kind, text)) = record {
        let svc = services(&w.dir, &Arc::new(Knobs::default()), false);
        // The item keeps its id, as when another window of the app wrote it.
        let mut file = OpenFile::open(&svc, &w.path, Password::new(PW)).unwrap();
        let item = file.body().items[0].id;
        let data = text.as_bytes().to_vec();
        file.set_kits(
            item,
            Record {
                kind,
                tier: 1,
                data,
            },
        )
        .unwrap();
    }
    w.sc.chain(common::chain_with(events));
    common::jobs(&w.sc, 2);
    open_saved_work(&w.app, &w.path);
}

/// Another window or computer wrote the item's record while it was closed here: the file's counts
/// at the next opening, not what is in memory, and it is not written over.
#[test]
fn nt_opened_file_wins_in_the_window() {
    let w = watched("nt_opened_wins");
    w.timer();
    let read = w.chain_read().expect("what was read");
    let mut v: serde_json::Value = serde_json::from_slice(&read).unwrap();
    let from = v["from"].as_u64().unwrap();
    assert!(from > 1_000 && v["coins"] == json!([]), "{v}");
    // The other one's reading starts earlier and has a payment before this one's start.
    let height = from - 500;
    let text = crate::round_screens::receive_descriptor();
    let paid = refugium_view::local::fake::paid(9, "0.00012345", text, 0, Some(height));
    let FakeEvent::Receive { txid, .. } = &paid else {
        unreachable!()
    };
    let coin = json!([[txid, 0, 12_345, 0, 0, height, 1_700_000_000, false, null]]);
    v["from"] = json!(from - 1_000);
    v["high"][0] = json!(0);
    v["coins"] = coin.clone();
    let events = vec![paid.clone()];
    reopened_with(&w, Some((KIND_CHAIN_READ, &v.to_string())), events);
    request_close(&w.app);
    pump_until(&w.app, "the window's end", |a| !a.window().is_visible());
    let after: serde_json::Value = serde_json::from_slice(&w.chain_read().unwrap()).unwrap();
    assert_eq!((&after["from"], &after["coins"]), (&v["from"], &coin));
}

/// A closing that does not happen: the reading that goes on is saved from time to time, as before.
#[test]
fn nt_own_save_after_go_back() {
    let r = reading_restore("nt_close_go_back");
    let top = || {
        let read = chain_read_in(&items_in(&r.dir, &r.path)[0])?;
        let v: serde_json::Value = serde_json::from_slice(&read).unwrap();
        v["top"][0].as_u64()
    };
    press(&r.app, "Back to start");
    press(&r.app, "Open saved work");
    saves_end(&r.app);
    let first = top().expect("the closing saved what was read");
    // Once for one closing.
    let bytes = std::fs::read(&r.path).unwrap();
    mock_elapsed_time(Duration::from_millis(2000));
    saves_end(&r.app);
    assert_eq!(std::fs::read(&r.path).unwrap(), bytes);
    press_id(&r.app, OQS_BACK);
    // 202 batches more, then the reading is held again.
    let batches = |sc: &ScriptedCore| {
        let calls = sc.calls();
        let of = |m: &&Method| **m == Method::GetDescriptorActivity;
        calls.iter().filter(of).count()
    };
    let before = batches(&r.sc);
    r.sc.clear();
    for _ in 0..201 {
        drop(r.sc.hold());
    }
    let go = r.sc.hold();
    let last = r.sc.hold();
    r.go.send(()).unwrap();
    let sc = r.sc.clone();
    pump_until(&r.app, "201 batches", move |_| batches(&sc) == before + 202);
    // The window is told of a block every 50 ms at the most: after that time it is told of the next.
    std::thread::sleep(Duration::from_millis(60));
    go.send(()).unwrap();
    let saved = (0..1000).any(|_| {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        mock_elapsed_time(Duration::from_millis(100));
        std::thread::sleep(Duration::from_millis(5));
        !r.app.global::<SaveLoadBridge>().get_running()
            && top().is_some_and(|t| t >= first + 20_000)
    });
    assert!(saved, "the reading that goes on is not saved again");
    assert!(r.app.global::<NodeBridge>().get_job_running(), "the end");
    drop(last);
}

/// Every closing writes what was read first, once, and goes on; also when that save fails.
#[test]
fn nt_own_save_before_close() {
    // The header's Close, with an ordinary save due too: both are in the file.
    let w = watched("nt_close_header");
    w.change();
    press_id(&w.app, "StartFlowHeader::header-close");
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Start);
    assert!(!lock_held(&w.dir, &w.path), "the file is still open");
    assert!(w.chain_read().is_some(), "header Close");
    assert_eq!(plates(&w.item()), 3, "the ordinary save, header Close");
    drop(w);

    // The window's close.
    let w = watched("nt_close_window");
    w.change();
    request_close(&w.app);
    assert!(w.app.window().is_visible(), "closed before the save");
    pump_until(&w.app, "the window's end", |a| !a.window().is_visible());
    assert!(w.chain_read().is_some(), "window close");
    assert_eq!(plates(&w.item()), 3, "the ordinary save, window close");
    drop(w);

    // "Open saved work", then the question's Close and open.
    let w = watched("nt_close_open");
    w.change();
    press(&w.app, "Back to start");
    press(&w.app, "Open saved work");
    settle(&w.app);
    assert!(w.chain_read().is_some(), "Open saved work");
    assert_eq!(plates(&w.item()), 3, "the ordinary save, Open saved work");
    press_id(&w.app, OQS_CLOSE);
    assert!(has_field(&w.app, "Open from"), "no Open dialog");
    drop(w);

    // The own save fails, the file still there: the Close goes on, and says nothing.
    let w = watched("nt_close_fails");
    let bytes = std::fs::read(&w.path).unwrap();
    w.knobs.fail_write.store(true, Ordering::SeqCst);
    press_id(&w.app, "StartFlowHeader::header-close");
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Start, "the Close stopped");
    assert_eq!(std::fs::read(&w.path).unwrap(), bytes);
    drop(w);

    // Both saves fail, then the question's Save writes both.
    let w = watched("nt_close_question");
    w.change();
    w.knobs.fail_write.store(true, Ordering::SeqCst);
    press_id(&w.app, "StartFlowHeader::header-close");
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Restore, "closed without the save");
    w.knobs.fail_write.store(false, Ordering::SeqCst);
    press_id(&w.app, CQ_SAVE);
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Start, "the question's Save");
    assert!(w.chain_read().is_some(), "the question's Save");
    assert_eq!(
        plates(&w.item()),
        3,
        "the ordinary save, the question's Save"
    );
    drop(w);

    // The save's thread does not start: nothing ends, and the save line says so.
    let w = watched("nt_close_no_thread");
    w.change();
    let hook = mr_gui::test_hooks::HOOK_VAR;
    // SAFETY: nextest runs this test alone in its process; no other thread reads the variable.
    unsafe { std::env::set_var(hook, mr_gui::test_hooks::SAVE_JOB_NOT_STARTED) };
    press_id(&w.app, "StartFlowHeader::header-close");
    // SAFETY: as above.
    unsafe { std::env::remove_var(hook) };
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Restore, "the item ended");
    assert!(has_label(&w.app, texts::SAVE_NOT_STARTED), "no save line");
    assert!(!has_label(&w.app, &t20("work.dat")), "T20");
    let rb = w.app.global::<RestoreBridge>();
    assert_eq!(slint::Model::row_count(&rb.get_plates()), 3, "unsaved work");
    drop(rb);
    drop(w);

    // The file was deleted: nothing ends, the unsaved work stays, and T20 shows.
    let w = watched("nt_close_deleted");
    w.change();
    std::fs::remove_file(&w.path).unwrap();
    press_id(&w.app, "StartFlowHeader::header-close");
    settle(&w.app);
    assert_eq!(route(&w.app), Route::Restore, "the item ended");
    assert!(has_label(&w.app, &t20("work.dat")), "no T20");
}

/// Closing the item stops a run and writes what it read once; the item opened next has nothing of
/// it on its screen.
#[test]
fn nt_run_outlives_item() {
    let r = reading_restore("nt_outlives");
    let other = file_with(&r.dir, "other.dat", &TWO[..1]);
    press_id(&r.app, "StartFlowHeader::header-close");
    pump_until(&r.app, "the Close", |a| {
        !a.global::<SaveLoadBridge>().get_running() && route(a) == Route::Start
    });
    let asked = r.sc.calls().len();
    let bytes = std::fs::read(&r.path).unwrap();
    press(&r.app, "Open saved work");
    field(&r.app, "Open from").set_accessible_value(other.display().to_string());
    field(&r.app, "Password, hidden").set_accessible_value(PW);
    press_id(&r.app, "SlOpenDialog::open-button");
    pump_until(&r.app, "the other item", |a| {
        !a.global::<SaveLoadBridge>().get_running() && route(a) == Route::CreateSetup
    });
    // The run of the closed item is still held in its batch.
    let kind = r.app.global::<RestoreBridge>().get_s6_kind();
    assert_eq!(kind, 0, "step 6 shows the closed item's run");
    r.go.send(()).unwrap();
    settle(&r.app);
    mock_elapsed_time(Duration::from_millis(2000));
    settle(&r.app);
    assert_eq!(r.sc.calls().len(), asked, "the run read on");
    assert_eq!(std::fs::read(&r.path).unwrap(), bytes, "the closed file");
    for item in items_in(&r.dir, &other) {
        assert!(chain_read_in(&item).is_none(), "in the other item");
    }
    let rb = r.app.global::<RestoreBridge>();
    assert_eq!(rb.get_s6_kind(), 0, "step 6 shows the closed item's run");
}

// ---- SPEC_no_trace 4.7 and 4.8: the grid's settings live in the save file ----------------------

/// The set id of [`RCARD`].
const SET_ID: &str = "52f7710efc8c50c5";

/// The Refugium's grid with two banners, as the dashboard shows it.
fn show_grid(app: &AppWindow) {
    let read = crate::grid_behaviour::banner_read(true, true);
    assert_eq!(read.set_id, SET_ID);
    mr_gui::grid_round::show(app, Some(&read));
}

/// The rows' order, and whether the lower banner shows.
fn grid_state(app: &AppWindow) -> (Vec<String>, bool) {
    show_grid(app);
    let variant = app.global::<GridBridge>().get_var_shown();
    (crate::grid_behaviour::row_names(app), variant)
}

fn grid_settings(w: &Watched) -> Option<Vec<u8>> {
    let records = w.item().records;
    let of = |r: &&Record| r.kind == KIND_GRID_SETTINGS;
    records.iter().find(of).map(|r| r.data.clone())
}

/// Close the item, put `record` in place of the file's 0x0016, and open the file again.
fn reopened(w: &Watched, record: Option<&str>) {
    let record = record.map(|text| (KIND_GRID_SETTINGS, text));
    reopened_with(w, record, Vec::new());
}

/// The order, Your order and a dismissed notice are in the save file and come back from it; in a
/// new run without a file they are gone; what a grid showed before the opening does not count.
#[test]
fn nt_grid_settings_saved() {
    let w = watched("nt_grid_settings");
    let first = (vec!["Alpha".to_owned(), "Beta".to_owned()], true);
    let kept = (vec!["Beta".to_owned(), "Alpha".to_owned()], false);
    assert_eq!(grid_state(&w.app), first);
    let g = w.app.global::<GridBridge>();
    g.invoke_move_row(1, false);
    g.invoke_dismiss_banner(true);
    assert_eq!(grid_state(&w.app), kept);
    reopened(&w, None);
    let saved = grid_settings(&w).expect("the Close saved the grid's settings");
    assert!(w.chain_read().is_some(), "and what was read");
    let text = String::from_utf8(saved).unwrap();
    assert!(text.contains("\"order\":\"yours\"") && text.contains("\"yours\":[1,0]"));
    assert_eq!(grid_state(&w.app), kept, "back from the file");

    // Records that are not this Refugium's, or not of this form, read as absent.
    for bad in [
        text.replace("\"v\":1", "\"v\":2"),
        "{ not json".to_owned(),
        text.replace("watch-52f7710e", "watch-00000000"),
    ] {
        reopened(&w, Some(&bad));
        assert_eq!(grid_state(&w.app), first, "{bad}");
    }

    // A grid looked at and changed before the file is opened: the file's record counts.
    reopened(&w, Some(&text));
    assert_eq!(grid_state(&w.app), kept);
    close_item(&w);
    w.app.global::<GridBridge>().invoke_choose_order(0);
    assert_ne!(grid_state(&w.app), kept);
    common::empty_chain(&w.sc);
    common::jobs(&w.sc, 2);
    open_saved_work(&w.app, &w.path);
    assert_eq!(grid_state(&w.app), kept, "the earlier grid won");

    // A new run without a file.
    common::quiet_settings_at(w.dir.join("cfg"));
    assert_eq!(grid_state(&w.app), first, "kept outside the file");
}

/// A whole run leaves the app's config folder with nothing about the Refugium.
#[test]
fn nt_config_folder() {
    let w = watched("nt_config_folder");
    let svc = services(&w.dir, &w.knobs, true);
    let own = config_dir(ConfigOs::this(), &svc.env).unwrap();
    common::quiet_settings_at(own.clone());
    mr_gui::app_settings::set_definitions(false);
    show_grid(&w.app);
    let g = w.app.global::<GridBridge>();
    g.invoke_move_row(1, false);
    g.invoke_dismiss_banner(true);
    w.timer();
    reopened(&w, None);
    show_grid(&w.app);
    close_item(&w);

    let mut files = Vec::new();
    let mut folders = vec![w.dir.join("cfg")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push(path);
            }
        }
    }
    let name = |p: &PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
    assert!(files.iter().any(|p| name(p) == "app-settings"), "{files:?}");
    // The hashes earlier versions wrote, and the plain one.
    let hashes = ["refugium-explained\n", "refugium-grid\n", ""].map(|salt| {
        let digest = <sha2::Sha256 as sha2::Digest>::digest(format!("{salt}{SET_ID}"));
        digest
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    });
    for path in &files {
        assert!(
            ["app-settings", "app-settings.lock", "cookie-paths"].contains(&name(path).as_str()),
            "{path:?}"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let clear = [SET_ID, "watch-", "wsh(", "work.dat"];
        for secret in clear.into_iter().chain(hashes.iter().map(String::as_str)) {
            assert!(!text.contains(secret), "{secret} in {path:?}: {text}");
        }
    }
}
