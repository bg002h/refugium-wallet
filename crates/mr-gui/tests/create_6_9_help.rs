//! Create steps 6 to 9, phase E (the Create 6-9 spec C9-9 to C9-11): the explainer, the hover
//! definition of "refuge", Settings and the off modal, on the dashboard of a restore set read to
//! Watching. Each test function carries its TRACE row name. The harness is `grid_behaviour.rs`'s
//! (the mock-time backend, which the 500 ms rest needs; the other rows of phase E that need the
//! system-time backend are in `create_6_9_behaviour.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{has_label, text_items};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, mock_elapsed_time};
use mr_gui::app_settings;
use mr_gui::clock::InstantClock;
use mr_gui::shell::{self, Installed};
use mr_gui::ui::{
    AppWindow, HelpBridge, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge,
    ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalPosition};

const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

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
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
}

fn app_with(sc: &ScriptedCore) -> (AppWindow, Installed) {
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
    app.show().unwrap();
    (app, installed)
}

fn route(app: &AppWindow) -> Route {
    app.global::<ShellBridge>().get_route()
}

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

fn pump(app: &AppWindow) {
    // Two turns: a `changed` handler runs after the turn that set the property.
    pump_until(app, "a turn", |_| true);
    pump_until(app, "a turn", |_| true);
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
    pump(app);
}

fn key(app: &AppWindow, k: slint::platform::Key) {
    common::press(app.window(), k);
    pump(app);
}

const RCARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const RPLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const RPLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const RSC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const RSC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const RN: &str = "watch-52f7710e";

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

fn set_descs() -> Vec<String> {
    r_descriptors()
        .into_iter()
        .map(|d| d["desc"].as_str().unwrap().to_owned())
        .collect()
}

fn tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

fn restore_step5(sc: &ScriptedCore) -> (AppWindow, Installed) {
    let (app, installed) = app_with(sc);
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
    assert!(rb.invoke_open_step(5));
    (app, installed)
}

fn script_run(sc: &ScriptedCore) {
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": r_descriptors() }),
    );
}

fn script_read(sc: &ScriptedCore) {
    let d = set_descs();
    let utxo = |n: u64, amount: &str, parent: &str| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
             \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{}, {}]",
            utxo(1, "0.00150000", &d[0]),
            utxo(2, "0.00050000", &d[1])
        ),
    );
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00200000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
}

fn watching(sc: &ScriptedCore) -> (AppWindow, Installed) {
    script_run(sc);
    let (app, installed) = restore_step5(sc);
    press(&app, "Check");
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    (app, installed)
}

/// The set id of the Refugium the fixture restores, as mr printed it.
fn set_id(installed: &Installed) -> String {
    installed
        .restore
        .with_model(|m| installed.node.with_ref(|n| m.step5(n).set_id))
        .expect("Check printed a set id")
}

