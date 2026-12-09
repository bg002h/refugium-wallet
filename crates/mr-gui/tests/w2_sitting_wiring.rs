//! W2 phase A (spec §W2-6, §W2-7, §W2-2 item 4): the sitting wired to the screen. Slint's
//! testing backend over a scripted Core and the real `CreateModel`; the OS pickers are a
//! stub and the terminal and `mr-sitting` are stub scripts. Rows are named `w2_wire_*`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use crate::common;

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
use mr_gui::picker::{PickReply, Picker};
use mr_gui::shell::{self, Installed};
use mr_gui::sitting_spawn::EnvSnapshot;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, SaveLoadBridge};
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
const W2_SI_01: &str = "Approve, then run the sitting from the approval file (refugium-approval-<id>.json; on a USB drive for an offline computer). Every holder whose seed is drawn or brought types it there, with no one else looking.";
const W2_SI_02: &str = "The sitting opened in a terminal. When it delivers the wallet, return here: Refugium Wallet reads it by itself.";
const W2_SI_05: &str = "mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the approval file there, run this command in its folder, and bring the result file it writes (refugium-result-<id>.json) back here:";
const W2_HB_05: &str = "Public keys received from the sitting.";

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
            result: Err(MrFailure::invalid(format!(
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
    file_starts: RefCell<Vec<Option<PathBuf>>>,
}

impl Picker for StubPicker {
    fn pick_folder(&self, start: Option<&Path>, reply: PickReply) {
        self.folder_starts
            .borrow_mut()
            .push(start.map(Path::to_path_buf));
        let mut f = self.folders.borrow_mut();
        reply(if f.is_empty() { None } else { f.remove(0) });
    }
    fn pick_file(&self, start: Option<&Path>, reply: PickReply) {
        self.file_starts
            .borrow_mut()
            .push(start.map(Path::to_path_buf));
        *self.file_calls.borrow_mut() += 1;
        let mut f = self.files.borrow_mut();
        reply(if f.is_empty() { None } else { f.remove(0) });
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
    restore: mr_gui::restore_round::RestoreHandle,
    picker: Rc<StubPicker>,
    clip: Recording,
    /// The window's own scripted Core.
    sc: ScriptedCore,
}

fn rig() -> Rig {
    init();
    let sc = ScriptedCore::new().synced(now());
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let Installed {
        create, restore, ..
    } = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.clone().factory()),
        Rc::new(InstantClock::new()),
    );
    let clip = Recording::default();
    mr_gui::round_fields::install(&app, Rc::new(clip.clone()));
    app.show().unwrap();
    shell::start_up_connect(&app);
    let r = Rig {
        app,
        create,
        restore,
        picker: Rc::new(StubPicker::default()),
        clip,
        sc,
    };
    settle(&r.app);
    assert_eq!(r.app.global::<NodeBridge>().get_state_name(), "Synced");
    r.create.set_picker(r.picker.clone());
    r.create.set_api(Arc::new(PathApi));
    r.create.set_clock(Arc::new(FixedClock(EXPORT_T)));
    // No test may start a real terminal: until a row sets its own stub PATH the spawn
    // environment finds nothing (never the process PATH, `EnvSnapshot::from_process`).
    r.create.set_env(inert_env());
    r
}

/// A spawn environment whose only search directory does not exist: nothing is found.
fn inert_env() -> EnvSnapshot {
    EnvSnapshot::from_pairs([(
        "PATH".to_owned(),
        OsString::from(std::env::temp_dir().join("w2-wire-no-such-dir")),
    )])
}

/// A spawn environment of the stub directory (which must lie under the temp dir) plus the
/// system tools the stub scripts use; never the process PATH.
fn stub_env(stubs: &Path) -> EnvSnapshot {
    assert!(
        stubs.starts_with(std::env::temp_dir()),
        "a stub directory lies under the temp dir: {}",
        stubs.display()
    );
    EnvSnapshot::from_pairs([(
        "PATH".to_owned(),
        OsString::from(format!("{}:/usr/bin:/bin", stubs.display())),
    )])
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
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(m, "Bob", &[Role::Cosigner]);
    let c = person(m, "Carol", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(m, v, &[a, b], PathKind::Multisig);
    add_path(m, v, &[c], PathKind::PrimaryHeir);
    common::grow_non_cosigners(m);
    (a, b, c)
}

#[test]
fn public_plates_follow_executor_custody() {
    let r = rig_with_example(Platform::Other);
    r.create.with_model(&r.app, |m| {
        let heir = m.people()[2];
        let helper = person(m, "Dana", &[Role::Helper]);
        m.set_person_heir_card(
            heir,
            refugium_view::create::HeirCard::Executor(Some(helper)),
        );
        let kits = m.sitting_public_kits();
        assert!(!kits.iter().any(|(name, _)| name == "Carol"));
        assert!(kits.contains(&("Dana".into(), vec![0, 1, 2])));
    });
}

#[test]
fn public_kits_title_a_two_role_person_by_role() {
    let r = rig_with_example(Platform::Other);
    r.create.with_model(&r.app, |m| {
        // Bob is a Co-signer and an Heir: two kits, told apart by the role in the title.
        let bob = m.people()[1];
        m.tick_role(bob, Role::Heir, true);
        let v = m.refuges()[0];
        add_path(m, v, &[bob], PathKind::PrimaryHeir);
        let names: Vec<String> = m
            .sitting_public_kits()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(
            names,
            [
                "Alice".to_owned(),
                format!("Bob ({})", Role::Cosigner.label()),
                format!("Bob ({})", Role::Heir.label()),
                "Carol".to_owned(),
            ]
        );
    });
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
fn w2_wire_preset_reaches_sitting_with_root_children() {
    let r = rig();
    r.create.set_api(Arc::new(refugium_view::create::RealApi));
    // RW-1: the 2-of-3 and heir card is added on the Start page (SH-1a); the sitting section
    // follows the plane's Create page.
    r.create.with_model(&r.app, |m| {
        m.start_toggle_preset("2of3-heir")
            .expect("the preset is added");
        common::grow_non_cosigners(m);
    });
    let b = r.app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    assert_eq!(b.get_people().row_count(), 4);
    assert!(b.get_show_sitting());
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    r.create
        .with_model(&r.app, |m| m.set_platform(Platform::Linux));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    b.invoke_export_plan();
    assert!(
        b.get_sitting_guide_open(),
        "{:?}",
        strs(b.get_sitting_refusal())
    );
    r.create.with_model(&r.app, |m| {
        let plan = std::str::from_utf8(m.exported_plan().unwrap()).unwrap();
        // RW-1: on the plane the two cosigner seats are drawn; the creator's and the heir's
        // seeds are the root's children.
        assert!(plan.contains("letters B,E"), "{plan}");
        assert_eq!(plan.matches("make grown root 1").count(), 2);
        assert_eq!(plan.matches("make draws").count(), 2);
        for (i, role) in ["creator", "cosigner", "cosigner", "heir"]
            .into_iter()
            .enumerate()
        {
            let letter = char::from(b"BCDE"[i]);
            let key = plan
                .split(&format!("key {letter}\n"))
                .nth(1)
                .unwrap()
                .split("\n\n")
                .next()
                .unwrap();
            assert!(key.contains(&format!("role {role}\n")));
            assert!(key.contains(&format!("seat @{i} ")));
        }
    });
    // The guide fills the synced node's tip; typed values that contradict it are asked about.
    b.invoke_review_offline(b.get_offline_height(), b.get_offline_time());
    assert!(
        !b.get_offline_review().is_empty(),
        "{}",
        b.get_offline_message()
    );
    let _sf = save_to_file(&r);
    common::by_label(&r.app, "Approve and start sitting").invoke_accessible_default_action();
    settle(&r.app);
    assert_eq!(texts(b.get_sitting_start()), [(W2_SI_02.to_owned(), false)]);
    let argv = std::fs::read_to_string(stubs.0.join("sit.argv")).unwrap();
    let exported = plan_files(&d.0)
        .into_iter()
        .find(|p| p.starts_with("refugium-approval-"))
        .unwrap();
    assert!(
        argv.lines()
            .any(|line| Path::new(line) == d.0.join(&exported))
    );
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
    let (home, d1, d2) = (TempDir::new(), TempDir::new(), TempDir::new());
    r.create.set_home(home.0.clone());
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
        [Some(home.0.clone()), Some(d1.0.clone()), Some(d2.0.clone())],
        "the picker opens at the home folder at first (no ~/sitting), then at the last folder chosen; cancelling keeps it"
    );
    r.create.with_model(&r.app, |m| {
        assert_eq!(m.sitting_folder(), Some(d2.0.as_path()));
    });
}

#[test]
fn w2_wire_folder_picker_starts_in_home_sitting_when_it_exists() {
    let r = rig_with_example(Platform::Other);
    let home = TempDir::new();
    std::fs::create_dir_all(home.0.join("sitting")).unwrap();
    r.create.set_home(home.0.clone());
    let b = r.app.global::<CreateBridge>();
    b.invoke_choose_sitting_folder();
    assert_eq!(
        *r.picker.folder_starts.borrow(),
        [Some(home.0.join("sitting"))],
        "the first pick opens in <home>/sitting when it exists"
    );
}

#[test]
fn w2_wire_handback_picker_start() {
    let (r, d) = exported();
    r.create.set_home(TempDir::new().0.clone());
    let b = r.app.global::<CreateBridge>();
    b.invoke_read_handback_other();
    assert_eq!(
        r.picker.file_starts.borrow().last(),
        Some(&Some(d.0.clone())),
        "the file chooser opens at the sitting folder"
    );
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
    assert!(
        !b.get_sitting_guide_open(),
        "a cancelled export opens no guide"
    );
    assert!(
        !b.get_sitting_exported(),
        "a cancelled export exports nothing"
    );
}

#[test]
fn w2_wire_export_not_linux() {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    assert!(b.get_sitting_command().is_empty());
    approve_in_ui(&r);
    let files = plan_files(&d.0);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(
        files[0].starts_with("refugium-approval-") && files[0].ends_with(".json"),
        "{files:?}"
    );
    let id = files[0]
        .trim_start_matches("refugium-approval-")
        .trim_end_matches(".json")
        .to_owned();
    assert_eq!(
        texts(b.get_sitting_start()),
        [(W2_SI_05.replace("<id>", &id), false)]
    );
    let cmd = b.get_sitting_command().to_string();
    assert!(
        cmd.starts_with(&format!("mr-sitting sit --plan ./{}", files[0])),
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

/// The class guard: with a real-looking terminal and `mr-sitting` first on the process PATH, a
/// Linux export through the rig starts nothing and shows the not-found text.
#[test]
fn w2_wire_rig_never_spawns_from_process_path() {
    let fake = TempDir::new();
    script(&fake.0, "x-terminal-emulator", TERMINAL);
    script(&fake.0, "mr-sitting", MR_SITTING);
    // SAFETY: nextest runs each test in its own process, and nothing else runs here.
    unsafe {
        std::env::set_var("PATH", format!("{}:/usr/bin:/bin", fake.0.display()));
    }
    let r = rig_with_example(Platform::Linux);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    approve_in_ui(&r);
    settle(&r.app);
    assert!(b.get_sitting_exported());
    assert!(
        !fake.0.join("term.argv").exists() && !fake.0.join("sit.argv").exists(),
        "the rig spawned a program from the process PATH"
    );
    assert_ne!(texts(b.get_sitting_start()), [(W2_SI_02.to_owned(), false)]);
}

#[test]
fn w2_wire_export_spawns() {
    let r = rig_with_example(Platform::Linux);
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert_eq!(
        strs(b.get_sitting_kit_lines()),
        [
            "Alice · MR1 wallet policy · MK1 public keys @1, @2",
            "Bob · MR1 wallet policy · MK1 public keys @0, @2",
            "Carol · MR1 wallet policy · MK1 public keys @0, @1",
        ]
    );
    assert!(b.get_sitting_guide_open());
    assert!(!stubs.0.join("sit.argv").exists());
    r.app
        .window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    common::by_label(&r.app, "View as text").invoke_accessible_default_action();
    common::by_label(&r.app, "View diagram").invoke_accessible_default_action();
    assert!(
        b.get_sitting_guide_paths()
            .iter()
            .any(|row| row.holder.contains("Alice")
                && row.source.contains("Root 1")
                && row.plate.contains("ROOT 1")
                && row.destination.contains("path 1"))
    );
    common::by_label(&r.app, "Back to setup").invoke_accessible_default_action();
    settle(&r.app);
    assert!(!stubs.0.join("sit.argv").exists());
    b.invoke_export_plan();
    // The guide fills the synced node's tip; typed values that contradict it are asked about.
    b.invoke_review_offline(b.get_offline_height(), b.get_offline_time());
    assert!(
        !b.get_offline_review().is_empty(),
        "{}",
        b.get_offline_message()
    );
    let _sf = save_to_file(&r);
    common::by_label(&r.app, "Approve and start sitting").invoke_accessible_default_action();
    settle(&r.app);
    assert_eq!(texts(b.get_sitting_start()), [(W2_SI_02.to_owned(), false)]);
    let argv = std::fs::read_to_string(stubs.0.join("sit.argv")).unwrap();
    let want = d.0.join(
        plan_files(&d.0)
            .into_iter()
            .find(|p| p.starts_with("refugium-approval-"))
            .unwrap(),
    );
    assert!(
        argv.contains(&want.display().to_string()),
        "mr-sitting got the plan path: {argv}"
    );
    assert!(b.get_sitting_exported());
}

#[test]
fn w2_wire_guide_keeps_plan_bytes_and_launch() {
    let r = rig_with_example(Platform::Linux);
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    let model_plan = || {
        r.create
            .with_model(&r.app, |m| m.exported_plan().unwrap().to_vec())
    };
    b.invoke_export_plan();
    let at_guide = model_plan();
    assert!(
        plan_files(&d.0).is_empty(),
        "RW-2: export writes no plan file"
    );
    // Back leaves the held plan untouched, and launches nothing.
    b.set_sitting_guide_open(false);
    settle(&r.app);
    assert_eq!(model_plan(), at_guide);
    assert!(!stubs.0.join("sit.argv").exists());
    // An unchanged re-export passes through the guide with the same bytes.
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    approve_in_ui(&r);
    settle(&r.app);
    assert_eq!(model_plan(), at_guide);
    let files = plan_files(&d.0);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].starts_with("refugium-approval-"), "{files:?}");
    let argv = std::fs::read_to_string(stubs.0.join("sit.argv")).unwrap();
    assert!(
        argv.contains(&d.0.join(&files[0]).display().to_string()),
        "{argv}"
    );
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
    assert!(
        !b.get_sitting_guide_open(),
        "a refused export opens no guide"
    );
    approve_in_ui(&r);
    assert!(
        !b.get_sitting_exported(),
        "a cancelled export exports nothing"
    );
    assert_eq!(plan_files(&d.0), Vec::<String>::new());
}

#[test]
fn w2_wire_refused_re_export_keeps_guide_closed() {
    let r = rig_with_example(Platform::Linux);
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    let gone = d.0.join("no such folder");
    r.picker
        .folders
        .borrow_mut()
        .extend([Some(d.0.clone()), Some(gone.clone())]);
    let b = r.app.global::<CreateBridge>();
    r.app
        .window()
        .set_size(slint::LogicalSize::new(1000.0, 700.0));
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    common::by_label(&r.app, "Back to setup").invoke_accessible_default_action();
    assert!(!b.get_sitting_guide_open());
    assert!(b.get_sitting_exported(), "the first plan stays exported");
    // The folder is now one that does not exist: the next export is refused, and the
    // earlier plan must not be launched by a guide that never opened.
    b.invoke_choose_sitting_folder();
    b.invoke_export_plan();
    let shown = strs(b.get_sitting_refusal());
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains(&gone.display().to_string()), "{shown:?}");
    assert!(
        !b.get_sitting_guide_open(),
        "a refused export opens no guide"
    );
    settle(&r.app);
    assert!(
        !stubs.0.join("sit.argv").exists(),
        "a refused export launched a stale plan"
    );
}

/// Export the example to a fresh folder (platform not Linux: no spawn).
fn exported() -> (Rig, TempDir) {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    r.app.global::<CreateBridge>().invoke_export_plan();
    approve_in_ui(&r);
    assert!(r.app.global::<CreateBridge>().get_sitting_exported());
    (r, d)
}

/// RW-2: the holder's approval through the real controls: review at the guide's own values, save
/// the draft first (SH-5), then the approve button's callback. The save folder lives on.
fn approve_in_ui(r: &Rig) {
    let b = r.app.global::<CreateBridge>();
    b.invoke_review_offline(b.get_offline_height(), b.get_offline_time());
    let sf = save_to_file(r);
    b.invoke_approve_offline();
    settle(&r.app);
    std::mem::forget(sf);
}

#[test]
fn continue_sitting_callback_gone_command_names_approval() {
    // D18 and E-12: the printed command passes the approval, never a text plan.
    let (r, d) = exported();
    r.create.with_model(&r.app, |m| {
        let plan = m.sit_command().unwrap().plan;
        let name = plan.file_name().unwrap().to_str().unwrap().to_owned();
        assert!(
            name.starts_with("refugium-approval-") && name.ends_with(".json"),
            "{name}"
        );
        assert!(plan.starts_with(&d.0), "{plan:?}");
    });
    assert!(
        plan_files(&d.0)
            .iter()
            .all(|n| !n.starts_with("refugium-plan-")),
        "{:?}",
        plan_files(&d.0)
    );
    // The callback is gone from the window: the source declares and handles none.
    let slint = include_str!("../ui/round/create.slint");
    let handler = include_str!("../src/create_round/sitting.rs");
    assert!(!slint.contains("continue-sitting"));
    assert!(!handler.contains("on_continue_sitting"));
}

#[test]
fn planted_text_plan_without_approval_launches_nothing() {
    // Security review 12-09: export writes no refugium-plan-<id>.txt, so a planted file at that
    // path must never reach mr-sitting. Real UI: export, then the Next/Approve controls with no
    // review made; and the model offers no command before an approval.
    let r = rig_with_example(Platform::Linux);
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    for n in plan_files(&d.0) {
        std::fs::write(
            d.0.join(n.replace("approval", "plan").replace(".json", ".txt")),
            "planted",
        )
        .unwrap();
    }
    std::fs::write(d.0.join("refugium-plan-00000000.txt"), "planted").unwrap();
    // Approve pressed with no preview made: nothing is approved, nothing launches.
    b.invoke_approve_offline();
    settle(&r.app);
    r.create.with_model(&r.app, |m| {
        assert!(m.sit_command().is_none());
        assert!(m.retained_offline_approval().is_none());
    });
    assert!(
        !stubs.0.join("sit.argv").exists(),
        "a planted plan was launched"
    );
    assert!(
        !stubs.0.join("term.argv").exists(),
        "a terminal was started"
    );
}
#[test]
fn w2_wire_handback_reads() {
    let (r, d) = exported();
    put_hb(&r, HANDBACK_FIXTURE);
    let b = r.app.global::<CreateBridge>();
    assert_eq!(b.get_sitting_read_label(), "Read the hand-back");
    assert_eq!(
        b.get_sitting_read_other_label(),
        "Read the sitting's result from a file…"
    );
    b.invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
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
    let _ = &d;
    // RW-2 (architect-rw2-groupb Q3): the read error alone.
    let os = std::fs::read(hb_path(&r)).unwrap_err().to_string();
    assert_eq!(shown, os);
    assert_eq!(texts(b.get_handback_notice()), []);
}

#[test]
fn w2_wire_handback_other_file() {
    let (r, _d) = exported();
    let other = TempDir::new();
    let f = other.0.join("brought-from-elsewhere.txt");
    {
        let a = r
            .create
            .with_model(&r.app, |m| m.retained_offline_approval().cloned().unwrap());
        std::fs::write(&f, common::result_for(&a, HANDBACK_FIXTURE).to_string()).unwrap();
    }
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
    confirm_if_asked(&r);
    assert_eq!(*r.picker.file_calls.borrow(), 2);
    assert_eq!(
        texts(b.get_handback_notice()),
        [(W2_HB_05.to_owned(), false)]
    );
}

// ---- the letter question (§W2-2 item 4, A9a) and a brought seed's read letter (§W2-7) ------

use refugium_view::create::menu::seeds::{Make, SeedKind};

fn blocks(app: &AppWindow) -> Vec<mr_gui::ui::CrSeedBlock> {
    app.global::<CreateBridge>()
        .get_seed_blocks()
        .iter()
        .collect()
}

const W2_S_06: &str = "Letter: read from the seed in the sitting.";
const W2_S_08: &str = "Which block holds this seed's first word?";

fn with_carol_brought(platform: Platform) -> Rig {
    let r = rig_with_example(platform);
    r.create.with_model(&r.app, |m| {
        let carol = m.build_seeds()[2];
        assert_eq!(carol.kind, SeedKind::Heir);
        assert!(m.set_seed_make(carol, Make::Existing));
    });
    r
}

#[test]
fn w2_wire_brought_question() {
    let r = with_carol_brought(Platform::Other);
    let bs = blocks(&r.app);
    let (bob, carol) = (&bs[1], &bs[2]);
    assert!(!bob.show_brought, "a drawn seed has no question");
    assert!(carol.show_brought);
    assert_eq!(carol.brought_label, W2_S_08);
    assert!(
        carol
            .brought_hint
            .starts_with("The BIP-39 word list is in alphabetical order")
    );
    assert!(!carol.show_pills, "no pills on a brought seed");
    assert_eq!(carol.letter_line, W2_S_06);
    let labels: Vec<String> = carol.brought.iter().map(|c| c.label.to_string()).collect();
    assert_eq!(labels.len(), 17);
    assert_eq!(labels[0], "Not known yet");
    assert!(labels[1].starts_with("A: abandon to "), "{}", labels[1]);
    assert!(labels[16].starts_with("P: "), "{}", labels[16]);
    assert!(
        carol.brought.row_data(0).unwrap().chosen,
        "Not known yet is the default"
    );
    assert!(
        carol
            .brought_warning
            .starts_with("Not known yet: if this seed's first word is in block B")
    );
    let b = r.app.global::<CreateBridge>();
    // Answer K (Carol's block is the third).
    b.invoke_set_brought_letter(3, "K".into());
    let carol = &blocks(&r.app)[2];
    let chosen: Vec<String> = carol
        .brought
        .iter()
        .filter(|c| c.chosen)
        .map(|c| c.letter.to_string())
        .collect();
    assert_eq!(chosen, ["K"]);
    assert_eq!(carol.brought_warning, "");
    // Answer C: Bob's letter moves to D and his block says so (W2-S-14, a hint).
    b.invoke_set_brought_letter(3, "C".into());
    let bs = blocks(&r.app);
    assert_eq!(
        bs[1].letter_notice,
        "Letter moved from C to D: C is Carol's seed's letter, from its first word."
    );
    // Not known yet again.
    b.invoke_set_brought_letter(3, "".into());
    let carol = &blocks(&r.app)[2];
    assert!(carol.brought.row_data(0).unwrap().chosen);
}

fn sha_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A hand-back answering `plan_bytes`: the fixture's records by seat, a brought key given
/// the letter `brought` (by person).
fn handback_for(plan_bytes: &[u8], brought: &[(&str, char)]) -> String {
    use mr_codec::sitting::{handback, plan};
    let p = plan::parse(plan_bytes).unwrap();
    let fx = handback::parse(HANDBACK_FIXTURE.as_bytes()).unwrap();
    let rec = |seat: u32| {
        fx.keys
            .iter()
            .flat_map(|k| k.records.iter())
            .find(|r| r.seat == seat)
            .unwrap()
            .clone()
    };
    let keys: Vec<handback::Key> = p
        .keys
        .iter()
        .map(|k| {
            let letter = k
                .letter
                .or_else(|| {
                    brought
                        .iter()
                        .find(|(who, _)| *who == k.person)
                        .map(|(_, l)| *l)
                })
                .unwrap();
            let records: Vec<handback::Record> = k.seats.iter().map(|s| rec(s.seat)).collect();
            handback::Key {
                letter,
                person: k.person.clone(),
                role: k.role.clone(),
                fingerprint: records[0].fingerprint.clone(),
                records,
                verified: true,
            }
        })
        .collect();
    let roots = p
        .roots
        .iter()
        .map(|r| handback::Root {
            number: r.number,
            letters: r.letters.clone(),
            children: r
                .letters
                .iter()
                .map(|l| handback::Child {
                    letter: *l,
                    index: 274_000 + u32::from(*l),
                    fingerprint: keys
                        .iter()
                        .find(|k| k.letter == *l)
                        .unwrap()
                        .fingerprint
                        .clone(),
                })
                .collect(),
            verified: true,
        })
        .collect();
    let h = handback::HandBack {
        network: "signet".to_owned(),
        plan_id: p.plan_id.clone(),
        plan_sha256: sha_hex(plan_bytes),
        made_by_version: "0.1.0".to_owned(),
        made_by_commit: "00000000".to_owned(),
        networked: false,
        roots,
        keys,
        hot: None,
        practice: false,
    };
    String::from_utf8(handback::write(&h)).unwrap()
}

#[test]
fn w2_wire_brought_letter_read() {
    let r = with_carol_brought(Platform::Other);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(
        b.get_sitting_guide_paths()
            .iter()
            .any(|r| r.holder.contains("Carol")
                && r.source.contains("Bring")
                && r.plate.contains("existing backup")
                && r.destination.contains("path 2"))
    );
    approve_in_ui(&r);
    assert!(b.get_sitting_exported());
    let _ = &d;
    let bytes = r
        .create
        .with_model(&r.app, |m| m.exported_plan().unwrap().to_vec());
    put_hb(&r, &handback_for(&bytes, &[("heir1", 'K')]));
    b.invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
    assert_eq!(b.get_handback_refusal(), "");
    let carol = &blocks(&r.app)[2];
    assert_eq!(
        carol.letter_line,
        "Letter: K, read from the seed in the sitting."
    );
    assert!(
        !carol.show_brought,
        "while the read letter shows the question is hidden"
    );
}

// ---- plates not checked in the sitting (§W2-10): the warning and "Check this plate" ------

const W2_SI_07: &str =
    "The check started in a terminal window. Type its verify code here when it shows one.";

/// The example exported (Carol's seed drawn) and its hand-back read with root 1 `verified no`.
fn read_unchecked(platform: Platform) -> (Rig, TempDir) {
    let r = rig_with_example(platform);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    approve_in_ui(&r);
    settle(&r.app);
    put_hb(
        &r,
        &HANDBACK_FIXTURE.replacen("verified yes", "verified no", 1),
    );
    b.invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
    assert_eq!(b.get_handback_refusal(), "");
    (r, d)
}

#[test]
fn w2_wire_plates_warn() {
    let (r, _d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    let plates: Vec<_> = b.get_plates().iter().collect();
    assert_eq!(plates.len(), 1, "one warning per plate, not per key");
    assert_eq!(plates[0].id, "root");
    assert_eq!(
        plates[0].warning,
        "Plate KEEP; DO NOT LOAD was not checked in the sitting (root 1, key B, key D). Check it before you rely on it: check it here, type the verify code mr-sitting verify printed, or type that its holder checked it at their kit."
    );
    assert_eq!(b.get_plate_check_label(), "Check this plate");
}

#[test]
fn w2_wire_plate_check_not_linux() {
    let (r, d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    b.invoke_check_plate("root".into());
    assert_eq!(texts(b.get_plate_start()), [(W2_SI_05.to_owned(), false)]);
    let cmd = b.get_plate_command().to_string();
    assert!(
        cmd.starts_with("mr-sitting verify --plan ./refugium-plan-2290d2c2.txt"),
        "{cmd}"
    );
    assert!(cmd.ends_with("--root 1"), "{cmd}");
    assert!(hb_path(&r).is_file());
    b.invoke_copy_plate_command();
    assert_eq!(r.clip.0.borrow().last(), Some(&cmd));
}

#[test]
fn w2_wire_plate_check_spawns() {
    let (r, d) = read_unchecked(Platform::Linux);
    let stubs = TempDir::new();
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    let b = r.app.global::<CreateBridge>();
    b.invoke_check_plate("root".into());
    settle(&r.app);
    assert_eq!(texts(b.get_plate_start()), [(W2_SI_07.to_owned(), false)]);
    let argv = std::fs::read_to_string(stubs.0.join("sit.argv")).unwrap();
    assert!(argv.starts_with("verify\n--plan\n"), "{argv}");
    assert!(argv.contains(&d.0.display().to_string()), "{argv}");
    assert!(argv.trim_end().ends_with("--root\n1"), "{argv}");
}

#[test]
fn w2_wire_section_renders() {
    use common::has_label;
    let r = rig_with_example(Platform::Linux);
    // The route and the step, as a holder opens them.
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    let b = r.app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4), "step 4 opens");
    assert!(has_label(&r.app, "Choose the sitting folder…"));
    assert!(has_label(&r.app, "Export the plan and start the sitting"));
    assert!(
        !has_label(&r.app, "Read the hand-back"),
        "before any export"
    );
}

const ROOT_FP: &str = "9a6a2580,0586b1ce";
const W2_V_02_ROOT: &str = "Plate KEEP; DO NOT LOAD: checked (verify code).";
const W2_V_03_ROOT: &str = "That is not plate KEEP; DO NOT LOAD's verify code. The code is printed by mr-sitting verify when the plate matches.";
const W2_V_04_HINT: &str =
    "Only for a check that passed: a plate that failed its check stays unchecked.";
const W2_V_05_ROOT: &str = "Plate KEEP; DO NOT LOAD: checked by its holder's word.";
const W2_V_06: &str = "That is not the sentence above. Type it exactly.";

/// The root plate's verify code for the exported plan in `d`.
fn root_code(r: &Rig) -> String {
    // RW-2: no plan file is written beside the plan (SPEC :51 D18); the model holds the plan.
    let plan = r
        .create
        .with_model(&r.app, |m| m.exported_plan().unwrap().to_vec());
    mr_codec::sitting::verify_code(&sha_hex(&plan), "root 1", ROOT_FP)
}

/// The root plate's row after a read with root 1 `verified no`.
fn root_row(r: &Rig) -> mr_gui::ui::CrPlate {
    r.app
        .global::<CreateBridge>()
        .get_plates()
        .row_data(0)
        .expect("the root plate's row")
}

#[test]
fn w2_wire_plate_fields() {
    use common::has_label;
    let (r, _d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    assert_eq!(b.get_plate_code_label(), "Verify code");
    assert_eq!(b.get_plate_holder_label(), "Holder's check");
    assert_eq!(b.get_plate_field_check_label(), "Check");
    // W2-V-04 and its hint show before anything is typed; no result yet.
    let row = root_row(&r);
    assert!(
        row.holder_prompt.starts_with("Type exactly: ")
            && row
                .holder_prompt
                .ends_with("checked plate KEEP; DO NOT LOAD at their kit and it matched"),
        "{}",
        row.holder_prompt
    );
    assert_eq!(row.holder_hint, W2_V_04_HINT);
    assert_eq!(row.code_result, "");
    assert_eq!(row.holder_result, "");
    assert!(!row.done);
    // The two fields, each with its Check button, are on the screen at step 4.
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(4), "step 4 opens");
    common::by_label(&r.app, "Enter a verify code or holder confirmation")
        .invoke_accessible_default_action();
    assert!(has_label(&r.app, "Verify code"));
    assert!(has_label(&r.app, "Holder's check"));
    assert!(has_label(&r.app, "Check"));
}

#[test]
fn w2_wire_plate_nothing_while_typing() {
    use common::by_label;
    let (r, _d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(4));
    common::by_label(&r.app, "Enter a verify code or holder confirmation")
        .invoke_accessible_default_action();
    by_label(&r.app, "Verify code").set_accessible_value("9A6A");
    by_label(&r.app, "Holder's check").set_accessible_value("Creator checked");
    settle(&r.app);
    let row = root_row(&r);
    assert_eq!(row.code_result, "", "no result for a partial code");
    assert_eq!(row.holder_result, "", "no result for a partial sentence");
    assert!(!row.done);
    assert!(
        row.warning
            .starts_with("Plate KEEP; DO NOT LOAD was not checked")
    );
}

#[test]
fn w2_wire_plate_code_check() {
    let (r, d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    // A wrong code: W2-V-03 under the field, the warning stays.
    b.invoke_check_code("root".into(), "ZZZZ-ZZZZ".into());
    let row = root_row(&r);
    assert_eq!(row.code_result, W2_V_03_ROOT);
    assert!(!row.done);
    assert!(
        row.warning
            .starts_with("Plate KEEP; DO NOT LOAD was not checked")
    );
    assert_eq!(row.code_text, "ZZZZ-ZZZZ", "the typed text is kept");
    // The right code, lower case without the hyphen: W2-V-02, the warning goes.
    let typed = root_code(&r).replace('-', "").to_lowercase();
    b.invoke_check_code("root".into(), typed.into());
    let row = root_row(&r);
    assert!(row.done);
    assert_eq!(row.done_text, W2_V_02_ROOT);
    assert_eq!(row.warning, "");
    assert_eq!(b.get_plates().row_count(), 1, "the sentence stays shown");
}

#[test]
fn w2_wire_plate_holder_check() {
    let (r, _d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    b.invoke_check_holder("root".into(), "it matched".into());
    let row = root_row(&r);
    assert_eq!(row.holder_result, W2_V_06);
    assert!(!row.done);
    let sentence = row.holder_prompt.strip_prefix("Type exactly: ").unwrap();
    let typed = format!("  {}  ", sentence.to_uppercase().replace(' ', "   "));
    b.invoke_check_holder("root".into(), typed.into());
    let row = root_row(&r);
    assert!(row.done);
    assert_eq!(row.done_text, W2_V_05_ROOT);
    assert_eq!(row.warning, "");
}

#[test]
fn w2_wire_plate_enter_is_check() {
    use common::by_label;
    let (r, d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(4));
    common::by_label(&r.app, "Enter a verify code or holder confirmation")
        .invoke_accessible_default_action();
    let field = by_label(&r.app, "Verify code");
    // Focus the field with a click, type a wrong code, press Enter.
    let (p, s) = (field.absolute_position(), field.size());
    let position = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = r.app.window();
    w.dispatch_event(slint::platform::WindowEvent::PointerPressed {
        position,
        button: slint::platform::PointerEventButton::Left,
    });
    w.dispatch_event(slint::platform::WindowEvent::PointerReleased {
        position,
        button: slint::platform::PointerEventButton::Left,
    });
    field.set_accessible_value("ZZZZ-ZZZZ");
    common::enter(w);
    assert_eq!(
        root_row(&r).code_result,
        W2_V_03_ROOT,
        "Enter judges the code"
    );
    // The right code through Enter, as "Check" would take it.
    let field = by_label(&r.app, "Verify code");
    field.set_accessible_value(root_code(&r));
    let (p, s) = (field.absolute_position(), field.size());
    let position = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    w.dispatch_event(slint::platform::WindowEvent::PointerPressed {
        position,
        button: slint::platform::PointerEventButton::Left,
    });
    w.dispatch_event(slint::platform::WindowEvent::PointerReleased {
        position,
        button: slint::platform::PointerEventButton::Left,
    });
    common::enter(w);
    let row = root_row(&r);
    assert!(row.done, "Enter accepted the right code");
    assert_eq!(row.done_text, W2_V_02_ROOT);
}

#[test]
fn w2_wire_plate_check_button() {
    use common::by_label;
    use i_slint_backend_testing::ElementHandle;
    let (r, d) = read_unchecked(Platform::Other);
    let b = r.app.global::<CreateBridge>();
    by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(4));
    common::by_label(&r.app, "Enter a verify code or holder confirmation")
        .invoke_accessible_default_action();
    let checks = || -> Vec<ElementHandle> {
        ElementHandle::find_by_accessible_label(&r.app, "Check").collect()
    };
    assert_eq!(checks().len(), 2, "one Check beside each field");
    // The first Check is the code field's; it judges what the field holds.
    by_label(&r.app, "Verify code").set_accessible_value("ZZZZ-ZZZZ");
    checks()[0].invoke_accessible_default_action();
    assert_eq!(root_row(&r).code_result, W2_V_03_ROOT);
    // The second is the holder's field's.
    by_label(&r.app, "Holder's check").set_accessible_value("it matched");
    checks()[1].invoke_accessible_default_action();
    assert_eq!(root_row(&r).holder_result, W2_V_06);
    by_label(&r.app, "Verify code").set_accessible_value(root_code(&r));
    checks()[0].invoke_accessible_default_action();
    assert!(root_row(&r).done);
}

// ---- the root label plate offer (§W2-11, plan A9-2, L9) ---------------------------------

const W2_L_01: &str = "Root 1's plate can have a second, optional plate beside it: a label with this card's set id. It is public; add it now or later.";
const W2_L_02_CARD1: &str = "Adding the label changed the card, so it was not added: card string 1 differs. The card stays as it was.";
const W2_L_03: &str =
    "Root 1's label plate is added to the Creator's kit (step 6); engrave it last.";

/// What one `create` call asked: the label flag.
#[derive(Default)]
struct Spy {
    labels: std::sync::Mutex<Vec<bool>>,
    change: bool,
    /// The `keys.keys` of the latest request that had keys (the Mint's).
    keys: std::sync::Mutex<Vec<String>>,
    /// The printed lines of the latest call that had keys.
    stdout: std::sync::Mutex<Vec<String>>,
}

impl refugium_view::create::CreateApi for Spy {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        self.labels.lock().unwrap().push(req.root_label_set_id);
        let minting = !req.keys.keys.is_empty();
        if minting {
            *self.keys.lock().unwrap() = req.keys.keys.clone();
        }
        let mut o = refugium_view::create::RealApi.create(req, network, io);
        if minting {
            *self.stdout.lock().unwrap() = o.stdout().lines().map(str::to_owned).collect();
        }
        if self.change
            && self.labels.lock().unwrap().len() > 1
            && let Ok((_, Some(card))) = &mut o.result
            && !card.strings.is_empty()
        {
            card.strings[0].push('x');
        }
        o
    }
}

fn big<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn_scoped(s, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// The example exported, its hand-back (all `verified yes`) read, and a card Minted by the
/// real api through the model; the window's api is `spy`.
fn minted(spy: Arc<Spy>) -> (Rig, TempDir) {
    minted_with(spy, HANDBACK_FIXTURE)
}

/// [`minted`], reading `handback` (its text) instead of the fixture.
fn minted_with(spy: Arc<Spy>, handback: &str) -> (Rig, TempDir) {
    use refugium_node::core::Method;
    let (r, d) = exported();
    r.create.set_api(spy.clone());
    put_hb(&r, handback);
    let b = r.app.global::<CreateBridge>();
    b.invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
    let info = serde_json::json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": 1_790_986_000u64,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(1_790_986_000, Method::GetBlockchainInfo, info.clone());
    let cookie = || PathBuf::from("/nonexistent/signet/.cookie");
    let mut node = refugium_node::node::Node::new(refugium_node::node::Network::signet(), cookie());
    node.connect_with(&sc.factory(), &FixedClock(1_790_986_000), &cookie)
        .unwrap();
    sc.reply(Method::GetBlockchainInfo, info);
    r.create.with_model(&r.app, |m| {
        m.set_sibling_tick(true);
        let mut core = sc.clone();
        big(|| {
            m.mint(
                &mut node,
                &mut core,
                &FixedClock(1_790_986_000),
                spy.as_ref(),
            )
        })
        .unwrap();
        assert!(m.minted().is_some(), "a card");
    });
    (r, d)
}

#[test]
fn w2_wire_label_offer() {
    use common::{by_label, has_label};
    let spy = Arc::new(Spy::default());
    let (r, _d) = minted(spy.clone());
    let b = r.app.global::<CreateBridge>();
    assert_eq!(
        spy.labels.lock().unwrap().clone(),
        [false],
        "the Mint asks no label"
    );
    // The offer: W2-L-01 and its action; nothing else yet.
    assert_eq!(b.get_label_offer_body(), W2_L_01);
    assert_eq!(b.get_label_offer_action(), "Add root 1's label plate");
    assert!(!b.get_label_confirming());
    assert_eq!(b.get_label_added_text(), "");
    // The action opens T24's warning with its two actions; Cancel runs nothing.
    b.invoke_label_offer_open();
    assert!(b.get_label_confirming());
    assert_eq!(
        b.get_label_confirm_warning(),
        mr_codec::error::t24_label_warning(1)
    );
    assert_eq!(b.get_label_add_label(), "Add the label plate");
    assert_eq!(b.get_label_cancel_label(), "Cancel");
    b.invoke_label_cancel();
    assert!(!b.get_label_confirming());
    assert_eq!(spy.labels.lock().unwrap().len(), 1, "Cancel runs nothing");
    // The offer is on the screen at step 5 and at step 6, with its action.
    by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(5), "step 5 opens");
    assert!(has_label(&r.app, "Add root 1's label plate"));
    assert!(b.invoke_open_step(6), "step 6 opens");
    assert!(has_label(&r.app, "Add root 1's label plate"));
    // Add: the second run asks the label; W2-L-03 shows and the offer goes.
    b.invoke_label_offer_open();
    b.invoke_label_add();
    assert_eq!(spy.labels.lock().unwrap().clone(), [false, true]);
    assert_eq!(b.get_label_added_text(), W2_L_03);
    assert_eq!(b.get_label_offer_body(), "");
    assert!(!b.get_label_confirming());
    assert_eq!(b.get_label_refusal(), "");
}

#[test]
fn w2_wire_label_changed_card() {
    let spy = Arc::new(Spy {
        change: true,
        ..Spy::default()
    });
    let (r, _d) = minted(spy.clone());
    let b = r.app.global::<CreateBridge>();
    b.invoke_label_offer_open();
    b.invoke_label_add();
    assert_eq!(b.get_label_refusal(), W2_L_02_CARD1);
    assert_eq!(b.get_label_added_text(), "");
    assert_eq!(b.get_label_offer_body(), W2_L_01, "the offer stays");
    assert!(!b.get_label_confirming());
}

// ---- FIX-D1 (architect D1, D1b): Create's finish ----

// ---- FIX-D1 (architect D1 ruling, text (4)): Receive warns for an unsaved Minted card ----

/// The fixture's hand-back with key D (its last `verified yes`) `verified no`.
fn handback_d_unchecked() -> String {
    let at = HANDBACK_FIXTURE.rfind("verified yes").unwrap();
    let mut s = HANDBACK_FIXTURE.to_owned();
    s.replace_range(at..at + "verified yes".len(), "verified no");
    s
}

fn card_of(r: &Rig) -> Vec<String> {
    r.app
        .global::<CreateBridge>()
        .get_card()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn tip_reply() -> serde_json::Value {
    serde_json::json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": EXPORT_T, "initialblockdownload": false, "pruned": false,
    })
}

