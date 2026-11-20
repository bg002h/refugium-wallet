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

// ---- steps 1.6 and 1.7: the hover card and the variant marks ----------------------------------

type Rgba = [u8; 4];

fn rgba(c: slint::Color) -> Rgba {
    [c.red(), c.green(), c.blue(), c.alpha()]
}

const CARD: Rgba = [0x0D, 0x1A, 0x30, 255];
const PANEL_RAISED: Rgba = [0x12, 0x28, 0x4A, 255];
const ICE: Rgba = [0x7C, 0xC4, 0xFF, 255];
const CONTROL_EDGE: Rgba = [0x5F, 0x80, 0xAE, 255];

fn ms(n: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(n));
}

fn near(a: Rgba, b: Rgba) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1)
}

/// One synthetic cell: its name (also its card's text), x, height and variant count.
struct Syn(&'static str, f32, f32, i32);

/// Replace the grid's rows by synthetic ones made from the read's first cell: one row per slice.
fn synth(app: &AppWindow, rows: &[&[Syn]]) {
    let g = app.global::<GridBridge>();
    let template = g.get_rows().row_data(0).expect("a row");
    let cell0 = template.cells.row_data(0).expect("a cell");
    let mut out = vec![];
    let mut y = 0.0_f32;
    for (i, cells) in rows.iter().enumerate() {
        let mut row = template.clone();
        row.k = i as i32;
        row.y = y;
        row.h = cells.iter().map(|s| s.2 + 32.0).fold(222.0, f32::max);
        y += row.h;
        let items: Vec<mr_gui::ui::GridCellItem> = cells
            .iter()
            .enumerate()
            .map(|(j, s)| {
                let mut c = cell0.clone();
                c.k = i as i32;
                c.e = j as i32;
                c.x = s.1;
                c.h = s.2;
                c.name = s.0.into();
                c.desc = s.0.into();
                c.hover = slint::ModelRc::new(slint::VecModel::from(vec![
                    slint::SharedString::from(s.0),
                    slint::SharedString::from("a second line"),
                ]));
                c.first = j == 0;
                c.last = i + 1 == rows.len();
                c.variants = s.3;
                c.chip = if s.3 > 99 {
                    "99+".into()
                } else {
                    s.3.to_string().into()
                };
                c
            })
            .collect();
        row.cells = slint::ModelRc::new(slint::VecModel::from(items));
        out.push(row);
    }
    g.set_rows_h(y);
    g.set_rows(slint::ModelRc::new(slint::VecModel::from(out)));
    pump_until(app, "the rows", |_| true);
}

/// The shown card (an invisible one is not in the dump).
fn card(app: &AppWindow) -> Option<common::Node> {
    common::dump(app)
        .into_iter()
        .find(|n| n.type_name == "HoverCard")
}

fn card_text(app: &AppWindow) -> Option<String> {
    card(app).map(|c| c.label)
}

fn cell_named(app: &AppWindow, name: &str) -> ElementHandle {
    cells(app)
        .into_iter()
        .find(|c| c.0 == name)
        .unwrap_or_else(|| panic!("no cell {name:?}"))
        .1
}

fn centre(e: &ElementHandle) -> slint::LogicalPosition {
    let p = e.absolute_position();
    let s = e.size();
    slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0)
}

fn point_at(app: &AppWindow, at: slint::LogicalPosition) {
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
    pump_until(app, "the pointer", |_| true);
}

fn away(app: &AppWindow) {
    point_at(app, slint::LogicalPosition::new(5.0, 5.0));
}