/// A fresh settings folder (or none).
fn fresh_settings(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("c69-help-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    mr_gui::grid_round::set_settings_dir(Some(d.clone()));
    d
}

/// The dashboard after Restore step 6's "Open your Refugium", its read done. With `explained` the
/// set id is recorded as explained first, so no modal shows.
fn dashboard(name: &str, explained: bool) -> (AppWindow, Installed, String, ScriptedCore) {
    fresh_settings(name);
    let sc = script();
    let (app, installed) = watching(&sc);
    let id = set_id(&installed);
    if explained {
        app_settings::mark_explained(&id);
    }
    script_read(&sc);
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    (app, installed, id, sc)
}

fn texts(app: &AppWindow) -> Vec<String> {
    text_items(app.window())
        .into_iter()
        .map(|t| t.text)
        .collect()
}

fn modal_open(app: &AppWindow) -> bool {
    app.global::<HelpBridge>().get_explainer_open()
}

fn focused(app: &AppWindow) -> Option<String> {
    let nodes = common::dump(app);
    let rings = common::focus_rings(app);
    let &(x, y, w, h) = rings.first()?;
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

fn tab_to(app: &AppWindow, label: &str) {
    for _ in 0..160 {
        if focused(app).as_deref() == Some(label) {
            return;
        }
        common::tab(app.window());
        pump(app);
    }
    panic!("the focus never reached {label:?}");
}

/// The defined word's element on the dashboard.
fn word(app: &AppWindow) -> ElementHandle {
    by_role(app, AccessibleRole::Button, "refuges").expect("the defined word")
}

fn centre(e: &ElementHandle) -> LogicalPosition {
    let p = e.absolute_position();
    let s = e.size();
    LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0)
}

fn pointer_to(app: &AppWindow, at: LogicalPosition) {
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
    pump(app);
}

fn card_shown(app: &AppWindow) -> bool {
    app.global::<HelpBridge>().get_card_open()
}

const T_GR_60: &str = "A refuge is a main wallet and its time-shifted copies, all derived from the same seed phrases, so one backup covers them all.";
const T_GR_61: &str = "Each copy has its own keys and time locks: later dates each epoch, shorter or split waits for variants. The backup is your seed phrases plus your Refugium plate.";
const T_GR_64: &str = "From the Refugium glossary, refuge.";
const T_GR_65: &str = "Turn definitions off in Settings";
const T_NV_01: &str = "Not in this version yet.";
const B_14: &str = "Turned off the definitions of Refugium words? Turn them back on in Settings, under Help while you learn.";

// ---- C9-9: the explainer ---------------------------------------------------------------------

#[test]
fn c69_explainer_first_open() {
    // Walk intro: the dashboard no longer shows the explainer by itself (it shows once, on Start).
    let (app, installed, id, _sc) = dashboard("first_open", false);
    assert!(!modal_open(&app), "no modal by itself on the dashboard");
    assert!(!app_settings::is_explained(&id), "nothing recorded");
    assert!(has_label(&app, "Confirmed"), "the Recheck balance read ran");
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "ExplainerModal").count(),
        0
    );
    drop(installed);
}

#[test]
fn c69_explainer_header() {
    let (app, _i, _id, _sc) = dashboard("header", true);
    assert!(!modal_open(&app));
    press(&app, "How Refugium works");
    assert!(modal_open(&app));
    assert_eq!(
        route(&app),
        Route::Dashboard,
        "no page: the route is the dashboard"
    );
    key(&app, slint::platform::Key::Escape);
    assert!(!modal_open(&app));
    assert_eq!(
        focused(&app).as_deref(),
        Some("How Refugium works"),
        "focus on the header button"
    );
}

#[test]
fn c69_explainer_line_always() {
    let (app, _i, _id, _sc) = dashboard("line_always", true);
    press(&app, "How Refugium works");
    assert!(texts(&app).contains(&B_14.to_owned()), "definitions On");
    key(&app, slint::platform::Key::Escape);
    app_settings::set_definitions(false);
    app.global::<HelpBridge>().set_definitions(false);
    press(&app, "How Refugium works");
    assert!(texts(&app).contains(&B_14.to_owned()), "definitions Off");
}

#[test]
fn c69_explainer_finding_your_way() {
    let (app, _i, _id, _sc) = dashboard("fyw", true);
    for (entry, page) in [
        ("Finding your way", Route::FindingYourWay),
        ("Recovery manual", Route::ManualPage),
        ("Glossary", Route::GlossaryPage),
    ] {
        press(&app, "How Refugium works");
        press(&app, entry);
        assert_eq!(route(&app), page, "{entry} opens its page");
        assert!(!modal_open(&app));
        if page == Route::FindingYourWay {
            assert!(has_label(&app, "Finding your way in Refugium Wallet"));
        }
        press(&app, "Close");
        assert_eq!(
            route(&app),
            Route::Dashboard,
            "Close returns to the dashboard"
        );
        assert!(modal_open(&app), "with the modal open again ({entry})");
        key(&app, slint::platform::Key::Escape);
    }
    // Esc on the page does the same.
    press(&app, "How Refugium works");
    press(&app, "Finding your way");
    key(&app, slint::platform::Key::Escape);
    assert_eq!(route(&app), Route::Dashboard);
    assert!(modal_open(&app), "Esc returns the same way");
}

