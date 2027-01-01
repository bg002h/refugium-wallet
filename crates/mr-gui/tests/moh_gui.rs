//! MOH (design/SPEC_minimal_owner_heir.md): the GUI rows of the CREATE lane. Each test function
//! carries its TRACE name from design/PLAN_minimal_owner_heir.md.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_gui::clock::InstantClock;
use mr_gui::create_round::CreateHandle;
use mr_gui::picker::{PickReply, Picker};
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{
    AppWindow, CreateBridge, HelpBridge, NodeBridge, RoundBridge, Route, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

fn now() -> u64 {
    SystemClock.now()
}

fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": 1_790_985_704u64, "initialblockdownload": false, "pruned": false,
        }),
    );
    sc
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
}

/// The window over a Synced node, on the shell's Start screen.
fn rig() -> (AppWindow, CreateHandle) {
    rig_core(script())
}

fn rig_core(sc: ScriptedCore) -> (AppWindow, CreateHandle) {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
    common::quiet_settings();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let Installed { create, .. } = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    (app, create)
}

/// Create opened from Start, nothing pressed since.
fn open_create() -> (AppWindow, CreateHandle) {
    let (app, create) = rig();
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    settle(&app);
    (app, create)
}

fn card(app: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(app, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::RadioButton))
        .unwrap_or_else(|| panic!("no card {label:?}"))
}

/// R-2 (A1): the first launch shows Start with no dialog; "How Refugium works" opens it;
/// `intro_seen` is still written.
#[test]
fn moh_a1_first_launch_shows_no_intro() {
    let (app, _create) = rig();
    assert!(!mr_gui::app_settings::intro_seen());
    mr_gui::help::start_opened(&app);
    settle(&app);
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
    assert!(
        !app.global::<HelpBridge>().get_explainer_open(),
        "no dialog by itself"
    );
    assert!(mr_gui::app_settings::intro_seen(), "still recorded");
    by_label(&app, "How Refugium works").invoke_accessible_default_action();
    settle(&app);
    assert!(
        app.global::<HelpBridge>().get_explainer_open(),
        "the button opens it"
    );
}

/// R-2 (A1, review s1 I-3): the title is "Where are you starting?" and the instruction is its own
/// line under it.
#[test]
fn moh_a1_start_instruction_is_its_own_line() {
    let (app, _create) = rig();
    let items = common::text_items(app.window());
    let at = |t: &str| {
        items
            .iter()
            .find(|i| i.text == t)
            .unwrap_or_else(|| panic!("no text {t:?}"))
    };
    let title = at("Where are you starting?");
    let line = at("Create a new Refugium, or open one from its plates.");
    assert!(
        line.rect.1 > title.rect.1,
        "the instruction sits under the title"
    );
}

/// R-40 (A2): "Owner and heir" is picked when step 1 opens and Continue is enabled; another pick
/// shows today's line.
#[test]
fn moh_a2_owner_heir_preselected() {
    let (app, create) = open_create();
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_step(), 1);
    assert!(
        b.get_bar_primary_enabled(),
        "Continue is enabled at first view"
    );
    assert_eq!(b.get_bar_reason().as_str(), "", "no pick-first line");
    assert_eq!(
        b.get_page_intro().as_str(),
        "Owner and heir is picked. Press Continue, or pick another refuge first.",
        "the A2 line says what is picked"
    );
    create.with_model(&app, |m| {
        let names: Vec<_> = m
            .refuges()
            .into_iter()
            .map(|r| m.refuge_is_preset(r))
            .collect();
        assert_eq!(names, [true], "one refuge, the preset");
    });
    assert!(
        card(&app, "Owner and heir")
            .accessible_checked()
            .unwrap_or(false),
        "the card shows as picked"
    );
    // Another card picked while Owner and heir is left: today's line.
    card(&app, "Owner and heir").invoke_accessible_default_action();
    settle(&app);
    assert!(!b.get_bar_primary_enabled());
    assert_eq!(
        b.get_bar_reason().as_str(),
        "Pick a refuge for this Refugium first."
    );
    card(&app, "2-of-3 and heir").invoke_accessible_default_action();
    settle(&app);
    assert_eq!(
        b.get_bar_reason().as_str(),
        "Pick a ready-made refuge, then press Continue."
    );
}

