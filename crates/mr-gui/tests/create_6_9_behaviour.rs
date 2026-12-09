//! Create steps 6 to 9 (the Create 6-9 spec and plan): the screen rows, on Slint's testing
//! backend over a scripted Core and the real `api::create`. Each test function carries its
//! TRACE row name.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use crate::menu_records;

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
use refugium_view::create::menu::path::PathKind;
use refugium_view::create::menu::{Band, RefugeId};
use refugium_view::create::{CreateModel, Role, RowId};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model, Timer, TimerMode};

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
    common::plane_preset_example(&app, &installed.create);
    let b = app.global::<CreateBridge>();
    settle(&app);
    assert!(b.invoke_open_step(5));
    assert!(b.get_mint_enabled(), "{}", b.get_mint_reason());
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    (app, installed)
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

/// Build my own, ready to Mint: Alice (Creator) and Bob (Heir), one Vault refuge with Alice's
/// Multisig and Bob as Primary heir, every key a record.
fn bmo_ready(m: &mut CreateModel) {
    const W: [&str; 7] = ["bacon", "flag", "gas", "slice", "summer", "they", "zebra"];
    let a = m.people()[0];
    m.set_person_name(a, "Alice");
    let b = person(m, "Bob", &[Role::Heir]);
    let v = m.add_refuge(Band::Vault).unwrap();
    add_path(m, v, &[a], PathKind::Multisig);
    add_path(m, v, &[b], PathKind::PrimaryHeir);
    m.type_keys_by_hand();
    for s in 0..m.seat_count() {
        assert!(!m.edit_key(s, menu_records::record(W[s % 7], s as u32)));
    }
    m.set_sibling_tick(true);
}

// ---- phase B rows ----------------------------------------------------------------

#[test]
fn c69_engrave_list() {
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_toggle_card_check(true);
    assert!(b.invoke_open_step(7));
    settle(&app);
    assert_eq!(b.get_kicker(), "CREATE A REFUGIUM · STEP 7 OF 10");
    assert_eq!(b.get_page_title(), "Engrave");
    assert!(shows_line(&app, b.get_page_intro().as_str()));
    // One group per kit, in kit order; a row per MR1 and MK1 card (E6-3 item 5); none for MS1.
    let groups: Vec<_> = b.get_engrave_groups().iter().collect();
    let titles: Vec<String> = groups.iter().map(|g| g.title.to_string()).collect();
    assert_eq!(titles, ["Ann's kit", "Ben's kit"]);
    for g in &groups {
        let rows: Vec<String> = g.rows.iter().map(|r| r.title.to_string()).collect();
        assert_eq!(
            rows,
            [
                format!("{}, the card", g.title),
                format!(
                    "{}, key {}",
                    g.title,
                    if g.title.starts_with("Ann") { "P" } else { "B" }
                ),
            ]
        );
        assert!(g.rows.iter().all(|r| !r.string.contains(' ')));
    }
    by_role(&app, AccessibleRole::Button, "All kits")
        .unwrap()
        .invoke_accessible_default_action();
    // Each tick's accessible name is "<title>, Engraved"; T-CE-04 stands under the list.
    for g in &groups {
        for r in g.rows.iter() {
            let name = format!("{}, Engraved", r.title);
            let tick = by_role(&app, AccessibleRole::Checkbox, &name)
                .unwrap_or_else(|| panic!("no tick {name:?}"));
            assert_eq!(tick.accessible_checked(), Some(false));
        }
    }
    // T-KE-03 stands in place of T-CE-04; Part 1's rows are "Seed B plate, Ann's kit" and
    // "Seed P plate, Ben's kit".
    assert!(has_label(
        &app,
        "Refugium Wallet never holds a seed: each row shows only the plate's letter. Tick a seed plate once it is engraved and read back."
    ));
    assert!(!has_label(
        &app,
        "Seed plates (MS1) are not listed: each is engraved where its seed is made."
    ));
    let seed_titles: Vec<String> = b
        .get_engrave_seed_rows()
        .iter()
        .map(|r| r.title.to_string())
        .collect();
    assert_eq!(
        seed_titles,
        ["Seed B plate, Ann's kit", "Seed P plate, Ben's kit"]
    );
    // Pressing a tick ticks the model's row; step 6's last tick opens step 7.
    let first = by_role(
        &app,
        AccessibleRole::Checkbox,
        "Ann's kit, the card, Engraved",
    )
    .unwrap();
    first.invoke_accessible_default_action();
    settle(&app);
    let again = by_role(
        &app,
        AccessibleRole::Checkbox,
        "Ann's kit, the card, Engraved",
    )
    .unwrap();
    assert_eq!(again.accessible_checked(), Some(true));
    assert!(!b.invoke_open_step(8), "step 7 waits for the other ticks");
    // Step 7 opens only after every counted tick and a Part 4 choice.
    for g in b.get_engrave_groups().iter() {
        for r in g.rows.iter() {
            b.invoke_toggle_engraved(r.kit, r.string.clone(), true);
        }
    }
    for r in b.get_engrave_seed_rows().iter() {
        b.invoke_toggle_seed(r.kit, r.name.clone(), true);
    }
    assert!(!b.invoke_open_step(8), "step 7 waits for the Part 4 choice");
    b.invoke_choose_end(1);
    assert!(
        b.invoke_open_step(8),
        "every counted tick and a Part 4 choice"
    );
}