/// The descriptors `api::export` gives for `card`, the Mint's keys as `api::record_plates` makes
/// them, and the Mint's printed seat checks, at the scripted tip.
fn descriptors_of(card: Vec<String>, spy: &Spy) -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, ScriptedIo};
    let mut checks = Vec::new();
    for l in spy.stdout.lock().unwrap().iter() {
        let mut rest = l.as_str();
        while let Some((_, after)) = rest.split_once("`--seat-check ") {
            let v = after.split('`').next().unwrap_or(after);
            if let Ok(a) = mr_codec::seatcheck::parse(v)
                && !checks.contains(&a)
            {
                checks.push(a);
            }
            rest = &after[v.len()..];
        }
    }
    let keys = spy.keys.lock().unwrap().clone();
    big(|| {
        let keys = mr_codec::api::record_plates(card.clone(), keys, MrNetwork::Signet).unwrap();
        let req = ExportRequest {
            card,
            keys: KeyRequest {
                keys,
                ..Default::default()
            },
            seat_checks: mr_codec::api::SeatCheckRequest { seat_check: checks },
            height: Some(324_700),
            time: Some(EXPORT_T as u32),
            ..Default::default()
        };
        let mut io = ScriptedIo::new("");
        let o = mr_codec::api::export(req, MrNetwork::Signet, &mut io);
        o.result
            .unwrap()
            .1
            .into_iter()
            .map(|w| serde_json::json!({ "desc": w.descriptor }))
            .collect()
    })
}