/// R-3 (A3): the names start Owner and Heir; Continue from step 2 shows step 4 (step 3 is passed
/// by); Back from step 4 returns to step 2 with the names kept; step 3 is reached by its tab.
#[test]
fn moh_a3_preset_defaults_names_and_passes_step_3() {
    let (app, create) = open_create();
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert_eq!(b.get_step(), 2);
    let names = |create: &CreateHandle| {
        create.with_model(&app, |m| {
            m.people()
                .into_iter()
                .map(|p| m.person_name(p))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(names(&create), ["Owner", "Heir"]);
    assert_eq!(
        b.get_page_intro().as_str(),
        "Type each person's name, or keep Owner and Heir.",
        "the A3 line"
    );
    assert!(b.get_bar_primary_enabled());
    assert_eq!(b.get_bar_primary_to(), 4, "Continue passes step 3 by");
    assert!(b.invoke_open_step(b.get_bar_primary_to()));
    settle(&app);
    assert_eq!(b.get_step(), 4);
    assert_eq!(b.get_bar_back_to(), 2, "Back names step 2");
    assert!(b.invoke_open_step(b.get_bar_back_to()));
    settle(&app);
    assert_eq!(b.get_step(), 2);
    assert_eq!(names(&create), ["Owner", "Heir"], "the names are kept");
    // Step 3 is reached by its tab only.
    assert!(b.invoke_open_step(3));
    settle(&app);
    assert_eq!(b.get_step(), 3);
}

/// How many accessible elements carry exactly `label`.
fn count(app: &AppWindow, label: &str) -> usize {
    ElementHandle::find_by_accessible_label(app, label).count()
}

const HINT: &str = "Drawn: this seed gets its own backup, made and checked in the sitting.";
const PASS_WARN: &str = "Every kit page holds this seed's key plate. Anyone holding a page and a backup of this seed can test passphrase guesses offline. Use a long passphrase.";

/// Create at step 4 on the preselected Owner and heir route.
fn at_step_4() -> (AppWindow, CreateHandle) {
    let (app, create) = open_create();
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert_eq!(b.get_step(), 4);
    (app, create)
}

/// R-4 (A4): a row set to Drawn shows one hint line; Grown rows show none.
#[test]
fn moh_a4_drawn_seed_shows_own_backup_hint() {
    let (app, create) = at_step_4();
    assert_eq!(count(&app, HINT), 0, "both rows Grown: no hint");
    let b = app.global::<CreateBridge>();
    b.invoke_set_seed_make(2, 0);
    settle(&app);
    assert_eq!(count(&app, HINT), 1, "one Drawn row: one hint");
    b.invoke_set_seed_make(1, 0);
    settle(&app);
    assert_eq!(count(&app, HINT), 2, "two Drawn rows: a hint each");
    b.invoke_set_seed_make(1, 1);
    b.invoke_set_seed_make(2, 1);
    settle(&app);
    assert_eq!(count(&app, HINT), 0, "Grown again: the hint goes");
    // Build my own has no hint (it keeps today's rows).
    create.with_model(&app, |m| {
        let r = m.refuges()[0];
        m.remove_refuge(r);
        m.start_build_my_own().unwrap();
        for s in m.build_seeds() {
            assert_eq!(m.seed_hint(s), None, "no hint on Build my own");
        }
    });
}

/// R-29 (A4): a passphrase switch shows one warning line beside it, with no extra step; turning
/// it off removes the line.
#[test]
fn moh_a4_passphrase_switch_shows_warning() {
    let (app, _create) = at_step_4();
    let b = app.global::<CreateBridge>();
    assert_eq!(
        count(&app, "Passphrase"),
        2,
        "a switch on each row, the heir's too"
    );
    assert_eq!(count(&app, PASS_WARN), 0, "off: no line");
    b.invoke_set_seed_passphrase(2, true);
    settle(&app);
    assert_eq!(b.get_step(), 4, "no extra screen");
    assert_eq!(count(&app, PASS_WARN), 1, "on: one line");
    assert_eq!(
        count(
            &app,
            "Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready."
        ),
        1,
        "the instruction takes the third variant"
    );
    b.invoke_set_seed_passphrase(2, false);
    settle(&app);
    assert_eq!(count(&app, PASS_WARN), 0, "off again: the line goes");
}

/// R-34 (A4), GUI leg: the words QR switch is under "More options", and pressing it reaches the
/// model.
#[test]
fn moh_a4_words_qr_switch_is_wired() {
    const LABEL: &str = "Add a words QR (CompactSeedQR) to each seed backup page";
    let (app, create) = at_step_4();
    let b = app.global::<CreateBridge>();
    assert_eq!(count(&app, LABEL), 0, "closed: the switch is not shown");
    by_label(&app, "More options").invoke_accessible_default_action();
    settle(&app);
    assert_eq!(count(&app, LABEL), 1, "open: the switch is on the page");
    assert!(!create.with_model(&app, |m| m.words_qr()), "off by default");
    by_label(&app, LABEL).invoke_accessible_default_action();
    settle(&app);
    assert!(
        create.with_model(&app, |m| m.words_qr()),
        "the press reaches the model"
    );
    assert!(b.get_words_qr());
}

/// R-33 (A4, review s1 I-1): another preset's A4 has no Passphrase switch and no Words QR
/// switch, because the sitting reads them only on the owner-heir route.
#[test]
fn moh_a4_other_preset_shows_no_owner_heir_switches() {
    // The window is not taken to Create by its button, so no card is preselected.
    let (app, create) = rig();
    create.with_model(&app, |m| {
        m.start_toggle_preset("2of3-heir").unwrap();
        common::grow_non_cosigners(m);
    });
    let b = app.global::<CreateBridge>();
    for step in 2..=4 {
        assert!(
            b.invoke_open_step(step),
            "step {step}: {}",
            b.get_bar_reason()
        );
        settle(&app);
    }
    assert_eq!(b.get_step(), 4);
    assert!(!b.get_a4_route(), "not the owner-heir route");
    assert_eq!(count(&app, "Passphrase"), 0, "no Passphrase switch");
    assert_eq!(
        count(
            &app,
            "Add a words QR (CompactSeedQR) to each seed backup page"
        ),
        0
    );
}

/// R-33 (A4): on the Owner and heir route each row offers Grown and Drawn only.
#[test]
fn moh_a4_owner_heir_offers_grown_and_drawn_only() {
    let (app, _create) = at_step_4();
    assert_eq!(count(&app, "Grown from root 1"), 2, "a Grown radio per row");
    assert_eq!(
        count(&app, "Drawn in the sitting"),
        2,
        "a Drawn radio per row"
    );
    assert_eq!(
        count(
            &app,
            "Brought: its holder types an existing seed in the sitting"
        ),
        0,
        "no Brought here"
    );
}

/// Save services over a folder of this test's own: its config folder and home are inside it.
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
        .join("moh_gui")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("cfg")).unwrap();
    std::fs::create_dir_all(d.join("home")).unwrap();
    d
}

/// A folder chooser that gives these answers in turn, then none.
struct Folders(RefCell<Vec<Option<PathBuf>>>);

impl Folders {
    fn new(answers: &[Option<&Path>]) -> Rc<Folders> {
        let answers = answers.iter().map(|a| a.map(Path::to_path_buf)).collect();
        Rc::new(Folders(RefCell::new(answers)))
    }
}

impl Picker for Folders {
    fn pick_folder(&self, _start: Option<&Path>, reply: PickReply) {
        let mut left = self.0.borrow_mut();
        reply(if left.is_empty() {
            None
        } else {
            left.remove(0)
        });
    }
    fn pick_file(&self, _start: Option<&Path>, reply: PickReply) {
        reply(None);
    }
}

/// The folder the holder picks for the sitting in [`at_step_4_in`].
fn stick(dir: &Path) -> PathBuf {
    dir.join("stick")
}

/// Create at step 4 on the preselected route, over save services of `dir`. The folder chooser
/// gives [`stick`] once.
fn at_step_4_in(dir: &std::path::Path) -> (AppWindow, CreateHandle) {
    at_step_4_core(dir, script())
}

fn at_step_4_core(dir: &std::path::Path, sc: ScriptedCore) -> (AppWindow, CreateHandle) {
    let (app, create) = rig_core(sc);
    create.set_services(services_in(dir));
    std::fs::create_dir_all(stick(dir)).unwrap();
    create.set_picker(Folders::new(&[Some(&stick(dir))]));
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    settle(&app);
    assert!(app.global::<CreateBridge>().invoke_open_step(4));
    settle(&app);
    (app, create)
}

fn pump_saved(app: &AppWindow) {
    let sl = app.global::<mr_gui::ui::SaveLoadBridge>();
    let until = Instant::now() + Duration::from_secs(60);
    while sl.get_save_open() && Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// R-5 (A5): Export with no file opens the Save dialog first, at `<owner> and <heir>.refugium`;
/// the password may stay empty. Cancel returns to A4 and writes no plan file and no folder.
#[test]
fn moh_a5_export_saves_first() {
    use mr_gui::ui::SaveLoadBridge;
    use refugium_view::restore::config_dir::{ConfigOs, config_dir};
    // Cancel leg.
    let dir = scratch_dir("a5_cancel");
    let (app, _create) = at_step_4_in(&dir);
    let (b, sl) = (app.global::<CreateBridge>(), app.global::<SaveLoadBridge>());
    let cfg = config_dir(ConfigOs::this(), &services_in(&dir).env).unwrap();
    b.invoke_export_plan();
    settle(&app);
    assert!(sl.get_save_open(), "the Save dialog opens at Export");
    assert!(!b.get_sitting_guide_open(), "nothing is exported yet");
    sl.invoke_save_cancel();
    settle(&app);
    assert!(!sl.get_save_open());
    assert_eq!(b.get_step(), 4, "back on A4");
    assert!(!b.get_sitting_guide_open());
    assert!(!cfg.join("Owner and Heir.refugium").exists(), "no file");
    assert!(!cfg.join("Owner and Heir-sitting").exists(), "no folder");
}

/// NT 4.8 (A5): after the save the app makes no folder and asks for one. No folder chosen: nothing
/// is exported and the section says so, until the next Export. A folder chosen gets the plan.
#[test]
fn nt_sitting_folder_asked() {
    use mr_gui::ui::SaveLoadBridge;
    use refugium_view::create::texts::NO_SITTING_FOLDER;
    use refugium_view::restore::config_dir::{ConfigOs, config_dir};
    let dir = scratch_dir("a5_save");
    let (app, create) = at_step_4_in(&dir);
    let stick = stick(&dir);
    create.set_picker(Folders::new(&[None, None, Some(&stick)]));
    let said = || {
        let lines = app.global::<CreateBridge>().get_sitting_refusal();
        let n = lines.iter().filter(|l| l == NO_SITTING_FOLDER).count();
        assert!(n <= 1);
        assert_eq!(has_label(&app, NO_SITTING_FOLDER), n == 1);
        n == 1 && lines.iter().last().is_some_and(|l| l == NO_SITTING_FOLDER)
    };
    let to = || create.with_model(&app, |m| m.exported_to().map(Path::to_path_buf));
    let cfg = config_dir(ConfigOs::this(), &services_in(&dir).env).unwrap();
    let (b, sl) = (app.global::<CreateBridge>(), app.global::<SaveLoadBridge>());
    b.invoke_export_plan();
    settle(&app);
    assert!(sl.get_save_open(), "the Save dialog opens at Export");
    let file = cfg.join("Owner and Heir.refugium");
    assert_eq!(
        sl.get_save_to().as_str(),
        file.display().to_string(),
        "the prefilled path"
    );
    assert_eq!(sl.get_save_password().as_str(), "", "no password typed");
    sl.invoke_save_press();
    pump_saved(&app);
    settle(&app);
    assert!(file.exists(), "the file is written with the empty password");
    let in_cfg = || {
        let mut names: Vec<_> = std::fs::read_dir(&cfg)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    let only_the_file = ["Owner and Heir.refugium", "Owner and Heir.refugium.lock"];
    assert_eq!(in_cfg(), only_the_file, "the app made no folder");
    assert!(said(), "no folder was chosen");
    assert!(to().is_none() && !b.get_sitting_guide_open());
    // "Choose the sitting folder…" and no answer: the line goes, and nothing else changes.
    b.invoke_choose_sitting_folder();
    settle(&app);
    assert!(!said());
    assert!(to().is_none());
    // Export again, and a folder.
    b.invoke_export_plan();
    settle(&app);
    assert!(!said());
    assert_eq!(to().as_deref(), Some(stick.as_path()));
    assert!(b.get_sitting_guide_open(), "the export went on");
    assert_eq!(in_cfg(), only_the_file);
}

/// Export on the preset route through the Save dialog (A5) up to A6's page.
fn open_a6(app: &AppWindow) -> mr_gui::ui::CreateBridge<'_> {
    use mr_gui::ui::SaveLoadBridge;
    let b = app.global::<CreateBridge>();
    b.invoke_export_plan();
    settle(app);
    assert!(app.global::<SaveLoadBridge>().get_save_open());
    app.global::<SaveLoadBridge>().invoke_save_press();
    pump_saved(app);
    settle(app);
    assert!(b.get_sitting_guide_open(), "the approve page is open");
    b
}

/// The label of the interactive element the one visible focus ring surrounds.
fn focus_label(app: &AppWindow) -> Option<String> {
    let nodes = common::dump(app);
    let &(x, y, w, h) = common::focus_rings(app).first()?;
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

/// R-6 (A6): a synced node's tip shows as "Today: block <height>, <date>. From your Bitcoin
/// node." in the page's largest text; no ten-digit number is on the page, and no field asks.
#[test]
fn moh_a6_approval_shows_node_tip_as_date() {
    let dir = scratch_dir("a6_node");
    let (app, _create) = at_step_4_in(&dir);
    let b = open_a6(&app);
    assert!(b.get_a6_route() && b.get_a6_node());
    let line = b.get_a6_first_line().to_string();
    let date = line
        .strip_prefix("Today: block 324,700, ")
        .and_then(|l| l.strip_suffix(". From your Bitcoin node."))
        .expect(&line);
    let shown = chrono::NaiveDate::parse_from_str(date, "%d %B %Y").expect(&line);
    assert!(
        (shown - chrono::Utc::now().date_naive()).num_days().abs() <= 1,
        "{line}"
    );
    let items = common::text_items(app.window());
    let first = items
        .iter()
        .find(|t| t.text == b.get_a6_first_line().as_str())
        .expect("the first line is on screen");
    assert!(
        items
            .iter()
            .all(|t| t.size.unwrap_or(0.0) <= first.size.unwrap_or(0.0)),
        "the first line is the page's largest text"
    );
    for t in &items {
        let mut run = 0;
        for c in t.text.chars() {
            run = if c.is_ascii_digit() { run + 1 } else { 0 };
            assert!(run < 10, "a ten-digit number on the page: {}", t.text);
        }
    }
    assert!(!has_label(&app, "Today's block height"), "no field asks");
    assert!(!has_label(&app, "Median block time (Unix seconds)"));
    assert!(b.get_a6_approvable());
    assert_eq!(
        b.get_a6_instruction().as_str(),
        "Approve to start the sitting. The heir's lock is checked against this block height."
    );
}

/// R-7 (A6, STOP-1 (a)): with no synced node the page asks "Today's block height" (empty, with
/// the focus) and "Today's date" (prefilled); Approve is disabled until the height is typed;
/// H1 for "92a", H2 for 0, H3 for "14/12/2026"; "927 000" and "927,000" are accepted.
#[test]
fn moh_a6_no_node_asks_height_only() {
    let dir = scratch_dir("a6_nonode");
    let sc = script();
    let (app, _create) = at_step_4_core(&dir, sc.clone());
    // The node falls back to initial block download: no synced node.
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 100, "headers": 324_700, "time": now(),
            "mediantime": 1_598_918_400u64, "initialblockdownload": true, "pruned": false,
        }),
    );
    app.global::<NodeBridge>().invoke_connect();
    settle(&app);
    assert_ne!(app.global::<NodeBridge>().get_state_name(), "Synced");
    let b = open_a6(&app);
    assert!(b.get_a6_route() && !b.get_a6_node());
    assert_eq!(
        b.get_a6_instruction().as_str(),
        "Type today's block height from a source you trust. The heir's lock is checked against it."
    );
    assert!(has_label(&app, "Today's block height"));
    assert!(
        !has_label(&app, "Median block time (Unix seconds)"),
        "no Unix seconds"
    );
    assert_eq!(b.get_a6_height().as_str(), "", "the height is empty");
    let today = chrono::Utc::now().date_naive();
    let shown = chrono::NaiveDate::parse_from_str(b.get_a6_date().as_str(), "%Y-%m-%d")
        .expect("the date is prefilled as YYYY-MM-DD");
    assert!((shown - today).num_days().abs() <= 1, "{shown} vs {today}");
    assert_eq!(focus_label(&app).as_deref(), Some("Today's block height"));
    assert!(!b.get_a6_approvable(), "Approve waits for the height");
    let type_in = |h: &str, d: &str| {
        b.set_a6_height(h.into());
        b.set_a6_date(d.into());
        b.invoke_a6_edited();
    };
    use refugium_view::create::approve::{H1, H2, H3};
    type_in("92a", "2026-12-14");
    assert_eq!(b.get_a6_line().as_str(), H1);
    assert!(!b.get_a6_approvable());
    type_in("0", "2026-12-14");
    assert_eq!(b.get_a6_line().as_str(), H2);
    type_in("92,700", "2026-12-14");
    // Signet has no anchor above 0: 92,700 reads, and the checkpoint check asks (R-23).
    assert!(b.get_a6_line().starts_with("Block 92,700 does not fit"));
    assert!(b.get_a6_confirmable() && !b.get_a6_approvable());
    b.invoke_a6_confirm();
    assert!(
        b.get_a6_line().is_empty() && b.get_a6_approvable(),
        "one press answers it"
    );
    type_in("927000", "14/12/2026");
    assert_eq!(b.get_a6_line().as_str(), H3);
    for h in ["927 000", "927,000"] {
        type_in(h, "2026-12-14");
        assert_ne!(b.get_a6_line().as_str(), H1, "{h}");
        assert_ne!(b.get_a6_line().as_str(), H2, "{h}");
    }
}