/// The fill, border colour and glow colour of the cell drawn at `cell`'s place.
fn look(app: &AppWindow, cell: &ElementHandle) -> (Rgba, Rgba, Rgba) {
    let p = cell.absolute_position();
    let b = common::boxes(app.window())
        .into_iter()
        .find(|b| {
            b.types.iter().any(|t| t == "GridCell")
                && (b.rect.0 - p.x).abs() < 0.6
                && (b.rect.1 - p.y).abs() < 0.6
        })
        .expect("the cell's box");
    let glow = common::shadows(app.window())
        .into_iter()
        .find(|s| (s.rect.0 - p.x).abs() < 0.6 && (s.rect.1 - p.y).abs() < 0.6)
        .map_or([0, 0, 0, 0], |s| rgba(s.color));
    (rgba(b.background), rgba(b.border_color), glow)
}

fn selected(app: &AppWindow, name: &str) -> bool {
    let (fill, border, _) = look(app, &cell_named(app, name));
    near(fill, PANEL_RAISED) && near(border, ICE)
}

const ONE_ROW: &[Syn] = &[Syn("Cell A", 0.0, 190.0, 0), Syn("Cell B", 131.0, 190.0, 0), Syn("Cell C", 262.0, 190.0, 0)];

/// GR-8.1: Tab to a cell opens its card at once; Esc closes it with focus kept on the cell; Tab away closes it.
#[test]
fn grid_hover_card_opens_on_focus_and_esc_closes() {
    let app = dashboard_at(1440.0);
    synth(&app, &[ONE_ROW]);
    assert!(card(&app).is_none(), "no card at rest");
    tab_to(&app, "Cell A");
    assert_eq!(card_text(&app).as_deref(), Some("Cell A"), "the card opens on focus");
    esc(&app);
    assert!(card(&app).is_none(), "Esc closes the card");
    assert_eq!(focused(&app).as_deref(), Some("Cell A"), "focus stays on the cell");
    assert_eq!(route(&app), Route::Dashboard, "Esc on a card is not a screen change");
    tab_to(&app, "Cell B");
    assert_eq!(card_text(&app).as_deref(), Some("Cell B"));
    common::tab(app.window());
    pump_until(&app, "the next focus", |_| true);
    assert_ne!(focused(&app).as_deref(), Some("Cell B"), "focus moved on");
    assert!(card(&app).is_none() || card_text(&app).as_deref() != Some("Cell B"), "Tab away closes the card");
}

/// GR-8.2: the last row's card's bottom edge is above the cell's top; other rows' card top is below the cell.
#[test]
fn grid_hover_card_above_in_last_row() {
    let app = dashboard_at(1440.0);
    synth(
        &app,
        &[&[Syn("Top cell", 0.0, 190.0, 0)], &[Syn("Bottom cell", 0.0, 190.0, 0)]],
    );
    tab_to(&app, "Top cell");
    let c = card(&app).expect("the card");
    let cell = cell_named(&app, "Top cell");
    assert!(
        c.y >= cell.absolute_position().y + cell.size().height,
        "below the cell in the first row"
    );
    tab_to(&app, "Bottom cell");
    let c = card(&app).expect("the card");
    let cell = cell_named(&app, "Bottom cell");
    assert!(
        c.y + c.h <= cell.absolute_position().y,
        "above the cell in the last row"
    );
}