#[test]
fn c69_closing_bmo_block() {
    let sc = script();
    let (app, installed) = open_create(&sc);
    installed.create.with_model(&app, bmo_ready);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(5));
    by_role(&app, AccessibleRole::Button, "Mint")
        .unwrap()
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
    // Step 7 (Build my own's Engrave) done: its ticks ticked through the screen, after step 6's
    // card check.
    assert!(b.invoke_open_step(6));
    b.invoke_toggle_card_check(true);
    assert!(b.invoke_open_step(7));
    settle(&app);
    assert_eq!(b.get_kicker(), "CREATE A REFUGIUM · STEP 7 OF 10");
    let rows: Vec<_> = b
        .get_engrave_groups()
        .iter()
        .flat_map(|g| g.rows.iter().collect::<Vec<_>>())
        .collect();
    assert!(!rows.is_empty());
    for r in rows {
        b.invoke_toggle_engraved(r.kit, r.string.clone(), true);
    }
    // Parts 1 and 4 through the model (no bridge callback for them before A4).
    installed.create.with_model(&app, |m| {
        for r in m.seed_rows() {
            m.set_seed_ticked(r.kit, &r.name, true);
        }
        m.set_end_choice(late::EndChoice::Wiped);
    });
    assert!(b.invoke_open_step(8), "step 8 opens once Engrave is done");
    settle(&app);
    assert_eq!(b.get_kicker(), "CREATE A REFUGIUM · STEP 8 OF 10");
    assert_eq!(b.get_page_title(), "Closing sitting");
    // The W2 closing block of step 6 is drawn on step 8 as well, from the same bridge data (a
    // records-only card has no sitting, so the data is set here, after the last redraw), and its
    // action goes to the one `closing-do` callback.
    let line = "W2-C-01 stands in for the closing check's first line.";
    b.set_closing_lines(slint::ModelRc::new(slint::VecModel::from(vec![
        slint::SharedString::from(line),
    ])));
    b.set_closing_action("Read the closing result".into());
    let pressed = Rc::new(std::cell::Cell::new(0));
    let p = pressed.clone();
    b.on_closing_do(move || p.set(p.get() + 1));
    assert!(shows_line(&app, line), "the closing block is on step 8");
    by_role(&app, AccessibleRole::Button, "Read the closing result")
        .expect("the action is on step 8")
        .invoke_accessible_default_action();
    assert_eq!(pressed.get(), 1);
}

#[test]
fn c69_step5_card_check_shown() {
    // Step 5 shows mr's card check before engraving (C9-3 item 7): its line, mr's role table,
    // T-CE-53 and the tick T-CE-55, which opens Engrave.
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    let cc = installed
        .create
        .with_model(&app, |m| m.step5().unwrap().card_check)
        .expect("a card check");
    assert!(b.invoke_open_step(6));
    settle(&app);
    assert!(b.get_card_check_shown());
    assert_eq!(b.get_card_check_heading().as_str(), cc.heading);
    assert_eq!(b.get_card_check_line().as_str(), cc.line);
    assert_eq!(b.get_card_check_table().as_str(), cc.role_table.join("\n"));
    assert_eq!(
        b.get_card_check_note().as_str(),
        refugium_view::create::CARD_CHECK_NOTE
    );
    assert!(!b.get_card_check_ticked());
    assert!(b.get_card_check_enabled() && b.get_card_check_reason().is_empty());
    assert!(shows_line(&app, &cc.line));
    for l in &cc.role_table {
        assert!(shows_line(&app, l), "role table line not shown: {l}");
    }
    assert!(shows_line(&app, refugium_view::create::CARD_CHECK_NOTE));
    assert!(!b.invoke_open_step(7), "Engrave waits for the card check");
    by_role(&app, AccessibleRole::Checkbox, &cc.tick_name)
        .expect("the card-check tick")
        .invoke_accessible_default_action();
    settle(&app);
    assert!(b.get_card_check_ticked());
    assert!(b.invoke_open_step(7), "the tick opens Engrave");
}

#[test]
fn c69_card_check_row_shown() {
    // Step 7 Part 2: mr's card-check row (errata E101) shows mr's role table beside it,
    // verbatim, and T-CE-53 (FOLLOWUP rw-mrgui-card-check-row).
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    let (table, line) = installed.create.with_model(&app, |m| {
        m.set_card_checked(true);
        for r in m.engrave_rows() {
            m.set_engraved(r.kit, &r.string, true);
        }
        for r in m.seed_rows() {
            m.set_seed_ticked(r.kit, &r.name, true);
        }
        m.set_end_choice(late::EndChoice::Wiped);
        let row = m
            .closing_checklist()
            .0
            .into_iter()
            .find(|r| late::is_card_check(&r.line))
            .expect("a card-check row");
        (row.role_table, row.line)
    });
    assert!(b.invoke_open_step(8));
    settle(&app);
    assert_eq!(b.get_page_title(), "Closing sitting");
    let rows: Vec<_> = b.get_closing_rows().iter().collect();
    let shown = rows
        .iter()
        .find(|r| r.line.as_str() == line)
        .expect("the card-check row is on step 7");
    assert_eq!(shown.role_table.as_str(), table.join("\n"));
    assert_eq!(shown.note.as_str(), refugium_view::create::CARD_CHECK_NOTE);
    for r in rows.iter().filter(|r| r.line.as_str() != line) {
        assert!(r.role_table.is_empty() && r.note.is_empty(), "{}", r.line);
    }
    assert!(table.len() > 2);
    for l in &table {
        assert!(shows_line(&app, l), "role table line not shown: {l}");
    }
    assert!(shows_line(&app, refugium_view::create::CARD_CHECK_NOTE));
}