/// Without a synced node no page before the approval says when the heir can spend: Start's note
/// needs a live tip. The typed height is enough to say it, so the approval page does.
#[test]
fn moh_a6_no_node_tells_a_far_heir_date() {
    let dir = scratch_dir("a6_far_date");
    // The node was never synced in this session: no page has had a tip.
    let sc = ScriptedCore::new().synced_but(
        now(),
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 100, "headers": 324_700, "time": now(),
            "mediantime": 1_598_918_400u64, "initialblockdownload": true, "pruned": false,
        }),
    );
    let (app, create) = rig_core(sc);
    create.set_services(services_in(&dir));
    std::fs::create_dir_all(stick(&dir)).unwrap();
    create.set_picker(Folders::new(&[Some(&stick(&dir))]));
    app.global::<mr_gui::ui::ShellBridge>()
        .invoke_navigate(mr_gui::ui::Route::Start);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    settle(&app);
    assert!(app.global::<CreateBridge>().invoke_open_step(4));
    settle(&app);
    let b = open_a6(&app);
    assert!(!b.get_a6_node());
    b.set_a6_height("324,700".into());
    b.invoke_a6_edited();
    if b.get_a6_confirmable() {
        b.invoke_a6_confirm();
    }
    assert!(b.get_a6_approvable(), "{}", b.get_a6_line());
    assert!(
        b.get_a6_line_more()
            .starts_with("The heir's date is far away: block 1,260,000, estimated between 204"),
        "approved without a word on the heir's wait: {:?}",
        b.get_a6_line_more()
    );
}

// ---- A10: the kits page (W6) ----

const E17: &str = "Kits not made yet. Make each kit's wallet restore page from Kits.";

#[cfg(unix)]
fn pump(app: &AppWindow) {
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
    std::thread::sleep(Duration::from_millis(5));
    let _ = app;
}

#[cfg(unix)]
/// The `0x0011` record of the saved file at `path`, read from a copy of it (the window holds the
/// file's lock); `None` while it is not in the file.
fn file_kits(path: &std::path::Path) -> Option<refugium_view::create::a10::KitsStatus> {
    use refugium_view::saveload::file::OpenFile;
    use refugium_view::saveload::format::{KIND_BACKUP_STATUS, Password};
    let copy = path.parent().unwrap().join("copy");
    std::fs::create_dir_all(&copy).unwrap();
    let to = copy.join(path.file_name().unwrap());
    std::fs::copy(path, &to).unwrap_or_else(|e| panic!("copy {path:?}: {e}"));
    let svc = refugium_view::saveload::file::SaveServices::production();
    let f = OpenFile::open(&svc, &to, Password::new("correct horse"))
        .unwrap_or_else(|e| panic!("open {to:?}: {e:?}"));
    let rec = f.body().items[0]
        .records
        .iter()
        .find(|r| r.kind == KIND_BACKUP_STATUS)?
        .data
        .clone();
    refugium_view::create::a10::KitsStatus::from_bytes(&rec)
}

#[cfg(unix)]
/// Pump the window until `done` holds of the saved file's kits, or fail after 30 s.
fn wait_file(
    app: &AppWindow,
    path: &std::path::Path,
    done: impl Fn(&refugium_view::create::a10::KitsStatus) -> bool,
) -> refugium_view::create::a10::KitsStatus {
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(k) = file_kits(path).filter(|k| done(k)) {
            return k;
        }
        assert!(
            Instant::now() < until,
            "the file never held the change: {:?}",
            file_kits(path).map(|k| k.rows().iter().map(|r| r.packed).collect::<Vec<_>>())
        );
        pump(app);
    }
}

/// R-27 (A8, A10, E17, E18): A8's Next opens A10 first; each kit's check and Packed box are saved
/// in the `.refugium` file at each change, with no Save press, and read back after a reopen;
/// E17's line shows until every row's box is ticked.
#[cfg(unix)]
#[test]
fn moh_kits_status_persists_and_reminds() {
    let (app, create, path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    let has = create.with_model(&app, |m| {
        (
            m.backup_status_record().is_some(),
            m.kits_open(),
            m.passes_step_3(),
        )
    });
    assert!(b.get_kits_open(), "A8's Next opens A10 first {has:?}");
    assert_eq!(b.get_kits_reminder().as_str(), E17);
    let rows = slint::Model::row_count(&b.get_kits_rows());
    assert!(rows >= 1);
    let tick = |app: &AppWindow| -> bool {
        let boxes: Vec<ElementHandle> = ["Packed", "Sealed"]
            .into_iter()
            .flat_map(|l| ElementHandle::find_by_accessible_label(app, l))
            .filter(|e| e.accessible_checked() == Some(false))
            .collect();
        match boxes.first() {
            Some(e) => {
                e.invoke_accessible_default_action();
                true
            }
            None => false,
        }
    };
    // A box is disabled while its page is not made: pressing it ticks nothing.
    let first = ElementHandle::find_by_accessible_label(&app, "Packed")
        .next()
        .or_else(|| ElementHandle::find_by_accessible_label(&app, "Sealed").next())
        .expect("a Packed or Sealed box");
    assert!(!first.accessible_enabled().unwrap_or(true));
    // The pages are made and checked (K1, K2 are later phases): the boxes enable.
    create.with_model(&app, |m| {
        for k in m.kits_rows() {
            assert!(m.kit_set_public(&k.id, "made and checked"));
        }
    });
    settle(&app);
    for done in 1..=rows {
        assert!(tick(&app));
        settle(&app);
        let all = done == rows;
        assert_eq!(
            b.get_kits_reminder().as_str(),
            if all { "" } else { E17 },
            "E17 shows until every box is ticked"
        );
        // The file holds the change without a Save press.
        wait_file(&app, &path, |k| {
            k.rows().iter().filter(|r| r.packed).count() == done
        });
    }
    let kits = file_kits(&path).unwrap();
    assert!(kits.all_packed());
    assert!(kits.any_checked(), "the check is kept too");
}

/// P-W6 (A10): the rows and the Kits button; Add a kit; an added kit counts for E17.
#[cfg(unix)]
#[test]
fn moh_p_a10_rows_and_add_a_kit() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    for label in [
        "Show wallet restore page",
        "Print wallet restore page",
        "Check the page",
        "Mark",
        "Add a kit",
        "Continue",
    ] {
        assert!(has_label(&app, label), "{label}");
    }
    assert!(common::text_items(app.window()).iter().any(|t| t
        .text
        .contains("Show or print the first kit's wallet restore page, then check it. The other kits can wait for a later day.")));
    let rows = slint::Model::row_count(&b.get_kits_rows());
    // Continue goes to A9; the Kits button brings A10 back.
    by_label(&app, "Continue").invoke_accessible_default_action();
    settle(&app);
    assert!(!b.get_kits_open());
    by_label(&app, "Kits").invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_kits_open());
    // Every page made, every box ticked: E17 gone; an added kit brings it back.
    create.with_model(&app, |m| {
        for k in m.kits_rows() {
            m.kit_set_public(&k.id, "made and checked");
            m.kit_set_packed(&k.id, true);
        }
    });
    settle(&app);
    assert_eq!(b.get_kits_reminder().as_str(), "");
    by_label(&app, "Add a kit").invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_kits_adding());
    b.set_kits_new_title("Third party".into());
    b.invoke_kits_add_title_edited();
    by_label(&app, "Make the kit").invoke_accessible_default_action();
    settle(&app);
    assert!(!b.get_kits_adding());
    assert_eq!(slint::Model::row_count(&b.get_kits_rows()), rows + 1);
    assert_eq!(
        b.get_kits_reminder().as_str(),
        E17,
        "an added kit counts for E17"
    );
    assert!(common::text_items(app.window()).iter().any(|t| {
        t.text
            .contains("Third party: its wallet restore page only.")
    }));
}