/// GR-15: the pointer on a cell: the card is there at once and the cell's selected look arrives over 180 ms; the same
/// cell reached by Tab shows its selected look at once.
#[test]
fn grid_hover_card_selected_look_eases_on_pointer() {
    let app = dashboard_at(1440.0);
    synth(&app, &[ONE_ROW]);
    ms(500);
    let cell = cell_named(&app, "Cell A");
    let (fill0, border0, _) = look(&app, &cell);
    assert!(near(fill0, CARD) && near(border0, CONTROL_EDGE), "rest {fill0:?} {border0:?}");
    point_at(&app, centre(&cell));
    assert_eq!(card_text(&app).as_deref(), Some("Cell A"), "the card is there at once");
    let _ = look(&app, &cell);
    ms(60);
    let (fill, border, glow) = look(&app, &cell);
    assert!(!near(fill, CARD) && !near(fill, PANEL_RAISED), "fill at 60 ms {fill:?}");
    assert!(!near(border, CONTROL_EDGE) && !near(border, ICE), "border at 60 ms {border:?}");
    assert!(glow[3] > 0 && glow[3] < 0x40, "glow colour at 60 ms {glow:?}");
    ms(130);
    let (fill, border, glow) = look(&app, &cell);
    assert!(near(fill, PANEL_RAISED), "fill at 190 ms {fill:?}");
    assert!(near(border, ICE), "border at 190 ms {border:?}");
    assert_eq!(glow, [0x7C, 0xC4, 0xFF, 0x40], "glow at 190 ms");
    away(&app);
    ms(500);
    assert!(card(&app).is_none());
    tab_to(&app, "Cell B");
    let (fill, border, _) = look(&app, &cell_named(&app, "Cell B"));
    assert!(near(fill, PANEL_RAISED) && near(border, ICE), "by Tab at once: {fill:?} {border:?}");
}

/// GR-8.1 (r1 I-15): focus on cell A and the pointer entering cell B: B's card shows and only B has the selected
/// look; then a focus change to cell C: C's card shows.
#[test]
fn grid_hover_latest_event_wins() {
    let app = dashboard_at(1440.0);
    synth(&app, &[ONE_ROW]);
    tab_to(&app, "Cell A");
    ms(500);
    assert_eq!(card_text(&app).as_deref(), Some("Cell A"));
    point_at(&app, centre(&cell_named(&app, "Cell B")));
    ms(500);
    assert_eq!(card_text(&app).as_deref(), Some("Cell B"), "the pointer's card");
    assert!(selected(&app, "Cell B"), "B is selected");
    assert!(!selected(&app, "Cell A"), "A is not");
    assert!(!selected(&app, "Cell C"), "C is not");
    away(&app);
    tab_to(&app, "Cell C");
    ms(500);
    assert_eq!(card_text(&app).as_deref(), Some("Cell C"), "the focus change's card");
    assert!(selected(&app, "Cell C") && !selected(&app, "Cell B"));
}

/// GR-8.2: a 320 px bubble in `surface-300`, role of a read-only text (Slint 1.18 has no `tooltip` role), not
/// focusable; it stays open while the pointer is on the cell or the card, closes when the pointer leaves both, when
/// focus leaves, and when a read ends; with focus on A, the pointer entering then leaving B shows A's card again, and
/// after Esc on A it does not (Q6); no animation on the card.
#[test]
fn grp_hover_card_look_and_stays() {
    let app = dashboard_at(1440.0);
    synth(&app, &[ONE_ROW]);
    let a = cell_named(&app, "Cell A");
    point_at(&app, centre(&a));
    let c = card(&app).expect("the card");
    assert_eq!(c.w, 320.0, "320 px wide");
    let b = common::boxes(app.window())
        .into_iter()
        .find(|b| b.types.iter().any(|t| t == "HoverCard"))
        .expect("the card's box");
    assert!(near(rgba(b.background), CARD) && near(rgba(b.border_color), CONTROL_EDGE), "surface-300 and its border");
    assert!(
        !common::dump(&app).iter().any(|n| n.type_name == "HoverCard" && common::INTERACTIVE.contains(&n.role)),
        "not focusable"
    );
    // The pointer goes onto the card: it stays.
    point_at(&app, slint::LogicalPosition::new(c.x + c.w / 2.0, c.y + c.h / 2.0));
    assert!(card(&app).is_some(), "stays while the pointer is on the card");
    ms(1000);
    assert!(card(&app).is_some());
    away(&app);
    assert!(card(&app).is_none(), "closes when the pointer leaves both");
    // Focus on A; the pointer enters and leaves B: A's card again.
    tab_to(&app, "Cell A");
    point_at(&app, centre(&cell_named(&app, "Cell B")));
    assert_eq!(card_text(&app).as_deref(), Some("Cell B"));
    away(&app);
    assert_eq!(card_text(&app).as_deref(), Some("Cell A"), "A's card shows again");
    // After Esc on A it does not.
    esc(&app);
    assert!(card(&app).is_none());
    point_at(&app, centre(&cell_named(&app, "Cell B")));
    away(&app);
    assert!(card(&app).is_none(), "not after Esc (Q6)");
    // Focus leaving closes it.
    tab_to(&app, "Cell B");
    assert!(card(&app).is_some());
    common::tab(app.window());
    common::tab(app.window());
    common::tab(app.window());
    pump_until(&app, "focus away", |_| true);
    assert!(card(&app).is_none() || card_text(&app).as_deref() != Some("Cell B"));
    // A read ending closes it.
    tab_to(&app, "Cell A");
    assert!(card(&app).is_some());
    mr_gui::grid_round::show(&app, None);
    pump_until(&app, "the read ends", |_| true);
    assert!(card(&app).is_none(), "a read ending closes the card");
}