// ---- phase C rows: step 8 Register signers -----------------------------------------------

use mr_codec::api::{GuardRequest, KeyRequest, MemberRequest, SeatCheckRequest, TipRequest};
use refugium_view::create::late;

/// Steps 6 and 7 done on the Minted card and step 8 open, through the model.
fn open_step8(app: &AppWindow, installed: &Installed) {
    installed.create.with_model(app, |m| {
        m.set_card_checked(true);
        for r in m.engrave_rows() {
            m.set_engraved(r.kit, &r.string, true);
        }
        for r in m.seed_rows() {
            m.set_seed_ticked(r.kit, &r.name, true);
        }
        m.set_end_choice(late::EndChoice::Wiped);
        assert!(m.open_step(8));
        for row in m.spot_rows() {
            for (i, rg) in row.ranges.iter().enumerate() {
                let want = late::range_chars(&row.string, rg.first);
                m.set_spot_range_text(row.kit, &row.string, i, &want);
            }
        }
        for r in m.closing_checklist().0 {
            m.set_closing_tick(&r.line, true);
        }
        assert!(m.open_step(9), "Register signers opens");
    });
}

/// `api::member_policy` on the card's held inputs, as the spec's row computes its expected value.
fn expected_policy(app: &AppWindow, installed: &Installed) -> (String, Vec<String>, String) {
    let (src, e, tip) = installed.create.with_model(app, |m| {
        let r = m.step_record().unwrap();
        (m.finish_source().unwrap(), r.e.unwrap(), r.tip.unwrap())
    });
    let held = refugium_view::create::finish::held_inputs(&src).unwrap();
    let out = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let req = MemberRequest {
                card: held.card.clone(),
                epoch: e,
                slot: 0,
                keys: KeyRequest {
                    keys: held.plates.clone(),
                    ..KeyRequest::default()
                },
                tip: TipRequest {
                    height: tip.0 as u32,
                    time: tip.1 as u32,
                    accept_tip: false,
                },
                guards: GuardRequest {
                    min_lead: 180,
                    ..GuardRequest::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: held
                        .seat_checks
                        .iter()
                        .map(|s| mr_codec::seatcheck::parse(s).unwrap())
                        .collect(),
                },
                ..MemberRequest::default()
            };
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::member_policy(req, mr_codec::api::Network::Signet, &mut io);
            let p = o.result.unwrap().1.unwrap();
            (p.desc_template, p.keys_info)
        })
        .unwrap()
        .join()
        .unwrap();
    (out.0, out.1, format!("{}-r0e{e}s0", &src.set_id[..8]))
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("c69-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn c69_register_file() {
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    open_step8(&app, &installed);
    let b = app.global::<CreateBridge>();
    assert_eq!(b.get_page_title(), "Register signers");
    assert!(
        b.get_register_file_enabled(),
        "{}",
        b.get_register_file_reason()
    );
    let (template, keys_info, name) = expected_policy(&app, &installed);
    let dir = temp_dir("file");
    let path = dir.join(format!("{name}.json"));
    let calls = sc.calls().len();
    b.invoke_open_registration_save();
    assert!(b.get_save_open(), "the save dialog opens");
    assert!(
        b.get_save_path()
            .as_str()
            .ends_with(&format!("{name}.json")),
        "{}",
        b.get_save_path()
    );
    b.set_save_path(path.display().to_string().into());
    b.invoke_save();
    assert!(!b.get_save_open(), "{}", b.get_save_message());
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(file["name"], name);
    assert_eq!(file["desc_template"], template);
    assert_eq!(file["keys_info"], serde_json::json!(keys_info));
    assert_eq!(
        b.get_register_saved_line(),
        format!(
            "Saved to {}. From this computer, copy it to each signer's microSD card and import it on the signer.",
            path.display()
        )
    );
    assert_eq!(sc.calls().len(), calls, "no node call is made");
    // A second save asks to replace.
    b.invoke_open_registration_save();
    b.set_save_path(path.display().to_string().into());
    b.invoke_save();
    assert!(b.get_save_ask_replace());
    let _ = std::fs::remove_dir_all(&dir);
    register_file_refused_by_mr();
}