/// R-16 (A7): one instruction line per route; the copy route shows the read button.
#[cfg(unix)]
#[test]
fn moh_a7_instruction_per_route() {
    const TERMINAL: &str =
        "The sitting opened in a terminal. Finish it there; this page moves on by itself.";
    const COMMAND: &str =
        "Run this command in a terminal on this computer. This page moves on by itself.";
    const COPY: &str = "Copy the approval file to the offline computer, run this command there, and bring its result file back.";
    const SHOWS: &str =
        "No offline computer? You can make one from a spare computer and two USB sticks.";
    // (terminal stub, mr-sitting stub): terminal opened, no terminal, no mr-sitting.
    for (terminal, sitting, line, shows, read) in [
        (true, true, TERMINAL, "", false),
        (false, true, COMMAND, "", false),
        (false, false, COPY, SHOWS, true),
    ] {
        let (app, _guards) = crate::w2_sitting_wiring::a7_page(terminal, sitting);
        let b = app.global::<CreateBridge>();
        assert_eq!(b.get_sitting_instruction().as_str(), line);
        assert_eq!(b.get_sitting_shows().as_str(), shows);
        assert!(
            common::text_items(app.window())
                .iter()
                .any(|t| t.text == line),
            "{line}"
        );
        assert_eq!(has_label(&app, "Read the hand-back"), read, "{line}");
    }
}

/// R-17 (A8): the cut line, and the button "The result check matches".
#[cfg(unix)]
#[test]
fn moh_a8_compare_line() {
    let (app, _create, _path, _guards) = crate::w2_sitting_wiring::preset_at_check();
    assert!(has_label(&app, "The result check matches"));
    assert!(common::text_items(app.window()).iter().any(|t| t.text
        == "Check the sitting shows this result check, then press \"The result check matches\"."));
    assert!(
        !common::text_items(app.window())
            .iter()
            .any(|t| t.text.starts_with("If they differ, do not press it")),
        "today's long sentence is gone on a preset route"
    );
}

/// R-17 (A8, ruled 2026-12-24): beside the check, the approve page says what to do when
/// the result check does not match.
#[cfg(unix)]
#[test]
fn moh_a8_mismatch_line() {
    const MISMATCH: &str = "If it does not match, do not press it: copy the result again.";
    let (app, _create, _path, _guards) = crate::w2_sitting_wiring::preset_at_check();
    let shown = common::text_items(app.window())
        .iter()
        .filter(|t| t.text == MISMATCH)
        .count();
    assert_eq!(shown, 1, "{MISMATCH}");
}

#[cfg(unix)]
fn walk_row_texts(app: &AppWindow) -> Vec<(String, Vec<String>)> {
    let b = app.global::<CreateBridge>();
    b.get_walk_rows()
        .iter()
        .map(|r| {
            (
                r.text.to_string(),
                r.buttons.iter().map(|s| s.to_string()).collect(),
            )
        })
        .collect()
}

#[cfg(unix)]
/// A9 after A10's Continue: the page the rows show on.
fn at_a9(app: &AppWindow) {
    let b = app.global::<CreateBridge>();
    if b.get_kits_open() {
        by_label(app, "Continue").invoke_accessible_default_action();
        settle(app);
    }
    assert!(!b.get_kits_open());
}