/// GR-17.3 (E-G10): n = 0 no chip, no shelf; n = 1, 2, 5 the chip (stack icon and the count) 5 px from the top and
/// right edges and two shelves; n = 100 reads "99+"; a cell taller than 190 px carries its shelves at its own bottom
/// edge; the next cell's x is the same with and without the marks; chip and shelves have no accessible node.
#[test]
fn grid_variant_marks_geometry() {
    let app = dashboard_at(1440.0);
    synth(
        &app,
        &[&[Syn("n0", 0.0, 190.0, 0), Syn("n1", 131.0, 190.0, 1), Syn("n2", 262.0, 190.0, 2), Syn("n5", 393.0, 190.0, 5), Syn("n100", 524.0, 190.0, 100), Syn("tall", 655.0, 230.0, 1)]],
    );
    let chips: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(&app, "VariantChip").collect();
    let shelves: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(&app, "VariantShelf").collect();
    assert_eq!(chips.len(), 5, "no chip on n = 0");
    assert_eq!(shelves.len(), 10, "two shelves on each marked cell");
    let t = texts(&app);
    for want in ["1", "2", "5", "99+"] {
        assert!(t.contains(&want.to_owned()), "the chip {want}");
    }
    for name in ["n1", "n2", "n5", "n100", "tall"] {
        let cell = cell_named(&app, name);
        let (p, s) = (cell.absolute_position(), cell.size());
        let chip = chips
            .iter()
            .find(|c| {
                let q = c.absolute_position();
                q.x > p.x && q.x < p.x + s.width && (q.y - (p.y + 5.0)).abs() < 0.6
            })
            .unwrap_or_else(|| panic!("the chip of {name}"));
        let q = chip.absolute_position();
        assert!(((q.x + chip.size().width) - (p.x + s.width - 5.0)).abs() < 0.6, "{name}: 5 px from the right edge");
        let mut mine: Vec<(f32, f32, f32, f32)> = shelves
            .iter()
            .map(|e| (e.absolute_position().x, e.absolute_position().y, e.size().width, e.size().height))
            .filter(|r| r.0 >= p.x && r.0 < p.x + s.width && r.1 > p.y + s.height - 8.0 && r.1 < p.y + s.height)
            .collect();
        mine.sort_by(|a, b| a.2.total_cmp(&b.2));
        assert_eq!(mine.len(), 2, "{name}: two shelves at its own bottom edge");
        let bottom = p.y + s.height;
        let lower = mine[0];
        let upper = mine[1];
        assert_eq!((lower.0 - p.x, lower.2, lower.3), (14.0, 96.0, 12.0), "{name}: the lower shelf");
        assert_eq!((upper.0 - p.x, upper.2, upper.3), (7.0, 110.0, 12.0), "{name}: the upper shelf");
        assert!((lower.1 - (bottom - 2.0)).abs() < 0.6, "{name}: lower top 2 px above the edge");
        assert!((upper.1 - (bottom - 7.0)).abs() < 0.6, "{name}: upper top 7 px above the edge");
    }
    assert_eq!(cell_named(&app, "tall").size().height, 230.0);
    // The next cell's x is the same with and without the marks.
    let x_with = cell_named(&app, "n2").absolute_position().x;
    synth(
        &app,
        &[&[Syn("n0", 0.0, 190.0, 0), Syn("n1", 131.0, 190.0, 0), Syn("n2", 262.0, 190.0, 0)]],
    );
    assert_eq!(cell_named(&app, "n2").absolute_position().x, x_with, "no placement space");
    assert_eq!(ElementHandle::find_by_element_type_name(&app, "VariantShelf").count(), 0, "n = 0: no shelf");
    assert_eq!(ElementHandle::find_by_element_type_name(&app, "VariantChip").count(), 0, "n = 0: no chip");
    // No accessible node.
    synth(&app, &[&[Syn("n1", 0.0, 190.0, 1)]]);
    assert!(
        !common::dump(&app).iter().any(|n| n.type_name == "VariantChip" || n.type_name == "VariantShelf"),
        "chip and shelves are decorative"
    );
}