#[test]
fn c69p_e_explainer_form() {
    let (app, _i, _id, _sc) = dashboard("form", true);
    press(&app, "How Refugium works");
    let y = |label: &str, role: AccessibleRole| {
        by_role(&app, role, label)
            .unwrap_or_else(|| panic!("no {label:?}"))
            .absolute_position()
    };
    let modal_texts: Vec<_> = text_items(app.window())
        .into_iter()
        .filter(|t| t.within("ExplainerModal"))
        .collect();
    let find = |s: &str| {
        modal_texts
            .iter()
            .find(|t| t.text == s)
            .unwrap_or_else(|| panic!("no text {s:?}"))
            .rect
    };
    let title = find("How Refugium works");
    let panel = find("One backup, many wallets");
    let line = find(B_14);
    assert!(
        modal_texts.iter().all(|t| t.text != T_NV_01),
        "no T-NV-01 in the modal"
    );
    assert!(
        modal_texts.iter().all(|t| !t.text.ends_with(" of 3")),
        "no 1-of-3 mark (canvas C3d ruling 1)"
    );
    for t in ["Each row is a refuge", "Each column is an epoch"] {
        let r = find(t);
        assert!(
            r.1 > panel.1 - 1.0 && r.1 < panel.1 + 1.0,
            "{t:?} level with panel one"
        );
    }
    let close = y("Close", AccessibleRole::Button);
    let fyw = y("Finding your way", AccessibleRole::Button);
    let man = y("Recovery manual", AccessibleRole::Button);
    let glo = y("Glossary", AccessibleRole::Button);
    assert!(
        close.y < panel.1 + 1.0 && title.1 < panel.1,
        "title, close, then the panel"
    );
    assert!(close.x > title.0, "the close button is at the top right");
    assert!(panel.1 < fyw.y, "the panel area is above the buttons");
    assert!(
        fyw.x < man.x && man.x < glo.x,
        "three buttons in a row, in order"
    );
    assert!((fyw.y - man.y).abs() < 1.0 && (man.y - glo.y).abs() < 1.0);
    assert!(fyw.y < line.1, "B-14 comes last, below the buttons");
    // A button, not a text link, and the x icon carries the name "Close" (T-NV-02).
    assert!(by_role(&app, AccessibleRole::Button, "Close").is_some());
}

#[test]
fn c69p_e_explainer_focus() {
    let (app, _i, _id, _sc) = dashboard("focus", true);
    press(&app, "How Refugium works");
    assert_eq!(
        focused(&app).as_deref(),
        Some("Close"),
        "X on open (canvas C3d ruling 1)"
    );
    let mut seen = vec![];
    for _ in 0..4 {
        common::tab(app.window());
        pump(&app);
        seen.push(focused(&app).unwrap_or_default());
    }
    assert_eq!(
        seen,
        ["Finding your way", "Recovery manual", "Glossary", "Close"],
        "Tab cycles inside the modal"
    );
    key(&app, slint::platform::Key::Escape);
    assert!(!modal_open(&app));
    assert_eq!(
        focused(&app).as_deref(),
        Some("How Refugium works"),
        "back on the header button"
    );
    // The Close button closes it too.
    press(&app, "How Refugium works");
    press(&app, "Close");
    assert!(!modal_open(&app));
    // The dashboard has no automatic opening any more (walk intro).
    let (app, _i, _id, _sc) = dashboard("focus_auto", false);
    assert!(!modal_open(&app));
}

#[test]
fn c69_fw_settings_item() {
    let (app, _i, _id, _sc) = dashboard("fw_item", true);
    press(&app, "How Refugium works");
    press(&app, "Finding your way");
    let t = texts(&app);
    assert!(
        t.contains(&"Settings.".to_owned())
            && t.contains(
                &"This computer's settings: Help while you learn, and rows for the Recovery manual and the glossary."
                    .to_owned()
            ),
        "T-HD-02: {t:?}"
    );
    assert!(
        !t.contains(
            &"This computer's settings, with rows for the Recovery manual and the glossary."
                .to_owned()
        ),
        "no T-FW-05"
    );
}

