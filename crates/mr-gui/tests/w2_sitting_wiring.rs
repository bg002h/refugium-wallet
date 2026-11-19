//! W2 phase A (spec §W2-6, §W2-7, §W2-2 item 4): the sitting wired to the screen. Slint's
//! testing backend over a scripted Core and the real `CreateModel`; the OS pickers are a
//! stub and the terminal and `mr-sitting` are stub scripts. Rows are named `w2_wire_*`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod common;

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use mr_codec::api::{
    CreateRequest, Failure as MrFailure, Io, MintedCard, Network as MrNetwork, Outcome, Report,
};
use mr_gui::clipboard::Clipboard;
use mr_gui::clock::InstantClock;
use mr_gui::picker::Picker;
use mr_gui::shell::{self, Installed};
use mr_gui::sitting_spawn::EnvSnapshot;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge};
use refugium_node::fake::ScriptedCore;
use refugium_node::node::Clock;
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::sitting::Platform;
use refugium_view::create::{CreateApi, CreateModel, Role, RowId};
use refugium_view::fixtures;
use slint::{ComponentHandle, Model, Timer, TimerMode};

const EXPORT_T: u64 = 1_790_985_704;
const HANDBACK_FIXTURE: &str =
    include_str!("../../refugium-view/tests/fixtures/w2/handback-example.txt");
const W2_SI_01: &str = "Export the plan to a folder (a USB drive for the offline computer), then run the sitting. Every holder whose seed is drawn or brought types it there, with no one else looking.";
const W2_SI_02: &str = "The sitting started in a terminal window. When it says the hand-back is written, come back and read it.";
const W2_SI_05: &str = "mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the plan file there, run this command in its folder, and bring the hand-back file back here:";
const W2_HB_05: &str = "Hand-back read: every seat's key is filled in below.";

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

struct PathApi;

impl CreateApi for PathApi {
    fn create(
        &self,
        _r: CreateRequest,
        _n: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let typed: Vec<String> = (0..20)
            .map(|i| format!("typed @{i} at m/270028'/1'/{i}'"))
            .collect();
        Outcome {
            report: Report::default(),
            result: Err(MrFailure::fail(format!(
                "create needs a key for every seat: {}; `mr` never generates a seed",
                typed.join(", ")
            ))),
        }
    }
}

/// A picker that answers from a script and records each call.
#[derive(Default)]
struct StubPicker {
    folders: RefCell<Vec<Option<PathBuf>>>,
    files: RefCell<Vec<Option<PathBuf>>>,
    folder_starts: RefCell<Vec<Option<PathBuf>>>,
    file_calls: RefCell<u32>,
}

impl Picker for StubPicker {
    fn pick_folder(&self, start: Option<&Path>) -> Option<PathBuf> {
        self.folder_starts
            .borrow_mut()
            .push(start.map(Path::to_path_buf));
        let mut f = self.folders.borrow_mut();
        if f.is_empty() { None } else { f.remove(0) }
    }
    fn pick_file(&self) -> Option<PathBuf> {
        *self.file_calls.borrow_mut() += 1;
        let mut f = self.files.borrow_mut();
        if f.is_empty() { None } else { f.remove(0) }
    }
}

#[derive(Clone, Default)]
struct Recording(Rc<RefCell<Vec<String>>>);

