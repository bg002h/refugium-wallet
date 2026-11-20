//! The grid on screen (design/SPEC_grid.md, plan design/PLAN_grid.md): the `(gui)` rows. Each
//! row's test is named exactly as the row. The scripted core and the helpers are those of
//! `screens_plan_behaviour.rs` (a restore set read to Watching, then a Balance read).
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

mod common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{has_label, text_items};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, GridBridge, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge,
    ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Model};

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

fn app_with(sc: &ScriptedCore) -> AppWindow {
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
    std::mem::forget(installed);
    app.show().unwrap();
    app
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

fn esc(app: &AppWindow) {
    common::press(app.window(), slint::platform::Key::Escape);
    pump_until(app, "Esc", |_| true);
}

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

fn restore_step5(sc: &ScriptedCore) -> AppWindow {
    let app = app_with(sc);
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
    app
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

fn script_read(sc: &ScriptedCore, trusted: &str, untrusted: &str) {
    let d = set_descs();
    let utxo = |n: u64, amount: &str, parent: &str, conf: u64| {
        format!(
            "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
             \"confirmations\": {conf}, \"spendable\": false, \"solvable\": true, \
             \"parent_descs\": [{}], \"safe\": true}}",
            json!(parent)
        )
    };
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply_text(
        Method::ListUnspent,
        &format!(
            "[{}, {}]",
            utxo(1, "0.00150000", &d[0], 2),
            utxo(2, "0.00050000", &d[1], 2)
        ),
    );
    sc.reply_text(
        Method::GetBalances,
        &format!(
            "{{\"mine\": {{\"trusted\": {trusted}, \"untrusted_pending\": {untrusted}, \"immature\": 0.00000000}}}}"
        ),
    );
}

fn watching(sc: &ScriptedCore) -> AppWindow {
    script_run(sc);
    let app = restore_step5(sc);
    press(&app, "Check");
    settle(&app);
    press(&app, "Watch this Refugium");
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    app
}

fn dashboard_at(width: f32) -> AppWindow {
    let sc = script();
    let app = watching(&sc);
    script_read(&sc, "0.00200000", "0.00000000");
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    resize(&app, width);
    app
}

fn resize(app: &AppWindow, width: f32) {
    app.window()
        .set_size(slint::LogicalSize::new(width, 1080.0));
    pump_until(app, "the resize", |_| true);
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
    for _ in 0..120 {
        if focused(app).as_deref() == Some(label) {
            return;
        }
        common::tab(app.window());
    }
    panic!("the focus never reached {label:?}");
}

/// The grid's cells, top to bottom, with their accessible names T-GR-56.
fn cells(app: &AppWindow) -> Vec<(String, ElementHandle)> {
    let mut v: Vec<(String, ElementHandle)> =
        ElementHandle::find_by_element_type_name(app, "GridCell")
            .map(|e| (e.accessible_label().unwrap_or_default().to_string(), e))
            .collect();
    v.sort_by(|a, b| {
        let (p, q) = (a.1.absolute_position(), b.1.absolute_position());
        (p.y, p.x).partial_cmp(&(q.y, q.x)).unwrap()
    });
    v
}

/// `<R>` of a cell name `<R>, <EPOCH A11Y>: ...`.
fn refuge_of(name: &str) -> String {
    let head = name.split(": ").next().unwrap();
    head[..head.rfind(", ").unwrap()].to_string()
}

fn texts(app: &AppWindow) -> Vec<String> {
    text_items(app.window())
        .into_iter()
        .map(|t| t.text)
        .collect()
}

const GRID_SRC: &str = include_str!("../ui/dashboard/grid.slint");

// ---- step 1.5: the panel on screen ------------------------------------------------------------

/// GR-5.3: click, Enter and Space on an empty cell (k, e) each open wallet (k, e).
#[test]
fn grid_cell_opens_wallet() {
    let app = dashboard_at(1440.0);
    let names: Vec<String> = cells(&app).into_iter().map(|c| c.0).collect();
    let empty = names
        .iter()
        .find(|n| n.ends_with("0.00000000 sBTC"))
        .or(names.first())
        .expect("a cell")
        .clone();
    for how in ["click", "Enter", "Space"] {
        let cell = cells(&app)
            .into_iter()
            .find(|c| c.0 == empty)
            .expect("the cell")
            .1;
        if how == "click" {
            cell.invoke_accessible_default_action();
        } else {
            tab_to(&app, &empty);
            common::press(app.window(), if how == "Enter" { "\n" } else { " " });
        }
        pump_until(&app, how, |_| true);
        assert_eq!(route(&app), Route::Wallet, "{how} on {empty}");
        esc(&app);
        assert_eq!(route(&app), Route::Dashboard, "back after {how}");
    }
}

/// GR-4.2: the rail is the label card's top edge: 2 px `caption`, from the card's left x; the card has no
/// other top border and a square top-right corner.
#[test]
fn grid_rail_is_label_top_edge() {
    let app = dashboard_at(1440.0);
    let mut rails: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(&app, "GridRow::rail").collect();
    let mut cards: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "LabelCard").collect();
    let by_y = |a: &ElementHandle, b: &ElementHandle| {
        a.absolute_position()
            .y
            .partial_cmp(&b.absolute_position().y)
            .unwrap()
    };
    rails.sort_by(by_y);
    cards.sort_by(by_y);
    assert!(
        !rails.is_empty() && rails.len() == cards.len(),
        "a rail and a card per row"
    );
    for (rail, card) in rails.iter().zip(&cards) {
        assert_eq!(rail.size().height, 2.0, "the rail is 2 px");
        assert_eq!(
            rail.absolute_position().x,
            card.absolute_position().x,
            "it starts at the card's left x"
        );
        assert_eq!(
            rail.absolute_position().y,
            card.absolute_position().y,
            "it is the card's top edge"
        );
        assert!(
            rail.size().width > card.size().width,
            "across the whole track"
        );
    }
    let rail_block = GRID_SRC
        .split("rail := Rectangle {")
        .nth(1)
        .and_then(|s| s.split('}').next())
        .expect("the rail's source");
    assert!(
        rail_block.contains("background: Theme.caption;"),
        "#8FA8C8 is the theme's caption"
    );
    assert!(
        GRID_SRC.contains("border-top-right-radius: 0px;"),
        "a square top-right corner"
    );
}

/// GR-3.1, SP-6: with a read with amounts the panel holds the heading, the subtitle, the axis row and one row per
/// refuge; with none, none of it and SP-6's text stands; no stub button remains.
#[test]
fn grp_panel_replaces_stub() {
    use refugium_view::balance::{CHECK_AGAIN_TEXT, TOTAL_NOT_READ_TEXT};
    let app = dashboard_at(1440.0);
    let t = texts(&app);
    assert!(
        t.contains(&"Your refuges on one time line".to_owned()),
        "T-GR-01"
    );
    assert!(
        t.contains(&"Starts at the oldest epoch still holding coins".to_owned())
            || t.contains(&"Starts today: no epoch holds coins yet".to_owned()),
        "T-GR-02 or T-GR-04"
    );
    assert!(t.contains(&"Refuge".to_owned()), "the axis row's corner");
    let k = app.global::<GridBridge>().get_rows().row_count();
    assert!(k >= 1, "a row per refuge");
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "LabelCard").count(),
        k,
        "one label card per row"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "StubCell").count(),
        0,
        "no stub button remains"
    );
    // No read with amounts: none of it, and the SP-6 panel text stands.
    let sc = script();
    let app = watching(&sc);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    assert!(!has_label(&app, "Confirmed"), "no read with amounts");
    assert!(
        !texts(&app).contains(&"Your refuges on one time line".to_owned()),
        "no grid without a read"
    );
    assert!(has_label(&app, TOTAL_NOT_READ_TEXT));
    let _ = CHECK_AGAIN_TEXT;
}