// ---- C9-10: the definition, Settings and the off modal ---------------------------------------

#[test]
fn c69_def_first_occurrence() {
    let (app, _i, _id, _sc) = dashboard("def_first", true);
    let w = word(&app);
    assert_eq!(
        w.accessible_label().as_deref(),
        Some("refuges"),
        "the accessible name is the word"
    );
    assert_eq!(w.accessible_description().as_deref(), Some(T_GR_60));
    let described = ElementHandle::find_by_accessible_label(&app, "refuges").count();
    assert_eq!(described, 1, "one underlined word on the dashboard");
    let buttons_with_description = common::dump(&app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Button && n.label == "refuges")
        .count();
    assert_eq!(buttons_with_description, 1);
    // A Tab stop.
    tab_to(&app, "refuges");
}

#[test]
fn c69_def_card_more() {
    let (app, _i, _id, _sc) = dashboard("def_more", true);
    tab_to(&app, "refuges");
    assert!(card_shown(&app), "the card opens at once on focus");
    let t = texts(&app);
    for want in ["DEFINITION", "refuge", T_GR_60, "More", T_GR_64, T_GR_65] {
        assert!(t.contains(&want.to_owned()), "{want:?} in {t:?}");
    }
    assert!(!t.contains(&T_GR_61.to_owned()), "T-GR-61 waits for More");
    press(&app, "More");
    let t = texts(&app);
    assert!(t.contains(&T_GR_61.to_owned()), "More adds T-GR-61");
    assert!(
        by_role(&app, AccessibleRole::Button, "Less").is_some(),
        "and reads Less"
    );
    assert!(card_shown(&app), "still one card");
}

#[test]
fn c69_def_card_closes() {
    let (app, _i, _id, _sc) = dashboard("def_closes", true);
    tab_to(&app, "refuges");
    assert!(card_shown(&app));
    key(&app, slint::platform::Key::Escape);
    assert!(!card_shown(&app), "Esc closes the card");
    assert_eq!(
        focused(&app).as_deref(),
        Some("refuges"),
        "focus stays on the word"
    );
    // Tab away closes it.
    key(&app, slint::platform::Key::Return);
    assert!(card_shown(&app), "Enter on the word opens it again");
    key(&app, slint::platform::Key::Escape);
    common::tab(app.window());
    pump(&app);
    assert!(!card_shown(&app), "Tab away closes it");
    assert_ne!(focused(&app).as_deref(), Some("refuges"));
}

#[test]
fn c69_def_link_focuses_switch() {
    let (app, _i, _id, _sc) = dashboard("def_link", true);
    tab_to(&app, "refuges");
    press(&app, T_GR_65);
    assert_eq!(route(&app), Route::RailSettings);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Show definitions of Refugium words"),
        "keyboard focus on the switch"
    );
}

#[test]
fn c69_settings_page() {
    let (app, _i, _id, _sc) = dashboard("settings", true);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::RailSettings);
    pump(&app);
    let t = texts(&app);
    for want in [
        "SETTINGS",
        "Settings",
        "Help while you learn",
        "Show definitions of Refugium words",
        "Words such as refuge carry a dotted underline. Point at one, or tab to it, to see what it means.",
        "On",
        "Kept on this computer, for every Refugium you open here. Never on a plate or a backup.",
    ] {
        assert!(t.contains(&want.to_owned()), "{want:?} in {t:?}");
    }
    assert!(has_label(&app, "Recovery manual") && has_label(&app, "Glossary"));
    assert!(!t.contains(&T_NV_01.to_owned()), "no T-NV-01 on Settings");
    // The rows open their pages and the page's Close returns to Settings.
    press(&app, "Recovery manual");
    assert_eq!(route(&app), Route::ManualPage);
    assert!(texts(&app).contains(&"Watch wallet".to_owned()));
    press(&app, "Close");
    assert_eq!(route(&app), Route::RailSettings);
    // Esc returns to the dashboard.
    key(&app, slint::platform::Key::Escape);
    assert_eq!(route(&app), Route::Dashboard);
}

