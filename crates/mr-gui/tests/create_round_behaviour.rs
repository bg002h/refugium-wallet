//! Plan lane D23, D23-3, `create_round_behaviour.rs`: the round's Create
//! screens (UI §8.3) on Slint's testing backend, over a scripted Core (plan
//! "Test seams") and the real `api::create`: the close question, "Print…",
//! and each step rendering the model's texts. The scripted tips are at this
//! computer's clock, which check 7 reads.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::create;
use refugium_view::fixtures;
use serde_json::json;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Timer, TimerMode};

/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const TIP_TIME: u64 = 1_790_985_704;
const CLOSE_QUESTION: &str = "Close Refugium? The card is not saved anywhere.";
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

fn app_with(sc: &ScriptedCore) -> AppWindow {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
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
    by_label(&app, "Create a setup").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    app
}

/// Steps 1 and 2 of UI §8.3's example, through the screens' callbacks.
fn fill_steps_1_and_2(app: &AppWindow) {
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = slint::Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_set_role(a, "creator".into());
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_letter(a, "B".into());
    let h = b.invoke_add_participant();
    b.invoke_set_role(h, "heir".into());
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_letter(h, "P".into());
    b.invoke_set_seat_letter(0, "B".into());
    b.invoke_set_seat_letter(1, "P".into());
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
    // Closing with a Minted card neither saved nor printed asks.
    request_close(&app);
    assert!(app.window().is_visible(), "closed without asking");
    assert!(has_label(&app, CLOSE_QUESTION));
    assert!(by_role(&app, AccessibleRole::Button, "Close").is_some());
    assert!(by_role(&app, AccessibleRole::Button, "Go back").is_some());
    // "Go back": the question goes, Refugium stays open, the card stays.
    press(&app, "Go back");
    assert!(!has_label(&app, CLOSE_QUESTION));
    assert!(app.window().is_visible());
    assert!(app.global::<CreateBridge>().get_minted());
    // "Close": Refugium closes.
    request_close(&app);
    assert!(has_label(&app, CLOSE_QUESTION));
    press(&app, "Close");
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
    // The close question counts only Save: still asked.
    request_close(&app);
    assert!(has_label(&app, CLOSE_QUESTION));
    press(&app, "Go back");
    // Save, at a scratch path in place of the home directory's.
    let dir = scratch("print");
    let path = dir.join("kit-notes.txt");
    press(&app, "Save as text file…");
    let field = by_role(&app, AccessibleRole::TextInput, "Save to").expect("the path field");
    assert!(
        field.accessible_value().unwrap().ends_with("kit-notes.txt"),
        "{:?}",
        field.accessible_value()
    );
    field.set_accessible_value(path.display().to_string());
    press(&app, "Save");
    assert!(path.is_file(), "nothing saved");
    let b = app.global::<CreateBridge>();
    assert!(!b.get_save_open(), "the dialog stays open");
    // Now closing asks nothing.
    request_close(&app);
    assert!(!has_label(&app, CLOSE_QUESTION));
    assert!(!app.window().is_visible());
}