/// R-18 (A9): the row texts and buttons of seed A (loaded in the sitting) and seed B (grown, its
/// page made later); "Register", "Load and register", "Later".
#[cfg(unix)]
#[test]
fn moh_a9_rows_per_seed() {
    let (app, _create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    at_a9(&app);
    let rows = walk_row_texts(&app);
    let later = rows
        .iter()
        .find(|r| r.0.ends_with("'s backup page"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    assert!(later.0.contains(": loads from seed "), "{rows:?}");
    assert_eq!(later.1, ["Load and register", "Later"]);
    let sitting = rows
        .iter()
        .find(|r| r.0.ends_with(": loaded in the sitting"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    assert_eq!(sitting.1, ["Register", "Load and register"]);
    assert!(
        common::text_items(app.window()).iter().any(|t| t.text
            == "Press Watch this Refugium to read its payments. The devices are set up after that."),
        "A9's instruction"
    );
}

/// P-W10 (E18, review rw#326 s1 I1): while no kit page is made and checked, W4 (the address the
/// device shows) carries "Do not send coins here until a kit page is made and checked." under
/// its text; the line is not on the earlier screens.
#[cfg(unix)]
#[test]
fn moh_w4_more_says_not_to_send_while_e18_holds() {
    const LINE: &str = "Do not send coins here until a kit page is made and checked.";
    let (app, _create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    at_a9(&app);
    let b = app.global::<CreateBridge>();
    let rows = walk_row_texts(&app);
    let row = rows
        .iter()
        .position(|r| r.0.ends_with(": loaded in the sitting"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    b.invoke_walk_press(i32::try_from(row).unwrap(), 0);
    settle(&app);
    // The seed's screens: fingerprint (It matches), registration (Done), then W4, the first
    // address of the refuge (its text is the "address missing" one with no node read, but W4's
    // More is E18's line all the same).
    for label in ["It matches", "Done"] {
        let at = b
            .get_walk_buttons()
            .iter()
            .position(|s| s.as_str() == label)
            .unwrap_or_else(|| {
                panic!(
                    "no {label}: {:?}",
                    b.get_walk_buttons().iter().collect::<Vec<_>>()
                )
            });
        b.invoke_walk_press(-1, i32::try_from(at).unwrap());
        settle(&app);
    }
    assert_eq!(
        b.get_walk_more().as_str(),
        LINE,
        "W4's More while E18 holds"
    );
}

/// R-35 (A9 and RF-G4): seed B's rows follow the receipt's `device`; A10's owner row names seed
/// B's backup when it has one; a `seed` item for a seed whose device is not `later` is RF-G4.
#[cfg(unix)]
#[test]
fn moh_a9_seed_b_row_follows_device() {
    // device `later`: the seed has its own page, and the seed item is accepted.
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    at_a9(&app);
    let a9 = walk_row_texts(&app);
    assert!(
        a9.iter().any(|r| r.0.starts_with("Seed B, ")
            && r.0.ends_with("loads from seed B's backup page")
            && r.1 == ["Load and register", "Later"]),
        "seed B's two A9 buttons follow its device: {a9:?}"
    );
    assert!(
        a9.iter()
            .any(|r| r.0.ends_with("loaded in the sitting")
                && r.1 == ["Register", "Load and register"]),
        "a `sitting` seed's two A9 buttons: {a9:?}"
    );
    let rows = create.with_model(&app, |m| m.kits_rows());
    assert!(
        rows.iter().any(|r| r.text.contains("backup")),
        "A10's owner row names seed B's backup: {rows:?}"
    );
    // device `sitting`: B is loaded in the sitting and no seed item may carry it.
    let refused = crate::w2_sitting_wiring::preset_at_check_with("sitting");
    assert!(
        refused
            .as_ref()
            .err()
            .is_some_and(|e| e.starts_with("This result does not show every backup checked")),
        "RF-G4 for a seed item of a `sitting` seed: {:?}",
        refused.as_ref().err()
    );
}

/// R-42 (W-31): with no seed counted, Receive shows the line beside the address of an
/// owner-heir wallet and OP-RCV-NONE's note stays; one counted seed removes both.
#[test]
fn moh_receive_warns_until_a_device_checks_address() {
    use crate::balance_behaviour::receive_paid_zero;
    const LINE: &str =
        "No signing device has confirmed this address yet. Check it on one before sending much.";
    let mut input = common::walk_test_input();
    input.unchecked_warn = true;
    let walk = refugium_view::create::walk::Walk::new(input.clone());
    let (app, _a0, _a1) = receive_paid_zero(Some(common::walk_bytes(&walk)));
    assert!(common::shows_line(&app, LINE), "W-31 line");
    assert!(
        common::shows_line(
            &app,
            "Only the first address is shown: no signing device is registered for Savings yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices."
        ),
        "OP-RCV-NONE stays"
    );
    // One counted seed lifts the limit and the line; a wallet of another template has none.
    let mut walk = refugium_view::create::walk::Walk::new(input);
    assert!(
        walk.limit_note(0, 0)
            .is_some_and(|n| n.unchecked_note.as_deref() == Some(LINE))
    );
    assert!(walk.answer_fp('A', true).is_none());
    assert!(walk.answer_addr('A', 0, true).is_some());
    assert!(
        walk.limit_note(0, 0).is_none(),
        "the limit and its lines lift together"
    );
    let other = refugium_view::create::walk::Walk::new(common::walk_test_input());
    assert!(
        other
            .limit_note(0, 0)
            .is_some_and(|n| n.unchecked_note.is_none())
    );
}

/// R-20 (K1 Print): the save dialog is prefilled `<folder of the .refugium file>/<kit title>
/// wallet restore page.html`; the browser opens the file only after the save.
#[cfg(unix)]
#[test]
fn moh_k1_save_path_and_browser_open() {
    let (app, create, path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    let title = create.with_model(&app, |m| m.kits_rows()[0].id.clone());
    let title = create.with_model(&app, |m| m.kit_title(&title).unwrap());
    let want = path
        .parent()
        .unwrap()
        .join(format!("{title} wallet restore page.html"));
    by_label(&app, "Print wallet restore page").invoke_accessible_default_action();
    settle(&app);
    assert_eq!(b.get_save_path().as_str(), want.display().to_string());
    let opened = std::path::PathBuf::from(format!("{}.opened", want.display()));
    assert!(
        !want.exists() && !opened.exists(),
        "nothing before the save"
    );
    b.invoke_save();
    settle(&app);
    assert!(want.exists(), "the page is saved");
    let html = std::fs::read_to_string(&want).unwrap();
    assert!(html.contains("WALLET RESTORE PAGE. Scan this page to restore the wallet."));
    assert!(html.contains("<svg"), "a QR image per code");
    assert!(
        run_until_file(&opened),
        "the system's opener was asked to open the saved file"
    );
    assert_eq!(
        std::fs::read_to_string(&opened).unwrap().trim(),
        want.display().to_string()
    );
    // The page is made.
    let public = create.with_model(&app, |m| m.kits_rows()[0].public.clone());
    assert_eq!(public, "made");
}

/// Print pressed while a save job holds the open file: the dialog is prefilled with the folder
/// of the last known .refugium path, not this computer's home. The header Save starts the job
/// at once and nothing runs the event loop before Print, so the job still holds the file.
#[cfg(unix)]
#[test]
fn moh_k1_print_during_save_uses_last_known_folder() {
    use mr_gui::ui::SaveLoadBridge;
    let (app, create, path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let (b, sl) = (app.global::<CreateBridge>(), app.global::<SaveLoadBridge>());
    let title = create.with_model(&app, |m| m.kits_rows()[0].id.clone());
    let title = create.with_model(&app, |m| m.kit_title(&title).unwrap());
    let want = path
        .parent()
        .unwrap()
        .join(format!("{title} wallet restore page.html"));
    // Make the page, which leaves a save due; the header Save then starts the job at once.
    by_label(&app, "Print wallet restore page").invoke_accessible_default_action();
    settle(&app);
    b.invoke_save();
    settle(&app);
    assert!(
        crate::w2_sitting_wiring::run_until(&app, 60, |a| !a
            .global::<SaveLoadBridge>()
            .get_running()),
        "timed out waiting for the preceding save to finish"
    );
    sl.invoke_header_save();
    assert!(sl.get_running(), "the save job holds the file");
    by_label(&app, "Print wallet restore page").invoke_accessible_default_action();
    assert_eq!(b.get_save_path().as_str(), want.display().to_string());
    assert!(
        crate::w2_sitting_wiring::run_until(&app, 60, |a| !a
            .global::<SaveLoadBridge>()
            .get_running()),
        "the save job ends"
    );
}

#[cfg(unix)]
fn run_until_file(p: &std::path::Path) -> bool {
    for _ in 0..100 {
        if p.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

// ---- W10: K2, K3, E18 ----

#[cfg(unix)]
const K2_OFF: &str = "Receive stays off until one kit's wallet restore page is made and checked.";
#[cfg(unix)]
const E18_RECEIVE_LINE: &str =
    "Receive turns on when one kit's wallet restore page is made and checked. Open Kits.";

#[cfg(unix)]
/// Kit row `row`'s id, title and the page's strings.
fn kit_page(app: &AppWindow, create: &CreateHandle, row: usize) -> (String, String, Vec<String>) {
    create.with_model(app, |m| {
        let id = m.kits_rows()[row].id.clone();
        let title = m.kit_title(&id).unwrap();
        let codes = m
            .k1_page(&id)
            .unwrap()
            .codes
            .iter()
            .map(|c| c.text.clone())
            .collect();
        (id, title, codes)
    })
}

#[cfg(unix)]
/// Show kit `row`'s page and close the view: the page is made.
fn make_page(app: &AppWindow, row: i32) {
    let b = app.global::<CreateBridge>();
    b.invoke_kits_show_page(row);
    settle(app);
    assert!(b.get_k1_open());
    b.invoke_k1_close();
    settle(app);
}

#[cfg(unix)]
fn k2_ticks(app: &AppWindow) -> Vec<bool> {
    app.global::<CreateBridge>()
        .get_k2_items()
        .iter()
        .map(|i| i.ticked)
        .collect()
}

/// R-10 (K2 skip): "Skip the check" sets "made, not read back", repeats the Receive line while
/// E18 holds, counts for nothing, and the row keeps "Check the page".
#[cfg(unix)]
#[test]
fn moh_k2_skip_marks_not_read_back() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    let (_, title, _) = kit_page(&app, &create, 0);
    assert!(
        !by_label(&app, "Check the page")
            .accessible_enabled()
            .unwrap_or(true),
        "no check before the page is made"
    );
    make_page(&app, 0);
    by_label(&app, "Check the page").invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_k2_open());
    assert_eq!(
        b.get_k2_instruction().as_str(),
        format!(
            "Scan each QR code from your photo or print of {title}'s page, not from this screen."
        )
    );
    assert_eq!(b.get_k2_reminder().as_str(), K2_OFF, "E18 holds");
    by_label(&app, "Skip the check").invoke_accessible_default_action();
    settle(&app);
    assert_eq!(
        b.get_k2_status().as_str(),
        format!("{title}: wallet restore page made, not read back.")
    );
    assert_eq!(b.get_k2_reminder().as_str(), K2_OFF, "repeated after Skip");
    let row = b.get_kits_rows().row_data(0).unwrap();
    assert_eq!(
        row.public_line.as_str(),
        "Wallet restore page: made, not read back."
    );
    let (any, holds) = create.with_model(&app, |m| {
        (m.kits_status().unwrap().any_checked(), m.e18_holds())
    });
    assert!(!any && holds, "a skipped check counts for nothing");
    assert!(
        by_label(&app, "Check the page")
            .accessible_enabled()
            .unwrap_or(false),
        "the row keeps Check the page"
    );
}

/// R-11 (K2 no match): a string that is on no item gives the no-match line and ticks nothing;
/// a string on the page ticks its item only.
#[cfg(unix)]
#[test]
fn moh_k2_unknown_string_line() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    let (_, title, codes) = kit_page(&app, &create, 0);
    make_page(&app, 0);
    by_label(&app, "Check the page").invoke_accessible_default_action();
    settle(&app);
    let line =
        format!("That string is not on {title}'s page. Scan the next QR, or print the page again.");
    for wrong in [
        format!("{}x", codes[1]),
        codes[1][..codes[1].len() - 1].to_owned(),
        "mk1 not a string of this page".to_owned(),
    ] {
        b.invoke_k2_scan(wrong.as_str().into());
        settle(&app);
        assert_eq!(b.get_k2_unknown().as_str(), line, "{wrong}");
        assert!(k2_ticks(&app).iter().all(|t| !t), "{wrong} ticked an item");
    }
    b.invoke_k2_scan(codes[2].as_str().into());
    settle(&app);
    assert_eq!(b.get_k2_unknown().as_str(), "", "a match clears the line");
    let t = k2_ticks(&app);
    assert_eq!(t.iter().filter(|x| **x).count(), 1);
    assert!(t[2], "the matching item ticked");
}

/// R-21 (K3): the check box sets "Packed"; it is off until the page is made, can be
/// un-ticked, and never changes the check; nothing is typed.
#[cfg(unix)]
#[test]
fn moh_k3_packed_checkbox() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    let boxes = |app: &AppWindow| -> Vec<ElementHandle> {
        ["Sealed", "Packed"]
            .into_iter()
            .flat_map(|l| ElementHandle::find_by_accessible_label(app, l))
            .collect()
    };
    // K3: the box sits under the kit's instruction line.
    let first_line = create.with_model(&app, |m| m.k3_lines(&m.kits_rows()[0].id)[0].clone());
    // The owner-heir kit 0 is the sealed one: its page goes in the tamper-evident bag.
    assert!(
        first_line.starts_with("Seal this page in the tamper-evident bag"),
        "{first_line}"
    );
    assert!(
        b.get_kits_rows()
            .row_data(0)
            .unwrap()
            .k3
            .row_data(0)
            .unwrap()
            .as_str()
            == first_line,
        "the row shows K3's instruction"
    );
    assert!(
        !boxes(&app)[0].accessible_enabled().unwrap_or(true),
        "off until the page is made"
    );
    make_page(&app, 0);
    let first = boxes(&app).remove(0);
    assert!(first.accessible_enabled().unwrap_or(false));
    assert_eq!(first.accessible_checked(), Some(false));
    first.invoke_accessible_default_action();
    settle(&app);
    let (packed, public) = create.with_model(&app, |m| {
        let r = &m.kits_rows()[0];
        (r.packed, r.public.clone())
    });
    assert!(packed, "the box sets Packed");
    assert_eq!(public, "made", "Packed never changes the check");
    assert_eq!(
        b.get_kits_rows().row_data(0).unwrap().packed_label.as_str(),
        "Sealed",
        "the sealed kit's box"
    );
    boxes(&app).remove(0).invoke_accessible_default_action();
    settle(&app);
    assert!(
        !create.with_model(&app, |m| m.kits_rows()[0].packed),
        "un-ticked"
    );
}

/// P-W10 (K3 lines): the instruction by kind of kit, and the passphrase line only for a seat
/// whose plate and a backup that regrows it sit in the kit.
#[cfg(unix)]
#[test]
fn moh_p_k3_passphrase_and_instruction_lines() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    // On the owner-heir fixture no grown seed can carry a passphrase (review rw#326 s1 M6, filed),
    // so the passphrase line is pinned for a drawn seed whose own backup is in the kit.
    let drawn = create.with_model(&app, |m| {
        let mut drawn = None;
        for seat in 0..8 {
            m.set_retained_passphrase_for_test(seat);
            drawn = drawn.or_else(|| m.passphrase_letters_for_k3().first().copied());
        }
        drawn.expect("a seed with a passphrase")
    });
    let status = serde_json::json!({"schema": 1, "backups": [
        {"id": "root-1", "what": "Root 1", "seed": null, "device": null,
         "copies": [{"id": "root-1/1", "form": "page", "status": "checked", "mark": null, "marked": null}]},
        {"id": "seed-x", "what": format!("Seed {drawn}"), "seed": drawn.to_string(), "device": null,
         "copies": [{"id": "seed-x/1", "form": "page", "status": "checked", "mark": null, "marked": null}]},
    ], "kits": [
        {"id": "kit-1", "title": "Ann's kit", "holds": ["root-1/1", "seed-x/1"], "public": "made",
         "packed": false, "mark": null, "marked": null},
        {"id": "kit-2", "title": "Cleo's kit", "holds": [], "public": "made",
         "packed": false, "mark": null, "marked": null, "added": true},
        {"id": "kit-3", "title": "Dan's kit", "holds": [], "public": "made",
         "packed": false, "mark": null, "marked": null},
    ]});
    let lines = create.with_model(&app, |m| {
        m.resume_a8_records(Some(serde_json::to_vec(&status).unwrap()), None);
        ["kit-1", "kit-2", "kit-3"].map(|k| m.k3_lines(k))
    });
    let passphrase = |l: char| {
        format!(
            "Seed {l} has a passphrase, and this kit holds its key plate and a backup of it. Use a long passphrase; never store it here."
        )
    };
    assert_eq!(
        lines[0][0],
        format!(
            "Put root 1's backup, seed {drawn}'s backup and this page in Ann's kit, and keep it safe."
        )
    );
    assert!(
        lines[0].contains(&passphrase(drawn)),
        "drawn seed: its own backup is here"
    );
    assert_eq!(lines[1], ["Keep this page where its holder can find it."]);
    assert_eq!(
        lines[2],
        ["Put this page in Dan's kit, and keep it safe."],
        "no regrowing backup, no passphrase line"
    );
    settle(&app);
    let row = b.get_kits_rows().row_data(0).unwrap();
    assert_eq!(
        row.k3.row_count(),
        lines[0].len(),
        "the row shows K3's lines"
    );
}

/// R-38 (K1 Show, K2 from a photo): Show writes no file; the K2 field is off while the page is
/// on the screen; after the view closes, the strings tick it; the box and statuses follow.
#[cfg(unix)]
#[test]
fn moh_k1_show_page_no_file_and_k2_from_photo() {
    let (app, create, path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    let (kit, title, codes) = kit_page(&app, &create, 0);
    let folder = path.parent().unwrap().to_owned();
    let listing = |d: &std::path::Path| {
        let mut v: Vec<_> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        v.sort();
        v
    };
    let before = listing(&folder);
    assert!(!create.with_model(&app, |m| m.kits_rows()[0].packable));
    by_label(&app, "Show wallet restore page").invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_k1_open(), "the view is on the screen");
    assert_eq!(listing(&folder), before, "Show writes no file");
    // The field is off while the page is shown, and a scan of the screen reads nothing.
    let scan = create.with_model(&app, |m| {
        m.k2_open(&kit).unwrap();
        m.k2_scan(&codes[1])
    });
    assert_eq!(scan, refugium_view::create::k2::K2Scan::Refused);
    assert!(!b.get_k2_enabled(), "K2's field is disabled");
    assert!(k2_ticks(&app).iter().all(|t| !t));
    b.invoke_k1_close();
    settle(&app);
    assert!(b.get_k2_enabled(), "enabled after the view closes");
    assert!(
        create.with_model(&app, |m| m.kits_rows()[0].packable),
        "K3's box"
    );
    for c in &codes {
        b.invoke_k2_scan(c.as_str().into());
    }
    settle(&app);
    assert!(k2_ticks(&app).iter().all(|t| *t));
    assert_eq!(
        b.get_k2_status().as_str(),
        format!("{title}: wallet restore page made and checked.")
    );
    assert_eq!(b.get_k2_reminder().as_str(), "", "E18 no longer holds");
    // Another kit: skipped, so "made, not read back".
    let status = create.with_model(&app, |m| {
        let k2 = m.kits_rows()[1].id.clone();
        m.k1_made(&k2);
        m.k2_close();
        m.k2_open(&k2).unwrap();
        m.k2_skip();
        m.k2_view().unwrap().status
    });
    let t2 = create.with_model(&app, |m| m.kit_title(&m.kits_rows()[1].id).unwrap());
    assert_eq!(
        status,
        format!("{t2}: wallet restore page made, not read back.")
    );
    assert_eq!(listing(&folder), before, "no file at any point");
}

/// R-28 (E18, review rw#326 s1 C1): the wallet page's own Receive is off too while no kit page is
/// made and checked: its control is disabled with E18's line, pressing it hands out no address,
/// and a wallet opened with Receive pressed does not press it by itself.
#[test]
fn moh_receive_off_on_the_wallet_page_too() {
    // The balance rig uses the testing backend's mock time: no timer runs, so pump by hand.
    fn pump(app: &AppWindow) {
        for _ in 0..40 {
            slint::quit_event_loop().unwrap();
            slint::run_event_loop_until_quit().unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = app;
    }
    let status = serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": [
        {"id": "kit-1", "title": "Owner's kit", "holds": [], "public": "not made",
         "packed": false, "mark": null, "marked": null}]}))
    .unwrap();
    let app = crate::balance_behaviour::balance_with_status(status);
    let a0 = crate::w2_receive_warns_screen::member00_address_at(1);
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    assert!(!b.get_header_receive_enabled(), "the header Receive is off");
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "".into());
    pump(&app);
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Wallet);
    let controls = app.global::<ShellBridge>().get_wallet_controls();
    let first = controls.row_data(0).expect("the wallet's controls");
    assert_eq!(first.label.as_str(), "Receive");
    assert!(
        !first.enabled,
        "the wallet page's Receive is off ({})",
        first.line
    );
    assert_eq!(first.line.as_str(), E18_SAVED_LINE);
    b.invoke_show_address();
    pump(&app);
    assert!(
        !has_label(&app, &a0),
        "no address is handed out while E18 holds"
    );
}

/// R-28 (E18): Receive is off, with E18's line, until a kit page is made and checked; a
/// skipped check or a ticked Packed box does not turn it on; one checked row does.
#[test]
fn moh_receive_off_until_kit_page_checked() {
    use refugium_view::saveload::file::OpenFile;
    use refugium_view::saveload::format::{
        KIND_BACKUP_STATUS, KIND_CARD_TEXT, KIND_CREATE_DRAFT, Password, Record,
    };
    let status = |public: &str, packed: bool| -> Vec<u8> {
        serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": [
            {"id": "kit-1", "title": "Owner's kit", "holds": [], "public": public,
             "packed": packed, "mark": null, "marked": null}]}))
        .unwrap()
    };
    // What the gate says for each state of a saved item (the same function the window asks).
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("moh_r28_gate");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("home")).unwrap();
    std::fs::create_dir_all(dir.join("cfg")).unwrap();
    let svc = crate::w2_receive_warns_screen::services(&dir);
    let card: Vec<String> = crate::w2_receive_warns_screen::CARD
        .lines()
        .map(str::to_owned)
        .collect();
    let gate = |name: &str, status: Option<Vec<u8>>| {
        let mut records = vec![
            Record {
                kind: KIND_CARD_TEXT,
                tier: 2,
                data: crate::w2_receive_warns_screen::CARD.as_bytes().to_vec(),
            },
            Record {
                kind: KIND_CREATE_DRAFT,
                tier: 2,
                data: b"{}".to_vec(),
            },
        ];
        records.extend(status.map(|data| Record {
            kind: KIND_BACKUP_STATUS,
            tier: 2,
            data,
        }));
        let f = OpenFile::create(
            &svc,
            &dir.join("home").join(name),
            Password::new(crate::w2_receive_warns_screen::PW),
            3,
            records,
        )
        .unwrap();
        refugium_view::balance::receive_gate(f.body(), &card)
    };
    let e17 = Some((false, E17.to_owned()));
    let e18 = Some((true, E18_SAVED_LINE.to_owned()));
    assert_eq!(gate("a", Some(status("not made", false))), e18);
    assert_eq!(gate("b", Some(status("made", false))), e18);
    assert_eq!(
        gate("c", Some(status("not read back", true))),
        e18,
        "skipped, then packed"
    );
    assert_eq!(gate("d", Some(status("made and checked", false))), e17);
    assert_eq!(gate("e", Some(status("made and checked", true))), None);
    assert_eq!(
        gate("f", None),
        None,
        "Build my own wallet and a restored wallet"
    );
    // The window: a skipped, packed page leaves Receive off with the line beside it.
    let app = crate::balance_behaviour::balance_with_status(status("not read back", true));
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    assert!(!b.get_header_receive_enabled(), "Receive is off");
    assert_eq!(b.get_header_receive_needs().as_str(), E18_SAVED_LINE);
    assert!(common::shows_line(&app, E18_SAVED_LINE));
}