fn open_settings(app: &AppWindow) {
    app.global::<ShellBridge>()
        .invoke_navigate(Route::RailSettings);
    pump(app);
}

#[test]
fn settings_from_start_returns_to_start_after_a_reference_page() {
    let (app, _, _, _) = dashboard("appearance_from_start", true);
    app.invoke_switch_profile();
    press(&app, "Settings");
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::RailSettings);
    assert!(!app.global::<ShellBridge>().get_rail_shown());
    press(&app, "Cards");
    press(&app, "Paper");
    press(&app, &app.global::<HelpBridge>().get_row_glossary());
    app.global::<ShellBridge>().invoke_close_page();
    press(&app, "Back to start");
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Start);
    assert_eq!(app_settings::appearance(), ("Cards".to_owned(), true));
    // Later, entering Settings from a wallet's manual uses the wallet rail.
    let shell = app.global::<ShellBridge>();
    shell.invoke_navigate(Route::Dashboard);
    shell.invoke_navigate(Route::ManualPage);
    shell.invoke_navigate(Route::RailSettings);
    assert!(shell.get_rail_shown());
    shell.invoke_close_page();
    assert_eq!(shell.get_route(), Route::Dashboard);
}

#[test]
fn settings_design_and_palette_are_independent_and_persist() {
    let (app, _installed, _id, _core) = dashboard("appearance", true);
    open_settings(&app);
    press(&app, "Register");
    press(&app, "Paper");
    press(&app, "Guided");
    mr_gui::app_settings::reset();
    assert_eq!(
        mr_gui::app_settings::appearance(),
        ("Guided".to_owned(), true)
    );
    press(&app, "Midnight");
    assert_eq!(
        app.global::<mr_gui::ui::Theme>().get_dashboard_view(),
        "Guided"
    );
    assert!(!app.global::<mr_gui::ui::Theme>().get_paper());
}

#[test]
fn settings_style_the_node_screen_after_navigation() {
    let (app, _installed, _id, _core) = dashboard("appearance_node", true);
    for (design, palette, family) in [
        ("Cards", "Paper", "Liberation Serif"),
        ("Register", "Midnight", "Liberation Serif"),
    ] {
        open_settings(&app);
        press(&app, design);
        press(&app, palette);
        app.global::<ShellBridge>().invoke_navigate(Route::Node);
        pump(&app);
        let title = text_items(app.window())
            .into_iter()
            .find(|item| item.text == "Node" && item.within("NodeForm"))
            .expect("visible node page title");
        assert_eq!(title.family.as_deref(), Some(family));
        let text = if palette == "Paper" {
            0x182e32
        } else {
            0xe8f3ff
        };
        assert_eq!(title.color.as_argb_encoded(), 0xff00_0000 | text);
    }
}

#[test]
fn c69_off_modal() {
    let (app, _i, _id, _sc) = dashboard("off_modal", true);
    open_settings(&app);
    let sw = by_role(
        &app,
        AccessibleRole::Switch,
        "Show definitions of Refugium words",
    )
    .expect("the switch");
    sw.invoke_accessible_default_action();
    pump(&app);
    assert!(!app_settings::definitions(), "the setting is Off");
    let t = texts(&app);
    for want in [
        "Definitions are off",
        "Words such as refuge no longer show what they mean when you point at them or tab to them.",
        "To turn them back on",
        "1. Choose Settings in the menu.",
        "2. Under Help while you learn, turn on Show definitions of Refugium words.",
    ] {
        assert!(t.contains(&want.to_owned()), "{want:?} in {t:?}");
    }
    assert_eq!(
        focused(&app).as_deref(),
        Some("Keep them off"),
        "the primary is focused"
    );
    key(&app, slint::platform::Key::Return);
    assert!(
        !app.global::<HelpBridge>().get_off_open(),
        "Enter closes it"
    );
    assert!(!app_settings::definitions(), "Enter means Keep them off");
    assert_eq!(
        focused(&app).as_deref(),
        Some("Show definitions of Refugium words"),
        "focus returns to the switch"
    );
    // Turning it On shows nothing; turning it Off again opens the modal, and Esc means the same
    // as Enter.
    let sw = by_role(
        &app,
        AccessibleRole::Switch,
        "Show definitions of Refugium words",
    )
    .unwrap();
    sw.invoke_accessible_default_action();
    pump(&app);
    assert!(app_settings::definitions(), "turning on shows nothing");
    assert!(!app.global::<HelpBridge>().get_off_open());
    sw.invoke_accessible_default_action();
    pump(&app);
    assert!(app.global::<HelpBridge>().get_off_open());
    key(&app, slint::platform::Key::Escape);
    assert!(
        !app.global::<HelpBridge>().get_off_open(),
        "Esc closes it like Enter"
    );
    assert!(!app_settings::definitions(), "Keep them off");
}