#[test]
fn c69_register_file_no_node() {
    // The records Create's plates are made from the card and its records with no node: the
    // file is written while the node is not asked (no Core call) and its keys are the Minted
    // card's.
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    open_step8(&app, &installed);
    let (_, keys_info, name) = expected_policy(&app, &installed);
    let dir = temp_dir("no-node");
    let path = dir.join(format!("{name}.json"));
    let before = sc.calls();
    let b = app.global::<CreateBridge>();
    b.invoke_open_registration_save();
    b.set_save_path(path.display().to_string().into());
    b.invoke_save();
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(file["keys_info"], serde_json::json!(keys_info));
    assert!(file["keys_info"].as_array().is_some_and(|k| k.len() == 2));
    assert_eq!(sc.calls(), before, "the node is not asked");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An epoch seam that answers epoch 0 whatever the tip.
struct EpochZero;

impl refugium_view::balance::AddressApi for EpochZero {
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
        _req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> refugium_view::balance::FirstEpoch {
        refugium_view::balance::FirstEpoch::Epoch(0)
    }
}

/// The plan leg of c69_register_file: mr refuses the policy.
fn register_file_refused_by_mr() {
    // The epoch seam keeps answering e = 0 while the kept tip moves on: at some tip the first
    // deadline of epoch 0 is under 180 days away, mr refuses the policy, no file is written and
    // mr's lines show under the button.
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    installed
        .create
        .set_epoch_api(std::sync::Arc::new(EpochZero));
    open_step8(&app, &installed);
    let b = app.global::<CreateBridge>();
    let mut refused = None;
    for step in 1..=120u64 {
        let (h, t) = (324_700 + step * 10_000, 1_790_985_704 + step * 10_000 * 600);
        installed.create.with_model(&app, |m| {
            m.set_tip_text(&h.to_string(), &t.to_string());
            m.use_typed_tip();
        });
        let r = installed.create.with_model(&app, |m| m.registration_file());
        if let Err(text) = r {
            refused = Some(text);
            break;
        }
    }
    let text = refused.expect("mr refuses at some later tip");
    assert!(!text.is_empty());
    let dir = temp_dir("refused");
    let path = dir.join("x.json");
    b.invoke_open_registration_save();
    b.set_save_path(path.display().to_string().into());
    b.invoke_save();
    assert!(!path.exists(), "no file is written");
    assert_eq!(b.get_save_message().to_string(), text);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn c69_ticks_saved_reopen() {
    // One of the example's two seats Registered and one Refused at step 8 (step 8 is not done); the item's step record as a save keeps
    // it; the card shown again with that record applied (what Continue does after its replay)
    // is on the same step, with the same radios, e kept, and steps 1 to 5 read-only. That
    // the autosave writes the record on each tick is `sl5_step_record_saved_on_tick`.
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    open_step8(&app, &installed);
    let b = app.global::<CreateBridge>();
    b.invoke_seat_registration(0, 1);
    b.invoke_seat_registration(1, 2);
    let (bytes, e) = installed.create.with_model(&app, |m| {
        let r = m.step_record().unwrap();
        (r.to_bytes(), r.e)
    });
    assert_eq!(e, Some(0));
    let name = b.get_register_wallet_line().to_string();
    assert!(name.starts_with("Wallet: "), "{name}");
    // The reopened card: nothing ticked, then the record applied and its step opened.
    installed.create.with_model(&app, |m| {
        m.apply_step_record(None);
        assert!(!m.is_live());
    });
    installed.create.with_model(&app, |m| {
        m.apply_step_record(Some(&bytes));
        assert!(m.open_step(m.continue_step(Some(&bytes))));
    });
    assert_eq!(b.get_step(), 9);
    assert_eq!(b.get_kicker(), "CREATE A REFUGIUM · STEP 9 OF 10");
    let seats: Vec<(bool, bool)> = b
        .get_register_seats()
        .iter()
        .map(|s| (s.registered, s.refused))
        .collect();
    assert_eq!(seats, [(true, false), (false, true)]);
    assert_eq!(b.get_register_wallet_line().to_string(), name, "e is kept");
    // Part 1's ticks and the Part 4 choice are as saved.
    assert!(b.invoke_open_step(7));
    assert!(b.get_engrave_seed_rows().iter().all(|r| r.ticked));
    assert_eq!(b.get_engrave_end(), 1);
    // Steps 1 to 5 are read-only and show T-CE-25 at their top.
    assert!(b.invoke_open_step(6));
    assert!(!b.get_inputs_enabled());
    assert_eq!(
        b.get_live_note(),
        "This setup is live: a signer has registered it, so it can no longer change. To change it, make a new setup and move to it."
    );
}

// ---- phase D rows: step 9 First address ------------------------------------------------

use std::cell::RefCell;

/// A clipboard that records what is put on it.
#[derive(Clone, Default)]
struct Recording(Rc<RefCell<Vec<String>>>);

impl mr_gui::clipboard::Clipboard for Recording {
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

/// mr's address 0 of wallet (0, e) at the kept tip, from the same inputs the job uses.
fn mr_address(app: &AppWindow, installed: &Installed, change: bool) -> String {
    let (src, e, tip) = installed.create.with_model(app, |m| {
        let r = m.step_record().unwrap();
        (m.finish_source().unwrap(), r.e.unwrap(), r.tip.unwrap())
    });
    let held = refugium_view::create::finish::held_inputs(&src).unwrap();
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let req = mr_codec::api::AddressRequest {
                card: held.card.clone(),
                epoch: e,
                slot: 0,
                index: 0,
                change,
                keys: KeyRequest {
                    keys: held.plates.clone(),
                    ..KeyRequest::default()
                },
                tip: TipRequest {
                    height: tip.0 as u32,
                    time: tip.1 as u32,
                    accept_tip: false,
                },
                guards: GuardRequest {
                    min_lead: 180,
                    ..GuardRequest::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: held
                        .seat_checks
                        .iter()
                        .map(|s| mr_codec::seatcheck::parse(s).unwrap())
                        .collect(),
                },
                ..mr_codec::api::AddressRequest::default()
            };
            let mut io = mr_codec::api::ScriptedIo::new("");
            mr_codec::api::address(req, mr_codec::api::Network::Signet, &mut io)
                .result
                .unwrap()
                .1
                .unwrap()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Steps 6 to 8 done (every seat Registered) and step 9 open; a second tip read is scripted.
fn open_step9(sc: &ScriptedCore) -> (AppWindow, Installed, Recording) {
    let (app, installed) = minted_preset(sc);
    let clip = Recording::default();
    mr_gui::round_fields::install(&app, Rc::new(clip.clone()));
    open_step8(&app, &installed);
    let b = app.global::<CreateBridge>();
    for i in 0..b.get_register_seats().row_count() {
        b.invoke_seat_registration(i as i32, 1);
    }
    installed
        .create
        .with_model(&app, |m| assert!(m.open_step(10)));
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
            "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
        }),
    );
    (app, installed, clip)
}

fn press_first(app: &AppWindow) {
    by_role(app, AccessibleRole::Button, "Show the first address")
        .expect("the button is on step 9")
        .invoke_accessible_default_action();
    settle(app);
}

#[test]
fn c69_first_address_handout() {
    let sc = script();
    let (app, installed, _clip) = open_step9(&sc);
    let b = app.global::<CreateBridge>();
    let address = mr_address(&app, &installed, false);
    let change = mr_address(&app, &installed, true);
    sc.reply(Method::DeriveAddresses, json!([address.clone()]));
    sc.reply(Method::DeriveAddresses, json!([change.clone()]));
    let before = sc.calls().len();
    press_first(&app);
    let calls: Vec<Method> = sc.calls()[before..].to_vec();
    assert_eq!(
        calls,
        [
            Method::GetBlockchainInfo,
            Method::DeriveAddresses,
            Method::DeriveAddresses
        ],
        "the job's Core calls, none naming a node wallet"
    );
    assert_eq!(b.get_first_address(), address);
    let id = installed
        .create
        .with_model(&app, |m| m.finish_source().unwrap().set_id);
    assert_eq!(
        b.get_first_under(),
        format!(
            "On your signer: Address Explorer, then {}-r0e0s0. Its first address (index 0) must be this one.",
            &id[..8]
        )
    );
    assert!(!b.get_first_copy_enabled());
    assert_eq!(
        b.get_first_copy_reason(),
        "Copy waits until your signer shows this same address."
    );
    // A Core that derives another address: T-RH-05, no address, no tick.
    let sc2 = script();
    let (app2, installed2, _) = open_step9(&sc2);
    sc2.reply(Method::DeriveAddresses, json!(["tb1qnotthesameaddress"]));
    press_first(&app2);
    let b2 = app2.global::<CreateBridge>();
    assert_eq!(b2.get_first_address(), "");
    assert!(!b2.get_first_tick_shown());
    assert!(
        b2.get_first_lines()
            .iter()
            .any(|l| l.contains("derived different addresses"))
    );
    // The line is on the screen, not only in the bridge (a restyle must not hide it).
    let shown_line = b2
        .get_first_lines()
        .iter()
        .find(|l| l.contains("derived different addresses"))
        .unwrap()
        .to_string();
    assert!(
        crate::common::shows_line(&app2, &shown_line),
        "{shown_line}"
    );
    let _ = installed2;
}

#[test]
fn c69_first_address_tick_unlocks_copy() {
    let sc = script();
    let (app, installed, clip) = open_step9(&sc);
    let b = app.global::<CreateBridge>();
    let address = mr_address(&app, &installed, false);
    let change = mr_address(&app, &installed, true);
    sc.reply(Method::DeriveAddresses, json!([address.clone()]));
    sc.reply(Method::DeriveAddresses, json!([change.clone()]));
    press_first(&app);
    assert!(b.get_first_tick_shown());
    b.invoke_copy_first_address();
    assert!(clip.0.borrow().is_empty(), "Copy waits for the tick");
    b.invoke_first_address_tick(true);
    assert!(b.get_first_copy_enabled());
    assert_eq!(b.get_first_copy_reason(), "");
    b.invoke_copy_first_address();
    assert_eq!(clip.0.borrow().as_slice(), [address]);
}

#[test]
fn c69_first_address_epoch_refused() {
    // The epoch seam answers e + 1 at the scripted tip: T-CE-44 with that tip's digits, no
    // address, no api::address call, step 9 not done, the step record unchanged.
    let sc = script();
    let (app, installed, _clip) = open_step9(&sc);
    let b = app.global::<CreateBridge>();
    let record = installed
        .create
        .with_model(&app, |m| m.step_record().unwrap().to_bytes());
    installed
        .create
        .set_epoch_api(std::sync::Arc::new(EpochOne));
    sc.reply(Method::DeriveAddresses, json!(["unused"]));
    let before = sc.calls().len();
    press_first(&app);
    assert_eq!(
        sc.calls()[before..],
        [Method::GetBlockchainInfo],
        "the job stops after the tip read"
    );
    assert_eq!(
        b.get_first_too_close(),
        format!(
            "This wallet's first deadline is now too close to hand out an address: the chain is at height 324700, median time {TIP_TIME}. On the offline computer, open the copy you kept there, type this height and time at Register signers, and register the new wallet on every signer."
        )
    );
    assert_eq!(b.get_first_address(), "");
    installed.create.with_model(&app, |m| {
        assert!(!m.first_address_ticked());
        assert_eq!(m.step_record().unwrap().to_bytes(), record);
    });
}

/// An epoch seam that answers epoch 1 whatever the tip.
struct EpochOne;

impl refugium_view::balance::AddressApi for EpochOne {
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
        _req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> refugium_view::balance::FirstEpoch {
        refugium_view::balance::FirstEpoch::Epoch(1)
    }
}

// ---- phase E: local settings (C9-11) -------------------------------------------------------

/// A fresh settings folder, given to the settings seam (`grid_round::set_settings_dir`).
fn settings_folder(name: &str) -> std::path::PathBuf {
    let d = temp_dir(name);
    mr_gui::grid_round::set_settings_dir(Some(d.clone()));
    d
}

const SET_ID: &str = "2137a84b584e5429a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718";

#[test]
fn c69_app_settings_file() {
    use mr_gui::app_settings as s;
    let dir = settings_folder("c69_app_settings_file");
    assert!(s::definitions(), "the default is On");
    assert!(!s::is_explained(SET_ID));
    s::set_definitions(false);
    s::mark_explained(SET_ID);
    assert!(s::is_explained(SET_ID));
    let text = std::fs::read_to_string(dir.join("app-settings")).expect("the file is written");
    let v: serde_json::Value = serde_json::from_str(&text).expect("UTF-8 JSON");
    let key = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(b"refugium-explained\n");
        h.update(SET_ID.as_bytes());
        h.finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    assert_eq!(
        v,
        json!({"v": 1, "definitions": false, "explained": [key]}),
        "the file's content"
    );
    assert_eq!(key.len(), 64);
    assert!(
        !text.contains(SET_ID),
        "the set id does not occur in the file"
    );
    assert!(!text.contains(&SET_ID[..8]), "nor a part of it");
    // An unparsable file reads as the defaults.
    std::fs::write(dir.join("app-settings"), "{ not json").unwrap();
    mr_gui::grid_round::set_settings_dir(Some(dir));
    assert!(s::definitions(), "defaults: On");
    assert!(!s::is_explained(SET_ID), "defaults: nothing explained");
}

#[test]
fn settings_keep_edits_from_another_open_window() {
    use mr_gui::app_settings as s;

    let dir = settings_folder("two_open_windows");
    assert!(s::definitions()); // This window has read its starting preferences.
    std::thread::spawn(move || {
        mr_gui::grid_round::set_settings_dir(Some(dir));
        s::set_dashboard_view("Register");
        s::mark_explained(SET_ID);
    })
    .join()
    .unwrap();
    s::set_paper(true);
    s::set_definitions(false);
    s::reset();
    assert_eq!(s::appearance(), ("Register".into(), true));
    assert!(s::is_explained(SET_ID));
    assert!(!s::definitions());
}

#[test]
fn simultaneous_windows_keep_each_explained_set() {
    use mr_gui::app_settings as s;
    let dir = settings_folder("simultaneous_windows");
    let start = std::sync::Barrier::new(4);
    std::thread::scope(|threads| {
        for i in 0..4 {
            let (dir, start) = (dir.clone(), &start);
            threads.spawn(move || {
                mr_gui::grid_round::set_settings_dir(Some(dir));
                let id = format!("set-{i}");
                assert!(!s::is_explained(&id));
                start.wait();
                s::mark_explained(&id);
            });
        }
    });
    s::reset();
    for i in 0..4 {
        assert!(s::is_explained(&format!("set-{i}")));
    }
}

#[test]
fn c69p_e_settings_file_io() {
    use mr_gui::app_settings as s;
    // Written .tmp, flush, rename: the file is whole and no .tmp is left.
    let dir = settings_folder("c69p_e_settings_file_io");
    s::set_definitions(false);
    assert!(dir.join("app-settings").is_file());
    assert!(
        !dir.join("app-settings.tmp").exists(),
        "the .tmp was renamed"
    );
    // The file is read at start: Off survives a restart.
    mr_gui::grid_round::set_settings_dir(Some(dir.clone()));
    assert!(!s::definitions(), "Off survives a restart");
    // A file that does not parse reads as the defaults and is replaced at the next write.
    std::fs::write(dir.join("app-settings"), [0xff, 0xfe, 0x00]).unwrap();
    mr_gui::grid_round::set_settings_dir(Some(dir.clone()));
    assert!(s::definitions(), "defaults");
    s::set_definitions(false);
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("app-settings")).unwrap()).unwrap();
    assert_eq!(v["v"], 1, "replaced at the next write");
    assert_eq!(v["definitions"], false);
    // With no folder nothing is written and the state lives in memory.
    mr_gui::grid_round::set_settings_dir(None);
    s::set_definitions(false);
    s::mark_explained(SET_ID);
    assert!(!s::definitions());
    assert!(s::is_explained(SET_ID));
    assert!(!dir.join("app-settings.none").exists());
    // An unwritable folder shows no error (a file stands where the folder should be).
    let blocker = temp_dir("c69p_e_settings_file_io_blocker").join("a-file");
    std::fs::write(&blocker, "x").unwrap();
    mr_gui::grid_round::set_settings_dir(Some(blocker.join("inside")));
    s::set_definitions(false);
    assert!(!s::definitions(), "the choice applies for the session");
    assert!(!blocker.join("inside").exists());
}

