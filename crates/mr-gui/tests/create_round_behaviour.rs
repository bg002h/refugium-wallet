//! Plan lane D23, D23-3, `create_round_behaviour.rs`: the round's Create
//! screens (UI §8.3) on Slint's testing backend, over a scripted Core (plan
//! "Test seams") and the real `api::create`: the close question, "Print…",
//! and each step rendering the model's texts. The scripted tips are at this
//! computer's clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create;
use refugium_view::create::menu::seeds::{SeedId, SeedKind};
use refugium_view::fixtures;
use refugium_view::saveload::texts;
use serde_json::json;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Timer, TimerMode};

/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const TIP_TIME: u64 = 1_790_985_704;
const PRINT_REASON: &str = "Printing is not part of this version: save the text file and print it.";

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

/// Slint's testing backend, once per test binary.
fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
}

fn app_with(sc: &ScriptedCore) -> AppWindow {
    init();
    mr_gui::grid_round::set_settings_dir(None);
    crate::common::redirect_config_env();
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
    std::mem::forget(installed);
    app.show().unwrap();
    app
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no job and no mr call runs. The timer asks to
/// quit at most once: the testing backend queues each quit, and a second one
/// left in the queue would end the next `settle`'s loop at once (FOLLOWUPS
/// `gui-settle-early-quit-flake`).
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
fn open_create(sc: &ScriptedCore) -> AppWindow {
    let app = app_with(sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(app.global::<NodeBridge>().get_state_name(), "Synced");
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    assert_eq!(route(&app), Route::CreateSetup);
    app
}

/// Steps 1 and 2 of UI §8.3's example, through the screens' callbacks.
fn fill_steps_1_and_2(app: &AppWindow) {
    common::plane_preset_example_kept(app);
}

/// The example, minted.
fn minted(sc: &ScriptedCore) -> AppWindow {
    let app = open_create(sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    app
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

/// The accessible labels of every element with `role` (for a failing lookup's message).
fn labels_of(app: &AppWindow, role: AccessibleRole) -> Vec<String> {
    let mut out = Vec::new();
    app.root_element().visit_descendants(|e| {
        if e.accessible_role() == Some(role) {
            out.extend(e.accessible_label().map(|l| l.to_string()));
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

fn request_close(app: &AppWindow) {
    app.window().dispatch_event(WindowEvent::CloseRequested);
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("create_round_behaviour")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn create_close_question_unsaved() {
    let sc = script();
    let app = minted(&sc);
    // Closing with a Minted card and unsaved Create input asks T16 (SL-6).
    request_close(&app);
    assert!(app.window().is_visible(), "closed without asking");
    assert!(has_label(&app, texts::T16));
    assert!(by_role(&app, AccessibleRole::Button, "Close without saving").is_some());
    assert!(by_role(&app, AccessibleRole::Button, "Go back").is_some());
    // "Go back": the question goes, Refugium stays open, the card stays.
    press(&app, "Go back");
    assert!(!has_label(&app, texts::T16));
    assert!(app.window().is_visible());
    assert!(app.global::<CreateBridge>().get_minted());
    // "Close without saving": Refugium closes.
    request_close(&app);
    assert!(has_label(&app, texts::T16));
    press(&app, "Close without saving");
    assert!(!app.window().is_visible(), "Close did not close");
}

#[test]
fn create_print_button() {
    let sc = script();
    let app = minted(&sc);
    // "Print…": shown disabled, with its reason.
    let print = by_role(&app, AccessibleRole::Button, "Print…").expect("Print…");
    assert!(
        !print.accessible_enabled().unwrap_or(true),
        "Print… is enabled"
    );
    assert_eq!(print.accessible_description().unwrap(), PRINT_REASON);
    assert!(has_label(&app, PRINT_REASON));
    print.invoke_accessible_default_action();
    // The close question counts only Save: still asked (T16: a card and
    // unsaved input).
    request_close(&app);
    assert!(has_label(&app, texts::T16));
    press(&app, "Go back");
    // Save, at a scratch path in place of the home directory's.
    let dir = scratch("print");
    let path = dir.join("kit-notes.txt");
    press(&app, "Save as text file…");
    let field = by_role(&app, AccessibleRole::TextInput, "Save to").expect("the path field");
    assert!(
        field
            .accessible_value()
            .unwrap()
            .ends_with("kit-notes-d4b55973d663a7a1.txt"),
        "{:?}",
        field.accessible_value()
    );
    field.set_accessible_value(path.display().to_string());
    // Two buttons are labelled Save (the header's and the dialog's): the
    // dialog's by its element id (save/load r1-m10).
    common::press_id(&app, "CreateScreen::kit-notes-save");
    assert!(path.is_file(), "nothing saved");
    let b = app.global::<CreateBridge>();
    assert!(!b.get_save_open(), "the dialog stays open");
    // The card is saved but the draft is not: closing asks T15 (SL-6).
    request_close(&app);
    assert!(has_label(&app, texts::T15));
    assert!(app.window().is_visible());
}

#[test]
fn create_screens_render_model() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    // Step 1: the presets, the header switch, Manual disabled with its reason.
    for p in ["Owner and heir", "2-of-3 and heir", "3-of-5 and two heirs"] {
        assert!(common::shows_line(&app, p), "{p}");
    }
    assert!(
        !common::shows_line(&app, "Owner and heir (taproot)"),
        "Guided shows no -tr form"
    );
    assert!(common::shows_line(&app, "Guided"));
    assert!(common::shows_line(&app, "Advanced"));
    assert!(common::shows_line(
        &app,
        "Manual (your own template) is not part of this version."
    ));
    // Steps 6 to 9 on the rail, locked (C9-16 row 3): Q-6's line is not shown; T-CE-40 shows in
    // the rail's reason line, naming the first step not done (nothing is chosen: Start).
    assert!(!common::shows_line(
        &app,
        "Engraving, the closing sitting, signer registration and the first address \
         are not part of this version."
    ));
    // The letter table (the plane draws it on the seed page, step 4), verbatim, and its hint.
    fill_steps_1_and_2(&app);
    assert!(b.invoke_open_step(4));
    settle(&app);
    press(&app, "Show the letter table");
    assert!(common::shows_line(
        &app,
        "seed letters (a seed's letter is its word 1's block of 128 in the English list):"
    ));
    assert!(common::shows_line(&app, "  A: abandon … avocado"));
    assert!(common::shows_line(&app, "  P: useless … zoo"));
    assert!(common::shows_line(
        &app,
        create::menu::seedpage::PARAGRAPHS[0]
    ));
    // Step 3: the path call's panel under "Show details", with Create's
    // --keys legend (D24-E20, D24-E29); the key-record text and the
    // other-cards tick (D24-E24).
    settle(&app);
    assert!(common::shows_line(&app, create::KEY_RECORD_TEXT));
    // DS-14 (walk-create F13): nothing is Brought here, so the question is not asked.
    assert!(!common::shows_line(
        &app,
        "No other mr1 or md1 card of mine is on these paths"
    ));
    assert!(!common::shows_line(
        &app,
        "Export each seat's key at this path"
    ));
    press(&app, "Show details");
    settle(&app);
    let line = b.get_path_text().to_string();
    assert!(
        line.starts_with("mr: create needs a key for every seat:"),
        "{line}"
    );
    assert!(common::shows_line(&app, &line));
    assert!(common::shows_line(
        &app,
        "`--keys` is the Key record field of each seat at step 3."
    ));
    // A key in another wallet's form: its refusal under the field.
    b.invoke_edit_key(0, "vpubXYZ".into());
    assert!(common::shows_line(
        &app,
        "This key is in a wallet-specific form (vpub…). Export it from your signer as a plain \
         tpub key record, `[fingerprint/path]tpub…`, at this seat's path."
    ));
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    // Step 4: Mint, then the Minted state's texts; mr's text under
    // Minted's "Show details" (D24-E27).
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_minted());
    press(&app, "Show details");
    settle(&app);
    for t in [
        "Set id",
        "Refugium digest",
        "Refugium plate",
        "What mr printed",
    ] {
        assert!(common::shows_line(&app, t), "{t}");
    }
    assert!(common::shows_line(&app, "d4b55973d663a7a1"));
    assert!(common::shows_line(&app, "aa92eb63129bd726"));
    assert!(common::shows_line(
        &app,
        "mr1ppgqs30yd2rzqqgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkjra00f9wjrukv"
    ));
    let todos: Vec<String> = slint::Model::iter(&b.get_todos())
        .map(|s| s.to_string())
        .collect();
    assert_eq!(todos.len(), 4, "{todos:?}");
    // Each to-do is spoken "To do: <text>"; its text is drawn as it is.
    let items = common::text_items(app.window());
    for t in &todos {
        assert!(items.iter().any(|i| &i.text == t), "{t}");
    }
}

/// Added by the implementer (FOLLOWUPS gui-d23-2-whole-diff-deferred-minors
/// M-3): the Node screen gates its fields, Connect and its job line on any
/// job (UI §4.2.1 "One Core job at a time"), here a Mint, not on a Connect
/// only.
#[test]
fn node_screen_gated_during_mint() {
    let sc = ScriptedCore::new().synced(now());
    let go = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    // The Mint's tip read is held: the job runs.
    let nb = app.global::<NodeBridge>();
    assert!(nb.get_job_running());
    assert!(!nb.get_connecting());
    app.global::<ShellBridge>().invoke_navigate(Route::Node);
    assert_eq!(route(&app), Route::Node);
    assert_eq!(
        nb.get_job_line(),
        "Refugium Wallet is minting the Refugium."
    );
    assert!(has_label(&app, "Refugium Wallet is minting the Refugium."));
    for field in ["Port", "Cookie file"] {
        let f = by_role(&app, AccessibleRole::TextInput, field).unwrap();
        assert_eq!(f.accessible_enabled(), Some(false), "{field}");
    }
    let connect = by_role(&app, AccessibleRole::Button, "Connect").unwrap();
    assert_eq!(connect.accessible_enabled(), Some(false));
    // The Mint ends: everything enabled again.
    go.send(()).unwrap();
    settle(&app);
    assert!(!nb.get_job_running());
    assert!(!has_label(&app, "Refugium Wallet is minting the Refugium."));
    let f = by_role(&app, AccessibleRole::TextInput, "Port").unwrap();
    assert_eq!(f.accessible_enabled(), Some(true));
    assert!(b.get_minted());
}

/// D23-3 STOP 8 (option C; `design/agent-reports/
/// gui-d23-3-stops-decided.md`): while a Mint job runs, steps 1 to 3's
/// inputs are disabled with Mint's line and a change is refused; the Mint's
/// card is shown when it ends.
#[test]
fn stop_8_inputs_disabled_during_mint() {
    const MINT_LINE: &str = "Refugium Wallet is minting the Refugium.";
    let sc = ScriptedCore::new().synced(now());
    let go = sc.hold();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.get_inputs_enabled());
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    assert!(app.global::<NodeBridge>().get_job_running());
    assert!(!b.get_inputs_enabled());
    assert_eq!(b.get_inputs_reason(), MINT_LINE);
    let disabled = |role: AccessibleRole, label: &str| {
        let e = by_role(&app, role, label)
            .unwrap_or_else(|| panic!("no {label:?} in {:?}", labels_of(&app, role)));
        assert_eq!(e.accessible_enabled(), Some(false), "{label} enabled");
    };
    // Step 1 (Start): the switch.
    assert!(b.invoke_open_step(1));
    assert!(has_label(&app, MINT_LINE), "step 1 shows Mint's line");
    disabled(AccessibleRole::Tab, "Guided");
    disabled(AccessibleRole::Tab, "Advanced");
    // Step 2 (People): names.
    assert!(b.invoke_open_step(2));
    assert!(has_label(&app, MINT_LINE), "step 2 shows Mint's line");
    disabled(AccessibleRole::TextInput, "Name");
    // Step 4 (Seeds): the key fields and the other-cards tick (R-7).
    assert!(b.invoke_open_step(4));
    assert!(has_label(&app, MINT_LINE), "step 4 shows Mint's line");
    disabled(AccessibleRole::TextInput, "Key record for Ann's seed");
    // A change pressed anyway is refused.
    b.invoke_set_name(0, "Anne".into());
    // The Mint ends: its card, for the inputs it was pressed with.
    go.send(()).unwrap();
    settle(&app);
    assert!(b.get_inputs_enabled());
    assert_eq!(b.get_inputs_reason(), "");
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    assert_eq!(b.get_set_id(), "d4b55973d663a7a1");
    assert!(b.invoke_open_step(1));
    let guided = by_role(&app, AccessibleRole::Tab, "Guided").unwrap();
    assert_eq!(guided.accessible_enabled(), Some(true));
}
/// Ratification batch item 34 (erratum D24-E12): after Advanced to Guided
/// drops the consent a Minted card was minted under, Guided (which shows no
/// consent tick) disables "Save as text file…" with "Switch to Advanced and
/// tick the consent again to save this card."; back in Advanced, with the
/// tick shown, the text is "Tick the consent again to save this Refugium.".
#[test]
fn ratify_item_34_guided_consent_text() {
    const GUIDED: &str = "Switch to Advanced and tick the consent again to save this Refugium.";
    const ADVANCED: &str = "Tick the consent again to save this Refugium.";
    let sc = script();
    // The tick's Mint job reads the tip too.
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_set_advanced(true);
    common::same_seed_ready(&app);
    settle(&app);
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    settle(&app);
    by_role(&app, AccessibleRole::Checkbox, "--same-seed")
        .expect("the --same-seed tick")
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    let save = || by_role(&app, AccessibleRole::Button, "Save as text file…").expect("Save");
    assert!(
        save().accessible_enabled().unwrap_or(false),
        "Save disabled"
    );
    // Advanced to Guided drops the tick: the card stays, Save waits with
    // the Guided text.
    b.invoke_set_advanced(false);
    assert!(b.get_minted(), "the card is cleared");
    assert!(
        by_role(&app, AccessibleRole::Checkbox, "--same-seed").is_none(),
        "Guided shows a consent tick"
    );
    assert!(!save().accessible_enabled().unwrap_or(true), "Save enabled");
    assert_eq!(save().accessible_description().unwrap(), GUIDED);
    assert!(has_label(&app, GUIDED), "no Guided gate text under Save");
    assert!(!has_label(&app, ADVANCED));
    // Back in Advanced, the tick is shown again (unticked): the Advanced
    // text.
    b.invoke_set_advanced(true);
    assert!(
        by_role(&app, AccessibleRole::Checkbox, "--same-seed").is_some(),
        "Advanced shows no consent tick"
    );
    assert!(!save().accessible_enabled().unwrap_or(true), "Save enabled");
    assert_eq!(save().accessible_description().unwrap(), ADVANCED);
    assert!(
        has_label(&app, ADVANCED),
        "no Advanced gate text under Save"
    );
    assert!(!has_label(&app, GUIDED));
}

/// Ratification batch item 34, STOP 2 ruling (Brian 2026-10-21): the save
/// dialog's own wait text (`SaveResult::Waits`), when "Save" is pressed in
/// the dialog after the consent dropped, is the Guided text in Guided and
/// "Tick the consent again to save this Refugium." in Advanced; nothing is
/// written.
#[test]
fn ratify_item_34_save_dialog_waits_guided_text() {
    const GUIDED: &str = "Switch to Advanced and tick the consent again to save this Refugium.";
    const ADVANCED: &str = "Tick the consent again to save this Refugium.";
    let sc = script();
    // The tick's Mint job reads the tip too.
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_set_advanced(true);
    common::same_seed_ready(&app);
    settle(&app);
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    settle(&app);
    by_role(&app, AccessibleRole::Checkbox, "--same-seed")
        .expect("the --same-seed tick")
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    // The dialog opens while Save is enabled.
    press(&app, "Save as text file…");
    assert!(b.get_save_open(), "the dialog did not open");
    let path = scratch("ratify-34-dialog").join("kit-notes.txt");
    let _ = std::fs::remove_file(&path);
    b.set_save_path(path.display().to_string().into());
    // Advanced to Guided drops the tick; "Save" in the dialog waits.
    b.invoke_set_advanced(false);
    b.invoke_save();
    assert_eq!(b.get_save_message(), GUIDED);
    assert!(has_label(&app, GUIDED), "the dialog's Guided wait text");
    assert!(!path.exists(), "written while the consent is unticked");
    // In Advanced (tick shown, unticked): the Advanced text.
    b.invoke_set_advanced(true);
    b.invoke_save();
    assert_eq!(b.get_save_message(), ADVANCED);
    assert!(has_label(&app, ADVANCED), "the dialog's Advanced wait text");
    assert!(!path.exists(), "written while the consent is unticked");
}

// ---- Walk-2 PR 2, S6: step 1's cards (D24-E22) -------------------------------

const C_PANEL: slint::Color = slint::Color::from_rgb_u8(0x0B, 0x16, 0x28);
const C_PANEL_RAISED: slint::Color = slint::Color::from_rgb_u8(0x12, 0x28, 0x4A);
const C_CONTROL_EDGE: slint::Color = slint::Color::from_rgb_u8(0x5F, 0x80, 0xAE);
const C_LINE: slint::Color = slint::Color::from_rgb_u8(0x16, 0x29, 0x4A);
const C_ICE: slint::Color = slint::Color::from_rgb_u8(0x7C, 0xC4, 0xFF);
const C_ICE_LIGHT: slint::Color = slint::Color::from_rgb_u8(0x9D, 0xD3, 0xFF);
const C_HEIR: slint::Color = slint::Color::from_rgb_u8(0xC9, 0xB6, 0xF2);
const C_FROST: slint::Color = slint::Color::from_rgb_u8(0xCF, 0xE9, 0xFF);
const C_ON_FROST: slint::Color = slint::Color::from_rgb_u8(0x05, 0x21, 0x3F);

/// A step 1 card as seen: (label, x, y, width, height, checked,
/// description).
type ShapeCardSeen = (String, f32, f32, f32, f32, bool, String);

/// The step 1 cards on screen, in reading order.
fn shape_cards(app: &AppWindow) -> Vec<ShapeCardSeen> {
    let mut v: Vec<_> = ElementHandle::find_by_element_type_name(app, "ShapeCard")
        .map(|e| {
            let (p, s) = (e.absolute_position(), e.size());
            (
                e.accessible_label().unwrap_or_default().to_string(),
                p.x,
                p.y,
                s.width,
                s.height,
                e.accessible_checked().unwrap_or(false),
                e.accessible_description().unwrap_or_default().to_string(),
            )
        })
        .collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.1.total_cmp(&b.1)));
    v
}

/// The box drawn at a card's own rect (its frame).
fn frame_of(app: &AppWindow, card: &ShapeCardSeen) -> Option<common::BoxItem> {
    common::boxes(app.window()).into_iter().find(|b| {
        b.types.iter().any(|t| t == "ShapeCard")
            && (b.rect.0 - card.1).abs() < 0.5
            && (b.rect.1 - card.2).abs() < 0.5
    })
}

#[test]
fn create_step1_cards_on_screen() {
    use refugium_view::create::cards::preset_card;
    use refugium_view::dashboard::format::{Dating, Tip};
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    let dating = Dating::Live(Tip {
        height: 324_700,
        time: i64::try_from(now()).unwrap() - 660,
    });
    let mut failures = Vec::new();
    let cards = shape_cards(&app);
    let titles: Vec<&str> = cards.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Owner and heir",
            "2-of-3 and heir",
            "3-of-5 and two heirs",
            "Build my own"
        ]
    );
    for (c, name) in cards.iter().zip(["owner-heir", "2of3-heir", "3of5-2heirs"]) {
        let want = preset_card(name, dating).unwrap().spoken;
        if c.6 != want {
            failures.push(format!("{}: described {:?}, not {want:?}", c.0, c.6));
        }
        if c.5 {
            failures.push(format!("{}: checked at rest", c.0));
        }
        match frame_of(&app, c) {
            Some(f)
                if f.background == C_PANEL
                    && (f.border_width - 1.0).abs() < 0.01
                    && f.border_color == C_CONTROL_EDGE
                    && (f.radius - 16.0).abs() < 0.01 => {}
            other => failures.push(format!("{} at rest: {other:?}", c.0)),
        }
    }
    let roles: Vec<Option<AccessibleRole>> =
        ElementHandle::find_by_element_type_name(&app, "ShapeCard")
            .map(|e| e.accessible_role())
            .collect();
    assert!(
        roles
            .iter()
            .all(|r| *r == Some(AccessibleRole::RadioButton)),
        "{roles:?}"
    );
    let items = common::text_items(app.window());
    for p in ["owner-heir", "2of3-heir", "3of5-2heirs"] {
        let blurb = preset_card(p, dating).unwrap().blurb;
        match items.iter().find(|t| t.text == blurb) {
            Some(t) if (t.line_height_factor.unwrap_or(1.0) - 1.5 / 1.3).abs() <= 0.001 => {}
            other => failures.push(format!("{p}'s blurb: {other:?}")),
        }
    }
    // Pressing "2-of-3 and heir" checks it.
    by_role(&app, AccessibleRole::RadioButton, "2-of-3 and heir")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    let chosen: Vec<String> = slint::Model::iter(&b.get_presets())
        .filter(|p| p.selected)
        .map(|p| p.name.to_string())
        .collect();
    assert_eq!(chosen, ["2of3-heir"]);
    let cards = shape_cards(&app);
    let c = cards.iter().find(|c| c.0 == "2-of-3 and heir").unwrap();
    if !c.5 {
        failures.push("2-of-3 and heir not checked".to_owned());
    }
    match frame_of(&app, c) {
        Some(f)
            if f.background == C_PANEL_RAISED
                && (f.border_width - 1.0).abs() < 0.01
                && f.border_color == C_ICE => {}
        other => failures.push(format!("the chosen card's frame: {other:?}")),
    }
    // The card's shadow: Slint draws it as its own item at the card's rect.
    let glow = common::shadows(app.window())
        .into_iter()
        .find(|s| (s.rect.0 - c.1).abs() < 0.5 && (s.rect.1 - c.2).abs() < 0.5);
    match glow {
        Some(s)
            if (s.blur - 24.0).abs() < 0.01
                && s.offset == (0.0, 0.0)
                && s.color.red() == C_ICE.red()
                && s.color.green() == C_ICE.green()
                && s.color.blue() == C_ICE.blue()
                && (f32::from(s.color.alpha()) / 255.0 - 0.25).abs() < 0.01 => {}
        other => failures.push(format!("the chosen card's glow: {other:?}")),
    }
    let items = common::text_items(app.window());
    let inside = |t: &common::TextItem| {
        t.rect.0 >= c.1 - 0.5
            && t.rect.1 >= c.2 - 0.5
            && t.rect.0 + t.rect.2 <= c.1 + c.3 + 0.5
            && t.rect.1 + t.rect.3 <= c.2 + c.4 + 0.5
    };
    let title = items
        .iter()
        .find(|t| inside(t) && t.text == "2-of-3 and heir");
    let chip = items.iter().find(|t| inside(t) && t.text == "Added");
    match (title, chip) {
        (Some(t), Some(ch)) => {
            if t.family.as_deref() != Some("Cinzel") || t.size != Some(19.0) {
                failures.push(format!("the title's look: {t:?}"));
            }
            if ch.rect.0 < t.rect.0 + t.rect.2 - 0.5
                || ch.family.as_deref() != Some("Refugium Sans")
                || ch.size != Some(12.0)
                || ch.weight != Some(600)
                || ch.color != C_ON_FROST
            {
                failures.push(format!("the chip: {ch:?}"));
            }
            let ground = common::boxes(app.window()).into_iter().find(|bx| {
                bx.rect.0 <= ch.rect.0
                    && bx.rect.1 <= ch.rect.1
                    && bx.rect.0 + bx.rect.2 >= ch.rect.0 + ch.rect.2
                    && bx.rect.1 + bx.rect.3 >= ch.rect.1 + ch.rect.3
                    && bx.background == C_ICE_LIGHT
            });
            if ground.is_none() {
                failures.push("no ice-light ground under the chip".to_owned());
            }
        }
        other => failures.push(format!("the title and chip: {other:?}")),
    }
    // Its parts top to bottom, a dot per line.
    let card = preset_card("2of3-heir", dating).unwrap();
    let mut order = vec![card.blurb.to_owned()];
    order.extend(card.lines.iter().map(|l| l.text.clone()));
    let ys: Vec<Option<f32>> = order
        .iter()
        .map(|t| {
            items
                .iter()
                .find(|i| inside(i) && &i.text == t)
                .map(|i| i.rect.1)
        })
        .collect();
    if ys.iter().any(Option::is_none) || ys.windows(2).any(|w| w[0] >= w[1]) {
        failures.push(format!(
            "the card's parts out of order: {order:?} at {ys:?}"
        ));
    }
    let dots: Vec<common::BoxItem> = common::boxes(app.window())
        .into_iter()
        .filter(|bx| {
            (bx.rect.2 - 8.0).abs() < 0.01
                && (bx.rect.3 - 8.0).abs() < 0.01
                && bx.rect.0 >= c.1
                && bx.rect.1 >= c.2
                && bx.rect.1 <= c.2 + c.4
        })
        .collect();
    for (line, want) in card.lines.iter().zip([C_ICE, C_HEIR]) {
        let y = items
            .iter()
            .find(|i| inside(i) && i.text == line.text)
            .map(|i| (i.rect.1, i.rect.1 + i.rect.3));
        let dot = y.and_then(|(t, bt)| {
            dots.iter()
                .find(|d| d.rect.1 >= t - 0.5 && d.rect.1 + d.rect.3 <= bt + 0.5)
        });
        if dot.is_none_or(|d| d.background != want) {
            failures.push(format!("{:?}'s dot: {dot:?}", line.text));
        }
    }
    let note = preset_card("3of5-2heirs", dating)
        .unwrap()
        .heir_note
        .unwrap();
    if !common::text_items(app.window())
        .iter()
        .any(|t| t.text == note && t.within("ShapeCard"))
    {
        failures.push("no heir-1 line on the 3-of-5 card".to_owned());
    }
    // Walk-2 PR 3 [D24-E20]: no card shows mr's description.
    for (name, _, d) in mr_codec::app::create::TEMPLATE_PRESETS {
        if common::text_items(app.window())
            .iter()
            .any(|t| t.text == d && t.within("ShapeCard"))
        {
            failures.push(format!("{name}'s card shows mr's description"));
        }
    }
    // The cards' texts are no Tab stops; no text holds "plate".
    let mut stops = Vec::new();
    app.root_element().visit_descendants(|e| {
        if e.accessible_role()
            .is_some_and(|r| common::INTERACTIVE.contains(&r))
        {
            stops.push(e.accessible_label().unwrap_or_default().to_string());
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    for t in order.iter().chain([&card.title]) {
        if t != &card.title && stops.contains(t) {
            failures.push(format!("{t:?} is a Tab stop"));
        }
    }
    let plate: Vec<String> = common::text_items(app.window())
        .into_iter()
        .filter(|t| {
            t.within("Step1")
                && t.text
                    .to_lowercase()
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == "plate" || w == "plates")
        })
        .map(|t| t.text)
        .collect();
    if !plate.is_empty() {
        failures.push(format!("step 1 says \"plate\": {plate:?}"));
    }
    // Advanced: seven cards, each -tr after its wsh form, Build my own last.
    b.invoke_set_advanced(true);
    settle(&app);
    let titles: Vec<String> = shape_cards(&app).into_iter().map(|c| c.0).collect();
    if titles.len() != 7
        || titles.last().map(String::as_str) != Some("Build my own")
        || titles.iter().position(|t| t == "Owner and heir (taproot)")
            != titles
                .iter()
                .position(|t| t == "Owner and heir")
                .map(|i| i + 1)
    {
        failures.push(format!("Advanced: {titles:?}"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn preset_card_text_stays_clear_when_heir_conditions_wrap() {
    use slint::Model;
    let app = open_create(&script());
    let bridge = app.global::<CreateBridge>();
    bridge.invoke_set_advanced(true);
    let names: Vec<_> = bridge.get_presets().iter().map(|p| p.name).collect();
    for mode in ["Map", "Cards", "Register", "Guided"] {
        app.global::<mr_gui::ui::Theme>()
            .set_dashboard_view(mode.into());
        for width in [960.0, 1156.0, 1440.0] {
            app.window()
                .set_size(slint::LogicalSize::new(width, 2000.0));
            for name in &names {
                bridge.invoke_choose_preset(name.clone());
                settle(&app);
                let labels: Vec<_> = common::text_items(app.window())
                    .into_iter()
                    .filter(|t| t.within("ShapeCard"))
                    .collect();
                assert!(labels.iter().any(|t| t.text.starts_with("Heir 2 alone")));
                for (i, a) in labels.iter().enumerate() {
                    let (x, y, w, h) = a.rect;
                    for b in &labels[i + 1..] {
                        let (xx, yy, ww, hh) = b.rect;
                        let dx = (x + w).min(xx + ww) - x.max(xx);
                        let dy = (y + h).min(yy + hh) - y.max(yy);
                        assert!(
                            dx <= 0.5 || dy <= 0.5,
                            "{mode} at {width} with {name} selected: {:?} overlaps {:?}",
                            a.text,
                            b.text
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn create_step1_cards_per_row() {
    let sc = script();
    let app = open_create(&sc);
    let mut failures = Vec::new();
    for (w, column, per_row) in [
        (576.0, 536.0, 2usize),
        (575.0, 535.0, 1),
        (1156.0, 812.0, 3),
        (1155.0, 811.0, 2),
        (1890.0, 1546.0, 3),
    ] {
        app.window().set_size(slint::LogicalSize::new(w, 2000.0));
        settle(&app);
        // The step's content column: the page title fills it.
        let grid = ElementHandle::find_by_element_type_name(&app, "PageTitle")
            .next()
            .map(|g| g.size().width);
        if grid.is_none_or(|g| (g - column).abs() > 0.5) {
            failures.push(format!("{w}: the content column {grid:?}, not {column}"));
            continue;
        }
        let cards = shape_cards(&app);
        if cards.len() != 4 {
            failures.push(format!("{w}: {} cards, not 4", cards.len()));
            continue;
        }
        let mut rows: Vec<Vec<ShapeCardSeen>> = Vec::new();
        for c in cards {
            match rows.last_mut() {
                Some(r) if (r[0].2 - c.2).abs() < 0.5 => r.push(c),
                _ => rows.push(vec![c]),
            }
        }
        if rows[0].len() != per_row {
            failures.push(format!("{w}: {} cards a row, not {per_row}", rows[0].len()));
        }
        for (i, r) in rows.iter().enumerate() {
            let h = r.iter().map(|c| c.4).fold(0.0, f32::max);
            for (j, c) in r.iter().enumerate() {
                if (c.3 - r[0].3).abs() > 0.5 || (c.4 - h).abs() > 0.5 {
                    failures.push(format!("{w}: row {i} card {j} {}x{}", c.3, c.4));
                }
                if j > 0 && (c.1 - (r[j - 1].1 + r[j - 1].3) - 16.0).abs() > 0.5 {
                    failures.push(format!("{w}: row {i} cards {j} not 16 px apart"));
                }
            }
            if i > 0 {
                let prev = &rows[i - 1];
                let gap = r[0].2 - (prev[0].2 + prev[0].4);
                if (gap - 16.0).abs() > 0.5 {
                    failures.push(format!("{w}: rows {i} {gap} px apart"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step1_pills_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    let mut failures = Vec::new();
    let group = common::boxes(app.window())
        .into_iter()
        .find(|bx| bx.types.iter().any(|t| t == "PillGroup"));
    match &group {
        Some(g)
            if g.background == C_PANEL
                && (g.border_width - 1.0).abs() < 0.01
                && g.border_color == C_LINE
                && (g.radius - 12.0).abs() < 0.01 => {}
        other => failures.push(format!("the pill group: {other:?}")),
    }
    let tab = |label: &str| by_role(&app, AccessibleRole::Tab, label);
    for (label, chosen) in [("Guided", true), ("Advanced", false)] {
        let Some(t) = tab(label) else {
            failures.push(format!("no {label} tab"));
            continue;
        };
        let (p, s) = (t.absolute_position(), t.size());
        if (s.height - 44.0).abs() > 0.5 {
            failures.push(format!("{label} {} px high", s.height));
        }
        if let Some(g) = &group
            && (p.x - g.rect.0 - 4.0).abs() > 0.5
            && label == "Guided"
        {
            failures.push(format!("the group's padding: {} to {}", g.rect.0, p.x));
        }
        let fill = common::boxes(app.window()).into_iter().find(|bx| {
            bx.types.iter().any(|t| t == "Pill")
                && (bx.rect.0 - p.x).abs() < 0.5
                && (bx.rect.1 - p.y).abs() < 0.5
        });
        let text = common::text_items(app.window())
            .into_iter()
            .find(|t| t.text == label && t.within("Pill"));
        if chosen
            && (fill.as_ref().is_none_or(|f| f.background != C_FROST)
                || text.as_ref().is_none_or(|t| t.color != C_ON_FROST))
        {
            failures.push(format!("{label} chosen: {fill:?} {text:?}"));
        }
    }
    let manual = ElementHandle::find_by_accessible_label(&app, "Manual")
        .find(|e| e.accessible_role() == Some(AccessibleRole::Tab));
    match manual {
        Some(m)
            if (m.computed_opacity() - 0.5).abs() < 0.01
                && m.accessible_enabled() == Some(false) =>
        {
            let reason = common::text_items(app.window())
                .into_iter()
                .find(|t| t.text == create::MANUAL_REASON && !t.within("Pill"));
            match (reason, &group) {
                (Some(r), Some(g))
                    if r.rect.1 >= g.rect.1 + g.rect.3
                        && r.family.as_deref() == Some("Refugium Sans")
                        && r.size == Some(14.0) => {}
                (r, _) => failures.push(format!("Manual's reason: {r:?}")),
            }
        }
        other => failures.push(format!(
            "Manual: {:?}",
            other.map(|m| (m.computed_opacity(), m.accessible_enabled()))
        )),
    }
    b.invoke_set_advanced(true);
    settle(&app);
    for label in ["none", "classic"] {
        let Some(t) = tab(label) else {
            failures.push(format!("no slot-table pill {label}"));
            continue;
        };
        let p = t.absolute_position();
        let fill = common::boxes(app.window()).into_iter().find(|bx| {
            bx.types.iter().any(|t| t == "Pill")
                && (bx.rect.0 - p.x).abs() < 0.5
                && (bx.rect.1 - p.y).abs() < 0.5
        });
        let at_rest = label == "classic";
        if at_rest
            && fill.as_ref().is_none_or(|f| {
                f.background != C_PANEL
                    || (f.border_width - 1.0).abs() > 0.01
                    || f.border_color != C_CONTROL_EDGE
            })
        {
            failures.push(format!("slot-table pill {label} at rest: {fill:?}"));
        }
        if !at_rest && fill.as_ref().is_none_or(|f| f.background != C_FROST) {
            failures.push(format!("slot-table pill {label} chosen: {fill:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The presses themselves, a preset card and then the pill "classic": the pill the screen shows
/// as chosen is the slot table the shapes file holds, and an own refuge is named beside it.
#[test]
fn create_step1_card_then_classic_pill_is_what_is_made() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_set_advanced(true);
    b.invoke_choose_preset("owner-heir".into());
    settle(&app);
    let tab = |label: &str| {
        by_role(&app, AccessibleRole::Tab, label).unwrap_or_else(|| panic!("no pill {label}"))
    };
    let made = || {
        common::kept_create().with_model(&app, |m| {
            m.shapes_text(refugium_node::node::Tip {
                blocks: 324_700,
                mediantime: 1_790_985_704,
            })
        })
    };
    for (pill, other) in [("classic", "none"), ("none", "classic")] {
        tab(pill).invoke_accessible_default_action();
        settle(&app);
        assert_eq!(tab(pill).accessible_item_selected(), Some(true), "{pill}");
        assert_eq!(tab(other).accessible_item_selected(), Some(false), "{pill}");
        let file = made();
        assert!(
            file.contains(&format!("\nslots {pill}\n")),
            "{pill}: {file}"
        );
    }
    tab("classic").invoke_accessible_default_action();
    b.invoke_choose_preset(create::menu::BMO_CARD.into());
    settle(&app);
    let own = common::kept_create().with_model(&app, |m| {
        let r = *m.refuges().last().expect("the own refuge");
        m.refuge_name(r)
    });
    assert!(common::shows_line(
        &app,
        &format!("The slot table is for the presets. Your own refuge {own} is made with none.")
    ));
}

// ---- Walk-2 PR 2, S7: step 2's page (D24-E23) ---------------------------------

const C_AMBER: slint::Color = slint::Color::from_rgb_u8(0xF2, 0xB3, 0x5B);
/// An element's rect: x, y, width, height.
fn rect(e: &ElementHandle) -> (f32, f32, f32, f32) {
    let (p, s) = (e.absolute_position(), e.size());
    (p.x, p.y, s.width, s.height)
}

/// Whether `inner` lies inside `outer` (0.5 px).
fn within(inner: (f32, f32, f32, f32), outer: (f32, f32, f32, f32)) -> bool {
    inner.0 >= outer.0 - 0.5
        && inner.1 >= outer.1 - 0.5
        && inner.0 + inner.2 <= outer.0 + outer.2 + 0.5
        && inner.1 + inner.3 <= outer.1 + outer.3 + 0.5
}

/// The elements of type `ty`, in reading order.
fn of_type(app: &AppWindow, ty: &str) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(app, ty).collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

/// The example with its two records, back at step 2.
fn example_at_step2(sc: &ScriptedCore) -> AppWindow {
    let app = open_create(sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    settle(&app);
    assert!(b.invoke_open_step(2));
    settle(&app);
    app
}

#[test]
fn create_cleared_notice_on_screen() {
    let sc = script();
    let app = example_at_step2(&sc);
    let b = app.global::<CreateBridge>();
    // Plane: a seed that takes another letter loses its key field, and the amber notice names it.
    let h = common::kept_create();
    let ben_seed = h.with_model(&app, |m| SeedId {
        n: 1,
        person: m.people()[1],
        kind: SeedKind::Heir,
    });
    assert!(h.with_model(&app, |m| m.set_seed_letter(ben_seed, 'O')));
    let notice = h
        .with_model(&app, |m| m.cleared_notice())
        .expect("the change clears Ben's key record");
    settle(&app);
    let shows_under_intro = |app: &AppWindow| {
        let intro = of_type(app, "PageIntro").first().map(rect);
        common::text_items(app.window()).iter().any(|t| {
            t.input
                && t.text == notice
                && t.color == C_AMBER
                && intro.is_some_and(|i| t.rect.1 >= i.1 + i.3)
        })
    };
    assert!(shows_under_intro(&app), "step 2: no notice under the intro");
    assert!(b.invoke_open_step(1));
    settle(&app);
    assert!(shows_under_intro(&app), "step 1: no notice under the intro");
    assert!(b.invoke_open_step(2));
    h.with_model(&app, |m| m.set_seed_letter(ben_seed, 'P'));
    assert!(b.invoke_open_step(4));
    settle(&app);
    for n in [1, 2] {
        assert!(b.invoke_open_step(n));
        settle(&app);
        assert!(
            !common::text_items(app.window())
                .iter()
                .any(|t| t.text == notice),
            "step {n}: the notice after step 3 opened"
        );
    }
}

// ---- Walk-2 PR 2, S8: steps 3 and 4's pages (D24-E24, D24-E25) -----------------

const TICK: &str = "No other mr1 or md1 card of mine is on these paths";

#[test]
fn create_step3_page_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    let mut failures = Vec::new();
    let items = common::text_items(app.window());
    let top = |t: &str| {
        items
            .iter()
            .filter(|i| i.text == t && i.color.alpha() > 0)
            .map(|i| i.rect.1)
            .reduce(f32::min)
    };
    let first = |ty: &str| of_type(&app, ty).first().map(|e| e.absolute_position().y);
    let key_field = |spoken: &str| {
        ElementHandle::find_by_accessible_label(&app, spoken)
            .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
            .map(|e| e.absolute_position().y)
    };
    let tops = [
        ("kicker", first("StepKicker")),
        ("title", first("PageTitle")),
        ("intro", first("PageIntro")),
        ("Owner's line", top("Ann's seed · seed B · Ann")),
        ("Owner's path", top("m/270028'/1'/0'")),
        ("Owner's key field", key_field("Key record for Ann's seed")),
        ("Heir's line", top("Ben's seed · seed P · Ben")),
        ("Heir's key field", key_field("Key record for Ben's seed")),
        ("the key-record text", top(create::KEY_RECORD_TEXT)),
        (
            "Show details",
            by_role(&app, AccessibleRole::Button, "Show details").map(|e| e.absolute_position().y),
        ),
    ];
    let missing: Vec<&str> = tops
        .iter()
        .filter(|(_, y)| y.is_none())
        .map(|(n, _)| *n)
        .collect();
    if !missing.is_empty() {
        failures.push(format!("not on step 3: {missing:?}"));
    } else {
        for w in tops.windows(2) {
            if w[0].1.unwrap() >= w[1].1.unwrap() {
                failures.push(format!("{} not above {}", w[0].0, w[1].0));
            }
        }
    }
    // Owner's block: its line, its Path line, its field.
    match items.iter().find(|t| t.text == "Ann's seed · seed B · Ann") {
        Some(t)
            if t.family.as_deref() == Some("Refugium Sans")
                && t.size == Some(15.0)
                && t.weight == Some(600) => {}
        other => failures.push(format!("Owner's line: {other:?}")),
    }
    let label = items.iter().find(|t| t.text == "Path:" && !t.input);
    let path = items
        .iter()
        .find(|t| t.text == "m/270028'/1'/0'" && t.input);
    match (label, path) {
        (Some(l), Some(p)) => {
            if l.family.as_deref() != Some("Refugium Sans")
                || l.size != Some(14.0)
                || l.color != slint::Color::from_rgb_u8(0xB7, 0xCB, 0xE4)
            {
                failures.push(format!("\"Path:\" look: {l:?}"));
            }
            if p.family.as_deref() != Some("Refugium Mono") || p.size != Some(14.0) {
                failures.push(format!("the path's look: {p:?}"));
            }
            if (p.rect.0 - (l.rect.0 + l.rect.2) - 8.0).abs() > 0.5
                || (p.rect.1 - l.rect.1).abs() > 4.0
            {
                failures.push(format!(
                    "the path not 8 px right of \"Path:\" on its line: {:?} {:?}",
                    l.rect, p.rect
                ));
            }
        }
        other => failures.push(format!("Owner's Path line: {other:?}")),
    }
    if items.iter().any(|t| t.input && t.text.contains("Path:")) {
        failures.push("\"Path:\" inside a block".to_owned());
    }
    if !items.iter().any(|t| t.text == "Key record" && !t.input) {
        failures.push("no field labelled \"Key record\"".to_owned());
    }
    // DS-14 (walk-create F13): the keys are typed by hand, so the other-cards question is not
    // asked; its layout is checked on a Brought seed (`f13_other_cards_layout_brought_on_screen`).
    if items.iter().any(|t| t.text == "Other Refugium cards") {
        failures.push("the other-cards block shown with nothing Brought".to_owned());
    }
    // The node lost: no Path line, the waiting text.
    sc.clear();
    sc.fail(
        Method::GetNetworkInfo,
        refugium_node::core::Failure::NoReply,
    );
    app.global::<NodeBridge>().invoke_connect();
    settle(&app);
    assert_ne!(app.global::<NodeBridge>().get_state_name(), "Synced");
    let items = common::text_items(app.window());
    if items.iter().any(|t| t.text == "Path:") {
        failures.push("a Path line while waiting".to_owned());
    }
    let wait = items
        .iter()
        .find(|t| {
            t.text
                .starts_with("The path for each seat's key shows once your node is synced")
        })
        .map(|t| t.rect.1);
    if wait.is_none() {
        failures.push("no waiting text".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// DS-14 (walk-create F13), moved here from `create_step3_page_on_screen`: with a seed Brought
/// (and no approval yet) the "Other Refugium cards" title, its text and the tick stand in that
/// order, the title in Cinzel 19, and nothing of the step below the tick; also while the node is
/// lost.
#[test]
fn f13_other_cards_layout_brought_on_screen() {
    use refugium_view::create::menu::seeds::{Make, SeedKind};
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    common::kept_create().with_model(&app, |m| {
        m.keys_by_sitting();
        let heir = m
            .build_seeds()
            .into_iter()
            .find(|s| s.kind == SeedKind::Heir)
            .expect("an heir seed");
        assert!(m.set_seed_make(heir, Make::Existing));
    });
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    let mut failures = Vec::new();
    let order = |app: &AppWindow, failures: &mut Vec<String>, when: &str| {
        let items = common::text_items(app.window());
        let top = |t: &str| {
            items
                .iter()
                .filter(|i| i.text == t && i.color.alpha() > 0)
                .map(|i| i.rect.1)
                .reduce(f32::min)
        };
        let tick_el = by_role(app, AccessibleRole::Checkbox, TICK);
        let tick = tick_el.as_ref().map(|e| e.absolute_position().y);
        match (
            top("Other Refugium cards"),
            top(create::OTHER_CARDS_TEXT),
            tick,
        ) {
            (Some(a), Some(c), Some(t)) if a < c && c < t => {}
            other => failures.push(format!("{when}: title, text, tick: {other:?}")),
        }
        match items.iter().find(|t| t.text == "Other Refugium cards") {
            Some(t) if t.family.as_deref() == Some("Cinzel") && t.size == Some(19.0) => {}
            other => failures.push(format!("{when}: the title's look: {other:?}")),
        }
        let tick_bottom = tick_el
            .as_ref()
            .map_or(0.0, |e| e.absolute_position().y + e.size().height);
        let below: Vec<String> = items
            .into_iter()
            .filter(|i| i.within("Step3") && i.rect.1 > tick_bottom + 0.5 && i.color.alpha() > 0)
            .map(|i| i.text)
            .collect();
        if !below.is_empty() {
            failures.push(format!("{when}: below the tick: {below:?}"));
        }
    };
    order(&app, &mut failures, "synced");
    sc.clear();
    sc.fail(
        Method::GetNetworkInfo,
        refugium_node::core::Failure::NoReply,
    );
    app.global::<NodeBridge>().invoke_connect();
    settle(&app);
    assert_ne!(app.global::<NodeBridge>().get_state_name(), "Synced");
    order(&app, &mut failures, "node lost");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- Walk-2 PR 3, S6: step 1's and step 3's screens (D24-E20, D24-E29) --------

const C_MUTED: slint::Color = slint::Color::from_rgb_u8(0xB7, 0xCB, 0xE4);

/// The text items showing `text`, not inside a text input.
fn plain_texts(app: &AppWindow, text: &str) -> Vec<common::TextItem> {
    common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == text && t.color.alpha() > 0)
        .collect()
}

/// Whether `t` is Plex Sans 14 px in `text-muted`.
fn muted_14(t: &common::TextItem) -> bool {
    t.family.as_deref() == Some("Refugium Sans") && t.size == Some(14.0) && t.color == C_MUTED
}

/// The buttons labelled `label`.
fn buttons(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect()
}

#[test]
fn create_step1_details_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    let calls = sc.calls().len();
    let mut failures = Vec::new();
    let guided = create::CreateModel::new().step1_details();
    let mut adv = create::CreateModel::new();
    adv.set_level(create::Level::Advanced);
    let advanced = adv.step1_details();
    assert_eq!(guided.len(), 4);
    let show = buttons(&app, "Show details");
    assert_eq!(show.len(), 1, "one \"Show details\" on step 1");
    assert_eq!(show[0].accessible_expandable(), Some(true));
    assert_eq!(show[0].accessible_expanded(), Some(false));
    if !plain_texts(
        &app,
        "owner-heir: the owner spends any time, the heir after the epoch deadline",
    )
    .is_empty()
    {
        failures.push("a details line shown while closed".to_owned());
    }
    show[0].invoke_accessible_default_action();
    settle(&app);
    let hide = buttons(&app, "Hide details");
    assert_eq!(hide.len(), 1, "pressed: \"Hide details\"");
    assert_eq!(hide[0].accessible_expanded(), Some(true));
    let shown = |app: &AppWindow, want: &[String], failures: &mut Vec<String>| -> Vec<f32> {
        let mut ys = Vec::new();
        for l in want {
            let found = plain_texts(app, l);
            match found.iter().find(|t| !t.input) {
                Some(t) => {
                    if !muted_14(t) {
                        failures.push(format!("{l:?}: {t:?}"));
                    }
                    ys.push(t.rect.1);
                }
                None => failures.push(format!("{l:?} not shown")),
            }
            if found.iter().any(|t| t.input) {
                failures.push(format!("{l:?} held by a text input"));
            }
        }
        if ys.windows(2).any(|w| w[0] >= w[1]) {
            failures.push(format!("the lines out of order: {ys:?}"));
        }
        ys
    };
    let ys = shown(&app, &guided, &mut failures);
    if guided[3]
        != "Heir 1's wait is 65,535 blocks (`older(65535)`): \"65,535 blocks (409 to 501 days)\" as Refugium Wallet writes it, \
            rounded down, and \"about 410 days\" as mr writes it; at 9 minutes per block it is \
            409.6 days."
    {
        failures.push(format!("heir 1's sentence: {:?}", guided[3]));
    }
    let cards_bottom = of_type(&app, "ShapeCard")
        .iter()
        .map(|e| e.absolute_position().y + e.size().height)
        .fold(0.0f32, f32::max);
    if ys.first().is_none_or(|y| *y < cards_bottom) {
        failures.push(format!(
            "the first line at {:?}, not below the cards ({cards_bottom})",
            ys.first()
        ));
    }
    // Advanced: seven lines, under the slot table's pills.
    b.invoke_set_advanced(true);
    settle(&app);
    let ys = shown(&app, &advanced, &mut failures);
    let pills_bottom = of_type(&app, "Pill")
        .iter()
        .filter(|e| {
            e.accessible_label()
                .is_some_and(|l| l == "none" || l == "classic")
        })
        .map(|e| e.absolute_position().y + e.size().height)
        .fold(0.0f32, f32::max);
    if ys.first().is_none_or(|y| *y < pills_bottom) {
        failures.push(format!(
            "Advanced: the first line at {:?}, not below the slot pills ({pills_bottom})",
            ys.first()
        ));
    }
    // Pressed again: no line.
    press(&app, "Hide details");
    settle(&app);
    if advanced.iter().any(|l| !plain_texts(&app, l).is_empty()) {
        failures.push("closed: a line still shown".to_owned());
    }
    // Opened, then steps 2 and 1 opened again: still open.
    press(&app, "Show details");
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert!(b.invoke_open_step(1));
    settle(&app);
    if buttons(&app, "Hide details").len() != 1 {
        failures.push("not open after steps 2 and 1".to_owned());
    }
    assert_eq!(
        app.global::<RoundBridge>().get_mr_running(),
        0,
        "an mr call"
    );
    assert_eq!(sc.calls().len(), calls, "a Core call by a press");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step3_details_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    let mut failures = Vec::new();
    for t in ["Export each seat's key at this path", "What mr printed"] {
        if !plain_texts(&app, t).is_empty() {
            failures.push(format!("{t:?} shown while closed"));
        }
    }
    let items = common::text_items(app.window());
    let path_labels = items
        .iter()
        .filter(|t| t.text == "Path:" && !t.input)
        .count();
    let paths: Vec<&str> = items
        .iter()
        .filter(|t| t.input && t.text.starts_with("m/270028'/1'/"))
        .map(|t| t.text.as_str())
        .collect();
    if path_labels != 2 || paths != ["m/270028'/1'/0'", "m/270028'/1'/1'"] {
        failures.push(format!("the Path lines: {path_labels} labels, {paths:?}"));
    }
    let show = buttons(&app, "Show details");
    assert_eq!(show.len(), 1, "one \"Show details\" on step 3");
    let heir_field = ElementHandle::find_by_accessible_label(&app, "Key record for Ben's seed")
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
        .map(|e| e.absolute_position().y + e.size().height)
        .unwrap();
    let y = show[0].absolute_position().y;
    if y < heir_field {
        failures.push(format!(
            "\"Show details\" at {y}, above Heir's field ({heir_field})"
        ));
    }
    show[0].invoke_accessible_default_action();
    settle(&app);
    let panels = of_type(&app, "MrPanel");
    if panels.len() != 1 || plain_texts(&app, "What mr printed").is_empty() {
        failures.push(format!("open: {} panels", panels.len()));
    }
    let line = b.get_path_text().to_string();
    // The panel's one block (its lines' bands are transparent copies).
    let block = common::text_items(app.window()).into_iter().find(|t| {
        t.input
            && t.color.alpha() > 0
            && t.text.contains(
                "template preset owner-heir, in the stored numbering: \
                 wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))",
            )
    });
    match block {
        Some(t) if t.text.contains("privacy: every preset's lock") && t.text.contains(&line) => {}
        other => failures.push(format!("the panel's lines: {other:?}")),
    }
    let legend = "`--keys` is the Key record field of each seat at step 3.";
    match plain_texts(&app, legend).first() {
        Some(t) if muted_14(t) && !t.input => {
            let panel_top = panels.first().map_or(f32::MAX, |p| p.absolute_position().y);
            if t.rect.1 < panel_top {
                failures.push("the legend above the panel".to_owned());
            }
        }
        other => failures.push(format!("Create's legend: {other:?}")),
    }
    if !plain_texts(&app, "`--keys` is the field Plates and key records.").is_empty() {
        failures.push("the Default --keys line shown".to_owned());
    }
    // "Path: see Show details" on a seat mr's line gives no path for.
    let seats = b.get_seats();
    let mut heir = slint::Model::row_data(&seats, 1).unwrap();
    heir.see_details = true;
    heir.path = "".into();
    slint::Model::set_row_data(&seats, 1, heir);
    let see = plain_texts(&app, "Path: see Show details");
    match see.first() {
        Some(t) if muted_14(t) && !see.iter().any(|t| t.input) => {}
        other => failures.push(format!("\"Path: see Show details\": {other:?}")),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- Walk-2 PR 3, S7: step 4 before Mint (D24-E25, D24-E26) -----------------

#[test]
fn create_step4_order_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    b.invoke_edit_key(0, REC1.trim_start_matches("@1=").into());
    b.invoke_edit_key(1, REC0.trim_start_matches("@0=").into());
    assert!(b.invoke_open_step(5));
    settle(&app);
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_has_shown(), "no refusal");
    let mut failures = Vec::new();
    let lead = "mr refused to mint this Refugium. Ann's seed, Ben's seed: the key record is not at the seat's \
                path. Export each again from its seed's hardware wallet, at the path step 4 shows \
                for its seat, and paste it there.";
    let reason = "Correct it at step 4, then press Mint again.";
    let items: Vec<common::TextItem> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.color.alpha() > 0)
        .collect();
    let top = |f: &dyn Fn(&common::TextItem) -> bool| {
        items
            .iter()
            .filter(|t| f(t))
            .map(|t| t.rect.1)
            .reduce(f32::min)
    };
    let first = |ty: &str| of_type(&app, ty).first().map(|e| e.absolute_position().y);
    let show =
        by_role(&app, AccessibleRole::Button, "Show details").map(|e| e.absolute_position().y);
    let tops = [
        ("the intro", first("PageIntro")),
        ("What Mint makes", top(&|t| t.text == "What Mint makes")),
        ("the lead", top(&|t| t.text == lead)),
        (
            "the failure line",
            top(&|t| t.text.starts_with("mr: seat @0: record 1 is at")),
        ),
        ("the reason", top(&|t| t.text == reason)),
        ("Show details", show),
    ];
    let missing: Vec<&str> = tops
        .iter()
        .filter(|(_, y)| y.is_none())
        .map(|(n, _)| *n)
        .collect();
    if !missing.is_empty() {
        failures.push(format!("not on step 4: {missing:?}"));
    } else {
        for w in tops.windows(2) {
            if w[0].1.unwrap() >= w[1].1.unwrap() {
                failures.push(format!("{} not above {}", w[0].0, w[1].0));
            }
        }
    }
    match items.iter().find(|t| t.text == lead) {
        Some(t)
            if t.input
                && t.within("SelectableNotice")
                && t.color == C_AMBER
                && t.size == Some(14.0) => {}
        other => failures.push(format!("the lead: {other:?}")),
    }
    let reasons: Vec<&common::TextItem> = items.iter().filter(|t| t.text == reason).collect();
    if reasons.is_empty() || reasons.iter().any(|t| t.input || !muted_14(t)) {
        failures.push(format!("the reason: {reasons:?}"));
    }
    if items.iter().any(|t| t.text == "What mr printed") {
        failures.push("\"What mr printed\" while closed".to_owned());
    }
    match by_role(&app, AccessibleRole::Button, "Show details") {
        Some(b) => b.invoke_accessible_default_action(),
        None => failures.push("no \"Show details\"".to_owned()),
    }
    settle(&app);
    let panels = of_type(&app, "MrPanel");
    if panels.len() != 1 {
        failures.push(format!("open: {} panels", panels.len()));
    } else if show.is_some_and(|y| panels[0].absolute_position().y < y) {
        failures.push("the panel above its button".to_owned());
    }
    let view = b.get_shown_panel();
    let legend: Vec<String> = slint::Model::iter(&view.legend)
        .map(|s| s.to_string())
        .collect();
    let create_legend: Vec<String> = refugium_view::mr_panel::legend(
        view.copy_text.as_str(),
        refugium_view::mr_panel::LegendContext::Create,
    )
    .into_iter()
    .map(str::to_owned)
    .collect();
    if legend != create_legend
        || legend
            .iter()
            .any(|l| l == "`--keys` is the field Plates and key records.")
    {
        failures.push(format!("the legend: {legend:?}"));
    }
    match by_role(&app, AccessibleRole::Button, "Mint") {
        Some(m) if m.accessible_enabled() == Some(true) => {}
        other => failures.push(format!("Mint: {:?}", other.map(|m| m.accessible_enabled()))),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---- S4 close (FIX_w14s2_s4_close): Create's wall clock, `CreateHandle::set_clock` ----------

/// A wall clock the row moves.
struct MovedClock(std::sync::atomic::AtomicU64);

impl Clock for MovedClock {
    fn now(&self) -> u64 {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// Build my own over `clock`, at step 5 with Mint enabled: Alice's Everyday
/// path with Not before the date of tomorrow (by `clock`), its seat's key
/// entered and step 4's ticks given.
fn bmo_at_step5(sc: &ScriptedCore, clock: &std::sync::Arc<MovedClock>) -> AppWindow {
    use refugium_view::create::menu::{self, Offer, path};
    init();
    crate::common::redirect_config_env();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    installed.create.set_clock(clock.clone());
    common::keep_create(&installed.create);
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(menu::BMO_CARD.into());
    let mut m = create::CreateModel::new();
    m.start_build_my_own().unwrap();
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    common::drop_empty_refuges(&app);
    for r in m.refuges() {
        if m.paths(r).is_empty() {
            m.remove_refuge(r);
        }
    }
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = i32::try_from(m.paths(r)[0].0).unwrap();
    let tomorrow = i64::try_from(clock.now() / 86_400).unwrap() + 1;
    b.invoke_set_nb_on(p, true);
    b.invoke_set_nb_mode(p, 1);
    b.invoke_set_path_field(p, 2, path::date_text(tomorrow).into());
    assert!(!b.invoke_open_step(4));
    b.invoke_set_locked_tick(i32::try_from(r.0).unwrap(), true);
    assert!(b.invoke_open_step(4));
    settle(&app);
    common::records_everywhere(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_set_sibling(true);
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    app
}

/// Step 3's gate reason once Alice's Everyday Not before date is today.
const DATE_GONE: &str = "Spending path 1 of Everyday: Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.";

/// choices15 / r2 I-1 (S4-9 "Step 3's gate at steps 4 and 5"): the clock
/// moves a day while step 5 is open and nothing redraws; Mint reads the
/// clock first, so it refuses with step 3's reason and makes no Mint job.
#[test]
fn s4c_mint_reads_the_clock() {
    let sc = script();
    let clock = std::sync::Arc::new(MovedClock(now().into()));
    let app = bmo_at_step5(&sc, &clock);
    let b = app.global::<CreateBridge>();
    let jobs = sc.made_jobs().len();
    clock
        .0
        .fetch_add(86_400, std::sync::atomic::Ordering::SeqCst);
    // Mint, the step 5 bar's button on screen.
    press(&app, "Mint");
    settle(&app);
    assert_eq!(
        sc.made_jobs().len(),
        jobs,
        "Mint made a job: {}",
        b.get_job_text()
    );
    assert!(!b.get_minted());
    assert!(!b.get_mint_enabled());
    assert_eq!(b.get_mint_reason().as_str(), DATE_GONE);
}

/// choices15 (refresh half): the clock moves a day while step 5 is open, and
/// a redraw (step 5 opened again) reads it: Mint is disabled with step 3's
/// reason before any press.
#[test]
fn s4c_redraw_reads_the_clock() {
    let sc = script();
    let clock = std::sync::Arc::new(MovedClock(now().into()));
    let app = bmo_at_step5(&sc, &clock);
    let b = app.global::<CreateBridge>();
    clock
        .0
        .fetch_add(86_400, std::sync::atomic::Ordering::SeqCst);
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(!b.get_mint_enabled());
    assert_eq!(b.get_mint_reason().as_str(), DATE_GONE);
    // The shown bar text too (s4-close-fix-r1-n5).
    assert!(
        common::text_items(app.window())
            .iter()
            .any(|t| t.text == DATE_GONE && t.within("ActionBar")),
        "the bar does not show {DATE_GONE:?}"
    );
}

// ---- Preset multi-role, G7: the mr-gui bridge and Slint ----

/// An app through `install_round`, so the test can reach the Create handle.
fn app_with_handle(sc: &ScriptedCore) -> (AppWindow, mr_gui::create_round::CreateHandle) {
    init();
    crate::common::redirect_config_env();
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    );
    let create = installed.create.clone();
    common::keep_create(&create);
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    common::blank_start(&app);
    (app, create)
}

/// Whether the one visible focus ring surrounds the first element with this
/// role and label (a ring sits 4 px outside its control).
fn ring_on(app: &AppWindow, role: AccessibleRole, label: &str) -> bool {
    let rings = common::focus_rings(app);
    let Some(e) = by_role(app, role, label) else {
        return false;
    };
    let r = rect(&e);
    rings.len() == 1 && within(r, rings[0]) && rings[0].2 - r.2 < 16.0 && rings[0].3 - r.3 < 16.0
}

/// Tab until the focus ring is on the element, at most 300 times.
fn tab_to(app: &AppWindow, role: AccessibleRole, label: &str) {
    for _ in 0..300 {
        common::tab(app.window());
        if ring_on(app, role, label) {
            return;
        }
    }
    panic!("Tab never reached {label:?}");
}

/// Kill row (`s4-mut-gui-focus-survivors`, `sync_people`): Build my own's
/// step 2 keeps a row's widgets across a redraw, so a Space on a role tick
/// leaves the focus on that tick.
#[test]
fn pmp_gui_sync_people_identity() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(create::menu::BMO_CARD.into());
    assert!(b.invoke_open_step(2));
    let id = b.invoke_add_person();
    settle(&app);
    tab_to(&app, AccessibleRole::Checkbox, "Heir");
    common::press(app.window(), " ");
    settle(&app);
    let heir = by_role(&app, AccessibleRole::Checkbox, "Heir").unwrap();
    assert_eq!(heir.accessible_checked(), Some(true), "Space ticked Heir");
    assert!(
        ring_on(&app, AccessibleRole::Checkbox, "Heir"),
        "the focus left the Heir tick of person {id} after the redraw"
    );
}

/// Kill row (`s4-mut-gui-focus-survivors`, `sync_bands`): step 3's path
/// editor keeps its parts' pills across a redraw, so a Space on the Days
/// pill leaves the focus on it.
#[test]
fn pmp_gui_sync_bands_identity() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(create::menu::BMO_CARD.into());
    assert!(b.invoke_open_step(2));
    let hid = b.invoke_add_person();
    b.invoke_tick_role(hid, 2, true);
    assert!(b.invoke_open_step(3));
    b.invoke_press_offer(1);
    settle(&app);
    // The M1 path has a wait: open its editor, where "Waits counted in"
    // draws the Blocks and Days pills.
    let mut edit = None;
    app.root_element().visit_descendants(|e| {
        if edit.is_none()
            && e.accessible_role() == Some(AccessibleRole::Button)
            && e.accessible_label()
                .is_some_and(|l| l.starts_with("Edit spending path 1 of "))
        {
            edit = Some(e);
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    edit.expect("an Edit button")
        .invoke_accessible_default_action();
    settle(&app);
    tab_to(&app, AccessibleRole::Tab, "Days");
    common::press(app.window(), " ");
    settle(&app);
    let days = by_role(&app, AccessibleRole::Tab, "Days").unwrap();
    assert_eq!(
        days.accessible_item_selected(),
        Some(true),
        "Space chose Days"
    );
    assert!(
        ring_on(&app, AccessibleRole::Tab, "Days"),
        "the focus left the Days pill after the redraw"
    );
}

/// A `CreateApi` that counts the `create` calls and passes each to the real
/// one.
struct CountingApi(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl create::CreateApi for CountingApi {
    fn create(
        &self,
        req: mr_codec::api::CreateRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<mr_codec::api::MintedCard>> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        create::RealApi.create(req, network, io)
    }
}

/// Kill row (`s4-close-wd-m1`): the path call runs at the seat step alone.
#[test]
fn pmp_gui_path_call_seat_step_only() {
    let sc = script();
    let (app, handle) = app_with_handle(&sc);
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    handle.set_api(std::sync::Arc::new(CountingApi(calls.clone())));
    let b = app.global::<CreateBridge>();
    fill_steps_1_and_2(&app);
    let count = || calls.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(count(), 0, "filling steps 1 and 2");
    assert!(b.invoke_open_step(1));
    settle(&app);
    assert_eq!(count(), 0, "opening step 1");
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert_eq!(count(), 0, "opening step 2");
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert_eq!(count(), 1, "opening step 3");
}

/// Kill row (`s4-close-wd-m2`): the Mint worker reads the Create handle's
/// clock, not the system's.
#[test]
fn pmp_gui_mint_worker_clock() {
    let moved = now() - 86_400;
    let sc = ScriptedCore::new().synced(now());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": moved,
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let (app, handle) = app_with_handle(&sc);
    handle.set_clock(std::sync::Arc::new(MovedClock(moved.into())));
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    handle.set_api(std::sync::Arc::new(CountingApi(calls.clone())));
    let b = app.global::<CreateBridge>();
    fill_steps_1_and_2(&app);
    assert!(b.invoke_open_step(4));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(5));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    let before = calls.load(std::sync::atomic::Ordering::SeqCst);
    press(&app, "Mint");
    settle(&app);
    assert_eq!(
        calls.load(std::sync::atomic::Ordering::SeqCst) - before,
        1,
        "Mint made one create call: {}",
        b.get_job_text()
    );
}

/// Survivor `rows` (create_round.rs): each set a row shows carries the
/// bridge index of its own role, and its ticked letters (SPEC §PM-1: one
/// set per ticked seat-holding role, in the order Creator, Co-signer, Heir).
#[test]
fn survivor_row_sets_carry_their_role_index() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    let bob = b.invoke_add_participant();
    b.invoke_tick_row_role(bob, common::role_index("cosigner"), true);
    b.invoke_tick_row_role(bob, common::role_index("heir"), true);
    b.invoke_toggle_row_letter(bob, common::role_index("cosigner"), "M".into());
    b.invoke_toggle_row_letter(bob, common::role_index("heir"), "G".into());
    let row = slint::Model::iter(&b.get_rows())
        .find(|r| r.id == bob)
        .unwrap();
    let got: Vec<(i32, Vec<String>)> = slint::Model::iter(&row.sets)
        .map(|s| {
            (
                s.role,
                slint::Model::iter(&s.letters)
                    .filter(|l| l.on)
                    .map(|l| l.letter.to_string())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (common::role_index("cosigner"), vec!["M".to_owned()]),
            (common::role_index("heir"), vec!["G".to_owned()]),
        ]
    );
}

/// Every button's (label, y) and the focus rings: what Page keys would move.
type Rect = (f32, f32, f32, f32);

fn paging_signature(app: &AppWindow) -> (Vec<(String, f32)>, Vec<Rect>) {
    let mut b: Vec<(String, f32)> = common::dump(app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| (n.label, n.y))
        .collect();
    b.sort_by(|a, c| a.0.cmp(&c.0).then(a.1.total_cmp(&c.1)));
    (b, common::focus_rings(app))
}

fn dialog_key(app: &AppWindow, k: slint::platform::Key) {
    use slint::platform::WindowEvent;
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    std::thread::sleep(Duration::from_millis(16));
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

/// SL-E36: with Create's save dialog open, Page Down, Page Up, Home and End
/// leave the page under it where it is and the focus ring where it is.
#[test]
fn page_keys_stay_in_create_save_dialog() {
    let app = open_create(&script());
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 400.0));
    app.global::<CreateBridge>().set_save_open(true);
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(16));
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
    }
    let before = paging_signature(&app);
    for k in [
        slint::platform::Key::PageDown,
        slint::platform::Key::PageUp,
        slint::platform::Key::End,
        slint::platform::Key::Home,
    ] {
        dialog_key(&app, k);
        assert_eq!(
            paging_signature(&app),
            before,
            "SL-E36: {k:?} in Create's save dialog pages nothing under it and keeps its focus"
        );
    }
}

// ---- H-14: the Mint button reads Minted until a change needs a new Mint -----------

/// The visible step-rail tabs ("Step N, ..."), top to bottom, as (y, height).
fn rail_tabs(app: &AppWindow) -> Vec<(f32, f32)> {
    let mut v: Vec<(f32, f32)> = common::dump(app)
        .into_iter()
        .filter(|n| {
            (n.role == AccessibleRole::Tab || n.role == AccessibleRole::Text)
                && n.label.starts_with("Step ")
        })
        .map(|n| (n.y, n.h))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Canvas C3d item 1 (G5-N9): the Create step rail is a compact list (board
/// pitch about 33 px), not items stretched over the window height.
#[test]
fn c3d_item1_g5_n9_create_rail_compact() {
    let sc = script();
    let app = open_create(&sc);
    let tabs = rail_tabs(&app);
    assert!(tabs.len() >= 5, "rail tabs seen: {}", tabs.len());
    for w in tabs.windows(2) {
        let pitch = w[1].0 - w[0].0;
        assert!(pitch < 60.0, "rail pitch {pitch} px is stretched");
    }
    for (_, h) in &tabs {
        assert!(*h < 60.0, "rail item {h} px tall is stretched");
    }
}
/// Pw14 (SH-5): saving a draft does not mean an approval was made.
#[test]
fn approve_note_waits_for_the_approval() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_approve_note().as_str(), "", "no file, no note");
    let dir = std::env::temp_dir().join(format!("pw14-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let since = std::time::SystemTime::now();
    let sl = app.global::<mr_gui::ui::SaveLoadBridge>();
    sl.invoke_header_save();
    sl.set_save_to(dir.join("pw14.refugium").display().to_string().into());
    sl.set_save_password("correct horse".into());
    sl.set_save_again("correct horse".into());
    sl.invoke_save_press();
    let until = Instant::now() + Duration::from_secs(60);
    while sl.get_save_open() && Instant::now() < until {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!sl.get_save_open(), "{}", sl.get_save_message());
    common::assert_config_redirected(since);
    let _ = dir;
    assert_eq!(b.get_approve_note().as_str(), "", "only a draft was saved");
}

/// R35 (RW-2 C): the Open walk reopens at the first screen neither done nor skipped, never
/// at screen 1 and never at a skipped screen. The holder answers through the page's own
/// buttons (`walk-press`); the walk's kept bytes are what a saved wallet holds, and a second
/// window resumes from them.
#[test]
fn rv_open_walk_resumes_after_close() {
    let sc = script();
    let app = minted(&sc);
    let b = app.global::<CreateBridge>();
    let kept = common::kept_create();
    let (input, record) = common::walk_bytes(&create::walk::Walk::new(common::walk_test_input()));
    kept.with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    assert!(b.get_walk_open(), "an imported wallet shows the Open walk");
    // The scripted node is connected, so there is no node screen: the walk starts at Signing devices.
    assert_eq!(
        b.get_walk_title().as_str(),
        "Signing devices",
        "a new walk starts at screen 1"
    );
    let press = |name: &str| {
        let i = slint::Model::iter(&b.get_walk_buttons())
            .position(|l| l == name)
            .unwrap_or_else(|| panic!("no {name} button"));
        b.invoke_walk_press(-1, i32::try_from(i).unwrap());
    };
    press("Skip");
    assert_eq!(b.get_walk_title().as_str(), "Test receive and spend");
    press("Skip");
    let third = b.get_walk_title().to_string();
    assert_eq!(third, "Finish");
    // Close and reopen: the kept bytes of the walk, in a new window.
    let bytes = kept.with_model(&app, |m| m.walk_bytes().expect("the walk has bytes"));
    drop(app);
    let sc2 = script();
    let app2 = minted(&sc2);
    let b2 = app2.global::<CreateBridge>();
    common::kept_create().with_model(&app2, |m| assert!(m.resume_walk(&bytes.0, &bytes.1)));
    assert_eq!(
        b2.get_walk_title().to_string(),
        third,
        "not screen 1, and no skipped screen again"
    );
}

/// The buttons of the far-date note on screen (FIX_pq_protect_v0_1 W1).
fn date_buttons(app: &AppWindow) -> Vec<String> {
    labels_of(app, AccessibleRole::Button)
        .into_iter()
        .filter(|l| l.starts_with("Use block") || l.starts_with("Keep block"))
        .collect()
}

#[test]
fn pqp_w6_far_date_note_on_screen() {
    let line = |app: &AppWindow| {
        common::text_items(app.window())
            .into_iter()
            .map(|t| t.text)
            .find(|t| t.starts_with("Heir from block 471,600, estimated between "))
    };
    let pick = |app: &AppWindow| {
        by_role(app, AccessibleRole::RadioButton, "2-of-3 and heir")
            .unwrap()
            .invoke_accessible_default_action();
        settle(app);
    };
    let both = ["Use block 471,600", "Keep block 1,260,000"];
    // One press takes the nearer date and ends the question.
    let app = open_create(&script());
    pick(&app);
    assert_eq!(date_buttons(&app), both);
    assert_eq!(line(&app), None);
    by_role(&app, AccessibleRole::Button, both[0])
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert_eq!(date_buttons(&app), Vec::<String>::new());
    assert!(line(&app).is_some());
    // Leaving Start answers "keep": no question there or on the Seeds step.
    let app = open_create(&script());
    pick(&app);
    let b = app.global::<CreateBridge>();
    b.invoke_open_step(2);
    settle(&app);
    b.invoke_open_step(1);
    settle(&app);
    assert_eq!(date_buttons(&app), Vec::<String>::new());
    assert_eq!(line(&app), None);
}

/// Brian 2026-12-24, "Grey out taproot presets for now": at the Advanced level the three
/// `-tr` cards show in their places with the reason, and no click, key or action chooses one.
#[test]
fn taproot_preset_cards_greyed_on_screen() {
    use slint::Model;
    use slint::platform::{Key, PointerEventButton};
    const REASON: &str =
        "Not in this version: no signing device has been tried with a taproot wallet yet.";
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_set_advanced(true);
    let cards = shape_cards(&app);
    assert_eq!(cards.len(), 7, "{cards:?}");
    let greyed: Vec<usize> = (0..7).filter(|&i| cards[i].6.ends_with(REASON)).collect();
    assert_eq!(greyed, [1, 3, 5], "{cards:?}");
    let shown = common::text_items(app.window())
        .iter()
        .filter(|t| t.text == REASON)
        .count();
    assert_eq!(shown, 3, "the reason is written on each greyed card");
    for (i, card) in cards.iter().enumerate() {
        let e = ElementHandle::find_by_element_type_name(&app, "ShapeCard")
            .find(|e| e.accessible_label().as_deref() == Some(card.0.as_str()))
            .unwrap();
        assert_eq!(
            e.accessible_enabled(),
            Some(!greyed.contains(&i)),
            "{}",
            card.0
        );
        if !greyed.contains(&i) {
            continue;
        }
        e.invoke_accessible_default_action();
        let at = slint::LogicalPosition::new(card.1 + card.3 / 2.0, card.2 + 20.0);
        let w = app.window();
        w.dispatch_event(WindowEvent::PointerPressed {
            position: at,
            button: PointerEventButton::Left,
        });
        w.dispatch_event(WindowEvent::PointerReleased {
            position: at,
            button: PointerEventButton::Left,
        });
        for key in [Key::Return, Key::Space] {
            let text: slint::SharedString = key.into();
            w.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            w.dispatch_event(WindowEvent::KeyReleased { text });
        }
        settle(&app);
        assert_eq!(b.get_start_refuges().row_count(), 0, "{}", card.0);
    }
    for name in ["owner-heir-tr", "2of3-heir-tr", "3of5-2heirs-tr"] {
        b.invoke_start_preset(name.into());
        b.invoke_toggle_extra_preset(name.into());
        assert_eq!(b.get_start_refuges().row_count(), 0, "{name}");
    }
    // "Add another preset" lists them too, off, with the reason.
    b.invoke_start_preset("owner-heir".into());
    settle(&app);
    press(&app, "Add another preset");
    settle(&app);
    let extra = b.get_extra_choices();
    let off: Vec<String> = extra
        .iter()
        .filter(|c| !c.off.is_empty())
        .map(|c| c.value.to_string())
        .collect();
    assert_eq!(off, ["owner-heir-tr", "2of3-heir-tr", "3of5-2heirs-tr"]);
    for c in extra.iter().filter(|c| !c.off.is_empty()) {
        let t = by_role(&app, AccessibleRole::Checkbox, &c.label).unwrap();
        assert_eq!(t.accessible_enabled(), Some(false), "{}", c.value);
        t.invoke_accessible_default_action();
    }
    settle(&app);
    assert_eq!(b.get_start_refuges().row_count(), 1);
}

// ---- rw1-port: rows RW-1 deleted that guard something no other row guards ----------------------

/// UI §8.3 Minted: the close question shows whatever screen is open when the window is closed,
/// over that screen, which stays as it was.
#[test]
fn fold_r1_i2_close_question_on_every_route() {
    let sc = script();
    let app = minted(&sc);
    let shell = app.global::<ShellBridge>();
    for (case, to) in [("start screen", Route::Start), ("Node screen", Route::Node)] {
        shell.invoke_navigate(to);
        assert_eq!(route(&app), to, "{case}");
        request_close(&app);
        assert!(app.window().is_visible(), "{case}: closed without asking");
        assert!(has_label(&app, texts::T16), "{case}: no close question");
        press(&app, "Go back");
        assert!(!has_label(&app, texts::T16), "{case}");
        assert!(app.window().is_visible(), "{case}");
        assert_eq!(route(&app), to, "{case}: the screen changed");
        assert!(app.global::<CreateBridge>().get_minted(), "{case}");
    }
    // "Close without saving", from the Node screen: Refugium closes.
    request_close(&app);
    assert!(has_label(&app, texts::T16));
    press(&app, "Close without saving");
    assert!(!app.window().is_visible(), "Close did not close");
}

/// UI §8.3 Gating: the seat step's path line waits for a Synced node, and is worked out once one
/// comes while the step is already open.
#[test]
fn fold_r1_i3_path_line_once_synced() {
    for case in [
        "Connect from the Node screen",
        "Connect while Create is shown",
    ] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc);
        let nb = app.global::<NodeBridge>();
        assert_eq!(nb.get_state_name(), "Not connected", "{case}");
        by_label(&app, "Create a Refugium").invoke_accessible_default_action();
        common::blank_start(&app);
        assert_eq!(route(&app), Route::CreateSetup, "{case}");
        fill_steps_1_and_2(&app);
        let b = app.global::<CreateBridge>();
        assert!(b.invoke_open_step(4), "{case}");
        settle(&app);
        assert_eq!(b.get_path_state(), 0, "{case}");
        assert_eq!(
            b.get_path_text(),
            "The path for each seat's key shows once your node is synced (Node: Not connected).",
            "{case}"
        );
        if case == "Connect from the Node screen" {
            app.global::<ShellBridge>().invoke_navigate(Route::Node);
            by_label(&app, "Connect").invoke_accessible_default_action();
            settle(&app);
            assert_eq!(nb.get_state_name(), "Synced", "{case}");
            app.global::<ShellBridge>()
                .invoke_navigate(Route::CreateSetup);
        } else {
            shell::start_up_connect(&app);
            settle(&app);
            assert_eq!(nb.get_state_name(), "Synced", "{case}");
        }
        settle(&app);
        assert_eq!(b.get_step(), 4, "{case}");
        assert_eq!(b.get_path_state(), 1, "{case}: {}", b.get_path_text());
    }
}

/// Every step of the guided Create (UI §8.3's example), at 1440 x 900 and 1440 x 700: the wheel
/// brings the step's last control inside the page.
#[test]
fn create_every_step_last_control_reachable() {
    let hs = [900.0f32, 700.0];
    let mut errs = Vec::new();
    let sc = script();
    let app = open_create(&sc);
    errs.extend(common::last_control_errors(&app, "step 1", &hs));
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    for n in [2, 3, 4] {
        assert!(b.invoke_open_step(n), "step {n}");
        settle(&app);
        errs.extend(common::last_control_errors(&app, &format!("step {n}"), &hs));
    }
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 4 with keys", &hs));
    b.invoke_toggle_details("step3".into());
    settle(&app);
    errs.extend(common::last_control_errors(
        &app,
        "step 4, Show details open",
        &hs,
    ));
    assert!(b.invoke_open_step(5));
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 5", &hs));
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    if let Some(n) = by_role(&app, AccessibleRole::Button, "Not now") {
        n.invoke_accessible_default_action();
        settle(&app);
    }
    errs.extend(common::last_control_errors(&app, "step 5 Minted", &hs));
    assert!(b.invoke_open_step(6), "step 6");
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 6", &hs));
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn create_step3_tick_keeps_card_on_screen() {
    let sc = script();
    let app = minted(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.get_minted());
    let id = b.get_set_id();
    press(&app, "Back to Seeds");
    settle(&app);
    assert_eq!(b.get_step(), 4);
    // What the tick's `toggled` calls; the box itself is drawn only with a Brought seed (DS-14).
    b.invoke_set_sibling(!b.get_sibling());
    settle(&app);
    assert!(b.invoke_open_step(5));
    settle(&app);
    assert!(b.get_minted(), "the card cleared");
    assert!(has_label(&app, &id));
    assert_eq!(
        by_role(&app, AccessibleRole::Button, "Save as text file…")
            .and_then(|e| e.accessible_enabled()),
        Some(true)
    );
    let label = |n: u32| {
        let head = format!("Step {n}, ");
        let mut found = None;
        app.root_element().visit_descendants(|e| {
            if found.is_none()
                && e.accessible_label().is_some_and(|l| l.starts_with(&head))
                && matches!(
                    e.accessible_role(),
                    Some(AccessibleRole::Tab | AccessibleRole::Text)
                )
            {
                found = e.accessible_label().map(|l| l.to_string());
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
        found.unwrap_or_default()
    };
    assert_eq!(label(5), "Step 5, Sitting, current step, done");
    assert_eq!(label(4), "Step 4, Seeds, reached");
    let mint = by_role(&app, AccessibleRole::Button, "Minted").expect("Mint");
    assert_eq!(mint.accessible_enabled(), Some(false));
    assert_eq!(
        mint.accessible_description().unwrap_or_default().as_str(),
        // DS-14: with no Brought seed the question is not asked, so the tick is no wait.
        "Minted. Change the setup to mint again."
    );
}

#[test]
fn h14_gui_minted_button_reads_minted_then_mint_again() {
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(4));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    // Minted: disabled, with its reason; no button "Mint" any more.
    let minted = by_role(&app, AccessibleRole::Button, "Minted").expect("Minted");
    assert_eq!(minted.accessible_enabled(), Some(false));
    assert_eq!(
        minted.accessible_description().unwrap_or_default().as_str(),
        "Minted. Change the setup to mint again."
    );
    assert!(by_role(&app, AccessibleRole::Button, "Mint").is_none());
    // Show details keeps it.
    press(&app, "Show details");
    settle(&app);
    assert_eq!(
        by_role(&app, AccessibleRole::Button, "Minted")
            .expect("Minted after details")
            .accessible_enabled(),
        Some(false)
    );
    // A change that clears the card: Mint again, enabled.
    b.invoke_edit_key(1, "x".into());
    b.invoke_edit_key(1, REC1.into());
    settle(&app);
    assert!(!b.get_minted());
    let mint = by_role(&app, AccessibleRole::Button, "Mint").expect("Mint");
    assert_eq!(mint.accessible_enabled(), Some(true));
    assert!(by_role(&app, AccessibleRole::Button, "Minted").is_none());
}

/// STOP 2 (Brian 2026-10-20, A′) on the screens: unticking `--same-seed` on
/// a card minted under it keeps the card, and "Save as text file…" is
/// disabled with "Tick the consent again to save this Refugium." beside and
/// under it; the re-tick enables it again with no Core call.
#[test]
fn stop_2_save_waits_on_screen() {
    const WAITS: &str = "Tick the consent again to save this Refugium.";
    let sc = script();
    // The tick's Mint job reads the tip too.
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_set_advanced(true);
    common::same_seed_ready(&app);
    settle(&app);
    assert!(b.invoke_open_step(5));
    press(&app, "Mint");
    settle(&app);
    assert!(!b.get_minted(), "minted without the consent");
    let tick = || {
        by_role(&app, AccessibleRole::Checkbox, "--same-seed")
            .unwrap_or_else(|| {
                panic!(
                    "no --same-seed tick: {:?}",
                    common::text_items(app.window())
                        .iter()
                        .map(|t| t.text.clone())
                        .filter(|t| t.contains("--") || t.contains("same") || t.contains("refus"))
                        .collect::<Vec<_>>()
                )
            })
            .invoke_accessible_default_action();
    };
    tick();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    let save = || by_role(&app, AccessibleRole::Button, "Save as text file…").expect("Save");
    assert!(
        save().accessible_enabled().unwrap_or(false),
        "Save disabled"
    );
    assert!(!has_label(&app, WAITS));
    // The untick: the card stays, Save waits.
    let core_calls = sc.calls().len();
    tick();
    assert!(b.get_minted(), "the card is cleared");
    assert!(
        !save().accessible_enabled().unwrap_or(true),
        "Save enabled while the consent is unticked"
    );
    assert_eq!(save().accessible_description().unwrap(), WAITS);
    assert!(has_label(&app, WAITS), "no gate text under Save");
    // The re-tick: Save enabled, no job.
    tick();
    assert!(
        !app.global::<NodeBridge>().get_job_running(),
        "the re-tick started a job"
    );
    settle(&app);
    assert_eq!(sc.calls().len(), core_calls, "the re-tick called Core");
    assert!(b.get_minted());
    assert!(
        save().accessible_enabled().unwrap_or(false),
        "Save still disabled"
    );
    assert!(!has_label(&app, WAITS));
}

#[test]
fn pqp_leaving_seeds_keeps_the_date_when_start_had_no_tip() {
    let app = open_create(&script());
    // Set the model directly as if the preset was chosen before the node supplied a tip.
    // No Start page callback has answered the question.
    common::kept_create().with_model(&app, |m| {
        assert!(m.start_toggle_preset("2of3-heir").is_ok());
        assert!(m.open_step(m.seat_step()));
    });
    settle(&app);
    assert_eq!(
        date_buttons(&app),
        ["Use block 471,600", "Keep block 1,260,000"]
    );
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert!(date_buttons(&app).is_empty());
}