impl Clipboard for Recording {
    fn text(&self) -> Option<String> {
        self.0.borrow().last().cloned()
    }
    fn set_text(&self, text: &str) {
        self.0.borrow_mut().push(text.to_owned());
    }
    fn set_text_excluded(&self, text: &str) {
        self.0.borrow_mut().push(text.to_owned());
    }
    fn clear(&self) {}
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> TempDir {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "w2-wire-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
}

fn now() -> u64 {
    refugium_node::node::SystemClock.now()
}

/// The window over a Synced node, the stub picker and the recording clipboard.
struct Rig {
    app: AppWindow,
    create: mr_gui::create_round::CreateHandle,
    picker: Rc<StubPicker>,
    clip: Recording,
}

fn rig() -> Rig {
    init();
    let sc = ScriptedCore::new().synced(now());
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let Installed { create, .. } = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    let clip = Recording::default();
    mr_gui::round_fields::install(&app, Rc::new(clip.clone()));
    app.show().unwrap();
    shell::start_up_connect(&app);
    let r = Rig {
        app,
        create,
        picker: Rc::new(StubPicker::default()),
        clip,
    };
    settle(&r.app);
    assert_eq!(r.app.global::<NodeBridge>().get_state_name(), "Synced");
    r.create.set_picker(r.picker.clone());
    r.create.set_api(Arc::new(PathApi));
    r.create.set_clock(Arc::new(FixedClock(EXPORT_T)));
    r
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
    assert!(!busy(app), "a job or an mr call did not end");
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

/// S4's example: Alice (Creator), Bob (Co-signer), Carol (Heir); the plan of the fixtures.
fn example(m: &mut CreateModel) -> (RowId, RowId, RowId) {
    assert!(m.choose_build_my_own());
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(m, "Bob", &[Role::Cosigner]);
    let c = person(m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(m, v, &[a, b], PathKind::Multisig);
    add_path(m, v, &[c], PathKind::PrimaryHeir);
    (a, b, c)
}

fn rig_with_example(platform: Platform) -> Rig {
    let r = rig();
    r.create.with_model(&r.app, |m| {
        example(m);
        m.set_platform(platform);
    });
    r
}

fn strs(m: slint::ModelRc<slint::SharedString>) -> Vec<String> {
    m.iter().map(|s| s.to_string()).collect()
}

fn texts(m: slint::ModelRc<mr_gui::ui::CrLine>) -> Vec<(String, bool)> {
    m.iter().map(|l| (l.text.to_string(), l.warning)).collect()
}

fn plan_files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn w2_wire_section_shown() {
    let r = rig_with_example(Platform::Linux);
    let b = r.app.global::<CreateBridge>();
    assert!(b.get_show_sitting());
    assert_eq!(b.get_sitting_body(), W2_SI_01);
    assert_eq!(b.get_sitting_choose_label(), "Choose the sitting folder…");
    assert_eq!(
        b.get_sitting_export_label(),
        "Export the plan and start the sitting"
    );
    assert_eq!(b.get_sitting_warning(), "");
    assert!(!b.get_sitting_exported());
}

#[test]
fn w2_wire_folder_picker() {
    let r = rig_with_example(Platform::Other);
    let (d1, d2) = (TempDir::new(), TempDir::new());
    r.picker
        .folders
        .borrow_mut()
        .extend([Some(d1.0.clone()), Some(d2.0.clone()), None]);
    let b = r.app.global::<CreateBridge>();
    b.invoke_choose_sitting_folder();
    b.invoke_choose_sitting_folder();
    b.invoke_choose_sitting_folder();
    assert_eq!(
        *r.picker.folder_starts.borrow(),
        [None, Some(d1.0.clone()), Some(d2.0.clone())],
        "the picker opens at the last folder chosen; cancelling keeps it"
    );
    r.create.with_model(&r.app, |m| {
        assert_eq!(m.sitting_folder(), Some(d2.0.as_path()));
    });
}

#[test]
fn w2_wire_export_picker_cancel() {
    let r = rig_with_example(Platform::Other);
    r.picker.folders.borrow_mut().push(None);
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert_eq!(
        r.picker.folder_starts.borrow().len(),
        1,
        "the picker opened"
    );
    assert!(!b.get_sitting_exported(), "cancelling exports nothing");
    assert_eq!(texts(b.get_sitting_start()), []);
}

#[test]
fn w2_wire_export_not_linux() {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert_eq!(plan_files(&d.0), ["refugium-plan-2290d2c2.txt"]);
    assert_eq!(texts(b.get_sitting_start()), [(W2_SI_05.to_owned(), false)]);
    let cmd = b.get_sitting_command().to_string();
    assert!(
        cmd.starts_with("mr-sitting sit --plan ./refugium-plan-2290d2c2.txt"),
        "{cmd}"
    );
    assert!(b.get_sitting_exported());
    assert_eq!(b.get_sitting_copy_label(), "Copy the command");
    b.invoke_copy_sit_command();
    assert_eq!(
        *r.clip.0.borrow(),
        [cmd],
        "the command shown is what Copy puts on the clipboard"
    );
}

const TERMINAL: &str = r#"d=$(dirname "$0")
printf '%s\n' "$@" > "$d/term.argv"
shift
printf '\n' | "$@" > "$d/term.out" 2>/dev/null
exit $?"#;
const MR_SITTING: &str = r#"d=$(dirname "$0")
printf '%s\n' "$@" > "$d/sit.argv"
exit 0"#;

fn script(dir: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn w2_wire_export_spawns() {
    let r = rig_with_example(Platform::Linux);
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(EnvSnapshot::from_pairs([(
        "PATH".to_owned(),
        OsString::from(format!("{}:/usr/bin:/bin", stubs.0.display())),
    )]));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    settle(&r.app);
    assert_eq!(texts(b.get_sitting_start()), [(W2_SI_02.to_owned(), false)]);
    let argv = std::fs::read_to_string(stubs.0.join("sit.argv")).unwrap();
    let want = d.0.join("refugium-plan-2290d2c2.txt");
    assert!(
        argv.contains(&want.display().to_string()),
        "mr-sitting got the plan path: {argv}"
    );
    assert!(b.get_sitting_exported());
}

#[test]
fn w2_wire_export_refused() {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    let gone = d.0.join("no such folder");
    r.picker.folders.borrow_mut().push(Some(gone.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    let shown = strs(b.get_sitting_refusal());
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains(&gone.display().to_string()), "{shown:?}");
    assert!(!b.get_sitting_exported());
    assert_eq!(plan_files(&d.0), Vec::<String>::new());
}

/// Export the example to a fresh folder (platform not Linux: no spawn).
fn exported() -> (Rig, TempDir) {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    r.app.global::<CreateBridge>().invoke_export_plan();
    assert!(r.app.global::<CreateBridge>().get_sitting_exported());
    (r, d)
}

#[test]
fn w2_wire_handback_reads() {
    let (r, d) = exported();
    std::fs::write(d.0.join("refugium-handback-2290d2c2.txt"), HANDBACK_FIXTURE).unwrap();
    let b = r.app.global::<CreateBridge>();
    assert_eq!(b.get_sitting_read_label(), "Read the hand-back");
    assert_eq!(
        b.get_sitting_read_other_label(),
        "Read a hand-back from another file…"
    );
    b.invoke_read_handback();
    settle(&r.app);
    assert_eq!(
        texts(b.get_handback_notice()),
        [(W2_HB_05.to_owned(), false)]
    );
    assert_eq!(b.get_handback_refusal(), "");
    let seats: Vec<_> = b.get_seats().iter().collect();
    assert_eq!(seats.len(), 3);
    for (j, s) in seats.iter().enumerate() {
        assert!(s.key_readonly, "seat {j} is read-only");
        assert_eq!(s.key_hint, "Filled in from the sitting's hand-back.");
        assert!(
            s.key.starts_with('['.to_string().as_str()) || !s.key.is_empty(),
            "seat {j}"
        );
    }
}

#[test]
fn w2_wire_handback_missing() {
    let (r, d) = exported();
    let b = r.app.global::<CreateBridge>();
    b.invoke_read_handback();
    let shown = b.get_handback_refusal().to_string();
    let path = d.0.join("refugium-handback-2290d2c2.txt");
    assert!(
        shown.starts_with(&format!(
            "The hand-back {} could not be read (",
            path.display()
        )),
        "{shown}"
    );
    assert_eq!(texts(b.get_handback_notice()), []);
}

#[test]
fn w2_wire_handback_other_file() {
    let (r, _d) = exported();
    let other = TempDir::new();
    let f = other.0.join("brought-from-elsewhere.txt");
    std::fs::write(&f, HANDBACK_FIXTURE).unwrap();
    r.picker.files.borrow_mut().extend([None, Some(f)]);
    let b = r.app.global::<CreateBridge>();
    b.invoke_read_handback_other();
    assert_eq!(*r.picker.file_calls.borrow(), 1);
    assert_eq!(
        texts(b.get_handback_notice()),
        [],
        "cancelling reads nothing"
    );
    b.invoke_read_handback_other();
    settle(&r.app);
    assert_eq!(*r.picker.file_calls.borrow(), 2);
    assert_eq!(
        texts(b.get_handback_notice()),
        [(W2_HB_05.to_owned(), false)]
    );
}