/// GR-4.3, GR-4.4: the card 224 x 203 px, name, rule line, row total, accessible name T-GR-14, role groupbox;
/// rows 222 px or the tallest cell plus 32 px.
#[test]
fn grp_label_card() {
    let app = dashboard_at(1440.0);
    let cards: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "LabelCard").collect();
    assert!(!cards.is_empty());
    let k = cards.len();
    for card in &cards {
        let s = card.size();
        assert_eq!(
            (s.width, s.height),
            (224.0, 203.0),
            "the card is 224 x 203 px"
        );
        assert_eq!(card.accessible_role(), Some(AccessibleRole::Groupbox));
        let name = card.accessible_label().unwrap_or_default().to_string();
        assert!(
            name.contains(&format!(" of {k}, ")) && name.contains(", row "),
            "T-GR-14: {name}"
        );
    }
    let rows = app.global::<GridBridge>().get_rows();
    for r in rows.iter() {
        assert!(
            texts(&app).contains(&r.rule.to_string()),
            "the rule line {:?}",
            r.rule
        );
        assert!(texts(&app).contains(&r.total.to_string()), "the row total");
        assert!(
            texts(&app).contains(&r.name.to_string()),
            "the refuge's name"
        );
        let tallest = r.cells.iter().map(|c| c.h).fold(0.0_f32, f32::max);
        assert!(
            (r.h - (222.0_f32).max(tallest + 32.0)).abs() < 0.01,
            "222 px or the tallest cell plus 32 px"
        );
    }
}