fn button(app: &AppWindow, label: &str) -> Option<i_slint_backend_testing::ElementHandle> {
    use i_slint_backend_testing::{AccessibleRole, ElementHandle};
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
}

/// SP-4 item 3 on Build my own: the button is on First address (step 10), not on step 5, and
/// its ready note and button come after the run checks and watches the Minted card with the
/// Mint request's keys.
#[test]
fn scp_create_finish_bmo_step10() {
    let _ = bmo_to_dashboard();
}

/// C9-1 on Build my own: the finish is on its last step, and at the end of the journey the
/// dashboard shows no explainer (the intro shows once, on Start).
#[test]
fn c69_journey_bmo() {
    let (r, _d) = bmo_to_dashboard();
    assert!(
        !r.app
            .global::<mr_gui::ui::HelpBridge>()
            .get_explainer_open(),
        "no explainer at the end of the journey (the intro shows once, on Start)"
    );
}

fn bmo_to_dashboard() -> (Rig, TempDir) {
    use mr_gui::ui::{RestoreBridge, Route, ShellBridge};
    mr_gui::grid_round::set_settings_dir(Some(
        std::env::temp_dir().join(format!("c69-bmo-settings-{}", std::process::id())),
    ));
    use refugium_node::core::Method;
    let spy = Arc::new(Spy::default());
    let (r, _d) = minted(spy.clone());
    let b = r.app.global::<CreateBridge>();
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(5), "step 5 opens");
    assert!(
        button(&r.app, "Open your Refugium").is_none(),
        "not on step 5"
    );
    common::c69_reach_step9(&r.app, &r.create, &r.sc, &|a| settle(a));
    let finish = button(&r.app, "Open your Refugium").expect("the button on step 10");
    assert_eq!(
        finish.accessible_enabled(),
        Some(false),
        "off until Watching"
    );
    let card = card_of(&r);
    let descs = descriptors_of(card.clone(), &spy);
    let set_id = b.get_set_id().to_string();
    let rn = format!("watch-{}", &set_id[..8]);
    let usable = serde_json::json!({ "walletname": rn, "private_keys_enabled": false,
        "descriptors": true, "scanning": false, "txcount": 0,
        "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } });
    r.sc.reply(Method::GetBlockchainInfo, tip_reply());
    r.sc.reply(Method::ListWallets, serde_json::json!([rn]));
    r.sc.reply(Method::GetWalletInfo, usable.clone());
    r.sc.reply(Method::GetWalletInfo, usable);
    r.sc.reply(
        Method::ListDescriptors,
        serde_json::json!({ "wallet_name": rn, "descriptors": descs }),
    );
    common::c69_tick_first_address(&r.app);
    let until = Instant::now() + Duration::from_secs(60);
    while button(&r.app, "Open your Refugium").and_then(|f| f.accessible_enabled()) != Some(true) {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        assert!(Instant::now() < until, "the ready note did not show");
        std::thread::sleep(Duration::from_millis(5));
    }
    button(&r.app, "Open your Refugium")
        .unwrap()
        .invoke_accessible_default_action();
    let until = Instant::now() + Duration::from_secs(60);
    while r.app.global::<ShellBridge>().get_route() != Route::Dashboard {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        assert!(Instant::now() < until, "the dashboard did not open");
        std::thread::sleep(Duration::from_millis(5));
    }
    let rb = r.app.global::<RestoreBridge>();
    assert_eq!(rb.get_card_text().to_string(), card.join("\n"));
    assert_eq!(rb.get_s6_kind(), 4, "Restore step 6 ended at Watching");
    drop(rb);
    drop(b);
    (r, _d)
}

/// SP-4 item 3 on Build my own: Export again to another folder, after the Mint, writes a new plan
/// and empties the sitting seats' key fields WITHOUT clearing the Minted card
/// (`export_inner`: `refresh_handback` and the new plan's `KeyField::default()`). The finish's
/// plates are still `record_plates` of the keys of the Mint that gave the card, not of the fields.
#[test]
fn scp_create_finish_bmo_keys_survive_export_step10() {
    use mr_gui::ui::{RestoreBridge, Route, ShellBridge};
    use refugium_node::core::Method;
    let spy = Arc::new(Spy::default());
    let (r, _d) = minted(spy.clone());
    let b = r.app.global::<CreateBridge>();
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    let seats_filled = |b: &CreateBridge| b.get_seats().iter().any(|s| !s.key.is_empty());
    assert!(
        seats_filled(&b),
        "the sitting seats' key fields are filled at the Mint"
    );
    assert!(b.invoke_open_step(3), "step 3 opens again");
    assert!(b.get_show_sitting(), "the sitting section shows on step 3");
    assert!(b.get_inputs_enabled(), "its buttons are enabled");
    assert!(b.get_minted(), "moving between steps keeps the card");
    let other = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(other.0.clone()));
    b.invoke_choose_sitting_folder();
    b.invoke_export_plan();
    approve_in_ui(&r);
    assert!(b.get_minted(), "the card stays shown after the new export");
    assert!(!seats_filled(&b), "the new export emptied the key fields");
    common::c69_reach_step9(&r.app, &r.create, &r.sc, &|a| settle(a));
    let finish = button(&r.app, "Open your Refugium").expect("the button on step 10");
    assert_eq!(
        finish.accessible_enabled(),
        Some(false),
        "off until Watching"
    );
    let card = card_of(&r);
    let descs = descriptors_of(card.clone(), &spy);
    let set_id = b.get_set_id().to_string();
    let rn = format!("watch-{}", &set_id[..8]);
    let usable = serde_json::json!({ "walletname": rn, "private_keys_enabled": false,
        "descriptors": true, "scanning": false, "txcount": 0,
        "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } });
    r.sc.reply(Method::GetBlockchainInfo, tip_reply());
    r.sc.reply(Method::ListWallets, serde_json::json!([rn]));
    r.sc.reply(Method::GetWalletInfo, usable.clone());
    r.sc.reply(Method::GetWalletInfo, usable);
    r.sc.reply(
        Method::ListDescriptors,
        serde_json::json!({ "wallet_name": rn, "descriptors": descs }),
    );
    common::c69_tick_first_address(&r.app);
    let until = Instant::now() + Duration::from_secs(60);
    while button(&r.app, "Open your Refugium").and_then(|f| f.accessible_enabled()) != Some(true) {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        assert!(Instant::now() < until, "the ready note did not show");
        std::thread::sleep(Duration::from_millis(5));
    }
    button(&r.app, "Open your Refugium")
        .unwrap()
        .invoke_accessible_default_action();
    let until = Instant::now() + Duration::from_secs(60);
    while r.app.global::<ShellBridge>().get_route() != Route::Dashboard {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        assert!(Instant::now() < until, "the dashboard did not open");
        std::thread::sleep(Duration::from_millis(5));
    }
    let rb = r.app.global::<RestoreBridge>();
    assert_eq!(rb.get_s6_kind(), 4, "Restore step 6 ended at Watching");
}

/// W2-V-07 on Receive for the card Create shows Minted in this window, with no file open
/// (W2-10 "Receive", architect D1 text (4)).
#[test]
fn w2_receive_warns_unsaved() {
    let (r, _d) = minted_with(Arc::new(Spy::default()), &handback_d_unchecked());
    let card = card_of(&r);
    assert!(!card.is_empty(), "a Minted card");
    assert_eq!(
        r.create.receive_warnings(&card),
        ["Plate SEED D is not yet checked; Carol can check it with mr-sitting verify."]
    );
    assert!(
        r.create
            .receive_warnings(&["mk1 another set".to_owned()])
            .is_empty(),
        "a card of another set"
    );
    // Every plate checked: nothing.
    let (r, _d) = minted(Arc::new(Spy::default()));
    assert!(r.create.receive_warnings(&card_of(&r)).is_empty());
}

/// W2-10 "Receive", text (4'): an edit that clears the card from the screen does not end
/// the warning of the card Minted in this window.
#[test]
fn w2_receive_warns_cleared() {
    let (r, _d) = minted_with(Arc::new(Spy::default()), &handback_d_unchecked());
    let card = card_of(&r);
    assert!(!card.is_empty(), "a Minted card");
    r.create.with_model(&r.app, |m| {
        let a = m.people()[0];
        let name = m.person_name(a);
        m.set_person_name(a, &format!("{name}x"));
        m.set_person_name(a, &name);
        assert!(m.minted().is_none(), "the edit cleared the card");
    });
    assert_eq!(
        r.create.receive_warnings(&card),
        ["Plate SEED D is not yet checked; Carol can check it with mr-sitting verify."]
    );
}

/// W2-10 "Receive", text (4'): re-reading the same plan's hand-back (re-written, the same
/// keys and `verified` lines) does not end the warning of the card Minted in this window
/// (rw#145 fold re-review I-1).
#[test]
fn w2_receive_warns_reread() {
    let (r, d) = minted_with(Arc::new(Spy::default()), &handback_d_unchecked());
    let card = card_of(&r);
    let rewritten = handback_d_unchecked().replace("(00000000)", "(11111111)");
    assert_ne!(
        rewritten,
        handback_d_unchecked(),
        "only the made-by build id changes"
    );
    put_hb(&r, &rewritten);
    let b = r.app.global::<CreateBridge>();
    b.invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
    assert_eq!(
        r.create.receive_warnings(&card),
        ["Plate SEED D is not yet checked; Carol can check it with mr-sitting verify."]
    );
}

// ---- The phone wallet's controls, the closing check and spend or watch (phase B) ----------
// Rows `w2_wire_phone_*`: the controls a holder presses exist on the screen (found by their
// accessible labels and pressed through them) and drive the model.

const HOT_KEYS: [&str; 4] = [
    "[7fc514ac/86h/1h/0h]tpubDDGBaz5h4AZkrcUF5YBYqmTxvKDdZV3bqCgW59fmgdbcKLRA1rkCsWg26WawgoBYDXeoNu3NDaLxbbxKoDr5B9NZdqaALfsPRUyn5cqLDg1",
    "[7fc514ac/84h/1h/0h]tpubDCvoHhSAPYRVn5ozh4NB9Ak1PHa2XnRuBSYAkPykEskARouivBtAbT5SC5UTsUKhhom3C6sJPxAxiJtBgwo3RuHCk5tUZowWVWdQTvVbTjY",
    "[7fc514ac/49h/1h/0h]tpubDD1gJWZgci2NPHGNCZdpz8uJJos2K2hSyuLNkkbxm25zGTeKJvCCipPVHMyQXVA81Mknmsgm8XnywXY7iUxZMjfEHJyLpPU3hYCLVqCP863",
    "[7fc514ac/44h/1h/0h]tpubDC6xBU757D6K21qHLnYvDSCszvFcjTXfiBQCVTCuid8WJbss6YoBMhoHUBEB9vMy64eBeP812tTX6rqqAmgusmEbGw6pQHskLUsQbMvWoZk",
];
const ADDRESSES: [(&str, &str); 4] = [
    ("86", "tb1pfirstaddress86"),
    ("84", "tb1qfirstaddress84"),
    ("49", "2NfirstAddress49"),
    ("44", "mfirstAddress44"),
];
const W2_C_01: &str = "Wallet check before any deposit: not yet done.";
const W2_C_05: &str = "Wallet check passed: each seat the sitting's seeds fill on the wallet card holds that seed's key.";
const W2_C_07_HEAD: &str = "Refugium Wallet could not write the closing file ";
const W2_W_01: &str = "The phone wallet's words were shown in the sitting. Where do they go?";
const W2_W_03: &str = "Open the phone wallet app with those words. Which of these does it show as its first receive address?";
const W2_W_05: &str = "Then the app uses another account or address type: set it to one of the four above, or type the words again.";

/// A fake api that gives a card and prints `lines`.
struct CardApi {
    lines: Vec<String>,
}

impl CreateApi for CardApi {
    fn create(
        &self,
        _req: CreateRequest,
        _network: MrNetwork,
        _io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut report = Report::default();
        for l in &self.lines {
            report.line(l.clone());
        }
        Outcome {
            report,
            result: Ok((
                0,
                Some(MintedCard {
                    strings: vec!["mr1cardone".to_owned(), "mr1cardtwo".to_owned()],
                    set_id: "881b843e8775d317".into(),
                    digest: "0000000000000003".into(),
                }),
            )),
        }
    }
}

/// What `create` prints for a phone wallet: the cheap wallet's addresses, then K16's line.
fn hot_lines() -> Vec<String> {
    let keys: String = HOT_KEYS.iter().map(|k| format!(" \"{k}\"")).collect();
    let addrs: Vec<String> = ADDRESSES
        .iter()
        .map(|(n, a)| format!("{a} (BIP {n})"))
        .collect();
    vec![
        "cheap hot wallet hot child B/12/3: tr(...)".to_owned(),
        format!("  first receive address of account 0: {}", addrs.join(", ")),
        format!(
            "before the first deposit, check hot child 12-word 3's parentage: `mr verify MR1_CARD --network signet --seeds - --keys \"KEY_1\" \"KEY_2\" --hot-record B/12/3 --hot-key{keys} --hot-parent-passphrase no --hot-parent-fp 9a6a2580 --first-hot-child B` (MR1_CARD this card)"
        ),
    ]
}

/// Alice's phone wallet answered Yes through the model, the plan exported to a folder; the
/// hand-back written (with a `hot` block when `hot`) but not read.
fn phone_exported(hot: bool) -> (Rig, TempDir, PathBuf) {
    use mr_codec::sitting::{handback, plan};
    let r = rig_with_example(Platform::Other);
    assert!(r.create.with_model(&r.app, |m| m.set_phone_wallet(true)));
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    r.app.global::<CreateBridge>().invoke_export_plan();
    approve_in_ui(&r);
    assert!(r.app.global::<CreateBridge>().get_sitting_exported());
    let (bytes, path) = r.create.with_model(&r.app, |m| {
        (
            m.exported_plan().unwrap().to_vec(),
            m.sit_command().unwrap().hand_back,
        )
    });
    let letter = match plan::parse(&bytes).unwrap().hot.unwrap().parent {
        plan::HotParent::Letter { letter, .. } => letter,
        plan::HotParent::Brought { .. } => panic!("a drawn parent"),
    };
    let mut h = handback::parse(handback_for(&bytes, &[]).as_bytes()).unwrap();
    h.hot = hot.then(|| handback::Hot {
        letter,
        words: 24,
        index: 5,
        word1: "L".to_owned(),
        parent_passphrase: false,
        seat: None,
        keys: HOT_KEYS.map(str::to_owned).to_vec(),
        verified: Some(true),
    });
    put_hb(&r, &String::from_utf8(handback::write(&h)).unwrap());
    (r, d, path)
}

/// The hand-back read through the screen's button.
fn read_it(r: &Rig) {
    r.app.global::<CreateBridge>().invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
}

/// Mint through the model with `lines` printed; a node a Connect gave Synced.
fn mint_lines(r: &Rig, lines: Vec<String>) {
    use refugium_node::core::Method;
    let info = serde_json::json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": 1_790_986_000u64,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(1_790_986_000, Method::GetBlockchainInfo, info.clone());
    let cookie = || PathBuf::from("/nonexistent/signet/.cookie");
    let mut node = refugium_node::node::Node::new(refugium_node::node::Network::signet(), cookie());
    node.connect_with(&sc.factory(), &FixedClock(1_790_986_000), &cookie)
        .unwrap();
    sc.reply(Method::GetBlockchainInfo, info);
    r.create.with_model(&r.app, |m| {
        m.set_sibling_tick(true);
        let mut core = sc.clone();
        let api = CardApi { lines };
        big(|| m.mint(&mut node, &mut core, &FixedClock(1_790_986_000), &api)).unwrap();
        assert!(m.minted().is_some(), "a card");
    });
}

/// Press the control with this accessible label (it must be on the screen).
fn press(r: &Rig, label: &str) {
    common::by_label(&r.app, label).invoke_accessible_default_action();
    settle(&r.app);
}

/// The closing-out file `pass` for the exported plan.
fn write_i9(r: &Rig, pass: bool) {
    use mr_codec::sitting::{closing, plan};
    let (bytes, (cin, out)) = r.create.with_model(&r.app, |m| {
        (
            m.exported_plan().unwrap().to_vec(),
            m.sit_command().unwrap().closing.unwrap(),
        )
    });
    let c = closing::ClosingOut {
        network: "signet".to_owned(),
        plan_id: plan::parse(&bytes).unwrap().plan_id,
        plan_sha256: sha_hex(&bytes),
        closing_in_sha256: sha_hex(&std::fs::read(cin).unwrap()),
        pass,
    };
    std::fs::write(out, closing::write_i9(&c)).unwrap();
}

#[test]
fn w2_wire_phone_question() {
    use common::{has_label, shows_line};
    let r = rig_with_example(Platform::Linux);
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(r.app.global::<CreateBridge>().invoke_open_step(4));
    let sec = |r: &Rig| r.create.with_model(&r.app, |m| m.phone_section().unwrap());
    // The answer: No is chosen; Yes is on the screen and opens the rest.
    assert!(has_label(&r.app, "Phone wallet: No"));
    assert!(!has_label(&r.app, "Words: 12 words"), "nothing before Yes");
    press(&r, "Phone wallet: Yes");
    let s = sec(&r);
    assert!(s.on);
    assert!(shows_line(&r.app, &s.hint));
    // Words: 24 is chosen; 12 is pressed.
    assert!(s.words.iter().any(|w| w.id == 24 && w.chosen));
    press(&r, "Words: 12 words");
    assert!(sec(&r).words.iter().any(|w| w.id == 12 && w.chosen));
    // Whose: Bob is pressed; his seed is the parent.
    let bob = s.whose.iter().find(|p| !p.chosen).unwrap().clone();
    press(&r, &format!("Whose: {}", bob.label));
    let s = sec(&r);
    assert!(s.whose.iter().any(|p| p.id == bob.id && p.chosen));
    let parent = s.parents.iter().find(|p| p.chosen).unwrap();
    assert!(has_label(
        &r.app,
        &format!("From which seed: {}", parent.label)
    ));
    // No: the rest goes.
    press(&r, "Phone wallet: No");
    assert!(!sec(&r).on);
    assert!(!has_label(&r.app, "Words: 12 words"));
}

#[test]
fn w2_wire_phone_notice() {
    use common::{has_label, shows_line};
    let (r, _d, _p) = phone_exported(false);
    read_it(&r);
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(r.app.global::<CreateBridge>().invoke_open_step(4));
    let n = r.create.with_model(&r.app, |m| m.phone_notice().unwrap());
    assert!(shows_line(&r.app, &n.text));
    assert!(has_label(&r.app, "Make the card without a phone wallet"));
    press(&r, "Make the card without a phone wallet");
    let n = r.create.with_model(&r.app, |m| m.phone_notice().unwrap());
    assert_eq!(n.action, None);
    assert!(shows_line(&r.app, &n.text));
    assert!(!has_label(&r.app, "Make the card without a phone wallet"));
}

#[test]
fn w2_wire_phone_closing_and_watch() {
    use common::{has_label, shows_line};
    let (r, d, _p) = phone_exported(true);
    read_it(&r);
    mint_lines(&r, hot_lines());
    let b = r.app.global::<CreateBridge>();
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(5));
    // W2-C-01 and W2-C-02 with "Read the closing result"; no spend or watch yet.
    let v = r.create.with_model(&r.app, |m| m.closing_view().unwrap());
    assert_eq!(v.lines[0], W2_C_01);
    assert!(
        v.lines.iter().all(|l| shows_line(&r.app, l)),
        "{:?}",
        v.lines
    );
    assert!(has_label(&r.app, "Read the closing result"));
    assert!(!has_label(&r.app, "Watch only; my phone spends"));
    // No result file yet: W2-C-03 shows under it.
    press(&r, "Read the closing result");
    let v = r.create.with_model(&r.app, |m| m.closing_view().unwrap());
    assert_eq!(v.lines.len(), 3);
    assert!(
        v.lines.iter().all(|l| shows_line(&r.app, l)),
        "{:?}",
        v.lines
    );
    // A passing result: W2-C-05, W2-W-01 and the two radios, Spend disabled with its reason.
    assert!(!b.get_closing_pass(), "no pass glyph before the result");
    write_i9(&r, true);
    press(&r, "Read the closing result");
    assert!(shows_line(&r.app, W2_C_05));
    // walk1205_p5: the passed check wears the pass glyph, not the warning triangle.
    assert!(b.get_closing_pass());
    assert!(!has_label(&r.app, "Read the closing result"));
    assert!(shows_line(&r.app, W2_W_01));
    let spend = common::by_label(&r.app, "Spend from this computer");
    assert_eq!(spend.accessible_enabled(), Some(false));
    assert!(
        spend
            .accessible_description()
            .is_some_and(|x| !x.is_empty())
    );
    assert!(!r.create.with_model(&r.app, |m| m.exchange_complete()));
    // Watch only: W2-W-03 and the four accounts, then None of these.
    press(&r, "Watch only; my phone spends");
    assert!(shows_line(&r.app, W2_W_03));
    for (n, a) in ADDRESSES {
        assert!(has_label(&r.app, &format!("BIP {n}: {a}")), "BIP {n}");
    }
    press(&r, "None of these");
    assert!(shows_line(&r.app, W2_W_05));
    assert!(!r.create.with_model(&r.app, |m| m.exchange_complete()));
    press(&r, "BIP 84: tb1qfirstaddress84");
    assert!(shows_line(
        &r.app,
        "Watching the phone wallet: its first address matches BIP 84."
    ));
    assert!(!shows_line(&r.app, W2_W_05));
    assert!(r.create.with_model(&r.app, |m| m.exchange_complete()));
    // Step 6 shows the result too, not the choice.
    assert!(b.invoke_open_step(6));
    assert!(shows_line(&r.app, W2_C_05));
    assert!(b.get_closing_pass(), "step 6 shows the pass glyph too");
    drop(d);
}

/// SP-4 item 3 (T-EN-03): on step 6 of a card with a phone wallet, "Open your Refugium" is
/// disabled with T-EN-03 until the exchange is complete; pressing it while disabled runs
/// nothing (no Core call); once complete it is enabled.
#[test]
fn w2_finish_waits_for_exchange_wired() {
    use common::shows_line;
    let (r, d, _p) = phone_exported(true);
    read_it(&r);
    mint_lines(&r, hot_lines());
    let b = r.app.global::<CreateBridge>();
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    let t_en_03 = "Open your Refugium waits for the phone wallet check to pass and for your answer about where its words go.";
    // Before the exchange is complete the later steps stay shut: First address cannot open.
    let last = r.create.with_model(&r.app, |m| m.first_late_step() + 3);
    assert!(
        !b.invoke_open_step(i32::from(last)),
        "the last step is shut"
    );
    let before = r.sc.calls().len();
    b.invoke_open_refugium();
    settle(&r.app);
    assert_eq!(r.sc.calls().len(), before, "the handler itself refuses");
    assert!(
        !r.restore
            .with_model(|m| m.held() || m.finish_note().is_some()),
        "Restore was given no inputs"
    );
    // Complete the exchange: pass, Watch only, an account.
    assert!(b.invoke_open_step(5));
    write_i9(&r, true);
    press(&r, "Read the closing result");
    press(&r, "Watch only; my phone spends");
    press(&r, "BIP 84: tb1qfirstaddress84");
    assert!(r.create.with_model(&r.app, |m| m.exchange_complete()));
    assert!(!shows_line(&r.app, t_en_03), "T-EN-03 gone");
    assert!(
        r.create.with_model(&r.app, |m| m.exchange_complete()),
        "the exchange is complete"
    );
    drop(d);
}

#[test]
fn w2_wire_phone_closing_write_again() {
    use common::{has_label, shows_line};
    use std::os::unix::fs::PermissionsExt;
    let (r, d, _p) = phone_exported(true);
    read_it(&r);
    // The folder cannot be written: Mint's card stands, W2-C-07 shows with its action.
    std::fs::set_permissions(&d.0, std::fs::Permissions::from_mode(0o555)).unwrap();
    mint_lines(&r, hot_lines());
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(r.app.global::<CreateBridge>().invoke_open_step(5));
    let v = r.create.with_model(&r.app, |m| m.closing_view().unwrap());
    assert!(v.lines[1].starts_with(W2_C_07_HEAD), "{:?}", v.lines);
    assert!(shows_line(&r.app, &v.lines[1]));
    assert!(has_label(&r.app, "Write the closing file again"));
    assert!(!has_label(&r.app, "Read the closing result"));
    std::fs::set_permissions(&d.0, std::fs::Permissions::from_mode(0o755)).unwrap();
    press(&r, "Write the closing file again");
    assert!(has_label(&r.app, "Read the closing result"));
    assert!(!has_label(&r.app, "Write the closing file again"));
}

// ---- H-12: the hand-back is read on its own when it appears ---------------------------

use mr_gui::ui::{Route, ShellBridge};

/// Run the event loop until `done` holds or `secs` pass; true when `done` held.
fn run_until(app: &AppWindow, secs: u64, done: impl Fn(&AppWindow) -> bool + 'static) -> bool {
    let weak = app.as_weak();
    let done = Rc::new(done);
    let inner = done.clone();
    let deadline = Instant::now() + Duration::from_secs(secs);
    let t = Timer::default();
    t.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        let ok = weak.upgrade().is_some_and(|a| inner(&a));
        if ok || Instant::now() > deadline {
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    t.stop();
    done(app)
}

fn read_shown(a: &AppWindow) -> bool {
    // RW-2: a result read stops at the compare note until the holder confirms it.
    a.global::<CreateBridge>().get_handback_notice().row_count() > 0
        || a.global::<CreateBridge>().get_handback_refusal().as_str() == RESULT_CHECK_ASK
}

/// RW-2: where the sitting's result file lands (the approval's, spec 3.3.1).
fn hb_path(r: &Rig) -> PathBuf {
    r.create
        .with_model(&r.app, |m| m.offline_return_path().unwrap())
}

const RESULT_CHECK_ASK: &str = "The wallet from the offline sitting is here and matches this approval. Compare its result check with the one on the offline sitting's last screen.";

/// RW-2: a result read that stops at the compare note (RESULT_CHECK_ASK) is confirmed, as the
/// holder presses "The result check matches"; the callback reads again.
fn confirm_if_asked(r: &Rig) {
    let b = r.app.global::<CreateBridge>();
    if b.get_handback_refusal().as_str() == RESULT_CHECK_ASK {
        b.set_handback_refusal("".into());
        b.invoke_confirm_result_check();
        settle(&r.app);
    }
}

/// RW-2: the sitting's v2 result for hand-back `text`, written where the model looks for it.
fn put_hb(r: &Rig, text: &str) {
    let a = r
        .create
        .with_model(&r.app, |m| m.retained_offline_approval().cloned().unwrap());
    std::fs::write(hb_path(r), common::result_for(&a, text).to_string()).unwrap();
}

fn on_create(r: &Rig) {
    r.app
        .global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    assert!(r.app.global::<CreateBridge>().invoke_open_step(4));
}

/// PORT w2_wire_autoread_reads_when_appears: the result is read on its own; the import makes
/// the card and the page moves to step 6 (3.3.1: the walk starts); Back to step 4 stays there.
#[test]
fn w2_wire_autoread_reads_when_appears() {
    let (r, _d) = exported();
    on_create(&r);
    let b = r.app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    assert!(!run_until(&r.app, 2, read_shown), "nothing to read yet");
    assert_eq!(b.get_step(), 4);
    put_hb(&r, HANDBACK_FIXTURE);
    assert!(run_until(&r.app, 8, read_shown), "read on its own");
    confirm_if_asked(&r);
    settle(&r.app);
    assert_eq!(
        texts(b.get_handback_notice()),
        [(W2_HB_05.to_owned(), false)]
    );
    assert_eq!(b.get_handback_refusal(), "");
    assert!(b.get_seats().iter().all(|s| s.key_readonly));
    assert_eq!(b.get_step(), 6);
    assert!(b.get_minted(), "the import made the card");
    assert!(b.invoke_open_step(4));
    settle(&r.app);
    assert_eq!(b.get_step(), 4, "Back stays on the seed page");
}

#[test]
fn w2_wire_autoread_waits_while_guide_open() {
    // An export armed the watch (Continue), then an unchanged re-export opens the guide
    // again: no hand-back may be read before the helper is launched.
    let (r, d) = exported();
    on_create(&r);
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    put_hb(&r, HANDBACK_FIXTURE);
    assert!(
        !run_until(&r.app, 3, read_shown),
        "no read while the guide is open"
    );
    assert!(b.get_sitting_guide_open());
    // Continue arms the watch again, and the file already there is read.
    approve_in_ui(&r);
    assert!(
        run_until(&r.app, 8, read_shown),
        "read after Continue arms the watch"
    );
    confirm_if_asked(&r);
    settle(&r.app);
    assert_eq!(
        texts(b.get_handback_notice()),
        [(W2_HB_05.to_owned(), false)]
    );
}

/// PORT w2_wire_autoread_bad_file_once: the refused file is not read again. Redraws (the
/// autosave of the exported fixture) restore the stored refusal, so the bridge property cannot
/// show a second read; instead the file is made unreadable with its size and mtime unchanged:
/// a second read would refuse with a different text.
#[test]
fn w2_wire_autoread_bad_file_once() {
    use std::os::unix::fs::PermissionsExt;
    let (r, _d) = exported();
    on_create(&r);
    let b = r.app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    let p = hb_path(&r);
    std::fs::write(&p, "not a hand-back\n").unwrap();
    assert!(
        run_until(&r.app, 8, |a| !a
            .global::<CreateBridge>()
            .get_handback_refusal()
            .is_empty()),
        "the failure text shows"
    );
    let shown = b.get_handback_refusal().to_string();
    assert_eq!(b.get_step(), 4);
    assert_eq!(shown, "Expected the complete offline result JSON file.");
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        std::fs::read(&p).is_err(),
        "the probe needs a file this user cannot read (not root)"
    );
    run_until(&r.app, 3, |_| false);
    assert_eq!(b.get_handback_refusal().to_string(), shown, "not read again");
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
    // A changed file is read again.
    put_hb(&r, HANDBACK_FIXTURE);
    assert!(run_until(&r.app, 8, read_shown), "the changed file is read");
    confirm_if_asked(&r);
    settle(&r.app);
    assert_eq!(b.get_handback_refusal(), "");
}

#[test]
fn w2_wire_autoread_button_first() {
    let (r, d) = exported();
    on_create(&r);
    let b = r.app.global::<CreateBridge>();
    put_hb(&r, HANDBACK_FIXTURE);
    b.invoke_read_handback();
    settle(&r.app);
    confirm_if_asked(&r);
    assert!(read_shown(&r.app));
    // A second read of a now-bad file would refuse and show text: it does not happen.
    assert!(b.invoke_open_step(4));
    std::fs::write(hb_path(&r), "not a hand-back\n").unwrap();
    assert!(!run_until(&r.app, 3, |a| !a
        .global::<CreateBridge>()
        .get_handback_refusal()
        .is_empty()));
    assert!(read_shown(&r.app));
}

#[test]
fn w2_wire_autoread_new_export_new_path() {
    let (r, d) = exported();
    on_create(&r);
    let old_path = hb_path(&r);
    let b = r.app.global::<CreateBridge>();
    let d2 = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d2.0.clone()));
    b.invoke_choose_sitting_folder();
    b.invoke_export_plan();
    approve_in_ui(&r);
    assert!(b.get_sitting_exported());
    let _ = &d;
    std::fs::write(&old_path, "stale").unwrap();
    assert!(
        !run_until(&r.app, 3, read_shown),
        "the old folder is not watched"
    );
    put_hb(&r, HANDBACK_FIXTURE);
    assert!(run_until(&r.app, 8, read_shown), "the new folder is");
    confirm_if_asked(&r);
}