// ---- rewalk 1 (Brian 2026-12-15): MOH walk fixes ----

/// A 1280x720 window: the standard monitor of W-FIT-1.
fn fit_1280x720(app: &AppWindow) {
    app.window()
        .set_size(slint::LogicalSize::new(1280.0, 720.0));
    pump_hard(app);
}

/// Every visible button of the window: its label and rectangle (x, y, w, h).
fn buttons_of(app: &AppWindow) -> Vec<(String, f32, f32, f32, f32)> {
    let mut out = Vec::new();
    app.root_element().visit_descendants(|e| {
        if e.accessible_role() == Some(AccessibleRole::Button) && e.computed_opacity() > 0.0 {
            let (p, s) = (e.absolute_position(), e.size());
            if s.width > 0.0 && s.height > 0.0 {
                out.push((
                    e.accessible_label()
                        .map(|l| l.to_string())
                        .unwrap_or_default(),
                    p.x,
                    p.y,
                    s.width,
                    s.height,
                ));
            }
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// The buttons whose rectangle is not inside (x0, y0, x1, y1), as text.
fn outside(app: &AppWindow, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> Vec<String> {
    buttons_of(app)
        .into_iter()
        .filter(|&(_, x, y, w, h)| {
            x < x0 - 0.5 || y < y0 - 0.5 || x + w > x1 + 0.5 || y + h > y1 + 0.5
        })
        .map(|(l, x, y, w, h)| format!("{l:?} at ({x:.0},{y:.0}) {w:.0}x{h:.0}"))
        .collect()
}

const ALL: (f32, f32, f32, f32) = (0.0, 0.0, 1280.0, 720.0);

fn pump_hard(app: &AppWindow) {
    for _ in 0..40 {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = app;
}

/// Every visible button lies inside the 1280x720 window.
fn assert_fits(app: &AppWindow, page: &str) {
    fit_1280x720(app);
    assert!(
        !buttons_of(app).is_empty(),
        "{page}: no button is visible at all"
    );
    let bad = outside(app, ALL);
    assert!(bad.is_empty(), "{page}: outside 1280x720: {bad:?}");
}

/// R-70 (W-FIT-1): the window opens at a size a 1280x720 monitor holds.
#[test]
fn moh_w_fit_1_window_prefers_a_1280x720_monitor() {
    let (app, _c) = rig();
    assert!(
        app.get_window_preferred_width() <= 1280.0 && app.get_window_preferred_height() <= 720.0,
        "the window opens {}x{}",
        app.get_window_preferred_width(),
        app.get_window_preferred_height()
    );
    assert!(app.get_window_min_width() <= 1280.0);
}

/// R-70 (W-FIT-1): Start.
#[test]
fn moh_w_fit_1_pages_fit_1280x720_start() {
    let (app, _c) = rig();
    assert_fits(&app, "Start");
}

/// R-70 (W-FIT-1): create step 1.
#[test]
fn moh_w_fit_1_pages_fit_1280x720_step1() {
    let (app, _c) = open_create();
    assert_fits(&app, "step 1");
}

/// R-70 (W-FIT-1): create step 4.
#[test]
fn moh_w_fit_1_pages_fit_1280x720_step4() {
    let (app, _c) = at_step_4();
    assert_fits(&app, "step 4");
}

/// R-70 (W-FIT-1): A8, the result check.
#[cfg(unix)]
#[test]
fn moh_w_fit_1_pages_fit_1280x720_a8() {
    let (app, _create, _path, _g) = crate::w2_sitting_wiring::preset_at_check();
    assert_fits(&app, "A8");
}

/// R-70 (W-FIT-1): A10, the kits, then A9, step 6.
#[cfg(unix)]
#[test]
fn moh_w_fit_1_pages_fit_1280x720_a10_and_a9() {
    let (app, _create, _path, _g) = crate::w2_sitting_wiring::imported_preset();
    assert_fits(&app, "A10");
    // Continue is below the fold of a 720-high window (the page scrolls): press it tall.
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    pump_hard(&app);
    at_a9(&app);
    assert_fits(&app, "A9");
}

/// R-70 (W-FIT-1): the wallet page.
#[test]
fn moh_w_fit_1_pages_fit_1280x720_wallet() {
    let status = serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": [
        {"id": "kit-1", "title": "Owner's kit", "holds": [], "public": "not made",
         "packed": false, "mark": null, "marked": null}]}))
    .unwrap();
    let app = crate::balance_behaviour::balance_with_status(status);
    assert_fits(&app, "dashboard");
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "".into());
    pump_hard(&app);
    assert_fits(&app, "wallet page");
}

/// R-70 (W-FIT-1): Receive, with its address shown.
#[test]
fn moh_w_fit_1_pages_fit_1280x720_receive() {
    use crate::balance_behaviour::receive_paid_zero;
    let walk = refugium_view::create::walk::Walk::new(common::walk_test_input());
    let (app, _a0, _a1) = receive_paid_zero(Some(common::walk_bytes(&walk)));
    assert_fits(&app, "Receive");
}

/// The modal's box and the buttons of its own, as rectangles.
fn modal_buttons(app: &AppWindow) -> (Vec<String>, usize) {
    let dialog = ElementHandle::find_by_element_id(app, "Modal::dialog")
        .next()
        .expect("a modal is open");
    let (p, s) = (dialog.absolute_position(), dialog.size());
    let ours = [
        "View as text",
        "View diagram",
        "These values are right",
        "Back to seeds",
        "Approve and start the sitting",
    ];
    let mine: Vec<_> = buttons_of(app)
        .into_iter()
        .filter(|b| ours.contains(&b.0.as_str()))
        .collect();
    let bad = mine
        .iter()
        .filter(|&&(_, x, y, w, h)| {
            x < p.x - 0.5
                || y < p.y - 0.5
                || x + w > p.x + s.width + 0.5
                || y + h > p.y + s.height + 0.5
        })
        .map(|(l, x, y, w, h)| {
            format!("{l:?} at ({x:.0},{y:.0}) {w:.0}x{h:.0} outside the box {p:?} {s:?}")
        })
        .collect();
    (bad, mine.len())
}

/// R-69 (W-LAYOUT-1): at 1280x720 the "Before your sitting" modal's buttons lie inside its box
/// and the window, with a synced node's tip.
#[test]
fn moh_w_layout_1_modal_buttons_inside_the_box() {
    let dir = scratch_dir("w_layout_node");
    let (app, _create) = at_step_4_in(&dir);
    let _ = open_a6(&app);
    fit_1280x720(&app);
    let (bad, n) = modal_buttons(&app);
    assert!(n >= 3, "the modal's buttons are visible ({n})");
    assert!(bad.is_empty(), "{bad:?}");
    assert!(outside(&app, ALL).is_empty(), "{:?}", outside(&app, ALL));
}

/// R-69 (W-LAYOUT-1): the same with no node, a typed height that does not fit its date (the
/// tallest state of the page: line, "These values are right" and the More line).
#[test]
fn moh_w_layout_1_modal_buttons_inside_the_box_typed_misfit() {
    let dir = scratch_dir("w_layout_typed");
    let sc = script();
    let (app, _create) = at_step_4_core(&dir, sc.clone());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 100, "headers": 324_700, "time": now(),
            "mediantime": 1_598_918_400u64, "initialblockdownload": true, "pruned": false,
        }),
    );
    app.global::<NodeBridge>().invoke_connect();
    settle(&app);
    let b = open_a6(&app);
    b.set_a6_height("92,700".into());
    b.invoke_a6_edited();
    fit_1280x720(&app);
    assert!(b.get_a6_confirmable(), "the tallest state shows");
    let (bad, n) = modal_buttons(&app);
    assert!(n >= 4, "the modal's buttons are visible ({n})");
    assert!(bad.is_empty(), "{bad:?}");
    assert!(outside(&app, ALL).is_empty(), "{:?}", outside(&app, ALL));
}