#[test]
fn c69_off_turn_back_on() {
    let (app, _i, _id, _sc) = dashboard("off_back_on", true);
    open_settings(&app);
    let sw = by_role(
        &app,
        AccessibleRole::Switch,
        "Show definitions of Refugium words",
    )
    .unwrap();
    sw.invoke_accessible_default_action();
    pump(&app);
    assert!(app.global::<HelpBridge>().get_off_open());
    press(&app, "Turn them back on");
    assert!(
        !app.global::<HelpBridge>().get_off_open(),
        "the modal closes"
    );
    assert!(app_settings::definitions(), "the switch is On");
    assert!(app.global::<HelpBridge>().get_definitions());
    // Switching On again shows no modal (the modal of the Off before it is closed first).
    sw.invoke_accessible_default_action();
    pump(&app);
    assert!(!app_settings::definitions());
    press(&app, "Keep them off");
    sw.invoke_accessible_default_action();
    pump(&app);
    assert!(app_settings::definitions());
    assert!(
        !app.global::<HelpBridge>().get_off_open(),
        "no modal on turning On"
    );
}

#[test]
fn c69_off_no_underline() {
    let (app, _i, _id, _sc) = dashboard("off_no_underline", true);
    app_settings::set_definitions(false);
    app.global::<HelpBridge>().set_definitions(false);
    pump(&app);
    assert!(
        by_role(&app, AccessibleRole::Button, "refuges").is_none(),
        "no word, so no Tab stop"
    );
    // The heading is still there, plain.
    assert!(texts(&app).contains(&"Your refuges on one time line".to_owned()));
    for _ in 0..40 {
        common::tab(app.window());
        pump(&app);
        assert!(!card_shown(&app), "no card opens");
    }
}

#[test]
fn c69p_e_card_pointer_rest() {
    let (app, _i, _id, _sc) = dashboard("pointer_rest", true);
    let w = word(&app);
    let at = centre(&w);
    pointer_to(&app, at);
    mock_elapsed_time(Duration::from_millis(499));
    pump(&app);
    assert!(!card_shown(&app), "closed at 499 ms");
    mock_elapsed_time(Duration::from_millis(1));
    pump(&app);
    assert!(card_shown(&app), "open at 500 ms");
    // Below the word with its point aimed at it.
    let card = ElementHandle::find_by_element_type_name(&app, "DefCard")
        .next()
        .expect("the card");
    let (cp, cs) = (card.absolute_position(), card.size());
    let wp = w.absolute_position();
    assert!(cp.y > wp.y + w.size().height - 1.0, "below the word");
    // The pointer on the card keeps it open.
    pointer_to(
        &app,
        LogicalPosition::new(cp.x + cs.width / 2.0, cp.y + 4.0),
    );
    mock_elapsed_time(Duration::from_millis(400));
    pump(&app);
    assert!(card_shown(&app), "stays while the pointer is on the card");
    // With More open it is a dialog that stays while focus is inside.
    press(&app, "More");
    assert!(texts(&app).contains(&T_GR_61.to_owned()));
    // The pointer leaves both: the card goes.
    pointer_to(&app, LogicalPosition::new(5.0, 5.0));
    mock_elapsed_time(Duration::from_millis(400));
    pump(&app);
    assert!(!card_shown(&app), "closes when the pointer leaves both");
    // Focus opens it at once; at most one card shows.
    tab_to(&app, "refuges");
    assert!(card_shown(&app), "at once on focus");
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "DefCard").count(),
        1,
        "one card"
    );
    // Above the word when there is no room below.
    key(&app, slint::platform::Key::Escape);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 560.0));
    pump(&app);
    key(&app, slint::platform::Key::Return);
    let card = ElementHandle::find_by_element_type_name(&app, "DefCard")
        .next()
        .expect("the card");
    assert!(
        card.absolute_position().y < word(&app).absolute_position().y,
        "above the word when there is no room below"
    );
}