#[test]
fn w2_wire_autoread_waits_off_create() {
    let (r, d) = exported();
    r.app.global::<ShellBridge>().invoke_navigate(Route::Node);
    put_hb(&r, HANDBACK_FIXTURE);
    assert!(!run_until(&r.app, 3, read_shown), "not on Create: no read");
    on_create(&r);
    assert!(run_until(&r.app, 8, read_shown), "back on Create: read");
    confirm_if_asked(&r);
}

#[test]
fn w2_wire_autoread_waits_while_hidden() {
    let (r, d) = exported();
    on_create(&r);
    r.create.with_model(&r.app, |m| {
        m.type_keys_by_hand();
    });
    settle(&r.app);
    let b = r.app.global::<CreateBridge>();
    assert!(!b.get_sitting_exported(), "section hidden: no read button");
    put_hb(&r, HANDBACK_FIXTURE);
    run_until(&r.app, 3, read_shown);
    // Show the section again: an unseen read would have left the stale line (W2-HB-06).
    r.create.with_model(&r.app, |m| {
        m.keys_by_sitting();
    });
    settle(&r.app);
    assert!(b.get_sitting_exported());
    assert_eq!(
        b.get_sitting_stale(),
        "",
        "read while the section was hidden"
    );
}

// ---- H-4 (host walk 2026-11-20): a chooser never blocks the UI event loop -----------------