#[test]
fn create_screens_render_model() {
    let sc = script();
    let app = open_create(&sc);
    let b = app.global::<CreateBridge>();
    // Step 1: the presets, the header switch, Manual disabled with its reason.
    for p in ["owner-heir", "2of3-heir", "3of5-2heirs"] {
        assert!(common::shows_line(&app, p), "{p}");
    }
    assert!(
        !common::shows_line(&app, "owner-heir-tr"),
        "Guided shows no -tr form"
    );
    assert!(common::shows_line(&app, "Guided"));
    assert!(common::shows_line(&app, "Advanced"));
    assert!(common::shows_line(
        &app,
        "Manual (your own template) is not part of this version."
    ));
    // Steps 6 to 9 on the rail, disabled with their reason.
    let reason = "Engraving, the closing sitting, signer registration and the first address \
                  are not part of this version.";
    assert!(common::shows_line(&app, reason));
    // Step 2: the letter table, verbatim, and its hint.
    fill_steps_1_and_2(&app);
    assert!(common::shows_line(
        &app,
        "seed letters (a seed's letter is its word 1's block of 128 in the English list):"
    ));
    assert!(common::shows_line(&app, "  A: abandon … avocado"));
    assert!(common::shows_line(&app, "  P: useless … zoo"));
    assert!(common::shows_line(&app, create::LETTER_HELP));
    assert!(common::shows_line(
        &app,
        "No other mr1 or md1 card of mine is on these paths"
    ));
    // Step 3: the path line under its heading, with the --keys legend.
    assert!(b.invoke_open_step(3));
    settle(&app);
    assert!(common::shows_line(
        &app,
        "Export each seat's key at this path"
    ));
    let line = b.get_path_text().to_string();
    assert!(
        line.starts_with("mr: create needs a key for every seat:"),
        "{line}"
    );
    assert!(common::shows_line(&app, &line));
    assert!(common::shows_line(
        &app,
        "`--keys` is the field Plates and key records."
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
    // Step 4: Mint, then the Minted state's texts.
    assert!(b.invoke_open_step(4));
    press(&app, "Mint");
    settle(&app);
    assert!(b.get_minted());
    for t in ["Set id", "Card digest", "Card", "What mr printed"] {
        assert!(common::shows_line(&app, t), "{t}");
    }
    assert!(common::shows_line(&app, "c28a084c0fcb06a1"));
    assert!(common::shows_line(&app, "7cd98b1f15bf0b1b"));
    assert!(common::shows_line(
        &app,
        "mr1q2qyytesqqsgqprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwcfk6qa6dkvly3f"
    ));
    assert!(common::shows_line(
        &app,
        "This card and its kit notes exist only on this screen. Save them, print them or write \
         them down before you close Refugium."
    ));
    let amber = b.get_amber();
    assert_eq!(slint::Model::row_count(&amber), 2);
    for i in 0..2 {
        let a = slint::Model::row_data(&amber, i).unwrap();
        assert!(common::shows_line(&app, &a), "{a}");
    }
    // Step 5: the kits and the checklist under their headings, the tokens
    // and the mk encode note.
    assert!(b.invoke_open_step(5));
    for t in [
        "Kits",
        "Closing checklist",
        "creator: Ann",
        "heir1: Ben",
        "kit creator (creator):",
        "closing checklist:",
        "Make each mk1 plate's strings with the `mk encode` command shown, on the offline \
         computer.",
    ] {
        assert!(common::shows_line(&app, t), "{t}");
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
    assert_eq!(nb.get_job_line(), "Refugium is minting the card.");
    assert!(has_label(&app, "Refugium is minting the card."));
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
    assert!(!has_label(&app, "Refugium is minting the card."));
    let f = by_role(&app, AccessibleRole::TextInput, "Port").unwrap();
    assert_eq!(f.accessible_enabled(), Some(true));
    assert!(b.get_minted());
}

/// D23-3 STOP 8 (PROVISIONAL, option C; `design/agent-reports/
/// gui-d23-3-stops-decided.md`): while a Mint job runs, steps 1 to 3's
/// inputs are disabled with Mint's line and a change is refused; the Mint's
/// card is shown when it ends.
#[test]
fn stop_8_inputs_disabled_during_mint() {
    const MINT_LINE: &str = "Refugium is minting the card.";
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
    disabled(AccessibleRole::Tab, "2of3-heir");
    // Step 2: rows, names, letters, the sibling tick.
    assert!(b.invoke_open_step(2));
    assert!(has_label(&app, MINT_LINE), "step 2 shows Mint's line");
    disabled(AccessibleRole::Button, "Add a participant");
    disabled(AccessibleRole::Button, "Remove");
    disabled(AccessibleRole::Tab, "Heir");
    disabled(AccessibleRole::TextInput, "Name");
    disabled(AccessibleRole::TextInput, "Seat @0's seed letter");
    disabled(
        AccessibleRole::Checkbox,
        "No other mr1 or md1 card of mine is on these paths",
    );
    // Step 3: the key fields.
    assert!(b.invoke_open_step(3));
    assert!(has_label(&app, MINT_LINE), "step 3 shows Mint's line");
    disabled(AccessibleRole::TextInput, "Seat @0's key record");
    // A change pressed anyway is refused.
    b.invoke_choose_preset("2of3-heir".into());
    b.invoke_set_name(0, "Anne".into());
    // The Mint ends: its card, for the inputs it was pressed with.
    go.send(()).unwrap();
    settle(&app);
    assert!(b.get_inputs_enabled());
    assert_eq!(b.get_inputs_reason(), "");
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    assert_eq!(b.get_set_id(), "c28a084c0fcb06a1");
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
        assert!(has_label(&app, CLOSE_QUESTION), "{case}: no close question");
        assert!(
            by_role(&app, AccessibleRole::Button, "Close").is_some(),
            "{case}"
        );
        assert!(
            by_role(&app, AccessibleRole::Button, "Go back").is_some(),
            "{case}"
        );
        // "Go back": the question goes, the screen and the card stay.
        press(&app, "Go back");
        assert!(!has_label(&app, CLOSE_QUESTION), "{case}");
        assert!(app.window().is_visible(), "{case}");
        assert_eq!(route(&app), to, "{case}: the screen changed");
        assert!(app.global::<CreateBridge>().get_minted(), "{case}");
    }
    // "Close", from the Node screen: Refugium closes.
    request_close(&app);
    assert!(has_label(&app, CLOSE_QUESTION));
    press(&app, "Close");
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
    const KEYS_LEGEND: &str = "`--keys` is the field Plates and key records.";
    for case in [
        "Connect from the Node screen",
        "Connect while Create is shown",
    ] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc);
        let nb = app.global::<NodeBridge>();
        assert_eq!(nb.get_state_name(), "Not connected", "{case}");
        by_label(&app, "Create a setup").invoke_accessible_default_action();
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
        let line = b.get_path_text().to_string();
        assert!(
            line.starts_with("mr: create needs a key for every seat:"),
            "{case}: {line}"
        );
        assert!(has_label(&app, &line), "{case}");
        let legend: Vec<String> = (0..slint::Model::row_count(&b.get_path_legend()))
            .filter_map(|i| slint::Model::row_data(&b.get_path_legend(), i))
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
/// disabled with "Tick the consent again to save this card." beside and
/// under it; the re-tick enables it again with no Core call.
#[test]
fn stop_2_save_waits_on_screen() {
    const WAITS: &str = "Tick the consent again to save this card.";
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
    b.invoke_choose_preset("2of3-heir".into());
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
        b.invoke_set_role(r, role.into());
        b.invoke_toggle_letter(r, letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_set_seat_letter(seat as i32, (*l).into());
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
/// tick shown, the text is "Tick the consent again to save this card.".
#[test]
fn ratify_item_34_guided_consent_text() {
    const GUIDED: &str = "Switch to Advanced and tick the consent again to save this card.";
    const ADVANCED: &str = "Tick the consent again to save this card.";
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
    b.invoke_choose_preset("2of3-heir".into());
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
        b.invoke_set_role(r, role.into());
        b.invoke_toggle_letter(r, letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_set_seat_letter(seat as i32, (*l).into());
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
/// "Tick the consent again to save this card." in Advanced; nothing is
/// written.
#[test]
fn ratify_item_34_save_dialog_waits_guided_text() {
    const GUIDED: &str = "Switch to Advanced and tick the consent again to save this card.";
    const ADVANCED: &str = "Tick the consent again to save this card.";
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
    b.invoke_choose_preset("2of3-heir".into());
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
        b.invoke_set_role(r, role.into());
        b.invoke_toggle_letter(r, letter.into());
    }
    for (seat, l) in ["B", "B", "F", "P"].iter().enumerate() {
        b.invoke_set_seat_letter(seat as i32, (*l).into());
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