/// A keyboard scanner must work without selecting a second field between records.
#[test]
fn u10_physical_scanner_keeps_focus_and_counts_only_readback() {
    use mr_gui::ui::KitReadbackBridge;
    use slint::platform::{Key, WindowEvent};

    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let read = app.global::<KitReadbackBridge>();
    let reference = read.get_kit_records();
    let row = reference
        .iter()
        .find(|r| r.value.starts_with("mk1"))
        .unwrap();
    by_label(&app, "Check physical copies").invoke_accessible_default_action();
    settle(&app);
    assert!(read.get_active());
    assert!(read.get_summary().starts_with("0 of "));
    let send = |text: slint::SharedString| {
        app.window()
            .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        app.window()
            .dispatch_event(WindowEvent::KeyReleased { text });
    };
    let scan = |text: &str| {
        for c in text.chars() {
            send(c.to_string().into());
        }
        send(Key::Return.into());
    };
    scan("different-public-code");
    assert!(!read.get_ok());
    assert!(read.get_notice().contains("No match"));
    scan(&format!("{}é", row.value));
    assert!(!read.get_ok(), "a trailing non-ASCII character was ignored");
    scan(row.value.as_str());
    assert!(
        read.get_notice().contains(row.label.as_str()),
        "{}",
        read.get_notice()
    );
    assert!(read.get_summary().starts_with("1 of "));
    scan(row.value.as_str());
    assert!(read.get_notice().starts_with("Already scanned"));
    send(Key::Return.into());
    assert!(read.get_summary().starts_with("1 of "));
    b.invoke_close_public_kit();
    b.invoke_open_public_kit(0);
    settle(&app);
    assert!(!read.get_active());
    assert!(read.get_summary().starts_with("0 of "));
}