/// A picker whose chooser stays open until the test answers it. Each call counts.
struct HeldPicker {
    rx: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Option<PathBuf>>>>,
    calls: Arc<std::sync::atomic::AtomicUsize>,
}

/// What a held-chooser run saw.
struct Held {
    ticks_at_release: usize,
    /// The longest a press of the button held the event loop before returning, in ms.
    longest_press_ms: usize,
    enabled_while_open: Option<bool>,
    calls: usize,
}

impl Held {
    /// A press only opens the chooser and returns. The turn count cannot show a press that
    /// held the loop (the turns resume afterwards), so the press itself is timed; the bound is
    /// 50 times what a press that opens a thread needs, so machine load does not reach it.
    fn assert_press_returned(&self) {
        assert!(
            self.longest_press_ms < 1000,
            "a press held the event loop for {} ms while the chooser opened",
            self.longest_press_ms
        );
    }
}

/// Press `button` from inside the event loop with a chooser that stays open while a 20 ms
/// timer counts the event-loop turns; the button is pressed again on the third turn, and
/// only then does the chooser answer `answer`.
fn run_held(r: &Rig, button: &'static str, answer: Option<PathBuf>) -> Held {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // The route and the step, as a holder opens them.
    if common::has_label(&r.app, "Return to your work") {
        common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    }
    assert!(
        r.app.global::<CreateBridge>().invoke_open_step(if button == "file" { 5 } else { 4 }),
        "the button's step opens"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    r.create
        .set_picker(Rc::new(HeldPicker::new(rx, calls.clone())));
    let ticks = Arc::new(AtomicUsize::new(0));
    let at_release = Arc::new(AtomicUsize::new(usize::MAX));
    let enabled = Rc::new(RefCell::new(None));
    let weak = r.app.as_weak();
    let (t2, en2, rel2) = (ticks.clone(), enabled.clone(), at_release.clone());
    let worst = Arc::new(AtomicUsize::new(0));
    let worst2 = worst.clone();
    let mut answer = Some(answer);
    let started = Instant::now();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        let Some(app) = weak.upgrade() else { return };
        let n = t2.fetch_add(1, Ordering::SeqCst);
        let b = app.global::<CreateBridge>();
        let press = |b: &CreateBridge| {
            let t = Instant::now();
            match button {
                "folder" => b.invoke_choose_sitting_folder(),
                "export" => b.invoke_export_plan(),
                _ => b.invoke_read_handback_other(),
            }
            worst2.fetch_max(t.elapsed().as_millis() as usize, Ordering::SeqCst);
        };
        if n == 0 {
            press(&b);
        } else if n == 3 {
            let label = match button {
                "folder" => "Choose the sitting folder…",
                "export" => "Export the plan and start the sitting",
                _ => "Read the sitting's result from a file…",
            };
            *en2.borrow_mut() = common::by_label(&app, label).accessible_enabled();
            press(&b);
            // The chooser stays open until the second press has been refused, however
            // slowly the turns come; counting turns, not milliseconds, keeps this
            // independent of machine load.
            rel2.store(n + 1, Ordering::SeqCst);
            if let Some(a) = answer.take() {
                let _ = tx.send(a);
            }
        }
        if n >= 60 || started.elapsed() > Duration::from_secs(30) {
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    timer.stop();
    settle(&r.app);
    let seen = *enabled.borrow();
    Held {
        ticks_at_release: at_release.load(Ordering::SeqCst),
        longest_press_ms: worst.load(Ordering::SeqCst),
        enabled_while_open: seen,
        calls: calls.load(Ordering::SeqCst),
    }
}

#[test]
fn h4_folder_button_keeps_event_loop_running() {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    let h = run_held(&r, "folder", Some(d.0.clone()));
    assert!(
        h.ticks_at_release >= 3,
        "the event loop stopped while the chooser was open: {} turns",
        h.ticks_at_release
    );
    h.assert_press_returned();
    assert_eq!(h.enabled_while_open, Some(false), "the button waits");
    assert_eq!(h.calls, 1, "a second chooser opened");
    r.create.with_model(&r.app, |m| {
        assert_eq!(m.sitting_folder(), Some(d.0.as_path()));
    });
}

#[test]
fn h4_export_keeps_event_loop_running() {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    let h = run_held(&r, "export", Some(d.0.clone()));
    assert!(
        h.ticks_at_release >= 3,
        "the event loop stopped while the chooser was open: {} turns",
        h.ticks_at_release
    );
    h.assert_press_returned();
    assert_eq!(h.enabled_while_open, Some(false), "the button waits");
    assert_eq!(h.calls, 1, "a second chooser opened");
    assert!(
        plan_files(&d.0).is_empty(),
        "RW-2: export writes no text plan: {:?}",
        plan_files(&d.0)
    );
    assert!(r.app.global::<CreateBridge>().get_sitting_exported());
}

#[test]
fn h4_handback_file_keeps_event_loop_running() {
    let (r, _d) = exported();
    let other = TempDir::new();
    let f = other.0.join("brought-from-elsewhere.txt");
    let a = r
        .create
        .with_model(&r.app, |m| m.retained_offline_approval().cloned().unwrap());
    std::fs::write(&f, common::result_for(&a, HANDBACK_FIXTURE).to_string()).unwrap();
    let h = run_held(&r, "file", Some(f));
    confirm_if_asked(&r);
    assert!(
        h.ticks_at_release >= 3,
        "the event loop stopped while the chooser was open: {} turns",
        h.ticks_at_release
    );
    h.assert_press_returned();
    assert_eq!(h.enabled_while_open, Some(false), "the button waits");
    assert_eq!(h.calls, 1, "a second chooser opened");
    let b = r.app.global::<CreateBridge>();
    assert_eq!(
        texts(b.get_handback_notice()),
        [(W2_HB_05.to_owned(), false)]
    );
}

#[test]
fn h4_cancelled_chooser_changes_nothing() {
    let r = rig_with_example(Platform::Other);
    let h = run_held(&r, "export", None);
    assert!(h.ticks_at_release >= 3, "{}", h.ticks_at_release);
    h.assert_press_returned();
    assert!(!r.app.global::<CreateBridge>().get_sitting_exported());
    // The chooser is closed again: the button works.
    let d = TempDir::new();
    let h = run_held(&r, "folder", Some(d.0.clone()));
    assert_eq!(h.calls, 1);
    r.create.with_model(&r.app, |m| {
        assert_eq!(m.sitting_folder(), Some(d.0.as_path()));
    });
}

impl HeldPicker {
    fn new(
        rx: std::sync::mpsc::Receiver<Option<PathBuf>>,
        calls: Arc<std::sync::atomic::AtomicUsize>,
    ) -> HeldPicker {
        HeldPicker {
            rx: std::sync::Mutex::new(Some(rx)),
            calls,
        }
    }

    /// Open the chooser: it answers `reply` from its own thread once the test releases it
    /// (at most 30 s).
    fn open(&self, reply: PickReply) {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let Some(rx) = self.rx.lock().unwrap().take() else {
            reply(None);
            return;
        };
        std::thread::spawn(move || {
            reply(rx.recv_timeout(Duration::from_secs(30)).ok().flatten());
        });
    }
}

impl Picker for HeldPicker {
    fn pick_folder(&self, _start: Option<&Path>, reply: PickReply) {
        self.open(reply);
    }
    fn pick_file(&self, _start: Option<&Path>, reply: PickReply) {
        self.open(reply);
    }
}
fn run_held_leaving(r: &Rig, button: &'static str, answer: Option<PathBuf>) -> Held {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // The route and the step, as a holder opens them.
    if common::has_label(&r.app, "Return to your work") {
        common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    }
    assert!(
        r.app.global::<CreateBridge>().invoke_open_step(4),
        "step 4 opens"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    r.create
        .set_picker(Rc::new(HeldPicker::new(rx, calls.clone())));
    let ticks = Arc::new(AtomicUsize::new(0));
    let at_release = Arc::new(AtomicUsize::new(usize::MAX));
    {
        let (ticks, at_release) = (ticks.clone(), at_release.clone());
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            at_release.store(ticks.load(Ordering::SeqCst), Ordering::SeqCst);
            let _ = tx.send(answer);
        });
    }
    let enabled = Rc::new(RefCell::new(None));
    let weak = r.app.as_weak();
    let (t2, en2) = (ticks.clone(), enabled.clone());
    let started = Instant::now();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        let Some(app) = weak.upgrade() else { return };
        let n = t2.fetch_add(1, Ordering::SeqCst);
        let b = app.global::<CreateBridge>();
        let press = |b: &CreateBridge| match button {
            "folder" => b.invoke_choose_sitting_folder(),
            "export" => b.invoke_export_plan(),
            _ => b.invoke_read_handback_other(),
        };
        if n == 0 {
            press(&b);
        } else if n == 1 {
            let _ = b.invoke_open_step(1);
        } else if n == 3 {
            let label = match button {
                "folder" => "Choose the sitting folder…",
                "export" => "Export the plan and start the sitting",
                _ => "Read the sitting's result from a file…",
            };
            let _ = (label, &en2);
            press(&b);
        }
        if started.elapsed() > Duration::from_millis(1200) {
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    timer.stop();
    settle(&r.app);
    let seen = *enabled.borrow();
    Held {
        ticks_at_release: at_release.load(Ordering::SeqCst),
        longest_press_ms: 0,
        enabled_while_open: seen,
        calls: calls.load(Ordering::SeqCst),
    }
}

#[test]
fn h4_export_answer_after_leaving_step_does_nothing() {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    let _ = run_held_leaving(&r, "export", Some(d.0.clone()));
    assert!(
        plan_files(&d.0).is_empty(),
        "an export ran after its screen was left: {:?}",
        plan_files(&d.0)
    );
}

/// SP-4 item 3 (architect rw161 I-2): taking the phone-wallet answer back ("None of these")
/// after "Open your Refugium" releases what the finish gave Restore, as a new Mint does: the
/// step 6 items under the button go and its Check or run goes on to nothing.
#[test]
fn w2_finish_released_when_exchange_taken_back() {
    use mr_gui::ui::RestoreBridge;
    let (r, d, _p) = phone_exported(true);
    let spy = Arc::new(Spy::default());
    r.create.set_api(spy.clone());
    read_it(&r);
    real_mint(&r, &spy);
    let b = r.app.global::<CreateBridge>();
    common::by_label(&r.app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(5));
    write_i9(&r, true);
    press(&r, "Read the closing result");
    press(&r, "Watch only; my phone spends");
    b.invoke_choose_account(1);
    settle(&r.app);
    assert!(
        r.create.with_model(&r.app, |m| m.exchange_complete()),
        "BIP 84 kept"
    );
    common::c69_reach_step9(&r.app, &r.create, &r.sc, &|a| settle(a));
    common::c69_tick_first_address(&r.app);
    settle(&r.app);
    let rb = r.app.global::<RestoreBridge>();
    assert!(rb.get_finish_shown(), "the finish gave Restore its inputs");
    assert_eq!(
        rb.get_finish_note().as_str(),
        "",
        "no refusal: Restore holds the inputs"
    );
    assert!(b.invoke_open_step(5));
    press(&r, "None of these");
    assert!(!r.create.with_model(&r.app, |m| m.exchange_complete()));
    assert!(
        !rb.get_finish_shown(),
        "taking the answer back releases them"
    );
    assert_ne!(r.app.global::<ShellBridge>().get_route(), Route::Dashboard);
    drop(d);
}

/// Mint through the model with the real api (spied); a node a Connect gave Synced.
fn real_mint(r: &Rig, spy: &Arc<Spy>) {
    use refugium_node::core::Method;
    let info = serde_json::json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": 1_790_986_000u64,
        "mediantime": 1_790_985_000u64, "initialblockdownload": false,
        "pruned": false, "signet_challenge": "512103ad",
    });
    let sc = ScriptedCore::new().synced_but(1_790_986_000, Method::GetBlockchainInfo, info.clone());
    let cookie = || PathBuf::from("/nonexistent/signet/.cookie");
    let mut node = refugium_node::node::Node::new(refugium_node::node::Network::signet(), cookie());
    node.connect_with(&sc.factory(), &FixedClock(1_790_986_000), &cookie)
        .unwrap();
    sc.reply(Method::GetBlockchainInfo, info);
    r.create.with_model(&r.app, |m| {
        m.set_sibling_tick(true);
        let mut core = sc.clone();
        let out = big(|| {
            m.mint(
                &mut node,
                &mut core,
                &FixedClock(1_790_986_000),
                spy.as_ref(),
            )
        });
        assert!(
            m.minted().is_some(),
            "a card: {out:?} {:?}",
            m.mint_shown().map(|s| s.panel().copy_all())
        );
    });
}

