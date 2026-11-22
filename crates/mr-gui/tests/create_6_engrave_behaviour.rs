//! Create step 6 "Engrave" as the engraving workflow (SPEC_create_6_engrave, S4): the screen
//! rows, on Slint's testing backend over a scripted Core and the real `api::create`. Each test
//! function carries its TRACE or plan row name (`c6e_` and `c6ep_`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label, shows_line};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{AppWindow, CreateBridge, NodeBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

/// Seat @0's and @1's key records (the API spec §8.2's `REC0`, `REC1`).
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const TIP_TIME: u64 = 1_790_985_704;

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

fn init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_system_time);
}

/// The window and its handles.
fn app_with(sc: &ScriptedCore) -> (AppWindow, Installed) {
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
    app.show().unwrap();
    (app, installed)
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

/// Run the event loop until no job and no mr call runs.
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
fn open_create(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = app_with(sc);
    shell::start_up_connect(&app);
    settle(&app);
    assert_eq!(app.global::<NodeBridge>().get_state_name(), "Synced");
    by_label(&app, "Create a Refugium").invoke_accessible_default_action();
    assert_eq!(route(&app), Route::CreateSetup);
    (app, installed)
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

/// UI §8.3's example, minted through the screens' callbacks.
fn minted_preset(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = open_create(sc);
    let b = app.global::<CreateBridge>();
    b.invoke_choose_preset("owner-heir".into());
    assert!(b.invoke_open_step(2));
    let a = Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_tick_row_role(a, common::role_index("creator"), true);
    b.invoke_set_name(a, "Ann".into());
    b.invoke_toggle_row_letter(a, common::role_index("creator"), "B".into());
    let h = Model::row_data(&b.get_rows(), 1).unwrap().id;
    b.invoke_tick_row_role(h, common::role_index("heir"), true);
    b.invoke_set_name(h, "Ben".into());
    b.invoke_toggle_row_letter(h, common::role_index("heir"), "P".into());
    b.invoke_choose_seed(0, "B".into());
    b.invoke_choose_seed(1, "P".into());
    b.invoke_set_sibling(true);
    let words: Vec<_> = Model::iter(&b.get_first_words()).collect();
    for w in words {
        b.invoke_toggle_first_word(w.letter);
    }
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
    (app, installed)
}

/// The Part 1 rows the screen draws: (title, hint).
fn seed_rows(b: &CreateBridge) -> Vec<(String, String)> {
    b.get_engrave_seed_rows()
        .iter()
        .map(|r| (r.title.to_string(), r.hint.to_string()))
        .collect()
}

/// UI §8.3's example, Minted, and step 6 open.
fn step6(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = minted_preset(sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    assert!(b.invoke_open_step(6));
    settle(&app);
    (app, installed)
}

fn press(app: &AppWindow, name: &str) {
    by_role(app, AccessibleRole::Checkbox, name)
        .unwrap_or_else(|| panic!("no tick {name:?}"))
        .invoke_accessible_default_action();
    settle(app);
}

#[test]
fn c6e_seed_rows_preset() {
    let sc = script();
    let (app, installed) = step6(&sc);
    let b = app.global::<CreateBridge>();
    assert_eq!(
        seed_rows(&b),
        [
            (
                "Seed B plate, Ann's kit".to_owned(),
                "engraved by Ann".to_owned()
            ),
            (
                "Seed P plate, Ben's kit".to_owned(),
                "engraved by Ben".to_owned()
            ),
        ]
    );
    for (title, hint) in seed_rows(&b) {
        assert!(shows_line(&app, &title), "{title}");
        assert!(shows_line(&app, &hint), "{hint}");
        let tick = by_role(
            &app,
            AccessibleRole::Checkbox,
            &format!("{title}, Engraved"),
        )
        .unwrap_or_else(|| panic!("no tick for {title}"));
        assert_eq!(tick.accessible_checked(), Some(false));
    }
    // Part 1 rows have no handshake line.
    assert!(
        b.get_engrave_seed_rows()
            .iter()
            .all(|r| !r.title.contains("Card "))
    );
    // Pressing a Part 1 tick ticks the model's row.
    press(&app, "Seed B plate, Ann's kit, Engraved");
    let ticked = installed.create.with_model(&app, |m| {
        m.seed_rows().iter().map(|r| r.ticked).collect::<Vec<_>>()
    });
    assert_eq!(ticked, [true, false]);
    assert_eq!(
        by_role(
            &app,
            AccessibleRole::Checkbox,
            "Seed B plate, Ann's kit, Engraved"
        )
        .unwrap()
        .accessible_checked(),
        Some(true)
    );
}

#[test]
fn c6ep_part1_heading() {
    let sc = script();
    let (app, _installed) = step6(&sc);
    assert!(has_label(&app, "Seed plates (MS1)"));
    assert!(has_label(
        &app,
        "Refugium Wallet never holds a seed: each row shows only the plate's letter. Tick a seed plate once it is engraved and read back."
    ));
}

#[test]
fn c6ep_part2_heading() {
    let sc = script();
    let (app, _installed) = step6(&sc);
    assert!(has_label(&app, "The kit payload"));
    let counts: Vec<String> = app
        .global::<CreateBridge>()
        .get_engrave_payloads()
        .iter()
        .map(|p| p.counts.to_string())
        .collect();
    assert_eq!(counts, ["4 cards, 6 records."]);
    assert!(has_label(&app, "4 cards, 6 records."));
}

#[test]
fn c6ep_part3_heading() {
    let sc = script();
    let (app, _installed) = step6(&sc);
    assert!(has_label(&app, "Public cards"));
}

#[test]
fn c6ep_part4_heading() {
    let sc = script();
    let (app, _installed) = step6(&sc);
    assert!(has_label(&app, "After the last plate"));
}

#[test]
fn c6ep_part4_lead() {
    let sc = script();
    let (app, installed) = step6(&sc);
    assert!(has_label(
        &app,
        "After the last plate, have mr-sitting write the wipe payload over the kit payload. Until then keep the SeedHammer unplugged and in your custody, and wipe it first if it will leave your custody."
    ));
    // The radio pair: T-KE-27 and T-KE-30, none chosen at first.
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_engrave_end(), 0);
    let wiped = "wipe payload written; SeedHammer unplugged and in your custody";
    let failed = "overwrite failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one is kept";
    assert_eq!(
        by_role(&app, AccessibleRole::Checkbox, wiped)
            .unwrap()
            .accessible_checked(),
        Some(false)
    );
    press(&app, failed);
    assert_eq!(b.get_engrave_end(), 2);
    press(&app, wiped);
    assert_eq!(b.get_engrave_end(), 1);
    assert_eq!(
        installed.create.with_model(&app, |m| m.end_choice()),
        Some(refugium_view::create::late::EndChoice::Wiped)
    );
    assert_eq!(
        by_role(&app, AccessibleRole::Checkbox, failed)
            .unwrap()
            .accessible_checked(),
        Some(false)
    );
}

#[test]
fn c6ep_part3_lines_screen() {
    let sc = script();
    let (app, _installed) = step6(&sc);
    let b = app.global::<CreateBridge>();
    let handshakes = [
        "Card 1 of 4: mr1, begins mr1q2qyy, ends 3q0s",
        "Card 2 of 4: mk1, begins mk1qplq0, ends 8pfq",
        "Card 3 of 4: mr1, begins mr1q2qyy, ends 3q0s",
        "Card 4 of 4: mk1, begins mk1qpe88, ends yfdq",
    ];
    let groups: Vec<_> = b.get_engrave_groups().iter().collect();
    let got: Vec<String> = groups
        .iter()
        .flat_map(|g| g.rows.iter().map(|r| r.handshake.to_string()))
        .collect();
    assert_eq!(got, handshakes);
    for h in handshakes {
        assert!(shows_line(&app, h), "{h}");
    }
    // After pressing the ticks of cards 1 and 2, T-KE-23 shows above the groups.
    let resume = "Next: card 3 of 4, Ben's kit, the card. On the SeedHammer, start at card 3.";
    assert!(!shows_line(&app, resume));
    press(&app, "Ann's kit, the card, Engraved");
    press(&app, "Ann's kit, key P, Engraved");
    assert!(shows_line(&app, resume));
    assert_eq!(b.get_engrave_resume(), resume);
    // With Ann's Part 1 row and her two Part 3 rows ticked, T-KE-24 shows under Ann's group
    // and under no other.
    let ann = "Ann's kit is complete. Keep each kit apart from the others: never store an mk1 plate with its own seed's ms1 plate.";
    let ben = ann.replace("Ann", "Ben");
    assert!(!shows_line(&app, ann));
    press(&app, "Seed B plate, Ann's kit, Engraved");
    assert!(shows_line(&app, ann));
    assert!(!shows_line(&app, &ben));
    let completes: Vec<String> = b
        .get_engrave_groups()
        .iter()
        .map(|g| g.complete.to_string())
        .collect();
    assert_eq!(completes, [ann.to_owned(), String::new()]);
}