/// While a physical readback runs, no record's QR can be on the screen, so the scanner
/// cannot be pointed at the wallet's own screen to satisfy the readback.
#[test]
fn readback_hides_screen_qr() {
    use mr_gui::ui::KitReadbackBridge;
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let read = app.global::<KitReadbackBridge>();
    let first = read.get_kit_records().iter().next().unwrap().label;
    let qr = format!("Show QR · {first}");
    assert!(has_label(&app, &qr), "QR button present before readback");
    by_label(&app, "Check physical copies").invoke_accessible_default_action();
    settle(&app);
    assert!(read.get_active());
    assert!(
        !has_label(&app, &qr),
        "a screen QR can be scanned into the physical readback"
    );
}

/// The readback screen tells the holder what to point the scanner at (Brian 2026-12-05).
#[test]
fn readback_shows_hint_line() {
    use mr_gui::ui::KitReadbackBridge;
    let hint = "Scan the paper or steel copy, not this screen.";
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let read = app.global::<KitReadbackBridge>();
    assert!(!has_label(&app, hint), "hint shown before the readback");
    by_label(&app, "Check physical copies").invoke_accessible_default_action();
    settle(&app);
    assert!(read.get_active());
    assert!(has_label(&app, hint), "hint missing during the readback");
}

/// A QR opened before the readback starts is taken off the screen when it starts.
#[test]
fn readback_hides_an_already_open_screen_qr() {
    use mr_gui::ui::KitReadbackBridge;
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let read = app.global::<KitReadbackBridge>();
    let first = read.get_kit_records().iter().next().unwrap().label;
    by_label(&app, &format!("Show QR · {first}")).invoke_accessible_default_action();
    settle(&app);
    let image = format!("{first} QR code");
    assert!(has_label(&app, &image), "QR image shown before readback");
    by_label(&app, "Check physical copies").invoke_accessible_default_action();
    settle(&app);
    assert!(read.get_active());
    assert!(
        !has_label(&app, &image),
        "an open screen QR stays on screen during the readback"
    );
}