/// The longest run of ASCII digits in `s`.
fn digit_run(s: &str) -> usize {
    let (mut best, mut cur) = (0, 0);
    for c in s.chars() {
        cur = if c.is_ascii_digit() { cur + 1 } else { 0 };
        best = best.max(cur);
    }
    best
}

/// Every text on screen has no run of 9 or more digits (a Unix time is 10) and no "Unix".
fn no_unix_time_on_screen(app: &AppWindow) {
    for t in common::text_items(app.window()) {
        let s = t.text.to_string();
        assert!(
            digit_run(&s) < 9,
            "a Unix-time-sized number is shown: {s:?}"
        );
        assert!(!s.to_lowercase().contains("unix"), "Unix is named: {s:?}");
        assert!(
            !s.to_lowercase().contains("median"),
            "a median time is named: {s:?}"
        );
    }
}

/// R-67 (W-UNIX-1, rewalk 1): the approve route (with the node) shows no Unix time, and the
/// sources that build its texts never name Unix seconds. The old field's dead block is gone.
#[test]
fn moh_w_unix_1_approve_route_shows_no_unix_time() {
    let dir = scratch_dir("w_unix_node");
    let (app, _create) = at_step_4_in(&dir);
    let _b = open_a6(&app);
    no_unix_time_on_screen(&app);
    for (name, src) in [
        (
            "create.slint",
            include_str!("../../mr-gui-ui/ui/round/create.slint"),
        ),
        ("sitting.rs", include_str!("../src/create_round/sitting.rs")),
    ] {
        assert!(!src.contains("Unix"), "{name} still names Unix");
        assert!(
            !src.contains("median block time"),
            "{name} still asks a median block time"
        );
    }
}

/// R-67 (W-UNIX-1): the same with no node (the typed route).
#[test]
fn moh_w_unix_1_approve_route_shows_no_unix_time_typed() {
    let dir = scratch_dir("w_unix_typed");
    let sc = script();
    let (app, _create) = at_step_4_core(&dir, sc.clone());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 100, "headers": 324_700, "time": now(),
            "mediantime": 1_598_918_400u64, "initialblockdownload": true, "pruned": false,
        }),
    );
    app.global::<NodeBridge>().invoke_connect();
    settle(&app);
    let b = open_a6(&app);
    no_unix_time_on_screen(&app);
    // Review walkfix1 s2 M1: the two holder strings of create_round/sitting.rs are pinned (a
    // reversion to "median time" wording or a Unix number must fail here).
    assert!(
        common::shows_line(
            &app,
            "A synced Bitcoin node is unavailable. You will need a trusted block height and date for this network."
        ),
        "the no-node warning is on screen"
    );
    b.invoke_review_offline("".into(), "".into());
    settle(&app);
    assert_eq!(
        b.get_offline_message().as_str(),
        "Enter the Bitcoin block height and date for this network.",
        "the no-height message"
    );
    no_unix_time_on_screen(&app);
    b.set_a6_height("324700".into());
    b.invoke_a6_edited();
    settle(&app);
    no_unix_time_on_screen(&app);
}

/// R-71 (W-A8-1, rewalk 1): a result delivered on this very computer still shows the result check
/// (four groups of four hex digits) and waits for "The result check matches" before the wallet
/// is made; the same-machine skip no longer applies to the owner-heir route.
#[cfg(unix)]
#[test]
fn moh_w_a8_1_result_check_shown_on_every_import() {
    let (app, _guards) = crate::w2_sitting_wiring::preset_delivered_here();
    let b = app.global::<CreateBridge>();
    assert!(
        has_label(&app, "The result check matches"),
        "the check is shown on the same computer"
    );
    assert!(
        !b.get_minted(),
        "nothing is made before the holder presses it"
    );
    let c = b.get_result_check().to_string();
    let groups: Vec<&str> = c.split(' ').collect();
    assert_eq!(groups.len(), 4, "{c}");
    assert!(
        groups
            .iter()
            .all(|g| g.len() == 4 && g.chars().all(|ch| ch.is_ascii_hexdigit())),
        "{c}"
    );
}

