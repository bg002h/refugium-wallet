//! Save and load v0, group P1c (`design/PLAN_gui_save_load_v0.md`): the start
//! screen's fourth button, the header Save and its line, the Save and Open
//! dialogs, the saves on a worker thread, the autosave timer and the close
//! request, on Slint's testing backend with its mock time (a timer runs only
//! when a test moves the clock). Every file goes under CARGO_TARGET_TMPDIR,
//! with the services' folder environment pointing there too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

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
    AppWindow, CreateBridge, NodeBridge, OverviewBridge, RestoreBridge, RoundBridge, Route,
    SaveLoadBridge, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::create;
use refugium_view::fixtures;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{
    Clock, FileOps, LockError, LockGuard, OpenFile, OsRandom, SaveServices, StdOps, WriteFile,
    lock_path,
};
use refugium_view::saveload::format::{
    Item, KIND_CREATE_DRAFT, KIND_NAME, KdfParams, Password, Record,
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
    let b = app.global::<CreateBridge>();
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_set_name(a, name.into());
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

// ---- P7: the weak-password warning (SL-13) ----------------------------------------------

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

// ---- SL-10 Finishing through the window (whole-diff P4+P5 s2 I-2) ------------------

const RCARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const RPLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const RPLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const RSC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const RSC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const RN: &str = "watch-2137a84b";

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
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": r_descriptors() }),
    );
    press(&app, "Check");
    settle(&app);
    press(&app, "Watch this Refugium");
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

// ---- close-and-open and the Word gaps G1, G2, G3, G8 (architect-close-and-open, -word-gap-audit) ----

const OQS_CLOSE: &str = "SlOpenQuestionSaved::oq-close";
const OQS_BACK: &str = "SlOpenQuestionSaved::oq-back";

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

// ---- FIX file workflow (the file-workflow FIX in design/): one Refugium per file ---------------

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

// ---- review rw#149 r2 I-1: every end of a Restore item gives back a waiting run -------------

/// The line Restore's waiting run puts on the Node screen while it holds the node job lock.
const RUN_WAITS_LINE: &str = "Refugium Wallet is waiting for your answer about Bitcoin Core's wallet file: open Restore, step 6, and press 'Create the wallet' or 'Back'. Restore's Refugium plate, key plates and seat checks can change after that.";

/// A Restore item saved to `<dir>/home/work.dat`, its run waiting at the wallet-file screen
/// (step 6, `s6_kind` 2) and holding the node job lock.
fn waiting_restore(name: &str) -> (AppWindow, PathBuf, PathBuf) {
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
    sc.reply(Method::ListWallets, json!([]));
    sc.reply(Method::ListWalletDir, json!({ "wallets": [] }));
    press(&app, "Check");
    settle(&app);
    press(&app, "Watch this Refugium");
    pump_until(&app, "the wallet-file screen", |a| {
        a.global::<RestoreBridge>().get_s6_kind() == 2
    });
    assert_eq!(
        app.global::<NodeBridge>().get_job_line(),
        RUN_WAITS_LINE,
        "the run holds the node job lock"
    );
    // The autosave of the steps taken: nothing is due afterwards. (The node job is held while the
    // run waits, so `settle` would never return here.)
    mock_elapsed_time(Duration::from_millis(2000));
    pump_until(&app, "the autosave", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
    let items = items_in(&dir, &path);
    let step = items[0].records.iter().find(|r| r.kind == 8).unwrap();
    assert_eq!(step.data, [6u8], "the step shown is saved");
    (app, dir, path)
}

/// The waiting run was given back: the Node screen no longer shows its line.
fn assert_run_given_back(app: &AppWindow, when: &str) {
    assert_ne!(
        app.global::<NodeBridge>().get_job_line(),
        RUN_WAITS_LINE,
        "the node job lock is still held {when}"
    );
    assert!(!app.global::<NodeBridge>().get_job_running());
}

/// Review rw#149 r2 I-1 (item_ended): header Close with nothing to save ends the Restore item
/// and gives back its waiting run.
#[test]
fn sl3_header_close_gives_back_a_waiting_run() {
    let (app, dir, path) = waiting_restore("fw_wait_header_close");
    press_id(&app, "StartFlowHeader::header-close");
    assert_eq!(route(&app), Route::Start);
    assert!(!lock_held(&dir, &path), "the file closed");
    assert_run_given_back(&app, "after the header Close");
}

/// Review rw#149 r2 I-1 (close_and_open): the Open question's "Close and open" ends the Restore
/// item and gives back its waiting run.
#[test]
fn sl3_close_and_open_gives_back_a_waiting_run() {
    let (app, dir, path) = waiting_restore("fw_wait_close_and_open");
    press(&app, "Back to start");
    press(&app, "Open saved work");
    press_id(&app, OQS_CLOSE);
    assert!(has_field(&app, "Open from"), "no Open dialog");
    assert!(!lock_held(&dir, &path), "the file closed");
    assert_run_given_back(&app, "after Close and open");
}

/// Review rw#149 r2 I-1 (jobs_ended): a header Close whose save runs ends the Restore item when
/// the save finishes, and gives back its waiting run.
#[test]
fn sl3_close_after_save_gives_back_a_waiting_run() {
    let (app, dir, path) = waiting_restore("fw_wait_close_save");
    // A change the file does not hold: the step shown (the fields are disabled while the run waits).
    assert!(app.global::<RestoreBridge>().invoke_open_step(2));
    press_id(&app, "StartFlowHeader::header-close");
    assert!(
        app.global::<SaveLoadBridge>().get_running(),
        "no save ran before the Close ended"
    );
    pump_until(&app, "the Close's save", |a| {
        !a.global::<SaveLoadBridge>().get_running()
    });
    assert_eq!(route(&app), Route::Start);
    assert!(!lock_held(&dir, &path), "the file closed");
    assert_run_given_back(&app, "after the Close's save");
}

// ---- H-2 (host walk 2026-11-20): a working pulse while Open or Continue runs -------------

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
    installed.create.set_services(services(&dir, &knobs, true));
    let held = Rc::new(HoldPicker::default());
    installed.create.set_picker(held.clone());
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    // The chooser opens on Create's screen, and the holder leaves for the start screen.
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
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
