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
    let app = AppWindow::new().unwrap();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(InstantClock::new()),
    ));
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
    assert_eq!(route(&app), Route::CreateSetup);
    app
}

/// Steps 1 and 2 of UI §8.3's example, through the screens' callbacks.
fn fill_steps_1_and_2(app: &AppWindow) {
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
}

/// The example, minted.
fn minted(sc: &ScriptedCore) -> AppWindow {
    let app = open_create(sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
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
            .ends_with("kit-notes-881b843e8775d317.txt"),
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
    assert!(common::shows_line(&app, "Finish Start first."));
    // Step 2: the letter table, verbatim, and its hint.
    fill_steps_1_and_2(&app);
    press(&app, "Show the letter table");
    assert!(common::shows_line(
        &app,
        "seed letters (a seed's letter is its word 1's block of 128 in the English list):"
    ));
    assert!(common::shows_line(&app, "  A: abandon … avocado"));
    assert!(common::shows_line(&app, "  P: useless … zoo"));
    assert!(common::shows_line(&app, create::LETTER_HELP));
    // Step 3: the path call's panel under "Show details", with Create's
    // --keys legend (D24-E20, D24-E29); the key-record text and the
    // other-cards tick (D24-E24).
    assert!(b.invoke_open_step(3));
    settle(&app);
    assert!(common::shows_line(&app, create::KEY_RECORD_TEXT));
    assert!(common::shows_line(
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
    assert!(b.invoke_open_step(4));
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
    assert!(common::shows_line(&app, "881b843e8775d317"));
    assert!(common::shows_line(&app, "e453a45deb8c4ca4"));
    assert!(common::shows_line(
        &app,
        "mr1q2qyyter2scsqz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwcc7fysh2jx3q0s"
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
    // Step 5 (D24-E28): the plate total, the kit cards, the mk encode note
    // and the closing checklist under its disclosure.
    assert!(b.invoke_open_step(5));
    settle(&app);
    for t in [
        "Kits",
        "Closing checklist",
        "creator: Ann",
        "heir1: Ben",
        "kit creator (creator):",
    ] {
        assert!(!common::shows_line(&app, t), "{t} shown");
    }
    for t in [
        "Plates to engrave: 6",
        "Ann's kit",
        "Ben's kit",
        "Creator · creator in mr's text",
        "Make each mk1 plate's strings with the `mk encode` command shown, on the offline \
         computer.",
    ] {
        assert!(common::shows_line(&app, t), "{t}");
    }
    press(&app, "Show the closing checklist");
    settle(&app);
    assert!(common::shows_line(&app, "closing checklist:"));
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
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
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
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.get_inputs_enabled());
    assert!(b.invoke_open_step(4));
    press(&app, "Mint");
    assert!(app.global::<NodeBridge>().get_job_running());
    assert!(!b.get_inputs_enabled());
    assert_eq!(b.get_inputs_reason(), MINT_LINE);
    let disabled = |role: AccessibleRole, label: &str| {
        let e = by_role(&app, role, label).unwrap_or_else(|| panic!("no {label:?}"));
        assert_eq!(e.accessible_enabled(), Some(false), "{label} enabled");
    };
    // Step 1: the switch and the presets.
    assert!(b.invoke_open_step(1));
    assert!(has_label(&app, MINT_LINE), "step 1 shows Mint's line");
    disabled(AccessibleRole::Tab, "Guided");
    disabled(AccessibleRole::Tab, "Advanced");
    disabled(AccessibleRole::RadioButton, "2-of-3 and heir");
    // Step 2: rows, names, letters, the sibling tick.
    assert!(b.invoke_open_step(2));
    assert!(has_label(&app, MINT_LINE), "step 2 shows Mint's line");
    disabled(AccessibleRole::Button, "Add a participant");
    disabled(AccessibleRole::Button, "Remove Ann");
    disabled(AccessibleRole::Checkbox, "Heir");
    disabled(AccessibleRole::TextInput, "Name");
    // The Tab labelled "B · Ann" (spoken "Seed B, kept by Ann").
    disabled(AccessibleRole::Tab, "Seed B, kept by Ann");
    // Step 3: the key fields and the other-cards tick (R-7).
    assert!(b.invoke_open_step(3));
    assert!(has_label(&app, MINT_LINE), "step 3 shows Mint's line");
    disabled(AccessibleRole::TextInput, "Key record for Owner");
    disabled(
        AccessibleRole::Checkbox,
        "No other mr1 or md1 card of mine is on these paths",
    );
    // A change pressed anyway is refused.
    common::bare_preset(&b, "2of3-heir");
    b.invoke_set_name(0, "Anne".into());
    // The Mint ends: its card, for the inputs it was pressed with.
    go.send(()).unwrap();
    settle(&app);
    assert!(b.get_inputs_enabled());
    assert_eq!(b.get_inputs_reason(), "");
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    assert_eq!(b.get_set_id(), "881b843e8775d317");
    let presets = b.get_presets();
    let picked: Vec<String> = (0..slint::Model::row_count(&presets))
        .filter_map(|i| slint::Model::row_data(&presets, i))
        .filter(|p| p.selected)
        .map(|p| p.name.to_string())
        .collect();
    assert_eq!(picked, ["owner-heir"]);
    assert!(b.invoke_open_step(1));
    let guided = by_role(&app, AccessibleRole::Tab, "Guided").unwrap();
    assert_eq!(guided.accessible_enabled(), Some(true));
}

/// Whole-diff r1 I-2 (UI §8.3 Minted: "Closing Refugium with a Minted card not
/// saved asks …"): the close question shows whatever screen is open when the
/// window is closed, over that screen, which stays as it was.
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
        assert!(
            by_role(&app, AccessibleRole::Button, "Close without saving").is_some(),
            "{case}"
        );
        assert!(
            by_role(&app, AccessibleRole::Button, "Go back").is_some(),
            "{case}"
        );
        // "Go back": the question goes, the screen and the card stay.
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

/// Whole-diff r1 I-3 (UI §8.3 Gating: "step 3's path line … also waits for
/// a Synced node"; "The path for each seat's key shows once your node is
/// synced"): step 3 open while Not connected, then a Connect that gives
/// Synced, made from the Node screen (cases: back on Create afterwards) or
/// while Create is shown: the path line call is made and step 3 shows the
/// paths with the `--keys` legend.
#[test]
fn fold_r1_i3_path_line_once_synced() {
    const KEYS_LEGEND: &str = "`--keys` is the Key record field of each seat at step 3.";
    for case in [
        "Connect from the Node screen",
        "Connect while Create is shown",
    ] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc);
        let nb = app.global::<NodeBridge>();
        assert_eq!(nb.get_state_name(), "Not connected", "{case}");
        by_label(&app, "Create a Refugium").invoke_accessible_default_action();
        assert_eq!(route(&app), Route::CreateSetup, "{case}");
        fill_steps_1_and_2(&app);
        let b = app.global::<CreateBridge>();
        assert!(b.invoke_open_step(3), "{case}");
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
        assert_eq!(b.get_step(), 3, "{case}");
        assert_eq!(b.get_path_state(), 1, "{case}: {}", b.get_path_text());
        // Walk-2 PR 3 [D24-E20]: the panel is under step 3's "Show details".
        b.invoke_toggle_details("step3".into());
        settle(&app);
        let line = b.get_path_text().to_string();
        assert!(
            line.starts_with("mr: create needs a key for every seat:"),
            "{case}: {line}"
        );
        assert!(has_label(&app, &line), "{case}");
        let legend: Vec<String> = slint::Model::iter(&b.get_path_panel().legend)
            .map(|s| s.to_string())
            .collect();
        assert_eq!(legend, [KEYS_LEGEND], "{case}");
        assert!(has_label(&app, KEYS_LEGEND), "{case}");
    }
}

/// Seats @1 to @3 of the `--same-seed` fixture (`2of3-heir`, seat map
/// `B,B,F,P`; refugium-view's `create_round.rs` `SS1` to `SS3`).
const SS1: &str = "@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn";
const SS2: &str = "@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG";
const SS3: &str = "@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK";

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
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    for (i, (role, letter)) in [("creator", "B"), ("cosigner", "F"), ("heir", "P")]
        .into_iter()
        .enumerate()
    {
        let r = if i == 0 {
            slint::Model::row_data(&b.get_rows(), 0).unwrap().id
        } else {
            b.invoke_add_participant()
        };
        b.invoke_tick_row_role(r, common::role_index(role), true);
        b.invoke_toggle_row_letter(r, common::role_index(role), letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_choose_seed(seat as i32, (*l).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    settle(&app);
    for (seat, k) in [REC0, SS1, SS2, SS3].iter().enumerate() {
        b.invoke_edit_key(seat as i32, (*k).into());
    }
    assert!(b.invoke_open_step(4));
    press(&app, "Mint");
    settle(&app);
    assert!(!b.get_minted(), "minted without the consent");
    let tick = || {
        by_role(&app, AccessibleRole::Checkbox, "--same-seed")
            .expect("the --same-seed tick")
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
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    for (i, (role, letter)) in [("creator", "B"), ("cosigner", "F"), ("heir", "P")]
        .into_iter()
        .enumerate()
    {
        let r = if i == 0 {
            slint::Model::row_data(&b.get_rows(), 0).unwrap().id
        } else {
            b.invoke_add_participant()
        };
        b.invoke_tick_row_role(r, common::role_index(role), true);
        b.invoke_toggle_row_letter(r, common::role_index(role), letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_choose_seed(seat as i32, (*l).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    settle(&app);
    for (seat, k) in [REC0, SS1, SS2, SS3].iter().enumerate() {
        b.invoke_edit_key(seat as i32, (*k).into());
    }
    assert!(b.invoke_open_step(4));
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
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    for (i, (role, letter)) in [("creator", "B"), ("cosigner", "F"), ("heir", "P")]
        .into_iter()
        .enumerate()
    {
        let r = if i == 0 {
            slint::Model::row_data(&b.get_rows(), 0).unwrap().id
        } else {
            b.invoke_add_participant()
        };
        b.invoke_tick_row_role(r, common::role_index(role), true);
        b.invoke_toggle_row_letter(r, common::role_index(role), letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_choose_seed(seat as i32, (*l).into());
    }
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
    assert!(b.invoke_open_step(3));
    settle(&app);
    for (seat, k) in [REC0, SS1, SS2, SS3].iter().enumerate() {
        b.invoke_edit_key(seat as i32, (*k).into());
    }
    assert!(b.invoke_open_step(4));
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
    let chip = items.iter().find(|t| inside(t) && t.text == "Selected");
    match (title, chip) {
        (Some(t), Some(ch)) => {
            if t.family.as_deref() != Some("Cinzel") || t.size != Some(19.0) {
                failures.push(format!("the title's look: {t:?}"));
            }
            if ch.rect.0 < t.rect.0 + t.rect.2 - 0.5
                || ch.family.as_deref() != Some("IBM Plex Sans")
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
                        && r.family.as_deref() == Some("IBM Plex Sans")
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

// ---- Walk-2 PR 2, S7: step 2's page (D24-E23) ---------------------------------

const C_AMBER: slint::Color = slint::Color::from_rgb_u8(0xF2, 0xB3, 0x5B);
const C_CAPTION: slint::Color = slint::Color::from_rgb_u8(0x8F, 0xA8, 0xC8);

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

/// The elements with `role` inside `area`.
fn roles_in(
    app: &AppWindow,
    role: AccessibleRole,
    area: (f32, f32, f32, f32),
) -> Vec<ElementHandle> {
    let mut out = Vec::new();
    app.root_element().visit_descendants(|e| {
        if e.accessible_role() == Some(role) && within(rect(&e), area) {
            out.push(e.clone());
        }
        std::ops::ControlFlow::<()>::Continue(())
    });
    out
}

/// A row id of the bridge's step 2.
fn row_at(b: &CreateBridge, i: usize) -> i32 {
    slint::Model::row_data(&b.get_rows(), i).unwrap().id
}

/// Step 2 with `rows` (role, name, letters; the first the start row), and
/// the seats chosen, on owner-heir.
fn step2_with(app: &AppWindow, rows: &[(&str, &str, &str)], seats: &[&str]) {
    let b = app.global::<CreateBridge>();
    common::bare_preset(&b, "owner-heir");
    assert!(b.invoke_open_step(2));
    for (i, (role, name, letters)) in rows.iter().enumerate() {
        let r = if i == 0 {
            row_at(&b, 0)
        } else {
            b.invoke_add_participant()
        };
        if !role.is_empty() {
            b.invoke_tick_row_role(r, common::role_index(role), true);
        }
        b.invoke_set_name(r, (*name).into());
        for l in letters.chars() {
            b.invoke_toggle_row_letter(
                r,
                common::role_index(if role.is_empty() { "creator" } else { role }),
                l.to_string().into(),
            );
        }
    }
    for (i, l) in seats.iter().enumerate() {
        if !l.is_empty() {
            b.invoke_choose_seed(i as i32, (*l).into());
        }
    }
    settle(app);
}

/// The example with its two records, back at step 2.
fn example_at_step2(sc: &ScriptedCore) -> AppWindow {
    let app = open_create(sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(2));
    settle(&app);
    app
}

fn top_of_text(app: &AppWindow, text: &str) -> Option<f32> {
    common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == text && t.color.alpha() > 0)
        .map(|t| t.rect.1)
        .reduce(f32::min)
}

#[test]
fn create_step2_page_order() {
    let sc = script();
    let app = example_at_step2(&sc);
    let b = app.global::<CreateBridge>();
    let ben = row_at(&b, 1);
    b.invoke_toggle_row_letter(ben, common::role_index("heir"), "O".into());
    b.invoke_choose_seed(1, "O".into());
    settle(&app);
    let notice = "A change cleared the key record of Heir at step 3: paste each again there.";
    let first = |ty: &str| of_type(&app, ty).first().map(|e| e.absolute_position().y);
    let cards = of_type(&app, "PersonCard");
    let seats = of_type(&app, "SeatPicker");
    let add =
        by_role(&app, AccessibleRole::Button, "Add a participant").map(|e| e.absolute_position().y);
    let show = by_role(&app, AccessibleRole::Button, "Show the letter table")
        .map(|e| e.absolute_position().y);
    let tops = [
        ("kicker", first("StepKicker")),
        ("title", first("PageTitle")),
        ("intro", first("PageIntro")),
        ("the notice", top_of_text(&app, notice)),
        ("the glance", top_of_text(&app, "Your Refugium at a glance")),
        ("the people", top_of_text(&app, create::PEOPLE_INSTRUCTION)),
        ("the letter help", top_of_text(&app, create::LETTER_HELP)),
        ("Show the letter table", show),
        ("Ann's card", cards.first().map(|e| e.absolute_position().y)),
        ("Ben's card", cards.get(1).map(|e| e.absolute_position().y)),
        ("Add a participant", add),
        ("the seats", top_of_text(&app, create::SEATS_INSTRUCTION)),
        (
            "Owner's block",
            seats.first().map(|e| e.absolute_position().y),
        ),
        (
            "Heir's block",
            seats.get(1).map(|e| e.absolute_position().y),
        ),
    ];
    let missing: Vec<&str> = tops
        .iter()
        .filter(|(_, y)| y.is_none())
        .map(|(n, _)| *n)
        .collect();
    assert!(missing.is_empty(), "not on step 2: {missing:?}");
    for w in tops.windows(2) {
        assert!(
            w[0].1.unwrap() < w[1].1.unwrap(),
            "{} ({:?}) not above {} ({:?})",
            w[0].0,
            w[0].1,
            w[1].0,
            w[1].1
        );
    }
}

#[derive(Clone, Default)]
struct Recording {
    sets: Rc<std::cell::RefCell<Vec<String>>>,
}

impl mr_gui::clipboard::Clipboard for Recording {
    fn text(&self) -> Option<String> {
        self.sets.borrow().last().cloned()
    }
    fn set_text(&self, text: &str) {
        self.sets.borrow_mut().push(text.to_owned());
    }
    fn set_text_excluded(&self, text: &str) {
        self.sets.borrow_mut().push(text.to_owned());
    }
    fn clear(&self) {}
}

#[test]
fn create_step2_glance_on_screen() {
    use refugium_view::create::{CreateModel, Role};
    use refugium_view::dashboard::format::{Dating, Tip};
    let sc = script();
    let app = open_create(&sc);
    let clip = Recording::default();
    mr_gui::round_fields::install(&app, Rc::new(clip.clone()));
    app.window()
        .set_size(slint::LogicalSize::new(1890.0, 1400.0));
    fill_steps_1_and_2(&app);
    settle(&app);
    // The same setup in the model, dated from the session tip.
    let mut m = CreateModel::new();
    assert!(m.choose_preset("owner-heir"));
    let a = m.participants()[0];
    m.set_name(a, "Ann");
    m.toggle_kit_letter(a, Role::Creator, 'B');
    let h = m.add_participant();
    assert!(m.tick_row_role(h, Role::Heir, true));
    m.set_name(h, "Ben");
    m.toggle_kit_letter(h, Role::Heir, 'P');
    assert!(m.choose_seat_seed(0, 'B'));
    assert!(m.choose_seat_seed(1, 'P'));
    let g = m.glance(Dating::Live(Tip {
        height: 324_700,
        time: i64::try_from(now()).unwrap() - 660,
    }));
    let mut failures = Vec::new();
    let card = of_type(&app, "GlanceCard");
    assert_eq!(card.len(), 1, "one glance card");
    let area = rect(&card[0]);
    let items: Vec<common::TextItem> = common::text_items(app.window())
        .into_iter()
        .filter(|t| within(t.rect, area))
        .collect();
    match items.iter().find(|t| t.text == "Your Refugium at a glance") {
        Some(t) if t.family.as_deref() == Some("Cinzel") && t.size == Some(19.0) => {}
        other => failures.push(format!("the title: {other:?}")),
    }
    let headers: Vec<&common::TextItem> = ["SEAT", "SPENDS", "SEED", "HELD BY"]
        .iter()
        .filter_map(|h| items.iter().find(|t| t.text == *h))
        .collect();
    if headers.len() != 4
        || headers.iter().any(|t| {
            t.family.as_deref() != Some("IBM Plex Sans")
                || t.size != Some(12.0)
                || (t.letter_spacing.unwrap_or(0.0) - 1.44).abs() > 0.01
                || t.color != C_CAPTION
        })
    {
        failures.push(format!("the headers: {headers:?}"));
    } else {
        let w: Vec<f32> = headers.iter().map(|t| t.rect.2).collect();
        let x: Vec<f32> = headers.iter().map(|t| t.rect.0).collect();
        if (w[2] - 64.0).abs() > 0.5 {
            failures.push(format!("the Seed column {} px wide", w[2]));
        }
        let rest = w[0] + w[1] + w[3];
        for (i, part) in [(0, 2.0), (1, 1.4), (3, 2.0)] {
            if (w[i] - rest * part / 5.4).abs() > 1.0 {
                failures.push(format!("column {i} {} px of {rest}", w[i]));
            }
        }
        for i in 1..4 {
            if (x[i] - (x[i - 1] + w[i - 1]) - 16.0).abs() > 0.5 {
                failures.push(format!("columns {} and {i} not 16 px apart", i - 1));
            }
        }
    }
    for row in &g.rows {
        for cell in row {
            if !items.iter().any(|t| &t.text == cell) {
                failures.push(format!("no cell {cell:?}"));
            }
        }
    }
    if !items.iter().any(|t| t.text == g.sentence) {
        failures.push("no sentence".to_owned());
    }
    if items.iter().any(|t| t.input) {
        failures.push("a text input in the card".to_owned());
    }
    let copy = by_role(
        &app,
        AccessibleRole::Button,
        "Copy Your Refugium at a glance",
    );
    match copy {
        Some(c) if within(rect(&c), area) => {
            c.invoke_accessible_default_action();
            settle(&app);
            let sets = clip.sets.borrow().clone();
            if sets.last() != Some(&g.copy_text) {
                failures.push(format!("Copy put {sets:?}, not {:?}", g.copy_text));
            }
        }
        other => failures.push(format!("the Copy button: {:?}", other.map(|c| rect(&c)))),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step2_rows_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    step2_with(
        &app,
        &[
            ("creator", "Ann", "B"),
            ("heir", "Ben", "P"),
            ("helper", "Eve", ""),
        ],
        &["B", "P"],
    );
    let b = app.global::<CreateBridge>();
    let mut failures = Vec::new();
    let cards = of_type(&app, "PersonCard");
    assert_eq!(cards.len(), 3);
    let (ann, eve) = (rect(&cards[0]), rect(&cards[2]));
    let items = common::text_items(app.window());
    match items
        .iter()
        .find(|t| t.text == "Ann" && !t.input && within(t.rect, ann))
    {
        Some(t)
            if t.family.as_deref() == Some("IBM Plex Sans")
                && t.size == Some(15.0)
                && t.weight == Some(600) => {}
        other => failures.push(format!("Ann's row title: {other:?}")),
    }
    match by_role(&app, AccessibleRole::Button, "Remove Ann") {
        Some(r) => {
            let rr = rect(&r);
            if !within(rr, ann)
                || (ann.0 + ann.2 - 16.0 - (rr.0 + rr.2)).abs() > 0.5
                || (rr.3 - 44.0).abs() > 0.5
            {
                failures.push(format!("Remove Ann at {rr:?} in {ann:?}"));
            }
            let quiet = common::boxes(app.window())
                .into_iter()
                .find(|bx| (bx.rect.0 - rr.0).abs() < 0.5 && (bx.rect.1 - rr.1).abs() < 0.5);
            if quiet
                .as_ref()
                .is_none_or(|q| q.border_width > 0.0 || q.background.alpha() != 0)
            {
                failures.push(format!("Remove Ann not quiet: {quiet:?}"));
            }
        }
        None => failures.push("no Remove Ann".to_owned()),
    }
    let boxes: Vec<ElementHandle> = roles_in(&app, AccessibleRole::Checkbox, ann)
        .into_iter()
        .take(4)
        .collect();
    let labels: Vec<String> = boxes
        .iter()
        .map(|t| t.accessible_label().unwrap_or_default().to_string())
        .collect();
    if labels != ["Creator", "Co-signer", "Heir", "Executor"] {
        failures.push(format!("Ann's role checkboxes {labels:?}"));
    }
    for (t, label) in boxes.iter().zip(&labels) {
        if t.accessible_checked() != Some(label == "Creator") {
            failures.push(format!("{label}'s checkbox: {:?}", t.accessible_checked()));
        }
    }
    if !roles_in(&app, AccessibleRole::Tab, ann).is_empty() {
        failures.push("role pills on Ann's card".to_owned());
    }
    for label in ["Roles", "Name", "Seeds this person keeps"] {
        if !items.iter().any(|t| t.text == label && within(t.rect, ann)) {
            failures.push(format!("no {label:?} in Ann's card"));
        }
    }
    match items.iter().find(|t| t.input && t.text == "Ann") {
        Some(t) if t.family.as_deref() == Some("IBM Plex Sans") => {}
        other => failures.push(format!("the Name field: {other:?}")),
    }
    let ticks: Vec<String> = roles_in(&app, AccessibleRole::Checkbox, ann)
        .iter()
        .skip(4)
        .map(|t| t.accessible_label().unwrap_or_default().to_string())
        .collect();
    let want: Vec<String> = ('A'..='P').map(String::from).collect();
    if ticks != want {
        failures.push(format!("Ann's ticks {ticks:?}"));
    }
    if items
        .iter()
        .any(|t| t.text == "creator" && t.color.alpha() > 0)
    {
        failures.push("the token \"creator\" shown".to_owned());
    }
    if roles_in(&app, AccessibleRole::Checkbox, eve).len() != 4 {
        failures.push("ticks beside the role boxes on Eve's card".to_owned());
    }
    let modes = |app: &AppWindow| -> Vec<(String, bool)> {
        roles_in(
            app,
            AccessibleRole::Tab,
            rect(&of_type(app, "PersonCard")[1]),
        )
        .iter()
        .map(|t| {
            (
                t.accessible_label().unwrap_or_default().to_string(),
                t.accessible_item_selected().unwrap_or(false),
            )
        })
        .collect()
    };
    let shows = |app: &AppWindow, t: &str| {
        common::text_items(app.window())
            .iter()
            .any(|i| i.text == t && within(i.rect, rect(&of_type(app, "PersonCard")[1])))
    };
    let exec_line =
        refugium_view::wizard::texts::fill(create::EXECUTOR_LINE, &[("<that row's title>", "Eve")]);
    if !shows(&app, "How this heir's Refugium plate is kept") {
        failures.push("no mode label on Ben's card".to_owned());
    }
    if modes(&app)
        != [
            ("Sealed".to_owned(), true),
            ("Open".to_owned(), false),
            ("Executor: Eve".to_owned(), false),
        ]
    {
        failures.push(format!("Ben's modes {:?}", modes(&app)));
    }
    if !shows(&app, create::SEALED_LINE) {
        failures.push("no Sealed line".to_owned());
    }
    by_role(&app, AccessibleRole::Tab, "Executor: Eve")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    if !shows(&app, &exec_line) {
        failures.push("no Executor line".to_owned());
    }
    let eve_id = row_at(&b, 2);
    b.invoke_tick_row_role(eve_id, common::role_index("helper"), false);
    settle(&app);
    if modes(&app) != [("Sealed".to_owned(), false), ("Open".to_owned(), false)]
        || shows(&app, create::SEALED_LINE)
        || shows(&app, create::OPEN_LINE)
        || shows(&app, &exec_line)
    {
        failures.push(format!(
            "Eve no longer an Executor: Ben's modes {:?}",
            modes(&app)
        ));
    }
    b.invoke_tick_row_role(eve_id, common::role_index("helper"), true);
    settle(&app);
    if !modes(&app).contains(&("Executor: Eve".to_owned(), true)) || !shows(&app, &exec_line) {
        failures.push(format!("Eve an Executor again: {:?}", modes(&app)));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step2_letter_table_disclosure() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    settle(&app);
    let shown = |app: &AppWindow| {
        common::text_items(app.window())
            .into_iter()
            .filter(|t| t.text.starts_with("  ") || t.text.starts_with("seed letters ("))
            .collect::<Vec<_>>()
    };
    let button = |app: &AppWindow, l: &str| by_role(app, AccessibleRole::Button, l);
    let show = button(&app, "Show the letter table").expect("Show the letter table");
    assert_eq!(show.accessible_expandable(), Some(true));
    assert_eq!(show.accessible_expanded(), Some(false));
    assert!(shown(&app).is_empty(), "the table shown at start");
    show.invoke_accessible_default_action();
    settle(&app);
    let hide = button(&app, "Hide the letter table").expect("Hide the letter table");
    assert_eq!(hide.accessible_expanded(), Some(true));
    let lines = shown(&app);
    let texts: Vec<&str> = lines.iter().map(|t| t.text.as_str()).collect();
    assert!(
        texts.contains(&"  A: abandon … avocado") && texts.contains(&"  P: useless … zoo"),
        "{texts:?}"
    );
    assert!(texts.contains(&create::LETTER_TABLE_HEADER));
    assert!(
        lines
            .iter()
            .all(|t| t.family.as_deref() == Some("IBM Plex Mono"))
    );
    press(&app, "Back to start");
    // FIX file workflow D12: the work is reached by "Return to your work".
    by_label(&app, "Return to your work").invoke_accessible_default_action();
    assert!(b.invoke_open_step(2));
    settle(&app);
    assert!(
        button(&app, "Hide the letter table").is_some(),
        "closed after Back to start"
    );
    assert_eq!(
        app.global::<RoundBridge>().get_mr_running(),
        0,
        "an mr call"
    );
    let other = open_create(&script());
    let ob = other.global::<CreateBridge>();
    ob.invoke_choose_preset("owner-heir".into());
    assert!(ob.invoke_open_step(2));
    settle(&other);
    assert!(
        button(&other, "Show the letter table").is_some(),
        "open in a new window"
    );
}

#[test]
fn create_step2_seat_pickers_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    step2_with(&app, &[("creator", "Ann", "B"), ("heir", "Ben", "P")], &[]);
    let b = app.global::<CreateBridge>();
    let mut failures = Vec::new();
    let reason = "Seed B already fills Owner. In Guided each seat has its own seed.";
    let blocks = |app: &AppWindow| {
        of_type(app, "SeatPicker")
            .iter()
            .map(rect)
            .collect::<Vec<_>>()
    };
    let bl = blocks(&app);
    assert_eq!(bl.len(), 2);
    let items = common::text_items(app.window());
    match items
        .iter()
        .find(|t| t.text == "Owner" && within(t.rect, bl[0]))
    {
        Some(t) if t.weight == Some(600) => {}
        other => failures.push(format!("Owner's name: {other:?}")),
    }
    match items
        .iter()
        .find(|t| t.text == "Alone, any time" && within(t.rect, bl[0]))
    {
        Some(t) if t.size == Some(14.0) && t.family.as_deref() == Some("IBM Plex Sans") => {}
        other => failures.push(format!("Owner's Spends: {other:?}")),
    }
    let pills = |app: &AppWindow, i: usize| roles_in(app, AccessibleRole::Tab, blocks(app)[i]);
    let spoken: Vec<String> = pills(&app, 0)
        .iter()
        .map(|p| p.accessible_label().unwrap_or_default().to_string())
        .collect();
    if spoken != ["Seed B, kept by Ann", "Seed P, kept by Ben"] {
        failures.push(format!("Owner's pills spoken {spoken:?}"));
    }
    for t in ["B · Ann", "P · Ben"] {
        if !items.iter().any(|i| i.text == t && within(i.rect, bl[0])) {
            failures.push(format!("no pill labelled {t:?}"));
        }
    }
    pills(&app, 0)[0].invoke_accessible_default_action();
    settle(&app);
    if pills(&app, 0)[0].accessible_item_selected() != Some(true) {
        failures.push("B · Ann not chosen".to_owned());
    }
    let heir_b = pills(&app, 1)[0].clone();
    if heir_b.accessible_enabled() != Some(false)
        || heir_b.accessible_description().as_deref() != Some(reason)
    {
        failures.push(format!(
            "Heir's B · Ann: enabled {:?}, described {:?}",
            heir_b.accessible_enabled(),
            heir_b.accessible_description()
        ));
    }
    let hints: Vec<common::TextItem> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.text == reason && within(t.rect, blocks(&app)[1]))
        .collect();
    if hints.len() != 1 {
        failures.push(format!("{} reason lines under Heir's block", hints.len()));
    }
    pills(&app, 0)[0].invoke_accessible_default_action();
    settle(&app);
    if pills(&app, 0)[0].accessible_item_selected() != Some(true) {
        failures.push("B · Ann unchosen by its second press".to_owned());
    }
    let seat0: Vec<bool> = slint::Model::row_data(&b.get_seats(), 0)
        .map(|s| slint::Model::iter(&s.choices).map(|c| c.chosen).collect())
        .unwrap_or_default();
    if seat0 != [true, false] {
        failures.push(format!("seat 0's choices {seat0:?}"));
    }
    // The 360 px minimum width, the window tall (as the rows' row).
    app.window()
        .set_size(slint::LogicalSize::new(360.0, 40000.0));
    settle(&app);
    for i in 0..2 {
        let blk = blocks(&app)[i];
        for p in pills(&app, i) {
            if !within(rect(&p), blk) {
                failures.push(format!("block {i}: a pill outside it"));
            }
        }
    }
    if ElementHandle::find_by_accessible_label(&app, "Seat @0's seed letter")
        .next()
        .is_some()
    {
        failures.push("the letter field still there".to_owned());
    }
    // No tick: each block says so.
    let other = open_create(&script());
    let ob = other.global::<CreateBridge>();
    ob.invoke_choose_preset("owner-heir".into());
    assert!(ob.invoke_open_step(2));
    settle(&other);
    let n = common::text_items(other.window())
        .into_iter()
        .filter(|t| t.text == "Tick a seed letter for a person above first.")
        .count();
    if n != 2 {
        failures.push(format!("{n} blocks say to tick a letter first"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step2_gate_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    step2_with(
        &app,
        &[
            ("creator", "Ann", "BC"),
            ("creator", "Cy", ""),
            ("creator", "", ""),
        ],
        &["B"],
    );
    let b = app.global::<CreateBridge>();
    let mut failures = Vec::new();
    if b.get_bar_reason() != "Only one person can be the Creator: untick Creator for Cy." {
        failures.push(format!("the bar's reason {:?}", b.get_bar_reason()));
    }
    let notices: Vec<common::TextItem> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.input && t.color == C_AMBER && t.within("SelectableNotice"))
        .collect();
    let cards: Vec<(f32, f32, f32, f32)> = of_type(&app, "PersonCard").iter().map(rect).collect();
    let under = |text: &str, i: usize| {
        notices.iter().any(|n| {
            n.text == text
                && n.rect.1 >= cards[i].1 + cards[i].3 - 0.5
                && cards.get(i + 1).is_none_or(|c| n.rect.1 < c.1)
        })
    };
    if !under(
        "Only one person can be the Creator: untick Creator for Cy.",
        1,
    ) || !under(
        "Only one person can be the Creator: untick Creator for Creator.",
        2,
    ) {
        failures.push(format!(
            "the second-Creator notices: {:?}",
            notices
                .iter()
                .map(|n| (&n.text, n.rect))
                .collect::<Vec<_>>()
        ));
    }
    let letter = "Seed C in Ann's kit fills no seat: choose it for a seat, or untick it.";
    let p_tick = roles_in(&app, AccessibleRole::Checkbox, cards[0])
        .into_iter()
        .find(|t| t.accessible_label().as_deref() == Some("P"))
        .map(|t| rect(&t));
    match (notices.iter().find(|n| n.text == letter), p_tick) {
        (Some(n), Some(p)) if within(n.rect, cards[0]) && n.rect.1 >= p.1 + p.3 => {}
        other => failures.push(format!("the letter notice: {other:?}")),
    }
    let heir = of_type(&app, "SeatPicker").get(1).map(rect);
    match (
        notices
            .iter()
            .find(|n| n.text == "Choose the seed for Heir."),
        heir,
    ) {
        (Some(n), Some(h)) if within(n.rect, h) => {}
        other => failures.push(format!("the seat notice: {other:?}")),
    }
    for i in (0..3).rev() {
        b.invoke_remove_participant(row_at(&b, i));
    }
    settle(&app);
    if b.get_bar_reason() != "Add a participant first." {
        failures.push(format!("no row: the bar's reason {:?}", b.get_bar_reason()));
    }
    if common::text_items(app.window())
        .iter()
        .any(|t| t.text == "Add a participant first." && t.input)
    {
        failures.push("a notice for no row".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_cleared_notice_on_screen() {
    let sc = script();
    let app = example_at_step2(&sc);
    let b = app.global::<CreateBridge>();
    let notice = "A change cleared the key record of Heir at step 3: paste each again there.";
    let ben = row_at(&b, 1);
    b.invoke_toggle_row_letter(ben, common::role_index("heir"), "O".into());
    b.invoke_choose_seed(1, "O".into());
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
    b.invoke_toggle_row_letter(ben, common::role_index("heir"), "P".into());
    assert!(b.invoke_open_step(3));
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
    assert!(b.invoke_open_step(3));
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
    let tick = by_role(&app, AccessibleRole::Checkbox, TICK).map(|e| e.absolute_position().y);
    let key_field = |spoken: &str| {
        ElementHandle::find_by_accessible_label(&app, spoken)
            .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
            .map(|e| e.absolute_position().y)
    };
    let tops = [
        ("kicker", first("StepKicker")),
        ("title", first("PageTitle")),
        ("intro", first("PageIntro")),
        ("the key-record text", top(create::KEY_RECORD_TEXT)),
        ("Owner's line", top("Owner · seed B · Ann")),
        ("Owner's path", top("m/270028'/1'/0'")),
        ("Owner's key field", key_field("Key record for Owner")),
        ("Heir's line", top("Heir · seed P · Ben")),
        ("Heir's key field", key_field("Key record for Heir")),
        (
            "Show details",
            by_role(&app, AccessibleRole::Button, "Show details").map(|e| e.absolute_position().y),
        ),
        ("Other Refugium cards", top("Other Refugium cards")),
        ("its text", top(create::OTHER_CARDS_TEXT)),
        ("the tick", tick),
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
    match items.iter().find(|t| t.text == "Owner · seed B · Ann") {
        Some(t)
            if t.family.as_deref() == Some("IBM Plex Sans")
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
            if l.family.as_deref() != Some("IBM Plex Sans")
                || l.size != Some(14.0)
                || l.color != slint::Color::from_rgb_u8(0xB7, 0xCB, 0xE4)
            {
                failures.push(format!("\"Path:\" look: {l:?}"));
            }
            if p.family.as_deref() != Some("IBM Plex Mono") || p.size != Some(14.0) {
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
    match items.iter().find(|t| t.text == "Other Refugium cards") {
        Some(t) if t.family.as_deref() == Some("Cinzel") && t.size == Some(19.0) => {}
        other => failures.push(format!("the title's look: {other:?}")),
    }
    // The node lost: no Path line, the waiting text, then the other cards last.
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
    let title = items
        .iter()
        .find(|t| t.text == "Other Refugium cards")
        .map(|t| t.rect.1);
    let text = items
        .iter()
        .find(|t| t.text == create::OTHER_CARDS_TEXT)
        .map(|t| t.rect.1);
    let tick_el = by_role(&app, AccessibleRole::Checkbox, TICK);
    let tick = tick_el.as_ref().map(|e| e.absolute_position().y);
    // Nothing of the step below the tick's bottom (its own check mark is
    // inside it).
    let tick_bottom = tick_el
        .as_ref()
        .map_or(0.0, |e| e.absolute_position().y + e.size().height);
    match (wait, title, text, tick) {
        (Some(w), Some(a), Some(c), Some(t)) if w < a && a < c && c < t => {
            let page = of_type(&app, "RoundPage");
            let below: Vec<String> = common::text_items(app.window())
                .into_iter()
                .filter(|i| {
                    i.within("Step3") && i.rect.1 > tick_bottom + 0.5 && i.color.alpha() > 0
                })
                .map(|i| i.text)
                .collect();
            if !below.is_empty() || page.is_empty() {
                failures.push(format!("below the tick while waiting: {below:?}"));
            }
        }
        other => failures.push(format!("waiting: {other:?}")),
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step3_tick_keeps_card_on_screen() {
    let sc = script();
    let app = minted(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.get_minted());
    press(&app, "Back to Seeds and keys");
    settle(&app);
    assert_eq!(b.get_step(), 3);
    by_role(&app, AccessibleRole::Checkbox, TICK)
        .expect("the tick at step 3")
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.invoke_open_step(4));
    settle(&app);
    assert!(b.get_minted(), "the card cleared");
    assert!(has_label(&app, "881b843e8775d317"));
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
    assert_eq!(label(4), "Step 4, Check and mint, current step, done");
    assert_eq!(label(3), "Step 3, Seeds and keys, reached");
    let mint = by_role(&app, AccessibleRole::Button, "Minted").expect("Mint");
    assert_eq!(mint.accessible_enabled(), Some(false));
    assert_eq!(
        mint.accessible_description().unwrap_or_default().as_str(),
        "Mint waits for your answer about other cards (step 3)."
    );
}

#[test]
fn create_step4_first_words_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = row_at(&b, 0);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = slint::Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    settle(&app);
    let checks = [
        "Seed B (Ann): its first word is between avoid and cable",
        "Seed P (Ben): its first word is between useless and zoo",
    ];
    let intro = of_type(&app, "PageIntro")
        .first()
        .map(rect)
        .expect("the intro");
    let text = top_of_text(&app, create::FIRST_WORD_TEXT);
    let ticks: Vec<Option<f32>> = checks
        .iter()
        .map(|c| by_role(&app, AccessibleRole::Checkbox, c).map(|e| e.absolute_position().y))
        .collect();
    match (text, &ticks[..]) {
        (Some(t), [Some(b0), Some(p0)]) if t >= intro.1 + intro.3 && t < *b0 && b0 < p0 => {}
        other => panic!("the first-word text and ticks: {other:?}"),
    }
    let mint = || by_role(&app, AccessibleRole::Button, "Mint").expect("Mint");
    assert_eq!(mint().accessible_enabled(), Some(false));
    assert_eq!(
        mint().accessible_description().unwrap_or_default().as_str(),
        "Mint waits until you tick each seed's first-word check."
    );
    let calls = sc.calls().len();
    for c in checks {
        by_role(&app, AccessibleRole::Checkbox, c)
            .unwrap()
            .invoke_accessible_default_action();
        settle(&app);
        assert_eq!(
            app.global::<RoundBridge>().get_mr_running(),
            0,
            "an mr call"
        );
    }
    assert_eq!(sc.calls().len(), calls, "a Core call by a tick");
    assert_eq!(mint().accessible_enabled(), Some(true));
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
    t.family.as_deref() == Some("IBM Plex Sans") && t.size == Some(14.0) && t.color == C_MUTED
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
    assert!(b.invoke_open_step(3));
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
    let heir_field = ElementHandle::find_by_accessible_label(&app, "Key record for Heir")
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
        .map(|e| e.absolute_position().y + e.size().height)
        .unwrap();
    let other = plain_texts(&app, "Other Refugium cards")
        .first()
        .map(|t| t.rect.1)
        .unwrap();
    let y = show[0].absolute_position().y;
    if y < heir_field || y > other {
        failures.push(format!(
            "\"Show details\" at {y}, not between Heir's field ({heir_field}) and Other Refugium \
             cards ({other})"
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

const C_TEXT: slint::Color = slint::Color::from_rgb_u8(0xE8, 0xF3, 0xFF);

/// Whether `t` has this family, size, weight and colour.
fn look(t: &common::TextItem, family: &str, size: f32, weight: i32, color: slint::Color) -> bool {
    t.family.as_deref() == Some(family)
        && t.size == Some(size)
        && t.weight.unwrap_or(400) == weight
        && t.color == color
}

/// Create step 4 of the example (its records given), on a Synced node.
fn example_at_step4(sc: &ScriptedCore) -> AppWindow {
    let app = open_create(sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
    settle(&app);
    app
}

#[test]
fn create_step4_summary_on_screen() {
    use refugium_view::create::cards::preset_card;
    use refugium_view::dashboard::format::{Dating, Tip};
    let sc = script();
    let app = example_at_step4(&sc);
    // The typeface and radius asserted below belong to the Map design.
    app.global::<mr_gui::ui::Theme>()
        .set_dashboard_view("Map".into());
    let clip = Recording::default();
    mr_gui::round_fields::install(&app, Rc::new(clip.clone()));
    let b = app.global::<CreateBridge>();
    let mut failures = Vec::new();
    let cards = of_type(&app, "MintSummaryCard");
    assert_eq!(cards.len(), 1, "one \"What Mint makes\"");
    let card = rect(&cards[0]);
    let inside = |t: &common::TextItem| within(t.rect, card);
    let items: Vec<common::TextItem> = common::text_items(app.window())
        .into_iter()
        .filter(|t| t.color.alpha() > 0)
        .collect();
    let find = |text: &str| items.iter().find(|t| inside(t) && t.text == text).cloned();
    match common::boxes(app.window())
        .into_iter()
        .find(|bx| (bx.rect.0 - card.0).abs() < 0.5 && (bx.rect.1 - card.1).abs() < 0.5)
    {
        Some(f)
            if f.background == C_PANEL
                && (f.border_width - 1.0).abs() < 0.01
                && f.border_color == C_LINE
                && (f.radius - 16.0).abs() < 0.01 => {}
        other => failures.push(format!("the card's frame: {other:?}")),
    }
    match find("What Mint makes") {
        Some(t) if look(&t, "Cinzel", 19.0, 600, C_TEXT) => {}
        other => failures.push(format!("the title: {other:?}")),
    }
    match find("Owner and heir") {
        Some(t) if look(&t, "IBM Plex Sans", 15.0, 600, C_TEXT) => {}
        other => failures.push(format!("the preset's title: {other:?}")),
    }
    let heir_line = preset_card(
        "owner-heir",
        Dating::Live(Tip {
            height: 324_700,
            time: i64::try_from(now()).unwrap() - 660,
        }),
    )
    .unwrap()
    .lines[1]
        .text
        .clone();
    assert!(
        heir_line.starts_with("Your heir: from block 1,260,000, estimated between "),
        "{heir_line}"
    );
    let dots: Vec<common::BoxItem> = common::boxes(app.window())
        .into_iter()
        .filter(|bx| {
            (bx.rect.2 - 8.0).abs() < 0.01
                && (bx.rect.3 - 8.0).abs() < 0.01
                && within(bx.rect, card)
        })
        .collect();
    for (l, dot) in [("You: any time", C_ICE), (heir_line.as_str(), C_HEIR)] {
        match find(l) {
            Some(t) if t.family.as_deref() == Some("IBM Plex Sans") && t.size == Some(14.0) => {
                let beside = dots.iter().find(|d| {
                    d.rect.1 >= t.rect.1 - 0.5 && d.rect.1 + d.rect.3 <= t.rect.1 + t.rect.3 + 0.5
                });
                if beside.is_none_or(|d| d.background != dot) {
                    failures.push(format!("{l:?}'s dot: {beside:?}"));
                }
            }
            other => failures.push(format!("{l:?}: {other:?}")),
        }
    }
    // The headers and the columns.
    let w = card.2 - 40.0;
    let widths = [
        ("SEAT", (w - 112.0) * 2.0 / 5.4),
        ("SEED", 64.0),
        ("HELD BY", (w - 112.0) * 2.0 / 5.4),
        ("KEY RECORD", (w - 112.0) * 1.4 / 5.4),
    ];
    for (h, want) in widths {
        match find(h) {
            Some(t)
                if t.family.as_deref() == Some("IBM Plex Sans")
                    && t.size == Some(12.0)
                    && t.letter_spacing == Some(1.44)
                    && t.color == C_CAPTION =>
            {
                if (t.rect.2 - want).abs() > 0.5 {
                    failures.push(format!("the {h} column {} px wide, not {want}", t.rect.2));
                }
            }
            other => failures.push(format!("the header {h:?}: {other:?}")),
        }
    }
    for row in [
        ["Owner", "B", "Ann", "9a6a2580"],
        ["Heir", "P", "Ben", "5d388376"],
    ] {
        for cell in &row[..3] {
            match find(cell) {
                Some(t) if look(&t, "IBM Plex Sans", 14.0, 400, C_TEXT) => {}
                other => failures.push(format!("the cell {cell:?}: {other:?}")),
            }
        }
        match find(row[3]) {
            Some(t) if look(&t, "IBM Plex Mono", 14.0, 400, C_TEXT) => {}
            other => failures.push(format!("the fingerprint {:?}: {other:?}", row[3])),
        }
    }
    for t in [
        "Ben's Refugium plate: sealed in a bag in their kit",
        "Mint makes one Refugium (mr1) and the kit notes of each person at step 2, one kit per role: 2 kits.",
    ] {
        if find(t).is_none() {
            failures.push(format!("{t:?} not in the card"));
        }
    }
    // No text input holds any of the card's texts.
    if items.iter().any(|t| t.input && inside(t)) {
        failures.push("a text input in the card".to_owned());
    }
    // Copy.
    let copy = by_role(&app, AccessibleRole::Button, "Copy What Mint makes");
    match copy {
        Some(c) => {
            c.invoke_accessible_default_action();
            let sets = clip.sets.borrow().clone();
            let want = b.get_summary_copy().to_string();
            if sets.last() != Some(&want) || !want.starts_with("What Mint makes\nOwner and heir\n")
            {
                failures.push(format!("Copy put {sets:?}, not {want:?}"));
            }
        }
        None => failures.push("no \"Copy What Mint makes\"".to_owned()),
    }
    // Heir's field emptied, Owner's an mk1 plate: "not yet", "mk1 plate".
    b.invoke_edit_key(1, "".into());
    b.invoke_edit_key(0, "mk1qxyz".into());
    settle(&app);
    let items = common::text_items(app.window());
    let card = rect(&of_type(&app, "MintSummaryCard")[0]);
    for cell in ["not yet", "mk1 plate"] {
        match items
            .iter()
            .find(|t| t.text == cell && within(t.rect, card))
        {
            Some(t) if look(t, "IBM Plex Sans", 14.0, 400, C_TEXT) => {}
            other => failures.push(format!("the cell {cell:?}: {other:?}")),
        }
    }
    // Minted: no "What Mint makes".
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    if !of_type(&app, "MintSummaryCard").is_empty()
        || common::text_items(app.window())
            .iter()
            .any(|t| t.text == "What Mint makes")
    {
        failures.push("\"What Mint makes\" while Minted".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn create_step4_order_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC1.trim_start_matches("@1=").into());
    b.invoke_edit_key(1, REC0.trim_start_matches("@0=").into());
    assert!(b.invoke_open_step(4));
    settle(&app);
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_has_shown(), "no refusal");
    let mut failures = Vec::new();
    let lead = "mr refused to mint this Refugium. Owner, Heir: the key record is not at the seat's \
                path. Export each again from its seed's hardware wallet, at the path step 3 shows \
                for its seat, and paste it there.";
    let reason = "Correct it at step 3, then press Mint again.";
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
        (
            "the first-word text",
            top(&|t| t.text == create::FIRST_WORD_TEXT),
        ),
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
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset(menu::BMO_CARD.into());
    let mut m = create::CreateModel::new();
    assert!(m.choose_build_my_own());
    assert!(b.invoke_open_step(3));
    assert!(m.open_step(3));
    b.invoke_press_offer(0);
    let r = m.offer_press(Offer::Everyday).unwrap();
    let p = i32::try_from(m.paths(r)[0].0).unwrap();
    let tomorrow = i64::try_from(clock.now() / 86_400).unwrap() + 1;
    b.invoke_set_nb_on(p, true);
    b.invoke_set_nb_mode(p, 1);
    b.invoke_set_path_field(p, 2, path::date_text(tomorrow).into());
    assert!(b.invoke_open_step(4));
    settle(&app);
    common::records_everywhere(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = slint::Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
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

/// Guided's step 5 bar primary is still "Save as text file…" and opens the
/// save dialog (item 8 keys Save on the mode's Save step); it makes no job.
#[test]
fn s4c_guided_step5_primary_opens_save() {
    let sc = script();
    let app = minted(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    settle(&app);
    let mut saves: Vec<ElementHandle> =
        ElementHandle::find_by_accessible_label(&app, create::SAVE_LABEL)
            .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .collect();
    saves.sort_by(|x, y| x.absolute_position().y.total_cmp(&y.absolute_position().y));
    let jobs = sc.made_jobs().len();
    // The lowest is the action bar's.
    saves
        .last()
        .expect("a Save button")
        .invoke_accessible_default_action();
    settle(&app);
    assert_eq!(sc.made_jobs().len(), jobs, "Save made a job");
    assert!(b.get_save_open(), "the save dialog did not open");
}

// ---- Preset multi-role, G7: the mr-gui bridge and Slint ----

/// An app through `install_round`, so the test can reach the Create handle.
fn app_with_handle(sc: &ScriptedCore) -> (AppWindow, mr_gui::create_round::CreateHandle) {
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
    let create = installed.create.clone();
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    settle(&app);
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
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

/// PM-1 drawn (§PM-1 items 2 and 4, "Who may tick what"): the four checkboxes
/// are drawn and spoken, a row with two sets labels each, a disabled letter's
/// hint line stands above that set's seeds notice, and the disabled Co-signer
/// on `owner-heir` shows the not-allowed cursor.
#[test]
fn pm_step2_multi_role_on_screen() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    common::bare_preset(&b, "2of3-heir");
    b.invoke_choose_slot("none".into());
    assert!(b.invoke_open_step(2));
    let ann = row_at(&b, 0);
    b.invoke_set_name(ann, "Ann".into());
    b.invoke_toggle_row_letter(ann, common::role_index("creator"), "B".into());
    let bob = b.invoke_add_participant();
    b.invoke_set_name(bob, "Bob".into());
    b.invoke_tick_row_role(bob, common::role_index("cosigner"), true);
    b.invoke_tick_row_role(bob, common::role_index("heir"), true);
    b.invoke_toggle_row_letter(bob, common::role_index("cosigner"), "M".into());
    settle(&app);
    let mut failures = Vec::new();
    let card = rect(&of_type(&app, "PersonCard")[1]);
    // The checkboxes, drawn and spoken.
    let boxes: Vec<ElementHandle> = roles_in(&app, AccessibleRole::Checkbox, card)
        .into_iter()
        .take(4)
        .collect();
    let spoken: Vec<(String, Option<bool>)> = boxes
        .iter()
        .map(|t| {
            (
                t.accessible_label().unwrap_or_default().to_string(),
                t.accessible_checked(),
            )
        })
        .collect();
    let want = [
        ("Creator".to_owned(), Some(false)),
        ("Co-signer".to_owned(), Some(true)),
        ("Heir".to_owned(), Some(true)),
        ("Executor".to_owned(), Some(false)),
    ];
    if spoken != want {
        failures.push(format!("Bob's role checkboxes {spoken:?}"));
    }
    let items = common::text_items(app.window());
    let inside = |text: &str| {
        items
            .iter()
            .find(|t| t.text == text && within(t.rect, card))
            .map(|t| t.rect)
    };
    if inside("Roles").is_none() {
        failures.push("no \"Roles\" label on Bob's card".to_owned());
    }
    // Two sets, each labelled, in the order Co-signer, Heir.
    let cosigner_label = inside("Seeds this person keeps as Co-signer");
    let heir_label = inside("Seeds this person keeps as Heir");
    match (cosigner_label, heir_label) {
        (Some(c), Some(h)) if c.1 < h.1 => {}
        other => failures.push(format!("the two set labels {other:?}")),
    }
    // The disabled letter M in Bob's Heir set: its reason is its spoken
    // description and a hint line under that set, above the set's notice.
    let reason = "Seed M is already in Bob's kit (Co-signer): each role keeps its own seed.";
    let notice = "Tick the seeds Bob keeps as Heir, or untick Heir.";
    let hint = items
        .iter()
        .find(|t| t.text == reason && within(t.rect, card) && !t.input);
    let note = items
        .iter()
        .find(|t| t.text == notice && within(t.rect, card) && t.input);
    match (hint, note, heir_label) {
        (Some(h), Some(n), Some(l)) if l.1 < h.rect.1 && h.rect.1 < n.rect.1 => {}
        other => failures.push(format!("the hint above the notice: {other:?}")),
    }
    let ms: Vec<ElementHandle> = roles_in(&app, AccessibleRole::Checkbox, card)
        .into_iter()
        .filter(|t| t.accessible_label().as_deref() == Some("M"))
        .collect();
    let described: Vec<(Option<bool>, String)> = ms
        .iter()
        .map(|t| {
            (
                t.accessible_enabled(),
                t.accessible_description().unwrap_or_default().to_string(),
            )
        })
        .collect();
    if described
        != [
            (Some(true), String::new()),
            (Some(false), reason.to_owned()),
        ]
    {
        failures.push(format!("Bob's M ticks {described:?}"));
    }
    // A click on the disabled M changes nothing.
    ms[1].invoke_accessible_default_action();
    settle(&app);
    if b.invoke_open_step(2) && sc.made_jobs().is_empty() {
        let heir_m = roles_in(&app, AccessibleRole::Checkbox, card)
            .into_iter()
            .filter(|t| t.accessible_label().as_deref() == Some("M"))
            .nth(1)
            .and_then(|t| t.accessible_checked());
        if heir_m != Some(false) {
            failures.push(format!("the disabled M ticked: {heir_m:?}"));
        }
    }
    // On owner-heir Co-signer is disabled on every row, with PT-1 as its
    // description and as a hint line under the four checkboxes.
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    settle(&app);
    let card = rect(&of_type(&app, "PersonCard")[0]);
    let pt1 = "This Refugium has no keys for co-signers.";
    let cosigner = roles_in(&app, AccessibleRole::Checkbox, card)
        .into_iter()
        .find(|t| t.accessible_label().as_deref() == Some("Co-signer"))
        .expect("a Co-signer checkbox");
    if cosigner.accessible_enabled() != Some(false)
        || cosigner.accessible_description().as_deref() != Some(pt1)
    {
        failures.push("the Co-signer checkbox is not disabled with PT-1".to_owned());
    }
    cosigner.invoke_accessible_default_action();
    settle(&app);
    if cosigner.accessible_checked() != Some(false) {
        failures.push("a click ticked the disabled Co-signer".to_owned());
    }
    let line = common::text_items(app.window())
        .into_iter()
        .find(|t| t.text == pt1 && within(t.rect, card));
    if line.is_none_or(|t| t.input) {
        failures.push("no PT-1 hint line (not selectable) under the checkboxes".to_owned());
    }
    // The not-allowed cursor: the testing backend does not report a cursor,
    // so the source is read: the tick box draws it when disabled.
    let src = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/round/create.slint"),
    )
    .unwrap()
    // A Windows checkout may end lines with CRLF.
    .replace("\r\n", "\n");
    let tickbox = &src[src.find("export component TickBox").unwrap()..];
    let tickbox = &tickbox[..tickbox.find("\n}\n").unwrap()];
    if !tickbox.contains("mouse-cursor: root.enabled ? pointer : not-allowed;") {
        failures.push("TickBox lacks the not-allowed cursor".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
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
    assert!(b.invoke_open_step(3));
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
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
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

/// The text inputs labelled `label`, top to bottom.
fn inputs(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    let mut v: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.type_name().as_deref() == Some("TextInput"))
        .collect();
    v.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    v
}

/// Tab to the `nth` (from 0, top to bottom) text input labelled `label` and
/// type `s` key by key, as a holder does.
fn type_into(app: &AppWindow, label: &str, nth: usize, s: &str) {
    let field = || {
        inputs(app, label)
            .into_iter()
            .nth(nth)
            .unwrap_or_else(|| panic!("no text input {nth} labelled {label:?}"))
    };
    let inside = || {
        let f = field();
        let (q, z) = (f.absolute_position(), f.size());
        common::focus_rings(app).iter().any(|&(x, y, w, h)| {
            x <= q.x && y <= q.y && q.x + z.width <= x + w && q.y + z.height <= y + h && h < 80.0
        })
    };
    let mut n = 0;
    while !inside() {
        common::tab(app.window());
        n += 1;
        assert!(n < 500, "Tab never reached {label:?} {nth}");
    }
    for c in s.chars() {
        common::press(app.window(), c.to_string());
    }
}

/// Each step 2 Name field shows its own row's name after a row above it is
/// removed. The names are typed on screen (key by key), as a holder types
/// them; the row tests call `set-name`, which never breaks the field's
/// `text: root.person.name` binding.
#[test]
fn preset_name_fields_follow_their_rows() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    common::bare_preset(&b, "owner-heir");
    assert!(b.invoke_open_step(2));
    let _ = b.invoke_add_participant();
    let _ = b.invoke_add_participant();
    settle(&app);
    for (i, name) in ["Ann", "Ben", "Cy"].iter().enumerate() {
        type_into(&app, "Name", i, name);
    }
    let model_names = |b: &CreateBridge| -> Vec<String> {
        slint::Model::iter(&b.get_rows())
            .map(|r| r.name.to_string())
            .collect()
    };
    let shown = |app: &AppWindow| -> Vec<String> {
        inputs(app, "Name")
            .iter()
            .map(|e| e.accessible_value().unwrap_or_default().to_string())
            .collect()
    };
    assert_eq!(model_names(&b), ["Ann", "Ben", "Cy"]);
    assert_eq!(shown(&app), ["Ann", "Ben", "Cy"]);
    // Remove Ann's row, the first.
    press(&app, "Remove Ann");
    settle(&app);
    let titles: Vec<String> = slint::Model::iter(&b.get_rows())
        .map(|r| r.title.to_string())
        .collect();
    assert_eq!(model_names(&b), ["Ben", "Cy"]);
    assert_eq!(
        shown(&app),
        model_names(&b),
        "after removing Ann the Name fields show {:?}, the rows (titled {titles:?}) hold {:?}",
        shown(&app),
        model_names(&b)
    );
}

/// Every step of the guided Create (UI §8.3's example), at 1440 x 900 and
/// 1440 x 700: the wheel brings the step's last control inside the page.
#[test]
fn create_every_step_last_control_reachable() {
    let hs = [900.0f32, 700.0];
    let mut errs = Vec::new();
    let sc = script();
    let app = open_create(&sc);
    errs.extend(common::last_control_errors(&app, "step 1", &hs));
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(2));
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 2", &hs));
    assert!(b.invoke_open_step(3));
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 3", &hs));
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 3 with keys", &hs));
    if !b.get_step3_details_open() {
        b.invoke_toggle_details("step3".into());
        settle(&app);
    }
    errs.extend(common::last_control_errors(
        &app,
        "step 3, Show details open",
        &hs,
    ));
    assert!(b.invoke_open_step(4));
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 4", &hs));
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    if let Some(n) = by_role(&app, AccessibleRole::Button, "Not now") {
        n.invoke_accessible_default_action();
        settle(&app);
    }
    errs.extend(common::last_control_errors(&app, "step 4 Minted", &hs));
    assert!(b.invoke_open_step(5));
    settle(&app);
    errs.extend(common::last_control_errors(&app, "step 5 Minted", &hs));
    assert!(errs.is_empty(), "{errs:#?}");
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

#[test]
fn h14_gui_minted_button_reads_minted_then_mint_again() {
    let sc = script();
    let app = open_create(&sc);
    fill_steps_1_and_2(&app);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(3));
    settle(&app);
    b.invoke_edit_key(0, REC0.into());
    b.invoke_edit_key(1, REC1.into());
    assert!(b.invoke_open_step(4));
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

/// H-11: choosing a Preset on the screen fills step 2's rows, one per
/// participant, each with its role ticked.
#[test]
fn h11_gui_preset_fills_the_rows() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("2of3-heir".into());
    assert!(b.invoke_open_step(2));
    assert_eq!(slint::Model::row_count(&b.get_rows()), 4);
    b.invoke_choose_preset("owner-heir".into());
    assert_eq!(slint::Model::row_count(&b.get_rows()), 2);
}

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