#[test]
fn s2_red_kit_qr_encodes_the_record_text() {
    use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let rows = b.get_public_kit_rows();
    assert!(rows.row_count() > 0);
    for r in rows.iter() {
        let v = r.value.as_str();
        let img = b.invoke_kit_qr(r.value.clone());
        let mut scratch = vec![0u8; Version::MAX.buffer_len()];
        scratch[..v.len()].copy_from_slice(v.as_bytes());
        let mut out = vec![0u8; scratch.len()];
        let code = QrCode::encode_binary(
            &mut scratch,
            v.len(),
            &mut out,
            QrCodeEcc::Medium,
            Version::MIN,
            Version::MAX,
            None,
            true,
        )
        .unwrap();
        let w = (code.size() + 8) as u32;
        assert_eq!(img.size().width, w, "QR size for {v}");
        let px = img.to_rgb8().unwrap();
        for (i, p) in px.as_slice().iter().enumerate() {
            let x = (i as u32 % w) as i32 - 4;
            let y = (i as u32 / w) as i32 - 4;
            let want = if code.get_module(x, y) { 0 } else { 255 };
            assert_eq!(p.r, want, "QR module ({x},{y}) of {v}");
        }
        assert_eq!(r.value.as_str(), v);
    }
    // the shown text file holds the same records
    let text = b.get_public_kit_text();
    for r in rows.iter() {
        assert!(text.contains(r.value.as_str()), "{}", r.value);
    }
}