/// GR-5.2: a cell 124 px wide and the row's height, its reading line, amount (the built `sbtc` form) and tag word;
/// no move, refresh or bulk button.
#[test]
fn grp_cell_faces() {
    let app = dashboard_at(1440.0);
    let cs = cells(&app);
    assert!(!cs.is_empty());
    for (name, c) in &cs {
        let s = c.size();
        assert_eq!(s.width, 124.0, "{name}");
        assert!(s.height >= 190.0, "{name}: at least 190 px tall");
        assert_eq!(c.accessible_role(), Some(AccessibleRole::Button), "{name}");
    }
    let t = texts(&app);
    let rows = app.global::<GridBridge>().get_rows();
    for r in rows.iter() {
        let hs: Vec<f32> = r.cells.iter().map(|c| c.h).collect();
        assert!(
            hs.windows(2).all(|w| w[0] == w[1]),
            "every cell takes the row's height"
        );
        for c in r.cells.iter() {
            assert!(
                t.contains(&c.reading.to_string()),
                "the reading line {:?}",
                c.reading
            );
            assert!(
                t.contains(&c.amount.to_string()),
                "the amount's value {:?}",
                c.amount
            );
            assert_eq!(c.unit, "sBTC", "the built sbtc unit");
            if !c.tag.is_empty() {
                assert!(
                    t.contains(&c.tag.to_string()),
                    "the tag's word is shown, not colour alone"
                );
            }
            assert!(c.bar >= 3.0, "the bar is at least 3 px");
        }
    }
    for forbidden in ["Move now", "Refresh now", "Move all", "Refresh all"] {
        assert!(!has_label(&app, forbidden), "no {forbidden:?} button");
    }
}

/// GR-5.2, GR-21 item 3: at scale 1, 1.5 and 2 the value "0.15000000" in 14 px Plex Mono fits the 112 px
/// inside a cell and the tag fits the 124 px.
#[test]
fn grp_amount_fit() {
    for scale in [1.0_f32, 1.5, 2.0] {
        let app = dashboard_at(1440.0);
        app.window()
            .dispatch_event(WindowEvent::ScaleFactorChanged {
                scale_factor: scale,
            });
        pump_until(&app, "the scale", |_| true);
        let g = app.global::<GridBridge>();
        let (v, t) = (g.get_value_w(), g.get_tag_w());
        assert!(
            v > 0.0 && v <= 112.0,
            "scale {scale}: the value is {v} px of 112"
        );
        assert!(t <= 124.0 - 12.0, "scale {scale}: the tag is {t} px");
    }
    assert!(
        GRID_SRC.contains("font-family: Theme.mono;") && GRID_SRC.contains("font-size: 14px;"),
        "the value is 14 px Plex Mono"
    );
}

/// GR-3.4: the past zone is a band of `surface-100` from the left edge to the today line, the today line 2 px, ticks a
/// fixed spacing apart; the track is the panel's width less the label column and its gap.
#[test]
fn grp_time_line_on_screen() {
    let app = dashboard_at(1440.0);
    let g = app.global::<GridBridge>();
    let tip_x = g.get_tip_x();
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .expect("the panel");
    let track_left = panel.absolute_position().x + 22.0 + 240.0;
    let track_w = panel.size().width - 44.0 - 240.0;
    assert!(track_w > 0.0);
    if tip_x >= 0.0 && tip_x < track_w {
        let today = ElementHandle::find_by_element_id(&app, "GridPanel::today-line")
            .next()
            .expect("the today line");
        assert_eq!(today.size().width, 2.0, "2 px");
        assert!(
            (today.absolute_position().x - (track_left + tip_x)).abs() < 0.01,
            "at the tip's x"
        );
        if tip_x > 0.0 {
            let past = ElementHandle::find_by_element_id(&app, "GridPanel::past-zone")
                .next()
                .expect("the past zone");
            assert!(
                (past.absolute_position().x - track_left).abs() < 0.01,
                "from the left edge"
            );
            assert!(
                (past.size().width - tip_x).abs() < 0.01,
                "to the today line"
            );
        }
    }
    let past_block = GRID_SRC
        .split("past-zone := Rectangle {")
        .nth(1)
        .and_then(|s| s.split("accessible-role").next())
        .expect("the past zone's source");
    assert!(
        past_block.contains("background: Theme.panel-deep;"),
        "surface-100"
    );
    assert!(!past_block.contains("opacity:"), "never reduced opacity");
    let ticks = g.get_ticks();
    let xs: Vec<f32> = ticks.iter().map(|t| t.x).collect();
    assert!(xs.len() >= 2, "ticks are drawn");
    for w in xs.windows(2) {
        assert!(
            (w[1] - w[0] - g.get_tau()).abs() < 0.01,
            "a tick every 52,560 blocks"
        );
    }
    resize(&app, 960.0);
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .expect("the panel");
    assert!(
        (panel.size().width - 44.0 - 240.0) > 0.0,
        "a track at 960 px: {} px of panel",
        panel.size().width
    );
}

/// GR-10.3: the crumb "<R>" focuses refuge k's first drawn cell.
#[test]
fn grid_crumb_row_focus() {
    let app = dashboard_at(1440.0);
    let cs = cells(&app);
    let (name, cell) = cs.last().cloned().expect("a cell");
    let r = refuge_of(&name);
    let first_of_r = cs
        .iter()
        .find(|c| refuge_of(&c.0) == r)
        .expect("first cell")
        .0
        .clone();
    cell.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    ElementHandle::find_by_accessible_label(&app, &r)
        .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
        .expect("the <R> crumb")
        .invoke_accessible_default_action();
    pump_until(&app, "the dashboard", |_| true);
    assert_eq!(route(&app), Route::Dashboard, "<R> opens the dashboard");
    assert_eq!(
        focused(&app),
        Some(first_of_r),
        "the first cell of the refuge has the focus (T-GR-56)"
    );
}