#[test]
fn walk1205_p3_guide_legend_names_each_token_and_no_name_reaches_the_plan() {
    let r = rig_with_example(Platform::Linux);
    let (d, stubs) = (TempDir::new(), TempDir::new());
    script(&stubs.0, "x-terminal-emulator", TERMINAL);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env(&stubs.0));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    assert_eq!(
        b.get_sitting_legend(),
        "In the sitting, people are named by role: creator is Alice, cosigner1 is Bob, heir1 is Carol."
    );
    let plan = String::from_utf8(
        r.create
            .with_model(&r.app, |m| m.exported_plan().unwrap().to_vec()),
    )
    .unwrap();
    for name in ["Alice", "Bob", "Carol"] {
        assert!(!plan.contains(name), "the plan file holds {name}");
    }
}

fn peak_rss_kib() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    let l = s.lines().find(|l| l.starts_with("VmHWM:")).unwrap();
    l.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[test]
fn rwa3_handback_read_is_bounded() {
    let (r, _d) = exported();
    let other = TempDir::new();
    let f = other.0.join("huge.txt");
    let h = std::fs::File::create(&f).unwrap();
    h.set_len(1 << 30).unwrap(); // 1 GiB sparse file of zeros
    drop(h);
    r.picker.files.borrow_mut().extend([Some(f)]);
    let b = r.app.global::<CreateBridge>();
    let before = peak_rss_kib();
    b.invoke_read_handback_other();
    settle(&r.app);
    let grew = peak_rss_kib().saturating_sub(before);
    assert!(
        grew < 64 * 1024,
        "reading a 1 GiB file grew peak RSS by {} MiB",
        grew / 1024
    );
    assert_eq!(texts(b.get_handback_notice()), []);
    let refusal = b.get_handback_refusal().to_string();
    assert!(
        refusal.contains("file is larger than 1,048,576 bytes"),
        "W2-HB-01 names the size: {refusal}"
    );
}