#[test]
fn s2_red_leaving_create_closes_the_open_kit_and_its_readback() {
    use mr_gui::ui::KitReadbackBridge;
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let read = app.global::<KitReadbackBridge>();
    assert!(b.get_public_kit_open());
    assert!(read.get_kit_records().row_count() > 0);
    app.global::<ShellBridge>().invoke_navigate(Route::Node);
    settle(&app);
    assert!(
        !b.get_public_kit_open(),
        "kit stayed open after leaving Create"
    );
    assert_eq!(
        read.get_kit_records().row_count(),
        0,
        "readback rows survive"
    );
    assert_eq!(b.get_public_kit_text().as_str(), "");
}

#[test]
fn s2_red_editing_the_wallet_closes_the_open_kit() {
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    assert!(b.get_public_kit_open());
    let a = Model::row_data(&b.get_rows(), 0).unwrap().id;
    b.invoke_set_name(a, "Renamed".into());
    settle(&app);
    assert!(
        !b.get_public_kit_open(),
        "kit of the old mint stayed open after an edit"
    );
    assert_eq!(b.get_public_kit_text().as_str(), "");
}

#[test]
fn walk1205_p2_kit_file_name_drops_the_repeated_token() {
    let sc = script();
    let (app, _installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    assert!(b.invoke_open_step(6));
    b.invoke_open_public_kit(0);
    settle(&app);
    let path = b.get_public_kit_file();
    let name = std::path::Path::new(path.as_str())
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    let rest = name
        .strip_prefix("public-kit-")
        .and_then(|r| r.strip_suffix(".txt"))
        .unwrap_or_else(|| panic!("unexpected file name {name}"));
    let (set, tail) = rest.split_once('-').unwrap();
    assert_eq!(set.len(), 16, "{name}");
    assert_eq!(tail, "creator", "{name}");
}

/// Pw43 (DS-22, 3.3.3): every walk screen carries Skip; each of a seed's screens carries Back
/// and Skip. The buttons are the page's own, pressed through the real `walk-press` callback.
#[test]
fn open_walk_screens_have_skip_and_back() {
    let sc = script();
    let (app, installed) = minted_preset(&sc);
    let b = app.global::<CreateBridge>();
    let (input, record) = common::walk_bytes(&refugium_view::create::walk::Walk::new(
        common::walk_test_input(),
    ));
    installed
        .create
        .with_model(&app, |m| assert!(m.resume_walk(&input, &record)));
    let buttons = |app: &AppWindow| -> Vec<String> {
        let b = app.global::<CreateBridge>();
        Model::iter(&b.get_walk_buttons())
            .map(|s| s.to_string())
            .collect()
    };
    let index = |app: &AppWindow, name: &str| -> i32 {
        i32::try_from(
            buttons(app)
                .iter()
                .position(|l| l == name)
                .unwrap_or_else(|| panic!("no {name} button among {:?}", buttons(app))),
        )
        .unwrap()
    };
    // The scripted node is connected: the walk starts at Signing devices, which carries Skip.
    assert_eq!(b.get_walk_title().as_str(), "Signing devices");
    assert!(
        buttons(&app).contains(&"Skip".to_owned()),
        "Signing devices"
    );
    // Seed A's screens: press the first device row's Load and register, then walk its screens.
    let load = Model::iter(&b.get_walk_rows())
        .next()
        .and_then(|r| Model::iter(&r.buttons).position(|l| l == "Load and register"))
        .expect("seed A's row offers Load and register");
    b.invoke_walk_press(0, i32::try_from(load).unwrap());
    for step in 0..5 {
        let seen = buttons(&app);
        assert!(
            seen.contains(&"Skip".to_owned()),
            "seed screen {step}: {seen:?}"
        );
        assert!(
            seen.contains(&"Back".to_owned()),
            "seed screen {step}: {seen:?}"
        );
        b.invoke_walk_press(-1, index(&app, "Skip"));
    }
    // Back at Signing devices, Skip moves on: Test receive and spend carries Skip too.
    b.invoke_walk_press(-1, index(&app, "Skip"));
    assert_eq!(b.get_walk_title().as_str(), "Test receive and spend");
    assert!(
        buttons(&app).contains(&"Skip".to_owned()),
        "Test receive and spend"
    );
}