/// A one-refuge read: the main wallet (0, 0) holds `main` sats and each of `variants` wallets (0, 0, s) holds `each`.
fn variant_read(main: u64, variants: usize, each: u64) -> refugium_view::dashboard::grid::GridRead {
    use refugium_view::balance::FirstEpoch;
    use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
    use refugium_view::epoch::EpochValues;
    let tip = 1_302_560_u64;
    let wallet = |s: usize, sats: u64| GridWallet {
        k: 0,
        e: 0,
        s,
        label: format!(
            "member (0, {s}) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height 1,322,560 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 01020300)"
        ),
        coins: vec![GridCoin {
            sats,
            confirmations: 10,
            txid: format!("{s:064x}"),
            vout: 0,
        }],
    };
    let mut wallets = vec![wallet(0, main)];
    wallets.extend((1..=variants).map(|s| wallet(s, each)));
    GridRead {
        refuges: vec!["Rainy-day refuge".to_owned()],
        wallets,
        epochs: EpochValues {
            blocks: tip,
            mediantime: 1_893_456_000,
            d: vec![FirstEpoch::Epoch(0)],
            o: vec![FirstEpoch::Epoch(0)],
        },
    }
}

/// GR-2, GR-17: variant coins lead the cell: the amount counts both, the chip and two shelves show, the hover card has
/// T-GR-97, T-GR-43, T-GR-44 and T-GR-98.
#[test]
fn grid_variant_coins_lead_the_cell() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&variant_read(30_000, 1, 10_000)));
    pump_until(&app, "the grid", |_| true);
    let item = app
        .global::<GridBridge>()
        .get_rows()
        .row_data(0)
        .unwrap()
        .cells
        .row_data(0)
        .unwrap();
    assert_eq!(item.amount.as_str(), "0.00040000", "the amount counts both");
    assert_eq!(item.variants, 1, "one variant wallet holds coins");
    assert_eq!(item.chip.as_str(), "1");
    let hover: Vec<String> = item.hover.iter().map(|s| s.to_string()).collect();
    for want in [
        "Variant wallets holding coins in this epoch: 1",
        "A future version of Refugium Wallet will show variants.",
    ] {
        assert!(hover.iter().any(|l| l == want), "{want}: {hover:?}");
    }
    assert!(
        hover.iter().any(|l| l.contains("0.00010000")),
        "T-GR-43 names the variant amount: {hover:?}"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "VariantChip").count(),
        1
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "VariantShelf").count(),
        2
    );
    mr_gui::grid_round::show(&app, Some(&variant_read(30_000, 100, 1_000)));
    pump_until(&app, "the grid", |_| true);
    assert!(texts(&app).contains(&"99+".to_owned()), "n = 100 reads 99+");
}