#[cfg(target_os = "linux")]
mod fresh;

#[test]
fn offline_approval_uses_the_reviewed_chain_reference_and_keeps_private_input_off_the_desktop() {
    let r = rig_with_example(Platform::Other);
    r.app
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 720.0));
    let visible_action = |label: &str| {
        settle(&r.app);
        let button = common::by_label(&r.app, label);
        let top = button.absolute_position().y;
        assert!(
            top >= 0.0 && top + button.size().height <= 720.0,
            "{label} at {top}"
        );
    };
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    let assert_view = |diagram: bool| {
        settle(&r.app);
        assert_eq!(
            common::has_label(
                &r.app,
                "Seed family tree and public key connections for your plan. Choose View as text for the full relationships."
            ),
            diagram
        );
        assert_eq!(
            common::has_label(&r.app, "Your seeds, keys and refuges"),
            !diagram
        );
    };
    assert_view(true);
    visible_action("Next");
    assert!(!b.get_sibling());
    assert!(
        !b.get_offline_height().is_empty(),
        "the synced node's tip is filled in"
    );
    common::by_label(&r.app, "Next").invoke_accessible_default_action();
    assert!(
        !b.get_offline_review().is_empty(),
        "{}",
        b.get_offline_message()
    );
    let check_review = || {
        let scroll = |delta_y| {
            r.app
                .window()
                .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                    position: slint::LogicalPosition::new(640.0, 360.0),
                    delta_x: 0.0,
                    delta_y,
                });
            settle(&r.app);
        };
        let review = b.get_offline_review();
        for _ in 0..30 {
            if common::has_label(&r.app, review.as_str()) {
                break;
            }
            scroll(-100.0);
        }
        assert!(
            common::has_label(&r.app, review.as_str()),
            "approval details reachable by scrolling"
        );
        scroll(10000.0);
    };
    visible_action("Approve and start sitting");
    assert_view(true);
    common::by_label(&r.app, "View as text").invoke_accessible_default_action();
    assert_view(false);
    check_review();
    common::by_label(&r.app, "Edit reference").invoke_accessible_default_action();
    assert_view(false);
    common::by_label(&r.app, "Next").invoke_accessible_default_action();
    assert_view(false);
    common::by_label(&r.app, "View diagram").invoke_accessible_default_action();
    assert_view(true);
    check_review();
    let _sf = save_to_file(&r);
    b.invoke_approve_offline();
    assert!(!b.get_sitting_guide_open(), "{}", b.get_offline_message());
    let p = std::fs::read_dir(&d.0)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("refugium-approval-")
        })
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    // The reviewed chain reference is the synced node's own, and the approval says so.
    assert_eq!(value["height"], 324700);
    assert_eq!(value["tip_source"], "node");
    assert_eq!(value["names"]["creator"], "Alice");
    assert!(b.get_offline_return());
}

/// Pump the event loop until the Save dialog has closed (a save job ends there).
fn pump_save(r: &Rig) {
    let sl = r.app.global::<SaveLoadBridge>();
    let until = Instant::now() + Duration::from_secs(60);
    while sl.get_save_open() && Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A save file opened in a folder of its own (SH-5: an approval needs one).
fn save_to_file(r: &Rig) -> TempDir {
    let dir = TempDir::new();
    let sl = r.app.global::<SaveLoadBridge>();
    sl.invoke_header_save();
    if !sl.get_save_open() {
        return dir; // a file is already open
    }
    sl.set_save_to(dir.0.join("w2-test.refugium").display().to_string().into());
    sl.set_save_password("correct horse".into());
    sl.set_save_again("correct horse".into());
    sl.invoke_save_press();
    pump_save(r);
    assert!(!sl.get_save_open(), "{}", sl.get_save_message());
    dir
}

/// R37 (SH-5, RF-G10): Approve with no save file open opens the Save dialog first; cancelled, nothing
/// is approved and the page shows RF-G10.
#[test]
fn approve_without_save_file_opens_save_first() {
    let (r, d) = guide_rig();
    let b = r.app.global::<CreateBridge>();
    let sl = r.app.global::<SaveLoadBridge>();
    let (h, t) = (
        b.get_offline_height().to_string(),
        b.get_offline_time().to_string(),
    );
    b.invoke_review_offline(h.into(), t.into());
    let approvals = || {
        std::fs::read_dir(&d.0)
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("refugium-approval-")
            })
            .count()
    };
    b.invoke_approve_offline();
    assert!(sl.get_save_open(), "the Save dialog opens first");
    assert!(b.get_sitting_guide_open(), "not approved yet");
    assert_eq!(approvals(), 0);
    sl.invoke_save_cancel();
    assert!(!sl.get_save_open());
    assert_eq!(
        b.get_offline_message().as_str(),
        "Not approved: save the Refugium to a file to approve it."
    );
    assert!(b.get_sitting_guide_open());
    assert_eq!(approvals(), 0, "no approval after a cancel");
    // Saved this time: the approval goes on by itself.
    b.invoke_approve_offline();
    assert!(sl.get_save_open());
    sl.set_save_to(d.0.join("w2-r37.refugium").display().to_string().into());
    sl.set_save_password("correct horse".into());
    sl.set_save_again("correct horse".into());
    sl.invoke_save_press();
    pump_save(&r);
    assert!(!b.get_sitting_guide_open(), "{}", b.get_offline_message());
    assert_eq!(approvals(), 1);
}

// ---- rw#257 fold (Brian 2026-12-06): the guide's chain reference and the retained approval ----