/// R-73 (W-DASH-1, rewalk 1): an owner-heir wallet's dashboard has no Map / Cards / Register /
/// Guided buttons and no "Dashboard view" label; the buttons come back when the wallet is not an
/// owner-heir one (the other presets keep them).
#[test]
fn moh_w_dash_1_owner_heir_dashboard_has_no_map_register_guided() {
    let status = serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": []})).unwrap();
    let app = crate::balance_behaviour::balance_with_status(status);
    pump_hard(&app);
    assert!(app.global::<mr_gui::ui::Theme>().get_owner_heir());
    assert_eq!(
        app.global::<mr_gui::ui::Theme>().get_dashboard_view(),
        "Map"
    );
    let shown = |app: &AppWindow| {
        ["Map", "Cards", "Register", "Guided"]
            .iter()
            .filter(|l| has_label(app, l))
            .count()
            + usize::from(has_label(app, "Dashboard view"))
    };
    assert_eq!(shown(&app), 0, "an owner-heir dashboard has one view");
    app.global::<mr_gui::ui::Theme>().set_owner_heir(false);
    pump_hard(&app);
    assert_eq!(shown(&app), 4, "the other presets keep the four views");
}

/// R-74 (W-RCV-1, rewalk 1): while E18 holds Receive off on a wallet this window's Create just
/// made, the line beside it (header and wallet page) and the button's own reason say what to do,
/// and a "Kits" button sits beside it and opens the Kits page itself (review walkfix1 s1 I2).
#[cfg(unix)]
#[test]
fn moh_w_rcv_1_receive_off_says_what_to_do() {
    let (app, _create, _restore, _guards) =
        crate::scp_create_finish::finished_owner_heir_dashboard();
    pump_hard(&app);
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    assert!(!b.get_header_receive_enabled());
    assert_eq!(b.get_header_receive_needs().as_str(), E18_RECEIVE_LINE);
    assert!(
        common::shows_line(&app, E18_RECEIVE_LINE),
        "the line is on screen"
    );
    assert!(b.get_receive_needs_kits());
    assert!(has_label(&app, "Kits"), "a Kits button sits beside Receive");
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "".into());
    pump_hard(&app);
    let first = app
        .global::<ShellBridge>()
        .get_wallet_controls()
        .row_data(0)
        .expect("controls");
    assert_eq!(first.line.as_str(), E18_RECEIVE_LINE);
    assert!(
        common::shows_line(&app, E18_RECEIVE_LINE),
        "the wallet page shows it"
    );
    assert!(has_label(&app, "Kits"), "the wallet page has a Kits button");
    by_label(&app, "Kits").invoke_accessible_default_action();
    pump_hard(&app);
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::CreateSetup);
    assert!(
        app.global::<CreateBridge>().get_kits_open(),
        "the Kits button opens the Kits page, not a new Create"
    );
}

/// The line beside Receive on a wallet opened from its saved file (no Create of this window
/// holds it): it names the way to a Kits page, and no "Kits" button is offered.
const E18_SAVED_LINE: &str = "Receive turns on when one kit's wallet restore page is made and checked. To make one: Open saved work, press Continue, then Kits.";

/// R-77 (W-RCV-1, review walkfix1 s1 I2): a wallet opened from its saved file shows the saved-work
/// line and no "Kits" button (that button would start a new Create at step 1), on the dashboard
/// and on the wallet page.
#[test]
fn moh_w_rcv_1_saved_wallet_names_the_path_and_has_no_kits_button() {
    let status = serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": [
        {"id": "kit-1", "title": "Owner's kit", "holds": [], "public": "not made",
         "packed": false, "mark": null, "marked": null}]}))
    .unwrap();
    let app = crate::balance_behaviour::balance_with_status(status);
    pump_hard(&app);
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    assert!(!b.get_header_receive_enabled());
    assert_eq!(b.get_header_receive_needs().as_str(), E18_SAVED_LINE);
    assert!(common::shows_line(&app, E18_SAVED_LINE));
    assert!(!b.get_receive_needs_kits());
    assert!(!has_label(&app, "Kits"), "no Kits button on the dashboard");
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "".into());
    pump_hard(&app);
    let first = app
        .global::<ShellBridge>()
        .get_wallet_controls()
        .row_data(0)
        .expect("controls");
    assert_eq!(first.line.as_str(), E18_SAVED_LINE);
    assert!(common::shows_line(&app, E18_SAVED_LINE));
    assert!(
        !has_label(&app, "Kits"),
        "no Kits button on the wallet page"
    );
}

/// R-79 (W-RCV-1, review walkfix1 s1 M2): when the Create handle is busy the gate fails closed
/// with the neutral line, which names no Kits button (any wallet can meet it).
#[cfg(unix)]
#[test]
fn moh_w_rcv_1_busy_gate_is_neutral_and_offers_no_kits() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let card = ["any card".to_owned()];
    let busy = create.with_model(&app, |_| create.receive_gate(&card));
    let (off, line) = busy.expect("fails closed");
    assert!(off, "Receive stays off");
    assert!(!line.contains("Open Kits"), "{line}");
    assert!(
        line.starts_with("No kit page is made and checked yet"),
        "{line}"
    );
}

/// R-82 (W-RCV-1, review walkfix1 s2 M2): the Create session's gate for the card it holds says
/// E18's line that names Kits while no kit page is made and checked.
#[cfg(unix)]
#[test]
fn moh_w_rcv_1_create_session_gate_names_kits() {
    let (app, create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let card = create.with_model(&app, |m| {
        m.finish_source().expect("the import made the card").card
    });
    let gate = create.with_model(&app, |m| m.receive_gate_for(&card));
    assert_eq!(gate, Some((true, E18_RECEIVE_LINE.to_owned())));
}

/// R-80 (W-RCV-1, review walkfix1 s1 I3): the pointer on the disabled Receive shows its tip, on
/// the dashboard header and on the wallet page (the button's own touch area took the hover).
#[test]
fn moh_w_rcv_1_tooltip_shows_when_the_pointer_is_on_the_disabled_receive() {
    use slint::platform::WindowEvent;
    let status = serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": [
        {"id": "kit-1", "title": "Owner's kit", "holds": [], "public": "not made",
         "packed": false, "mark": null, "marked": null}]}))
    .unwrap();
    let app = crate::balance_behaviour::balance_with_status(status);
    fit_1280x720(&app);
    let tip = app
        .global::<mr_gui::ui::BalanceBridge>()
        .get_header_receive_needs()
        .to_string();
    let count = |app: &AppWindow| {
        common::text_items(app.window())
            .into_iter()
            .filter(|t| t.text.as_str() == tip)
            .count()
    };
    let hover = |app: &AppWindow, where_: &str| {
        let before = count(app);
        let (x, y, w, h) = buttons_of(app)
            .into_iter()
            .find(|b| b.0 == "Receive")
            .map(|b| (b.1, b.2, b.3, b.4))
            .unwrap_or_else(|| panic!("{where_}: no Receive button"));
        app.window().dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(x + w / 2.0, y + h / 2.0),
        });
        pump_hard(app);
        let after = count(app);
        app.window().dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(1.0, 1.0),
        });
        pump_hard(app);
        assert!(
            after > before,
            "{where_}: the tip does not show on hover ({before} -> {after})"
        );
    };
    hover(&app, "dashboard header");
    app.global::<ShellBridge>()
        .invoke_open_wallet(0, 0, "".into());
    pump_hard(&app);
    hover(&app, "wallet page");
}

/// R-81 (W-RCV-1 control for R-80): the pointer still presses an ENABLED Receive.
#[test]
fn moh_w_rcv_1_enabled_receive_still_takes_a_pointer_click() {
    use slint::platform::{PointerEventButton, WindowEvent};
    let status = serde_json::to_vec(&json!({"schema": 1, "backups": [], "kits": [
        {"id": "kit-1", "title": "Owner's kit", "holds": [], "public": "made and checked",
         "packed": true, "mark": null, "marked": null}]}))
    .unwrap();
    let app = crate::balance_behaviour::balance_with_status(status);
    fit_1280x720(&app);
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    assert!(b.get_header_receive_enabled(), "Receive is on");
    let (_, x, y, w, h) = buttons_of(&app)
        .into_iter()
        .find(|b| b.0 == "Receive")
        .expect("Receive");
    let at = slint::LogicalPosition::new(x + w / 2.0, y + h / 2.0);
    let before = (app.global::<ShellBridge>().get_route(), b.get_picker_open());
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: PointerEventButton::Left,
    });
    pump_hard(&app);
    let after = (app.global::<ShellBridge>().get_route(), b.get_picker_open());
    assert_ne!(before, after, "the click did nothing");
}

/// R-72 (W-A9-1, rewalk 1): after A8 the Kits page is showing, and its first instruction line
/// names one next action (no "now or on any later day" list of three); step 6's likewise.
#[cfg(unix)]
#[test]
fn moh_w_a9_1_kits_open_first_with_one_instruction() {
    let (app, _create, _path, _guards) = crate::w2_sitting_wiring::imported_preset();
    let b = app.global::<CreateBridge>();
    assert!(b.get_kits_open(), "the Kits page opens first after A8");
    let a10 = b.get_kits_instruction().to_string();
    assert_eq!(
        a10,
        "Show or print the first kit's wallet restore page, then check it. The other kits can wait for a later day."
    );
    assert!(!a10.contains("any later day:"), "{a10}");
    assert!(common::shows_line(&app, &a10), "the line is on screen");
    at_a9(&app);
    let a9 = common::text_items(app.window())
        .into_iter()
        .map(|t| t.text.to_string())
        .find(|t| t.starts_with("Press Watch this Refugium to"))
        .expect("A9's instruction");
    assert_eq!(
        a9,
        "Press Watch this Refugium to read its payments. The devices are set up after that."
    );
}