#[test]
fn c69p_e_def_every_route() {
    // The walk of every route (C9-20 item 5, STOP-10 (a)): on each route, the first
    // occurrence of "refuge" or "refuges" in a text outside buttons, tags and cards. The
    // dashboard's is T-GR-01 and carries the underline; every other route's first occurrence
    // sits inside a running sentence, which Slint cannot underline inline (decision 33), so
    // no other element carries it.
    let (app, _i, _id, _sc) = dashboard("every_route", true);
    let routes = [
        Route::Dashboard,
        Route::RailPlates,
        Route::RailSigners,
        Route::RailSettings,
        Route::RailKits,
        Route::FindingYourWay,
        Route::ManualPage,
        Route::GlossaryPage,
    ];
    let mut report = vec![];
    for r in routes {
        app.global::<ShellBridge>().invoke_navigate(r);
        pump(&app);
        let first = text_items(app.window())
            .into_iter()
            .filter(|t| {
                !t.types
                    .iter()
                    .any(|ty| ty.contains("Button") || ty.contains("DefCard"))
                    && !t
                        .ancestors
                        .iter()
                        .any(|a| a.contains("IceButton") || a.contains("DefCard"))
            })
            .find(|t| refugium_view::texts::first_defined_word(&t.text).is_some());
        let words: Vec<_> = ElementHandle::find_by_element_type_name(&app, "DefWord").collect();
        let line = format!(
            "{r:?}: first occurrence {:?}; underlined words {}",
            first.as_ref().map(|t| t.text.clone()),
            words.len()
        );
        println!("{line}");
        report.push((r, first.map(|t| t.text), words.len()));
    }
    for (r, first, n) in &report {
        if *r == Route::Dashboard {
            assert_eq!(first.as_deref(), Some("refuges"), "T-GR-01's word");
            assert_eq!(
                *n, 1,
                "the dashboard's first occurrence carries the underline"
            );
        } else {
            assert_eq!(*n, 0, "{r:?}: no other occurrence is underlined");
        }
    }
}

#[test]
fn c69p_e_settings_rows_and_keys() {
    let (app, _i, _id, _sc) = dashboard("rows_keys", true);
    assert!(app_settings::definitions(), "the default is On");
    open_settings(&app);
    let sw = by_role(
        &app,
        AccessibleRole::Switch,
        "Show definitions of Refugium words",
    )
    .expect("the switch");
    assert_eq!(
        sw.accessible_value().as_deref(),
        Some("On"),
        "the state reads On"
    );
    press(&app, "Glossary");
    assert_eq!(route(&app), Route::GlossaryPage);
    assert!(
        texts(&app).contains(&"Relative lock".to_owned()),
        "glossary entries"
    );
    press(&app, "Close");
    assert_eq!(route(&app), Route::RailSettings);
    key(&app, slint::platform::Key::Escape);
    assert_eq!(
        route(&app),
        Route::Dashboard,
        "Esc returns to the dashboard"
    );
}

#[test]
fn settings_list_rows_accept_space_and_return() {
    use slint::platform::Key;
    let (app, _i, _id, _sc) = dashboard("rows_keyboard", true);
    open_settings(&app);
    for k in [Key::Space, Key::Return] {
        tab_to(&app, "Glossary");
        key(&app, k);
        assert_eq!(route(&app), Route::GlossaryPage);
        key(&app, Key::Escape);
    }
}