fn guide_rig() -> (Rig, TempDir) {
    let r = rig_with_example(Platform::Other);
    let d = TempDir::new();
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    r.app.global::<CreateBridge>().invoke_export_plan();
    assert!(r.app.global::<CreateBridge>().get_sitting_guide_open());
    (r, d)
}

#[test]
fn w2_wire_offline_typing_doubt_asks_and_confirms() {
    let (r, _d) = guide_rig();
    let b = r.app.global::<CreateBridge>();
    // The guide fills in the synced node's tip, and that fits.
    let (h, t) = (
        b.get_offline_height().to_string(),
        b.get_offline_time().to_string(),
    );
    assert!(!h.is_empty() && !t.is_empty());
    b.invoke_review_offline(h.clone().into(), t.clone().into());
    assert!(
        !b.get_offline_review().is_empty(),
        "{}",
        b.get_offline_message()
    );
    assert!(!b.get_offline_doubt());
    assert!(
        b.get_offline_review().contains("synced node"),
        "{}",
        b.get_offline_review()
    );
    assert!(
        !b.get_offline_review().contains(&t),
        "no raw seconds: {}",
        b.get_offline_review()
    );
    // A typed height below the node's is asked about, not believed.
    let below = (h.parse::<u64>().unwrap() - 1000).to_string();
    b.set_offline_height(below.clone().into());
    b.invoke_review_offline(below.clone().into(), t.clone().into());
    assert!(b.get_offline_doubt());
    assert!(b.get_offline_review().is_empty());
    assert!(
        b.get_offline_message().contains("typing mistake"),
        "{}",
        b.get_offline_message()
    );
    // "These values are right" makes the approval at the typed values, marked as typed.
    b.invoke_confirm_offline_typing();
    assert!(!b.get_offline_doubt());
    assert!(
        b.get_offline_review().contains("typed by you"),
        "{}",
        b.get_offline_review()
    );
    assert!(
        b.get_offline_review().contains(&below),
        "{}",
        b.get_offline_review()
    );
    // Changing a value drops the confirmation.
    let again = (h.parse::<u64>().unwrap() - 2000).to_string();
    b.invoke_review_offline(again.into(), t.into());
    assert!(b.get_offline_doubt());
}

#[test]
fn w2_wire_offline_retained_approval_keeps_its_tip_until_set_aside() {
    let (r, _d) = guide_rig();
    let b = r.app.global::<CreateBridge>();
    let (h, t) = (
        b.get_offline_height().to_string(),
        b.get_offline_time().to_string(),
    );
    let typed = (h.parse::<u64>().unwrap() - 1000).to_string();
    b.set_offline_height(typed.clone().into());
    b.invoke_review_offline(typed.clone().into(), t.clone().into());
    b.invoke_confirm_offline_typing();
    let _sf = save_to_file(&r);
    b.invoke_approve_offline();
    assert!(!b.get_sitting_guide_open(), "{}", b.get_offline_message());
    let approved_at = |r: &Rig| {
        r.create.with_model(&r.app, |m| {
            m.retained_offline_approval()
                .map(|a| a["height"].as_u64().unwrap())
        })
    };
    assert_eq!(approved_at(&r), Some(typed.parse().unwrap()));
    assert!(
        b.get_held_reference().contains(&typed),
        "{}",
        b.get_held_reference()
    );
    assert!(
        b.get_held_reference().contains("typed by you"),
        "{}",
        b.get_held_reference()
    );
    // Opened again, the guide fills the approved tip, never the node's newer one.
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    assert_eq!(b.get_offline_height().as_str(), typed);
    // The node's own tip is refused, naming the approved one: no silent replacement.
    b.invoke_review_offline(h.clone().into(), t.clone().into());
    assert!(b.get_offline_review().is_empty());
    assert!(
        b.get_offline_message().contains(&typed),
        "{}",
        b.get_offline_message()
    );
    assert_eq!(approved_at(&r), Some(typed.parse().unwrap()));
    // The explicit action sets it aside, loudly, and can be taken back.
    b.invoke_set_aside_offline();
    assert!(!b.get_sitting_guide_open());
    assert_eq!(approved_at(&r), None);
    assert!(b.get_held_superseded());
    assert!(
        b.get_held_notice().contains("cannot be imported"),
        "{}",
        b.get_held_notice()
    );
    b.invoke_keep_earlier_offline();
    assert_eq!(approved_at(&r), Some(typed.parse().unwrap()));
    assert!(!b.get_held_superseded());
    b.invoke_set_aside_offline();
    // A new approval at the node's tip names what it replaces.
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    assert_eq!(b.get_offline_height().as_str(), h);
    b.invoke_review_offline(h.clone().into(), t.into());
    assert!(
        !b.get_offline_review().is_empty(),
        "{}",
        b.get_offline_message()
    );
    let notice = b.get_offline_notice().to_string();
    assert!(
        notice.contains("cannot be imported") && notice.contains(&typed) && notice.contains(&h),
        "{notice}"
    );
    let _sf = save_to_file(&r);
    b.invoke_approve_offline();
    assert_eq!(approved_at(&r), Some(h.parse().unwrap()));
    assert!(!b.get_held_superseded());
}

// ---- Brian 2026-12-08: the holder never types a hash (architect-handback-no-typed-hash-1208) ----

const TYPED_FIELD: &str = "Result SHA-256 from the verified offline screen or print";
const MATCHES: &str = "The result check matches";

fn result_check_of(packet: &serde_json::Value) -> String {
    use sha2::Digest;
    // RW-2: the result check hashes `core` (spec 3.3.1), not the whole file.
    let id = format!(
        "{:x}",
        sha2::Sha256::digest(packet["core"].to_string().as_bytes())
    );
    format!("{} {} {} {}", &id[0..4], &id[4..8], &id[8..12], &id[12..16])
}

/// The approved packet for the rig's retained approval, written where the watch looks.
fn write_result(r: &Rig) -> serde_json::Value {
    let (a, plan, path) = r.create.with_model(&r.app, |m| {
        (
            m.retained_offline_approval().unwrap().clone(),
            m.exported_plan().unwrap().to_vec(),
            m.offline_return_path().unwrap(),
        )
    });
    let hb = handback_for(&plan, &[]);
    let packet = common::v2_result(&a, &hb);
    std::fs::write(&path, packet.to_string()).unwrap();
    packet
}

/// RC-5: the sitting ran elsewhere (no local start): the ticks show while the sitting runs,
/// the watch reads the result by itself, shows its result check and one button; no typed field.
#[test]
fn w2_wire_rc5_result_check_is_compared_not_typed() {
    let (r, _d) = guide_rig();
    let b = r.app.global::<CreateBridge>();
    let (h, t) = (
        b.get_offline_height().to_string(),
        b.get_offline_time().to_string(),
    );
    b.invoke_review_offline(h.into(), t.into());
    let _sf = save_to_file(&r);
    b.invoke_approve_offline();
    assert!(!b.get_sitting_guide_open(), "{}", b.get_offline_message());
    r.app
        .global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    settle(&r.app);
    assert!(
        common::has_label(&r.app, refugium_view::create::SIBLING_TICK),
        "the other-cards tick shows before the result is there"
    );
    b.invoke_set_sibling(true);
    for word in b.get_first_words().iter() {
        b.invoke_toggle_first_word(word.letter);
    }
    let packet = write_result(&r);
    assert!(
        run_until(&r.app, 8, |a| common::has_label(a, MATCHES)),
        "no result check offered: {}",
        b.get_handback_refusal()
    );
    settle(&r.app);
    assert!(!common::has_label(&r.app, TYPED_FIELD));
    assert!(common::has_label(
        &r.app,
        &format!("Result check: {}", result_check_of(&packet))
    ));
    assert!(!b.get_minted());
    common::by_label(&r.app, MATCHES).invoke_accessible_default_action();
    settle(&r.app);
    assert!(b.get_minted(), "{}", b.get_handback_refusal());
}

/// RC-6: the sitting ran on this computer: mr-sitting marked the result it delivered in the
/// session's runtime folder (mr-gui's `XDG_RUNTIME_DIR`), so the result is read and the wallet
/// made with no press at all.
#[test]
fn w2_wire_rc6_a_result_delivered_here_finds_the_wallet_by_itself() {
    let (r, dirs) = launched_rig(TERMINAL);
    let b = r.app.global::<CreateBridge>();
    write_marked_result(&r, &dirs[2].0);
    assert!(
        run_until(&r.app, 8, |a| a.global::<CreateBridge>().get_minted()),
        "the watch did not make the wallet by itself: {}",
        b.get_handback_refusal()
    );
}

// ---- architect-handback-c1-1208: no launch vouches for a result (rw#269 review C-1) ----

/// A terminal stub that runs the sitting command, then stays open `secs` seconds and leaves
/// `term.done` when it closes.
fn terminal_open_for(secs: u32) -> String {
    format!(
        r#"d=$(dirname "$0")
printf '%s\n' "$@" > "$d/term.argv"
shift
printf '\n' | "$@" > "$d/term.out" 2>/dev/null
s=$?
sleep {secs}
: > "$d/term.done"
exit $s"#
    )
}

/// A private folder, as `$XDG_RUNTIME_DIR` is.
fn private_run() -> TempDir {
    use std::os::unix::fs::PermissionsExt;
    let d = TempDir::new();
    std::fs::set_permissions(&d.0, std::fs::Permissions::from_mode(0o700)).unwrap();
    d
}

/// `stub_env` plus the session's private runtime folder, which mr-gui passes on to the terminal.
fn stub_env_run(stubs: &Path, run: &Path) -> EnvSnapshot {
    let _ = stub_env(stubs);
    EnvSnapshot::from_pairs([
        (
            "PATH".to_owned(),
            OsString::from(format!("{}:/usr/bin:/bin", stubs.display())),
        ),
        ("XDG_RUNTIME_DIR".to_owned(), run.as_os_str().to_owned()),
    ])
}

/// A Linux export and approval whose sitting mr-gui launched in the stub `terminal` (the launch
/// has been handled), with every tick the import needs set. Returns the rig and its folders
/// (export, stubs, runtime).
fn launched_rig(terminal: &str) -> (Rig, [TempDir; 3]) {
    let r = rig_with_example(Platform::Linux);
    let (d, stubs, run) = (TempDir::new(), TempDir::new(), private_run());
    script(&stubs.0, "x-terminal-emulator", terminal);
    script(&stubs.0, "mr-sitting", MR_SITTING);
    r.create.set_env(stub_env_run(&stubs.0, &run.0));
    r.picker.folders.borrow_mut().push(Some(d.0.clone()));
    let b = r.app.global::<CreateBridge>();
    b.invoke_export_plan();
    assert!(b.get_sitting_guide_open());
    let (h, t) = (
        b.get_offline_height().to_string(),
        b.get_offline_time().to_string(),
    );
    b.invoke_review_offline(h.into(), t.into());
    let _sf = save_to_file(&r);
    b.invoke_approve_offline();
    assert!(!b.get_sitting_guide_open(), "{}", b.get_offline_message());
    r.app
        .global::<ShellBridge>()
        .invoke_navigate(Route::CreateSetup);
    let sat = stubs.0.join("sit.argv");
    assert!(
        run_until(&r.app, 8, move |_| sat.is_file()),
        "the stub sitting did not start"
    );
    settle(&r.app);
    b.invoke_set_sibling(true);
    for word in b.get_first_words().iter() {
        b.invoke_toggle_first_word(word.letter);
    }
    (r, [d, stubs, run])
}

/// The result was compared, not imported: its check and the one button show, nothing minted.
fn assert_compared(r: &Rig, packet: &serde_json::Value, why: &str) {
    let b = r.app.global::<CreateBridge>();
    assert!(
        run_until(&r.app, 8, |a| {
            common::has_label(a, MATCHES) || a.global::<CreateBridge>().get_minted()
        }),
        "the watch did not read the result: {}",
        b.get_handback_refusal()
    );
    settle(&r.app);
    assert!(!b.get_minted(), "{why}");
    assert!(common::has_label(
        &r.app,
        &format!("Result check: {}", result_check_of(packet))
    ));
}

/// What mr-sitting does when it delivers on this computer: the mark in the runtime folder
/// first, then the result where the watch looks.
fn write_marked_result(r: &Rig, run: &Path) -> serde_json::Value {
    use sha2::Digest;
    let (a, plan, path) = r.create.with_model(&r.app, |m| {
        (
            m.retained_offline_approval().unwrap().clone(),
            m.exported_plan().unwrap().to_vec(),
            m.offline_return_path().unwrap(),
        )
    });
    let packet = common::v2_result(&a, &handback_for(&plan, &[]));
    let id = sha2::Sha256::digest(packet["core"].to_string().as_bytes());
    let mark = path.with_extension("sha256");
    std::fs::write(run.join(mark.file_name().unwrap()), format!("{id:x}\n")).unwrap();
    std::fs::write(&path, packet.to_string()).unwrap();
    packet
}

/// RC-8 (C-1): mr-gui launched this approval's sitting in a local terminal, which ended; the
/// result that then arrives at the same return path (a drive the offline computer wrote,
/// remounted at the same path) is compared, not imported.
#[test]
fn w2_wire_rc8_a_launched_terminal_does_not_vouch_for_a_result() {
    let (r, _dirs) = launched_rig(TERMINAL);
    let packet = write_result(&r);
    assert_compared(
        &r,
        &packet,
        "a result that arrived after a local launch was imported with no comparison",
    );
}

/// RC-12 (C-1, s1's option (a)): the local terminal is still open when the result arrives;
/// that proves nothing about where the result was made, so it is compared too.
#[test]
fn w2_wire_rc12_an_open_local_terminal_does_not_vouch_for_a_result() {
    let (r, dirs) = launched_rig(&terminal_open_for(20));
    let packet = write_result(&r);
    assert_compared(
        &r,
        &packet,
        "a result that arrived while a local terminal was open was imported with no comparison",
    );
    assert!(
        !dirs[1].0.join("term.done").exists(),
        "the terminal was still open when the result was read"
    );
}
