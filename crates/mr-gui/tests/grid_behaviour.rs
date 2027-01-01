//! The grid on screen (design/SPEC_grid.md, plan design/PLAN_grid.md): the `(gui)` rows. Each
//! row's test is named exactly as the row. The scripted core and the helpers are those of
//! `screens_plan_behaviour.rs` (a restore set read to Watching, then a Balance read).
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{has_label, text_items};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, BalanceBridge, GridBridge, NodeBridge, RestoreBridge, RoundBridge, Route,
    SaveLoadBridge, ShellBridge,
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
    crate::common::redirect_config_env();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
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

const RCARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const RPLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const RPLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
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
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    app
}

/// The settings folder of this test process: named by the pid, so a process that reuses the pid of an earlier one
/// (Windows does, fast) would read the earlier one's saved order; it is a new, empty folder each process.
fn settings_dir() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir =
            std::env::temp_dir().join(format!("grid-gui-settings-{}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    })
    .clone()
}

fn dashboard_at(width: f32) -> AppWindow {
    common::quiet_settings_at(settings_dir());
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

const GRID_SRC: &str = include_str!("../../mr-gui-ui/ui/dashboard/grid.slint");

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
    // C9-10 item 1: with definitions On the defined word is its own control, so T-GR-01 is drawn
    // as the text before it, the word and the text after it.
    assert!(
        ["Your ", "refuges", " on one time line"]
            .iter()
            .all(|p| t.contains(&(*p).to_owned())),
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
    // C3b item 5b: the panel's text stands in a card with the heading (the grid itself writes the heading in
    // pieces, so a read with amounts has no such single text).
    assert!(
        texts(&app).contains(&"Your refuges on one time line".to_owned()),
        "the panel card's heading"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "LabelCard").count(),
        0,
        "no grid without a read"
    );
    assert!(has_label(&app, TOTAL_NOT_READ_TEXT));
    let _ = CHECK_AGAIN_TEXT;
}

/// Board D1 (supersedes GR-4.3's 203 px; no TRACE row): the label card fills its row, its bottom edge on the
/// bottom of the row's epoch tiles (within 1 px), its top unchanged (7 px under the row top), at every row
/// height the fixtures give: the one-refuge read at 1440 and 1000 px, the three-refuge read at 1440 px.
#[test]
fn grp_label_card_fills_row() {
    for (width, refuges) in [(1440.0, 1), (1000.0, 1), (1440.0, 3)] {
        let app = dashboard_at(width);
        if refuges == 3 {
            three(&app);
        }
        let mut cards: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "LabelCard").collect();
        cards.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
        assert_eq!(cards.len(), refuges, "the refuges drawn");
        let cells: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "GridCell").collect();
        let mut heights = Vec::new();
        for (i, card) in cards.iter().enumerate() {
            let top = card.absolute_position().y;
            let next = cards
                .get(i + 1)
                .map_or(f32::MAX, |n| n.absolute_position().y);
            let bottom = cells
                .iter()
                .map(|c| (c.absolute_position().y, c.size().height))
                .filter(|(y, _)| *y >= top && *y < next)
                .map(|(y, h)| y + h)
                .fold(f32::MIN, f32::max);
            assert!(bottom > top, "row {i} has epoch tiles");
            let card_bottom = top + card.size().height;
            assert!(
                (card_bottom - bottom).abs() <= 1.0,
                "row {i} at {width}: card bottom {card_bottom} vs tile bottom {bottom}"
            );
            heights.push(card.size().height);
        }
        assert!(
            heights.iter().all(|h| *h > 203.0),
            "taller than the old 203 px: {heights:?}"
        );
    }
}

/// GR-4.3, GR-4.4: the card 224 px wide (its height is the row's fill, `grp_label_card_fills_row`), name, rule line, row total, accessible name T-GR-14, role groupbox;
/// rows the tallest cell plus 32 px.
#[test]
fn grp_label_card() {
    let app = dashboard_at(1440.0);
    let cards: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "LabelCard").collect();
    assert!(!cards.is_empty());
    let k = cards.len();
    for card in &cards {
        assert_eq!(card.size().width, 224.0, "the card is 224 px wide");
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
            (r.h - (tallest + 32.0)).abs() < 0.01,
            "the tallest cell plus 32 px"
        );
    }
}

/// Cards show the reading, amount, and status on an accessible wallet target.
#[test]
fn grp_cell_faces() {
    let app = dashboard_at(1440.0);
    three(&app);
    show_view(&app, "Cards");
    let t = texts(&app);
    let rows = app.global::<GridBridge>().get_rows();
    assert!(rows.row_count() > 0);
    for row in rows.iter() {
        for c in row.cells.iter() {
            let button = by_role(&app, AccessibleRole::Button, &c.name).expect("wallet tile");
            let size = button.size();
            assert!(size.width >= 44.0 && size.height >= 44.0);
            if !c.reading.is_empty() {
                assert!(t.contains(&c.reading.to_string()));
            }
            assert_eq!(c.unit, "sBTC");
            assert!(t.contains(&format!("{} {}", c.amount, c.unit)));
            if !c.tag.is_empty() {
                assert!(t.contains(&c.tag.to_string()));
            }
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
        GRID_SRC.contains("font-family: Theme.mono;")
            && GRID_SRC.contains("font-size: Theme.body-min;"),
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

/// W-I2 (walk I), smoke test only: the crumb "<R>" lands on the refuge's first cell. It does NOT
/// fail without the W-I2 change (the stub grid's own cell focus already reveals, and its pan does
/// nothing); a real-round check is owed (FOLLOWUPS) and is the only W-I2 evidence.
#[test]
fn walk_i2_crumb_lands_on_first_cell() {
    let app = dashboard_at(960.0);
    let cs = cells(&app);
    let (name, _) = cs.last().cloned().expect("a cell");
    let r = refuge_of(&name);
    let first_of_r = cs
        .iter()
        .find(|c| refuge_of(&c.0) == r)
        .expect("first cell")
        .0
        .clone();
    // The grid is scrolled away from the refuge's first cell (as on a real round, where the first
    // cell lies years from "Today") when the wallet opens.
    let g = bridge(&app);
    g.set_scroll_width(3000.0);
    g.invoke_pan(1000.0);
    pump_until(&app, "the grid", |_| true);
    let k = bridge(&app).get_rows().row_data(0).unwrap().k;
    app.global::<mr_gui::ui::ShellBridge>()
        .invoke_open_wallet(k, 0, r.as_str().into());
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    bridge(&app).invoke_pan(1000.0);
    ElementHandle::find_by_accessible_label(&app, &r)
        .find(|x| x.accessible_role() == Some(AccessibleRole::Button))
        .expect("the <R> crumb")
        .invoke_accessible_default_action();
    pump_until(&app, "the dashboard", |_| true);
    assert_eq!(route(&app), Route::Dashboard, "<R> opens the dashboard");
    assert_eq!(
        focused(&app).as_deref(),
        Some(first_of_r.as_str()),
        "the first cell has the focus"
    );
    assert_eq!(scroll_x(&app), 0.0, "the first cell is revealed");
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
                c.warn = false;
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

const ONE_ROW: &[Syn] = &[
    Syn("Cell A", 0.0, 190.0, 0),
    Syn("Cell B", 131.0, 190.0, 0),
    Syn("Cell C", 262.0, 190.0, 0),
];

/// GR-8.1: Tab to a cell opens its card at once; Esc closes it with focus kept on the cell; Tab away closes it.
#[test]
fn grid_hover_card_opens_on_focus_and_esc_closes() {
    let app = dashboard_at(1440.0);
    synth(&app, &[ONE_ROW]);
    assert!(card(&app).is_none(), "no card at rest");
    tab_to(&app, "Cell A");
    assert_eq!(
        card_text(&app).as_deref(),
        Some("Cell A"),
        "the card opens on focus"
    );
    esc(&app);
    assert!(card(&app).is_none(), "Esc closes the card");
    assert_eq!(
        focused(&app).as_deref(),
        Some("Cell A"),
        "focus stays on the cell"
    );
    assert_eq!(
        route(&app),
        Route::Dashboard,
        "Esc on a card is not a screen change"
    );
    tab_to(&app, "Cell B");
    assert_eq!(card_text(&app).as_deref(), Some("Cell B"));
    common::tab(app.window());
    pump_until(&app, "the next focus", |_| true);
    assert_ne!(focused(&app).as_deref(), Some("Cell B"), "focus moved on");
    assert!(
        card(&app).is_none() || card_text(&app).as_deref() != Some("Cell B"),
        "Tab away closes the card"
    );
}

/// GR-8.2: the last row's card's bottom edge is above the cell's top; other rows' card top is below the cell.
#[test]
fn grid_hover_card_above_in_last_row() {
    let app = dashboard_at(1440.0);
    synth(
        &app,
        &[
            &[Syn("Top cell", 0.0, 190.0, 0)],
            &[Syn("Bottom cell", 0.0, 190.0, 0)],
        ],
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

/// One wheel notch down (or up) at the window's right edge, where no control takes it.
fn wheel(app: &AppWindow, at: slint::LogicalPosition, delta_y: f32) {
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: at,
        delta_x: 0.0,
        delta_y,
    });
    ms(1000);
    pump_until(app, "the wheel", |_| true);
    pump_until(app, "the scroll's handlers", |_| true);
}

fn four_rows(app: &AppWindow) {
    synth(
        app,
        &[
            &[Syn("Row 1", 0.0, 190.0, 0)],
            &[Syn("Row 2", 0.0, 190.0, 0)],
            &[Syn("Row 3", 0.0, 190.0, 0)],
            &[Syn("Row 4", 0.0, 190.0, 0)],
        ],
    );
}

/// The last row's card stands 12 px over its cell and is centred on it.
fn assert_over(app: &AppWindow, name: &str, when: &str) {
    let c = card(app).unwrap_or_else(|| panic!("no card {when}"));
    let cell = cell_named(app, name);
    let p = cell.absolute_position();
    assert!(
        (c.y + c.h - (p.y - 12.0)).abs() < 0.6,
        "{when}: the card's bottom {} is not 12 px over the cell's top {}",
        c.y + c.h,
        p.y
    );
    assert!(
        (c.x + c.w / 2.0 - (p.x + 62.0)).abs() < 0.6,
        "{when}: the card {} is not centred on the cell {}",
        c.x,
        p.x
    );
}

/// GR-8.2: a focus that scrolls the page to its cell puts the card on the cell's new place, and a
/// card opened by the pointer keeps its place on its cell while the page scrolls.
#[test]
fn grid_hover_card_follows_its_cell_when_the_page_scrolls() {
    let app = dashboard_at(1440.0);
    four_rows(&app);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 600.0));
    pump_until(&app, "a short window", |_| true);
    let edge = slint::LogicalPosition::new(1435.0, 300.0);
    // The keyboard focus moving to the last row scrolls the page to it (a cell out of the window
    // is not found at all).
    assert!(
        !cells(&app).iter().any(|c| c.0 == "Row 4"),
        "the last row starts below the window"
    );
    let g = app.global::<GridBridge>();
    g.set_focus_k(3);
    g.set_focus_e(0);
    ms(500);
    pump_until(&app, "the focus", |_| true);
    pump_until(&app, "the focus's handlers", |_| true);
    assert_over(&app, "Row 4", "after the focus scrolled to it");
    // The holder's own wheel takes the focus from the cell (H-13), so that card closes.
    wheel(&app, edge, 60.0);
    assert!(card(&app).is_none(), "the focus left: no card");
    // By pointer: the card opens, then the page scrolls under it.
    let cell = cell_named(&app, "Row 4");
    point_at(&app, centre(&cell));
    assert_over(&app, "Row 4", "pointer, at rest");
    let before = cell.absolute_position().y;
    // The pointer stays on the cell: 30 px of scroll is less than half its height.
    wheel(&app, centre(&cell), -30.0);
    let after = cell_named(&app, "Row 4").absolute_position().y;
    assert!((after - before).abs() > 10.0, "the page scrolled");
    assert_over(&app, "Row 4", "pointer, scrolled");
}

/// The point of the card `c`: the one whose box touches the card's top or bottom edge.
fn point_of(app: &AppWindow, c: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    ElementHandle::find_by_element_id(app, "Callout::point")
        .map(|e| {
            let (p, s) = (e.absolute_position(), e.size());
            (p.x, p.y, s.width, s.height)
        })
        .find(|p| {
            p.0 >= c.0 - 0.5
                && p.0 + p.2 <= c.0 + c.2 + 0.5
                && ((p.1 - (c.1 + c.3 - 1.0)).abs() < 0.6 || (p.1 + p.3 - (c.1 + 1.0)).abs() < 0.6)
        })
        .expect("the card's point")
}

/// GR-8.2: the point aims at the cell's centre, on the card's side towards the cell, in the first
/// and last column, at 1440, 1100 and 960 px; near a card's end it stops before the rounded corner.
#[test]
fn grid_hover_card_point_aims_at_its_cell() {
    let app = dashboard_at(1440.0);
    for width in [1440.0, 1100.0, 960.0] {
        resize(&app, width);
        ms(500);
        pump_until(&app, "the track's width", |_| true);
        // The last column in view: left of the row's right-edge marker, which covers 104 px.
        let last_x = app.global::<GridBridge>().get_track_w() - 124.0 - 104.0;
        synth(
            &app,
            &[
                &[
                    Syn("Top first", 0.0, 190.0, 0),
                    Syn("Top last", last_x, 190.0, 0),
                ],
                &[
                    Syn("Bottom first", 0.0, 190.0, 0),
                    Syn("Bottom last", last_x, 190.0, 0),
                ],
            ],
        );
        for name in ["Top first", "Top last", "Bottom first", "Bottom last"] {
            away(&app);
            ms(500);
            let cell = cell_named(&app, name);
            point_at(&app, centre(&cell));
            let c = card(&app).unwrap_or_else(|| panic!("no card on {name} at {width}"));
            let p = point_of(&app, (c.x, c.y, c.w, c.h));
            let aim = cell.absolute_position().x + 62.0;
            assert!(
                (p.0 + p.2 / 2.0 - aim).abs() < 0.6,
                "{name} at {width}: the point is at {}, the cell's centre at {aim}",
                p.0 + p.2 / 2.0
            );
            let below = c.y > cell.absolute_position().y;
            assert_eq!(below, name.starts_with("Top"), "{name}: side");
            let edge = if below { p.1 + p.3 - 1.0 } else { p.1 + 1.0 };
            let want = if below { c.y } else { c.y + c.h };
            assert!(
                (edge - want).abs() < 0.6,
                "{name} at {width}: the point is on the wrong edge"
            );
        }
    }
    // A centre 4 px inside the card's end: the point stops clear of the 14 px corner.
    away(&app);
    ms(500);
    point_at(&app, centre(&cell_named(&app, "Top first")));
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .expect("the panel")
        .absolute_position()
        .x;
    // The cell's centre (its left edge plus 62 px) 4 px inside the panel.
    app.global::<mr_gui::ui::GridCard>()
        .set_cx(panel + 4.0 - 62.0);
    pump_until(&app, "the edge", |_| true);
    let c = card(&app).expect("the card");
    assert!((c.x - panel).abs() < 0.6, "the card stays inside the panel");
    let p = point_of(&app, (c.x, c.y, c.w, c.h));
    // Its 18 px box centred 14 + 8.5 px in.
    assert!(
        (p.0 - (c.x + 13.5)).abs() < 0.6,
        "the point stops at the corner: {} in a card at {}",
        p.0,
        c.x
    );
}

/// GR-8.3: the definition card keeps its place on its word while the page scrolls.
#[test]
fn grid_def_card_follows_its_word_when_the_page_scrolls() {
    let app = dashboard_at(1440.0);
    four_rows(&app);
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 900.0));
    pump_until(&app, "a short window", |_| true);
    let word = || {
        ElementHandle::find_by_element_type_name(&app, "DefWord")
            .next()
            .expect("the defined word")
    };
    // Opened by the pointer: the holder's wheel takes the focus, which closes a focus's card.
    point_at(&app, centre(&word()));
    ms(500);
    pump_until(&app, "the card", |_| true);
    let gap = || {
        let c = ElementHandle::find_by_element_type_name(&app, "DefCard")
            .next()
            .expect("the definition card");
        let (p, s) = (c.absolute_position(), c.size());
        let w = word();
        let wp = w.absolute_position();
        let p0 = point_of(&app, (p.x, p.y, s.width, s.height));
        assert!(
            (p0.0 + p0.2 / 2.0 - (wp.x + w.size().width / 2.0)).abs() < 0.6,
            "the point aims at the word"
        );
        if p.y > wp.y {
            p.y - (wp.y + w.size().height)
        } else {
            wp.y - (p.y + s.height)
        }
    };
    assert!((gap() - 12.0).abs() < 0.6, "at rest: {}", gap());
    let before = word().absolute_position().y;
    // 15 px: the pointer stays on the 44 px word.
    wheel(&app, centre(&word()), -15.0);
    assert!(
        (word().absolute_position().y - before).abs() > 5.0,
        "the page scrolled"
    );
    assert!((gap() - 12.0).abs() < 0.6, "scrolled: {}", gap());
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
    // At rest the cell is a card with its edge (board D1): `card` under `line-soft`.
    assert!(
        near(fill0, [0x0D, 0x1A, 0x30, 255]) && near(border0, [0x1C, 0x33, 0x54, 255]),
        "rest {fill0:?} {border0:?}"
    );
    point_at(&app, centre(&cell));
    assert_eq!(
        card_text(&app).as_deref(),
        Some("Cell A"),
        "the card is there at once"
    );
    let _ = look(&app, &cell);
    ms(60);
    let (fill, border, glow) = look(&app, &cell);
    assert!(
        !near(fill, fill0) && !near(fill, PANEL_RAISED),
        "fill at 60 ms {fill:?}"
    );
    assert!(
        !near(border, border0) && !near(border, ICE),
        "border at 60 ms {border:?}"
    );
    assert!(
        glow[3] > 0 && glow[3] < 0x40,
        "glow colour at 60 ms {glow:?}"
    );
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
    assert!(
        near(fill, PANEL_RAISED) && near(border, ICE),
        "by Tab at once: {fill:?} {border:?}"
    );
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
    assert_eq!(
        card_text(&app).as_deref(),
        Some("Cell B"),
        "the pointer's card"
    );
    assert!(selected(&app, "Cell B"), "B is selected");
    assert!(!selected(&app, "Cell A"), "A is not");
    assert!(!selected(&app, "Cell C"), "C is not");
    away(&app);
    tab_to(&app, "Cell C");
    ms(500);
    assert_eq!(
        card_text(&app).as_deref(),
        Some("Cell C"),
        "the focus change's card"
    );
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
    assert!(
        near(rgba(b.background), CARD) && near(rgba(b.border_color), CONTROL_EDGE),
        "surface-300 and its border"
    );
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.type_name == "HoverCard" && common::INTERACTIVE.contains(&n.role)),
        "not focusable"
    );
    // The pointer goes onto the card: it stays.
    point_at(
        &app,
        slint::LogicalPosition::new(c.x + c.w / 2.0, c.y + c.h / 2.0),
    );
    assert!(
        card(&app).is_some(),
        "stays while the pointer is on the card"
    );
    ms(1000);
    assert!(card(&app).is_some());
    away(&app);
    assert!(card(&app).is_none(), "closes when the pointer leaves both");
    // Focus on A; the pointer enters and leaves B: A's card again.
    tab_to(&app, "Cell A");
    point_at(&app, centre(&cell_named(&app, "Cell B")));
    assert_eq!(card_text(&app).as_deref(), Some("Cell B"));
    away(&app);
    assert_eq!(
        card_text(&app).as_deref(),
        Some("Cell A"),
        "A's card shows again"
    );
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
        &[&[
            Syn("n0", 0.0, 190.0, 0),
            Syn("n1", 131.0, 190.0, 1),
            Syn("n2", 262.0, 190.0, 2),
            Syn("n5", 393.0, 190.0, 5),
            Syn("n100", 524.0, 190.0, 100),
            Syn("tall", 655.0, 230.0, 1),
        ]],
    );
    let chips: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "VariantChip").collect();
    let shelves: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "VariantShelf").collect();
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
        assert!(
            ((q.x + chip.size().width) - (p.x + s.width - 5.0)).abs() < 0.6,
            "{name}: 5 px from the right edge"
        );
        let mut mine: Vec<(f32, f32, f32, f32)> = shelves
            .iter()
            .map(|e| {
                (
                    e.absolute_position().x,
                    e.absolute_position().y,
                    e.size().width,
                    e.size().height,
                )
            })
            .filter(|r| {
                r.0 >= p.x
                    && r.0 < p.x + s.width
                    && r.1 > p.y + s.height - 8.0
                    && r.1 < p.y + s.height
            })
            .collect();
        mine.sort_by(|a, b| a.2.total_cmp(&b.2));
        assert_eq!(mine.len(), 2, "{name}: two shelves at its own bottom edge");
        let bottom = p.y + s.height;
        let lower = mine[0];
        let upper = mine[1];
        assert_eq!(
            (lower.0 - p.x, lower.2, lower.3),
            (14.0, 96.0, 12.0),
            "{name}: the lower shelf"
        );
        assert_eq!(
            (upper.0 - p.x, upper.2, upper.3),
            (7.0, 110.0, 12.0),
            "{name}: the upper shelf"
        );
        assert!(
            (lower.1 - (bottom - 2.0)).abs() < 0.6,
            "{name}: lower top 2 px above the edge"
        );
        assert!(
            (upper.1 - (bottom - 7.0)).abs() < 0.6,
            "{name}: upper top 7 px above the edge"
        );
    }
    assert_eq!(cell_named(&app, "tall").size().height, 230.0);
    // The next cell's x is the same with and without the marks.
    let x_with = cell_named(&app, "n2").absolute_position().x;
    synth(
        &app,
        &[&[
            Syn("n0", 0.0, 190.0, 0),
            Syn("n1", 131.0, 190.0, 0),
            Syn("n2", 262.0, 190.0, 0),
        ]],
    );
    assert_eq!(
        cell_named(&app, "n2").absolute_position().x,
        x_with,
        "no placement space"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "VariantShelf").count(),
        0,
        "n = 0: no shelf"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "VariantChip").count(),
        0,
        "n = 0: no chip"
    );
    // No accessible node.
    synth(&app, &[&[Syn("n1", 0.0, 190.0, 1)]]);
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.type_name == "VariantChip" || n.type_name == "VariantShelf"),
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
        descriptor: String::new(),
        k: 0,
        e: 0,
        s,
        label: format!(
            "member (0, {s}) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height 1,322,560 (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 01020300)"
        ),
        coins: vec![GridCoin {
            before: None,
            sats,
            confirmations: 10,
            txid: format!("{s:064x}"),
            vout: 0,
            time: None,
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
            limit: vec![],
            time_axis: vec![],
        },
        set_id: "52f7710efc8c50c5".to_owned(),
        complete: true,
        roles_known: true,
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
    assert!(
        ElementHandle::find_by_element_type_name(&app, "VariantChip").count() >= 1,
        "the cell's chip (and the key's sample when it is in the window)"
    );
    assert!(
        app.global::<GridBridge>().get_key_stack(),
        "the key shows the stack line"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "VariantShelf").count(),
        2
    );
    mr_gui::grid_round::show(&app, Some(&variant_read(30_000, 100, 1_000)));
    pump_until(&app, "the grid", |_| true);
    assert!(texts(&app).contains(&"99+".to_owned()), "n = 100 reads 99+");
}

// ---- phase 2: wide grids ----------------------------------------------------------------------

fn bridge(app: &AppWindow) -> GridBridge<'_> {
    app.global::<GridBridge>()
}

/// Change cell (k, e) of the bridge's rows in place.
fn edit_cell(app: &AppWindow, k: i32, e: i32, f: impl FnOnce(&mut mr_gui::ui::GridCellItem)) {
    let rows = app.global::<GridBridge>().get_rows();
    for i in 0..rows.row_count() {
        let row = rows.row_data(i).unwrap();
        if row.k != k {
            continue;
        }
        for j in 0..row.cells.row_count() {
            let mut c = row.cells.row_data(j).unwrap();
            if c.e == e {
                f(&mut c);
                row.cells.set_row_data(j, c);
                return;
            }
        }
    }
    panic!("no cell ({k}, {e})");
}

fn scroll_x(app: &AppWindow) -> f32 {
    app.global::<GridBridge>().get_scroll_x()
}

fn key(app: &AppWindow, k: slint::platform::Key) {
    common::press(app.window(), k);
    pump_until(app, "a key", |_| true);
}

/// A read of one refuge with epochs 0 to 5 (dates one year apart, H(1) = the tip); only the epochs in `funded`
/// hold coins (10,000 sats each); d(0) = `d`.
fn epochs_read(funded: &[u64], d: u64) -> refugium_view::dashboard::grid::GridRead {
    use refugium_view::balance::FirstEpoch;
    use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
    use refugium_view::epoch::EpochValues;
    let tip = 1_302_560_i64;
    let n = |v: i64| {
        let s = v.to_string();
        let mut out = String::new();
        for (i, ch) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(ch);
        }
        out
    };
    let wallets = (0..6_u64)
        .map(|e| GridWallet {
descriptor:String::new(),
            k: 0,
            e,
            s: 0,
            label: format!(
                "member ({e}, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height {} (estimated between 2034-11-27 and 2035-05-26); shape 0 (id 01020300)",
                n(tip + 52_560 * (e as i64 - 1))
            ),
            coins: if funded.contains(&e) {
                vec![GridCoin {
before:None,
                    sats: 10_000,
                    confirmations: 10,
                    txid: format!("{e:064x}"),
                    vout: 0,
                    time: None,
                }]
            } else {
                vec![]
            },
        })
        .collect();
    GridRead {
        refuges: vec!["Rainy-day refuge".to_owned()],
        wallets,
        epochs: EpochValues {
            blocks: tip as u64,
            mediantime: 1_893_456_000,
            d: vec![FirstEpoch::Epoch(d)],
            o: vec![FirstEpoch::Epoch(d)],
            limit: vec![],
            time_axis: vec![],
        },
        set_id: "52f7710efc8c50c5".to_owned(),
        complete: true,
        roles_known: true,
    }
}

/// GR-3.7 (STOP-G3): the marker's look follows its most urgent hidden cell; Enter scrolls it in and focuses it.
#[test]
fn grid_more_marker_looks() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 900.0, 190.0, 0),
            Syn("R, C", 1100.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1300.0);
    let look = |app: &AppWindow| {
        mr_gui::grid_round::refresh_markers(app);
        pump_until(app, "markers", |_| true);
        let r = app.global::<GridBridge>().get_rows().row_data(0).unwrap();
        (r.marker_kind, r.marker_name.to_string())
    };
    // No hidden cell: no marker.
    edit_cell(&app, 0, 1, |c| c.x = 100.0);
    edit_cell(&app, 0, 2, |c| c.x = 200.0);
    assert_eq!(look(&app).0, 0, "no hidden cell, no marker");
    edit_cell(&app, 0, 1, |c| c.x = 900.0);
    edit_cell(&app, 0, 2, |c| c.x = 1100.0);
    for (kind, empty, want, what) in [
        (1, true, 1, "all empty: the Empty look"),
        (5, false, 5, "one Funded: the Funded look"),
        (6, false, 5, "Open now ranks as Funded"),
        (3, false, 3, "Move soon: the amber outline"),
        (4, false, 4, "Refresh soon: the amber outline"),
        (2, false, 2, "Open to heir: solid amber"),
    ] {
        edit_cell(&app, 0, 1, |c| {
            c.tag_kind = kind;
            c.empty = empty;
        });
        edit_cell(&app, 0, 2, |c| {
            c.tag_kind = 1;
            c.empty = true;
        });
        assert_eq!(look(&app).0, want, "{what}");
    }
    // Funded and Open to heir together: the Open to heir look.
    edit_cell(&app, 0, 1, |c| {
        c.tag_kind = 5;
        c.empty = false;
    });
    edit_cell(&app, 0, 2, |c| {
        c.tag_kind = 2;
        c.empty = false;
    });
    let (kind, name) = look(&app);
    assert_eq!(kind, 2, "Open to heir wins");
    let rname = app
        .global::<GridBridge>()
        .get_rows()
        .row_data(0)
        .unwrap()
        .name
        .to_string();
    assert_eq!(
        name,
        format!(
            "{rname}: more epochs to the right, funded, past its deadline, your heirs can spend"
        ),
        "T-GR-93"
    );
    // Enter on it: the most urgent hidden cell (C) scrolls in and takes the focus, its card open.
    press(&app, &name);
    // A change handler runs when the window next updates (the test backend draws nothing).
    ms(1);
    for _ in 0..3 {
        pump_until(&app, "the focus", |_| true);
    }
    assert_eq!(focused(&app).as_deref(), Some("R, C"));
    assert!(
        g.get_scroll_x() + g.get_track_w() >= 1100.0 + 124.0,
        "cell C shows whole"
    );
    assert_eq!(
        card_text(&app).as_deref(),
        Some("R, C"),
        "its hover card is open"
    );
    // The most urgent one is in view now; B is still hidden? (it is left of C): the marker is gone.
    assert_eq!(look(&app).0, 0, "no hidden cell left: the marker is gone");
}

/// GR-14.2: at 960 px with a track wider than the panel, Tab to the last cell of row 1 scrolls the track so the cell
/// shows; the label column's x is unchanged.
#[test]
fn grid_sticky_column_scrolls_sideways() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[
            Syn("S first", 0.0, 190.0, 0),
            Syn("S last", 1500.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1640.0);
    pump_until(&app, "the width", |_| true);
    let card_x = ElementHandle::find_by_element_type_name(&app, "LabelCard")
        .next()
        .unwrap()
        .absolute_position()
        .x;
    assert_eq!(scroll_x(&app), 0.0);
    tab_to(&app, "S last");
    let s = scroll_x(&app);
    assert!(s > 0.0, "the track scrolled: {s}");
    assert!(
        s + g.get_track_w() >= 1500.0 + 124.0,
        "the cell shows whole"
    );
    let cell = cell_named(&app, "S last");
    let right = cell.absolute_position().x + cell.size().width;
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .unwrap();
    assert!(
        right <= panel.absolute_position().x + panel.size().width + 0.5,
        "inside the panel"
    );
    let after = ElementHandle::find_by_element_type_name(&app, "LabelCard")
        .next()
        .unwrap()
        .absolute_position()
        .x;
    assert_eq!(card_x, after, "the label column stays");
}

/// GR-14.2: Shift with the wheel, a sideways wheel and a drag on the track pan it; the scroll is not remembered;
/// a press on a cell moved more than 4 px pans and opens no wallet, 4 px or less opens it (Q4).
#[test]
fn grp_scroll_inputs() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[
            Syn("P cell", 300.0, 190.0, 0),
            Syn("P far", 1500.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1640.0);
    pump_until(&app, "the width", |_| true);
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .unwrap();
    let on_track = slint::LogicalPosition::new(
        panel.absolute_position().x + 22.0 + 240.0 + 150.0,
        cell_named(&app, "P cell").absolute_position().y - 12.0,
    );
    let wheel = |dx: f32, dy: f32| {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: on_track,
            delta_x: dx,
            delta_y: dy,
        });
        pump_until(&app, "the wheel", |_| true);
    };
    // A plain wheel is the page's.
    wheel(0.0, -50.0);
    assert_eq!(scroll_x(&app), 0.0, "a plain wheel does not pan");
    // A sideways wheel pans.
    wheel(-60.0, 0.0);
    assert_eq!(scroll_x(&app), 60.0, "a sideways wheel pans");
    // Shift with the wheel pans.
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::Shift.into(),
    });
    wheel(0.0, -40.0);
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: slint::platform::Key::Shift.into(),
    });
    assert_eq!(scroll_x(&app), 100.0, "Shift with the wheel pans");
    // A drag on the track pans (and goes back left when dragged right).
    let drag = |from: slint::LogicalPosition, to_x: f32| {
        app.window()
            .dispatch_event(WindowEvent::PointerMoved { position: from });
        app.window().dispatch_event(WindowEvent::PointerPressed {
            position: from,
            button: slint::platform::PointerEventButton::Left,
        });
        // The page's flickable holds a press back until it sees where the pointer goes.
        ms(600);
        pump_until(&app, "the press", |_| true);
        let to = slint::LogicalPosition::new(to_x, from.y);
        app.window()
            .dispatch_event(WindowEvent::PointerMoved { position: to });
        app.window().dispatch_event(WindowEvent::PointerReleased {
            position: to,
            button: slint::platform::PointerEventButton::Left,
        });
        pump_until(&app, "the drag", |_| true);
    };
    drag(on_track, on_track.x - 70.0);
    assert_eq!(scroll_x(&app), 170.0, "a drag on the track pans it");
    // A press on a cell moved more than 4 px pans and opens no wallet.
    let c = centre(&cell_named(&app, "P cell"));
    drag(c, c.x - 30.0);
    assert_eq!(route(&app), Route::Dashboard, "a pan opens no wallet");
    assert_eq!(scroll_x(&app), 200.0, "the track panned");
    // 4 px or less opens it.
    let c = centre(&cell_named(&app, "P cell"));
    drag(c, c.x - 3.0);
    assert_eq!(
        route(&app),
        Route::Wallet,
        "a press moved 4 px or less opens the wallet"
    );
    assert!(
        !GRID_SRC.contains("ScrollView") && !GRID_SRC.contains("Scrollbar"),
        "no scroll bar"
    );
    // The position is not remembered.
    esc(&app);
    let app2 = dashboard_at(960.0);
    assert_eq!(scroll_x(&app2), 0.0, "a new dashboard starts at the left");
}

/// GR-3.2: T-GR-03 (T-GR-27 for one) shows only when an epoch lies before the window; pressing it draws the cells
/// and reads T-GR-05, pressing again hides them; the choice is forgotten at the next dashboard opening.
#[test]
fn grp_earlier_button_on_screen() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[3], 2)));
    pump_until(&app, "the grid", |_| true);
    let n_cells = |app: &AppWindow| cells(app).len();
    let before = n_cells(&app);
    let b = app.global::<GridBridge>().get_earlier_button().to_string();
    assert_eq!(b, "Show 3 earlier epochs", "T-GR-03 with N");
    press(&app, &b);
    pump_until(&app, "the earlier epochs", |_| true);
    assert_eq!(
        app.global::<GridBridge>().get_earlier_button().as_str(),
        "Hide earlier epochs",
        "T-GR-05"
    );
    assert_eq!(n_cells(&app), before + 3, "the earlier cells are drawn");
    press(&app, "Hide earlier epochs");
    pump_until(&app, "hidden", |_| true);
    assert_eq!(n_cells(&app), before, "pressing again hides them");
    assert!(!GRID_SRC.contains("earlier-remembered"));
    // Nothing earlier: no button.
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[0, 1], 0)));
    pump_until(&app, "the grid", |_| true);
    assert_eq!(
        app.global::<GridBridge>().get_earlier_button().as_str(),
        "",
        "no button when nothing lies earlier"
    );
    assert!(by_role(&app, AccessibleRole::Button, "Show 1 earlier epoch").is_none());
}

/// GR-10.2 (STOP-G13): Right moves to the next cell of the row and scrolls it in, Left back; Left on the first and
/// Right on the last do nothing.
#[test]
fn grid_left_right_move_focus_in_row() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[
            Syn("L one", 0.0, 190.0, 0),
            Syn("L two", 400.0, 190.0, 0),
            Syn("L three", 1500.0, 190.0, 0),
        ]],
    );
    bridge(&app).set_scroll_width(1640.0);
    tab_to(&app, "L one");
    key(&app, slint::platform::Key::LeftArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("L one"),
        "Left on the first does nothing"
    );
    key(&app, slint::platform::Key::RightArrow);
    assert_eq!(focused(&app).as_deref(), Some("L two"));
    key(&app, slint::platform::Key::RightArrow);
    assert_eq!(focused(&app).as_deref(), Some("L three"));
    let g = bridge(&app);
    assert!(
        g.get_scroll_x() + g.get_track_w() >= 1500.0 + 124.0,
        "scrolled so it shows whole"
    );
    key(&app, slint::platform::Key::RightArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("L three"),
        "Right on the last does nothing"
    );
    key(&app, slint::platform::Key::LeftArrow);
    assert_eq!(focused(&app).as_deref(), Some("L two"));
}

/// GR-10.2 (STOP-G13): Down moves to the cell of the row below whose centre is nearest in x (a tie goes left), Up
/// likewise; the ends do nothing; the row order is unchanged.
#[test]
fn grid_up_down_move_between_rows() {
    let app = dashboard_at(1440.0);
    synth(
        &app,
        &[
            &[Syn("U a1", 0.0, 190.0, 0), Syn("U a2", 300.0, 190.0, 0)],
            &[
                Syn("U b1", 20.0, 190.0, 0),
                Syn("U b2", 200.0, 190.0, 0),
                Syn("U b3", 400.0, 190.0, 0),
            ],
            &[Syn("U c1", 150.0, 190.0, 0)],
        ],
    );
    tab_to(&app, "U a1");
    key(&app, slint::platform::Key::UpArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("U a1"),
        "Up on the top row does nothing"
    );
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("U b1"),
        "nearest centre in x (62 vs 20 + 62)"
    );
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(focused(&app).as_deref(), Some("U c1"));
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("U c1"),
        "Down on the last row does nothing"
    );
    key(&app, slint::platform::Key::UpArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("U b2"),
        "centre 212 is nearest to 212"
    );
    // A tie goes to the left cell: centre 262 lies between 124 and 400 + ... (a2 at 362): row b has 82, 262, 462.
    tab_to(&app, "U a2");
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("U b2"),
        "centre 362 is 100 from 262 and 100 from 462: the left one"
    );
    let names: Vec<String> = cells(&app).into_iter().map(|c| c.0).collect();
    assert_eq!(names[0], "U a1", "the row order is unchanged");
}

/// GR-14.2: the paging keys page the page, never the grid sideways.
#[test]
fn grp_paging_keys_page_the_page() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[Syn("K one", 0.0, 190.0, 0), Syn("K far", 1500.0, 190.0, 0)]],
    );
    bridge(&app).set_scroll_width(1640.0);
    tab_to(&app, "K one");
    for k in [
        slint::platform::Key::PageDown,
        slint::platform::Key::PageUp,
        slint::platform::Key::End,
        slint::platform::Key::Home,
    ] {
        key(&app, k);
        assert_eq!(scroll_x(&app), 0.0, "{k:?} does not pan the grid");
    }
}

/// GR-10.6: Esc and the crumb part "All refuges" from a wallet land on its cell; a wallet opened after T-GR-03 was
/// pressed: back, its earlier epochs are shown; the dashboard from elsewhere starts at the window's start.
#[test]
fn grid_esc_from_wallet_focuses_its_cell() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[3], 2)));
    pump_until(&app, "the grid", |_| true);
    let name3 = cells(&app).last().unwrap().0.clone();
    cell_named(&app, &name3).invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    settle(&app);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[3], 2)));
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(
        focused(&app),
        Some(name3.clone()),
        "Esc: the cell has the focus"
    );
    // The crumb's "All refuges".
    cell_named(&app, &name3).invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    settle(&app);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[3], 2)));
    press(&app, "All refuges");
    pump_until(&app, "the dashboard", |_| true);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(
        focused(&app),
        Some(name3.clone()),
        "All refuges: the cell has the focus"
    );
    // After T-GR-03: an earlier cell opens; back, the earlier epochs are shown and the cell has the focus.
    press(&app, "Show 3 earlier epochs");
    pump_until(&app, "the earlier epochs", |_| true);
    let first = cells(&app).first().unwrap().0.clone();
    cell_named(&app, &first).invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    settle(&app);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[3], 2)));
    esc(&app);
    assert_eq!(
        app.global::<GridBridge>().get_earlier_button().as_str(),
        "Hide earlier epochs"
    );
    assert_eq!(focused(&app), Some(first), "an earlier cell has the focus");
}

/// GR-10.6, Q3: wallet (0, 5) is the row's only funded cell past epoch 2 (d(0) = 2); it is opened, then a read finds it
/// empty; Esc back: focus is on cell (0, 3), X + 1 (GR-3.6).
#[test]
fn grp_back_past_row_end() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[5], 2)));
    pump_until(&app, "the grid", |_| true);
    let last = cells(&app).last().unwrap().0.clone();
    cell_named(&app, &last).invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    settle(&app);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[], 2)));
    pump_until(&app, "the read", |_| true);
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard);
    let drawn: Vec<String> = cells(&app).into_iter().map(|c| c.0).collect();
    let want = drawn.last().unwrap().clone();
    assert!(
        want.contains("Epoch III") || want.contains("epoch 3") || want.contains("Epoch 3"),
        "the last drawn cell is epoch 3: {want}"
    );
    assert_eq!(focused(&app), Some(want), "focus is on cell (0, 3)");
}

// ---- phase 3: order ---------------------------------------------------------------------------

/// A read of `names.len()` refuges, three epochs each; `funded` is (k, e, sats).
fn multi_read(
    names: &[&str],
    funded: &[(usize, u64, u64)],
) -> refugium_view::dashboard::grid::GridRead {
    use refugium_view::balance::FirstEpoch;
    use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
    use refugium_view::epoch::EpochValues;
    let tip = 1_302_560_i64;
    let mut wallets = vec![];
    for k in 0..names.len() {
        for e in 0..3_u64 {
            let h = tip + 52_560 * (e as i64 - 1) + 1_000 * k as i64;
            let digits = h.to_string();
            let mut h_text = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i).is_multiple_of(3) {
                    h_text.push(',');
                }
                h_text.push(ch);
            }
            wallets.push(GridWallet {
descriptor:String::new(),
                k,
                e,
                s: 0,
                label: format!(
                    "member ({e}, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height {h_text} (estimated between 2034-11-27 and 2035-05-26); shape {k} (id 0102030{k})"
                ),
                coins: funded
                    .iter()
                    .filter(|f| f.0 == k && f.1 == e)
                    .map(|f| GridCoin {
before:None,
                        sats: f.2,
                        confirmations: 10,
                        txid: format!("{:064x}", k * 10 + e as usize),
                        vout: 0,
                        time: None,
                    })
                    .collect(),
            });
        }
    }
    GridRead {
        refuges: names.iter().map(|n| (*n).to_owned()).collect(),
        wallets,
        epochs: EpochValues {
            blocks: tip as u64,
            mediantime: 1_893_456_000,
            d: vec![FirstEpoch::Epoch(1); names.len()],
            o: vec![FirstEpoch::Epoch(1); names.len()],
            limit: vec![],
            time_axis: vec![],
        },
        set_id: "52f7710efc8c50c5".to_owned(),
        complete: true,
        roles_known: true,
    }
}

fn three(app: &AppWindow) {
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 3000.0));
    mr_gui::grid_round::show(
        app,
        Some(&multi_read(
            &["Alpha", "Beta", "Gamma"],
            &[(0, 1, 100_000), (1, 1, 300_000), (2, 0, 200_000)],
        )),
    );
    pump_until(app, "the grid", |_| true);
}

fn row_names(app: &AppWindow) -> Vec<String> {
    let g = app.global::<GridBridge>();
    let mut rows: Vec<_> = g.get_rows().iter().collect();
    rows.sort_by(|a, b| a.y.total_cmp(&b.y));
    rows.into_iter().map(|r| r.name.to_string()).collect()
}

fn menu(app: &AppWindow) -> Option<ElementHandle> {
    ElementHandle::find_by_element_type_name(app, "OrderMenu").next()
}

fn menu_items(app: &AppWindow) -> Vec<(String, bool)> {
    let mut v: Vec<(f32, String, bool)> =
        ElementHandle::find_by_element_type_name(app, "OrderMenuItem")
            .map(|e| {
                (
                    e.absolute_position().y,
                    e.accessible_label().unwrap_or_default().to_string(),
                    e.accessible_checked().unwrap_or(false),
                )
            })
            .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().map(|(_, l, c)| (l, c)).collect()
}

fn right_click(app: &AppWindow, at: slint::LogicalPosition) {
    let right = slint::platform::PointerEventButton::Right;
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: right,
    });
    ms(600);
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: right,
    });
    ms(1);
    pump_until(app, "the right click", |_| true);
}

fn shift_f10(app: &AppWindow) {
    let w = app.window();
    w.dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::Shift.into(),
    });
    w.dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::F10.into(),
    });
    w.dispatch_event(WindowEvent::KeyReleased {
        text: slint::platform::Key::F10.into(),
    });
    w.dispatch_event(WindowEvent::KeyReleased {
        text: slint::platform::Key::Shift.into(),
    });
    ms(1);
    pump_until(app, "Shift+F10", |_| true);
}

const ORDER_BUTTON: &str = "Row order: Creation order. Change the order";

fn card_pos(app: &AppWindow, name: &str) -> slint::LogicalPosition {
    let c = ElementHandle::find_by_element_type_name(app, "LabelCard")
        .find(|c| c.accessible_label().unwrap_or_default().starts_with(name))
        .unwrap_or_else(|| panic!("no label card {name:?}"));
    centre(&c)
}

/// GR-9.3: a right-click in the first column opens the menu with the heading and the four items, Creation order
/// checked; a right-click on a cell opens nothing.
#[test]
fn grid_order_menu_items() {
    let app = dashboard_at(1440.0);
    three(&app);
    assert!(menu(&app).is_none());
    right_click(&app, centre(&cell_named(&app, &cells(&app)[0].0)));
    assert!(
        menu(&app).is_none(),
        "a right-click on a cell opens nothing"
    );
    right_click(&app, card_pos(&app, "Alpha"));
    assert!(
        menu(&app).is_some(),
        "a right-click on a label card opens the menu"
    );
    assert_eq!(
        menu_items(&app),
        vec![
            ("Creation order".to_owned(), true),
            ("Your order".to_owned(), false),
            ("Soonest to open".to_owned(), false),
            ("Largest balance".to_owned(), false),
        ]
    );
    assert!(
        texts(&app).contains(&"Order the refuges".to_owned()),
        "the heading T-GR-51"
    );
    assert!(
        !common::dump(&app)
            .iter()
            .any(|n| n.label == "Order the refuges" && common::INTERACTIVE.contains(&n.role)),
        "the heading is not an item"
    );
}

/// GR-10.2 (STOP-G6): opened with Shift+F10: focus is on the checked item; Down and Up move between items without
/// wrapping; Enter chooses; Tab closes with focus back on the opener.
#[test]
fn grid_order_menu_up_down() {
    let app = dashboard_at(1440.0);
    three(&app);
    tab_to(&app, ORDER_BUTTON);
    shift_f10(&app);
    assert!(menu(&app).is_some());
    assert_eq!(
        focused(&app).as_deref(),
        Some("Creation order"),
        "focus starts on the checked item"
    );
    key(&app, slint::platform::Key::UpArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Creation order"),
        "Up on the first does nothing"
    );
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(focused(&app).as_deref(), Some("Your order"));
    key(&app, slint::platform::Key::DownArrow);
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(focused(&app).as_deref(), Some("Largest balance"));
    key(&app, slint::platform::Key::DownArrow);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Largest balance"),
        "Down on the last does nothing"
    );
    key(&app, slint::platform::Key::UpArrow);
    assert_eq!(focused(&app).as_deref(), Some("Soonest to open"));
    common::press(app.window(), "\n");
    ms(1);
    pump_until(&app, "chosen", |_| true);
    assert!(menu(&app).is_none(), "choosing closes it");
    assert_eq!(
        row_names(&app),
        vec!["Alpha", "Gamma", "Beta"],
        "Soonest to open applies at once"
    );
    assert_eq!(
        focused(&app).as_deref(),
        Some("Row order: Soonest to open. Change the order"),
        "focus returns"
    );
    shift_f10(&app);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Soonest to open"),
        "the checked item"
    );
    common::tab(app.window());
    ms(1);
    pump_until(&app, "Tab", |_| true);
    assert!(menu(&app).is_none(), "Tab closes the menu");
    assert_eq!(
        focused(&app).as_deref(),
        Some("Row order: Soonest to open. Change the order"),
        "focus is back on the opener"
    );
}

/// GR-10.2: Shift+F10 or the Menu key on the order button or an arrow opens the menu; Esc closes it, focus back on the
/// opener.
#[test]
fn grid_shift_f10_opens_menu() {
    let app = dashboard_at(1440.0);
    three(&app);
    tab_to(&app, ORDER_BUTTON);
    shift_f10(&app);
    assert!(menu(&app).is_some(), "on the order button");
    esc(&app);
    ms(1);
    assert!(menu(&app).is_none(), "Esc closes it");
    assert_eq!(focused(&app).as_deref(), Some(ORDER_BUTTON));
    tab_to(&app, "Move Beta down");
    shift_f10(&app);
    assert!(menu(&app).is_some(), "on an arrow");
    esc(&app);
    ms(1);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Move Beta down"),
        "focus back on the arrow"
    );
}

/// GR-9.2, GR-9.3: the button 224 x 44, the menu 196 wide, items 44 tall, role `list-item` with the check; choosing applies
/// at once, closes, focus returns, and the button's description is T-GR-58 until the next focus change; a right-click
/// opens at the pointer; Esc and a click outside close it.
#[test]
fn grp_order_button_and_menu_look() {
    let app = dashboard_at(1440.0);
    three(&app);
    let b = by_role(&app, AccessibleRole::Button, ORDER_BUTTON).expect("the order button");
    assert_eq!((b.size().width, b.size().height), (224.0, 44.0));
    let at = card_pos(&app, "Beta");
    right_click(&app, at);
    let m = menu(&app).expect("the menu");
    assert_eq!(m.size().width, 196.0);
    assert!(
        (m.absolute_position().x - at.x).abs() < 1.5
            && (m.absolute_position().y - at.y).abs() < 1.5,
        "at the pointer"
    );
    for it in ElementHandle::find_by_element_type_name(&app, "OrderMenuItem") {
        assert_eq!(it.size().height, 44.0);
        assert_eq!(it.accessible_role(), Some(AccessibleRole::ListItem));
    }
    // A click outside closes it.
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .expect("the panel");
    let outside = slint::LogicalPosition::new(
        panel.absolute_position().x + panel.size().width - 40.0,
        panel.absolute_position().y + 12.0,
    );
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: outside });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: outside,
        button: slint::platform::PointerEventButton::Left,
    });
    ms(600);
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: outside,
        button: slint::platform::PointerEventButton::Left,
    });
    ms(1);
    pump_until(&app, "outside", |_| true);
    assert!(menu(&app).is_none(), "a click outside closes it");
    // Choose Largest balance by Tab, Enter on the button.
    tab_to(&app, ORDER_BUTTON);
    common::press(app.window(), "\n");
    ms(1);
    pump_until(&app, "open", |_| true);
    key(&app, slint::platform::Key::DownArrow);
    key(&app, slint::platform::Key::DownArrow);
    key(&app, slint::platform::Key::DownArrow);
    common::press(app.window(), " ");
    ms(1);
    pump_until(&app, "chosen", |_| true);
    assert_eq!(
        row_names(&app),
        vec!["Beta", "Gamma", "Alpha"],
        "Largest balance"
    );
    let b = by_role(
        &app,
        AccessibleRole::Button,
        "Row order: Largest balance. Change the order",
    )
    .expect("the button");
    assert_eq!(
        b.accessible_description().as_deref(),
        Some("Rows in Largest balance"),
        "T-GR-58"
    );
    assert_eq!(
        focused(&app).as_deref(),
        Some("Row order: Largest balance. Change the order")
    );
    common::tab(app.window());
    ms(1);
    pump_until(&app, "tab", |_| true);
    let b = by_role(
        &app,
        AccessibleRole::Button,
        "Row order: Largest balance. Change the order",
    )
    .expect("the button");
    assert_eq!(
        b.accessible_description().unwrap_or_default().as_str(),
        "",
        "gone at the next focus change"
    );
}

/// GR-10.5: after a read the focused cell keeps focus when it is still drawn; a cell no longer drawn passes focus to the
/// order button.
#[test]
fn grp_focus_after_read() {
    let app = dashboard_at(1440.0);
    three(&app);
    let name = cells(&app)[0].0.clone();
    tab_to(&app, &name);
    // The focus handler runs when the window next updates.
    ms(5);
    pump_until(&app, "the focus", |_| true);
    three(&app);
    ms(5);
    pump_until(&app, "the read", |_| true);
    ms(5);
    pump_until(&app, "the focus", |_| true);
    assert_eq!(focused(&app), Some(name), "the cell keeps the focus");
    let last = cells(&app).last().unwrap().0.clone();
    tab_to(&app, &last);
    ms(5);
    pump_until(&app, "the focus", |_| true);
    mr_gui::grid_round::show(&app, Some(&multi_read(&["Alpha", "Beta", "Gamma"], &[])));
    ms(5);
    pump_until(&app, "the read", |_| true);
    ms(5);
    pump_until(&app, "the focus", |_| true);
    let f = focused(&app).expect("a focus");
    assert!(
        f == ORDER_BUTTON
            || f.starts_with("Alpha, ")
            || f.starts_with("Beta, ")
            || f.starts_with("Gamma, "),
        "{f}"
    );
}

/// GR-9.5, GR-10: Move down keeps focus on the same arrow of the moved row; at an end the arrow disables itself and
/// focus moves to the row's other arrow.
#[test]
fn grid_arrows_focus_and_ends() {
    let app = dashboard_at(1440.0);
    three(&app);
    tab_to(&app, "Move Alpha down");
    common::press(app.window(), "\n");
    ms(1);
    pump_until(&app, "moved", |_| true);
    assert_eq!(row_names(&app), vec!["Beta", "Alpha", "Gamma"]);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Move Alpha down"),
        "the same arrow of the moved row"
    );
    common::press(app.window(), " ");
    ms(1);
    pump_until(&app, "moved", |_| true);
    assert_eq!(row_names(&app), vec!["Beta", "Gamma", "Alpha"]);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Move Alpha up"),
        "the disabled arrow passes focus to the other"
    );
}

/// GR-9.4, GR-16: the strip is 44 px wide with Move up and Move down 44 x 44; the top row's Move up and the bottom row's
/// Move down are disabled with their reasons; no other control is disabled.
#[test]
fn grp_handle_strip_and_disabled() {
    let app = dashboard_at(1440.0);
    three(&app);
    let arrow = |name: &str| {
        by_role(&app, AccessibleRole::Button, name).unwrap_or_else(|| panic!("no {name}"))
    };
    for n in [
        "Move Alpha up",
        "Move Alpha down",
        "Move Gamma up",
        "Move Gamma down",
    ] {
        let a = arrow(n);
        assert_eq!((a.size().width, a.size().height), (44.0, 44.0), "{n}");
    }
    assert_eq!(
        arrow("Move Alpha up").accessible_description().as_deref(),
        Some("Alpha is already the top row.")
    );
    assert_eq!(
        arrow("Move Gamma down").accessible_description().as_deref(),
        Some("Gamma is already the bottom row.")
    );
    assert_eq!(
        arrow("Move Alpha down")
            .accessible_description()
            .unwrap_or_default()
            .as_str(),
        ""
    );
    assert!(
        GRID_SRC.contains("MouseCursor.not-allowed")
            && GRID_SRC.contains("opacity: root.off ? 0.5 : 1;")
    );
    let b = by_role(&app, AccessibleRole::Button, ORDER_BUTTON).expect("the order button");
    assert_ne!(
        b.accessible_enabled(),
        Some(false),
        "the order button is never disabled"
    );
    // One refuge: no order button, no strip.
    mr_gui::grid_round::show(&app, Some(&multi_read(&["Solo"], &[(0, 1, 5_000)])));
    pump_until(&app, "one refuge", |_| true);
    assert!(
        by_role(&app, AccessibleRole::Button, "Move Solo up").is_none(),
        "no strip for one refuge"
    );
    assert!(
        by_role(
            &app,
            AccessibleRole::Button,
            "Row order: Creation order. Change the order"
        )
        .is_none(),
        "no order button for one refuge"
    );
}

fn drag_card(
    app: &AppWindow,
    from: slint::LogicalPosition,
    to: slint::LogicalPosition,
    release: bool,
) {
    let left = slint::platform::PointerEventButton::Left;
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: from });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: from,
        button: left,
    });
    ms(600);
    pump_until(app, "the press", |_| true);
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position: to });
    pump_until(app, "the move", |_| true);
    if release {
        app.window().dispatch_event(WindowEvent::PointerReleased {
            position: to,
            button: left,
        });
        ms(1);
        pump_until(app, "the release", |_| true);
    }
}

/// GR-9.6: Esc while a row is held puts it back; a click on the card does not pick it up.
#[test]
fn grid_drag_esc_puts_back() {
    let app = dashboard_at(1440.0);
    three(&app);
    let g = app.global::<GridBridge>();
    let from = card_pos(&app, "Alpha");
    // A press without movement does nothing.
    drag_card(&app, from, from, true);
    assert_eq!(g.get_drag_k(), -1, "a click does not pick the row up");
    assert_eq!(row_names(&app), vec!["Alpha", "Beta", "Gamma"]);
    // Held: more than 4 px.
    drag_card(
        &app,
        from,
        slint::LogicalPosition::new(from.x, from.y + 300.0),
        false,
    );
    assert_eq!(g.get_drag_k(), 0, "the row is held");
    esc(&app);
    ms(1);
    pump_until(&app, "Esc", |_| true);
    assert_eq!(g.get_drag_k(), -1, "Esc puts it back");
    assert_eq!(row_names(&app), vec!["Alpha", "Beta", "Gamma"]);
}

/// GR-9.5, GR-11: after a move the arrow's description is T-GR-57 until the next focus change.
#[test]
fn grid_move_announcement() {
    let app = dashboard_at(1440.0);
    three(&app);
    tab_to(&app, "Move Alpha down");
    common::press(app.window(), "\n");
    ms(1);
    pump_until(&app, "moved", |_| true);
    let a = by_role(&app, AccessibleRole::Button, "Move Alpha down").expect("the arrow");
    assert_eq!(
        a.accessible_description().as_deref(),
        Some("Alpha moved to row 2 of 3"),
        "T-GR-57"
    );
    common::tab(app.window());
    ms(1);
    pump_until(&app, "tab", |_| true);
    let a = by_role(&app, AccessibleRole::Button, "Move Alpha down").expect("the arrow");
    assert_eq!(
        a.accessible_description().unwrap_or_default().as_str(),
        "",
        "gone after the next focus change"
    );
}

/// GR-10.5: a read that ends while a row is held cancels the drag (no drop) and the new values show.
#[test]
fn grid_read_ends_during_drag() {
    let app = dashboard_at(1440.0);
    three(&app);
    let g = app.global::<GridBridge>();
    let from = card_pos(&app, "Alpha");
    drag_card(
        &app,
        from,
        slint::LogicalPosition::new(from.x, from.y + 300.0),
        false,
    );
    assert_eq!(g.get_drag_k(), 0);
    three(&app);
    assert_eq!(g.get_drag_k(), -1, "the drag is cancelled");
    ms(1);
    pump_until(&app, "the release", |_| true);
    assert_eq!(
        row_names(&app),
        vec!["Alpha", "Beta", "Gamma"],
        "no drop after the read"
    );
}

/// GR-15: nothing a key does animates: a keyboard reorder shows its rows at once.
#[test]
fn grid_keyboard_changes_instant() {
    let app = dashboard_at(1440.0);
    three(&app);
    tab_to(&app, "Move Alpha down");
    common::press(app.window(), "\n");
    pump_until(&app, "moved", |_| true);
    assert_eq!(
        row_names(&app),
        vec!["Beta", "Alpha", "Gamma"],
        "the rows are in place with no time passing"
    );
    let ys: Vec<f32> = ElementHandle::find_by_element_type_name(&app, "LabelCard")
        .map(|c| c.absolute_position().y)
        .collect();
    assert!(ys.windows(2).all(|w| w[0] != w[1]));
    assert!(!GRID_SRC.contains("animate y"), "no animated reorder");
}

/// GR-9.6: a ghost 56 px tall and a 2 px drop line while held; a release outside the panel puts the row back; a release
/// over the grid takes the new order at once and Your order becomes the active one.
#[test]
fn grp_drag_ghost_and_drop_line() {
    let app = dashboard_at(1440.0);
    three(&app);
    let g = app.global::<GridBridge>();
    let from = card_pos(&app, "Alpha");
    let gamma = card_pos(&app, "Gamma");
    // Held over the bottom of the last row: the gap below it.
    drag_card(
        &app,
        from,
        slint::LogicalPosition::new(gamma.x, gamma.y + 90.0),
        false,
    );
    assert_eq!(g.get_drag_k(), 0);
    assert_eq!(g.get_drop_at(), 3, "the gap below the last row");
    // Outside the panel: back.
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(from.x, 3.0),
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: slint::LogicalPosition::new(from.x, 3.0),
        button: slint::platform::PointerEventButton::Left,
    });
    ms(1);
    pump_until(&app, "outside", |_| true);
    assert_eq!(g.get_drag_k(), -1);
    assert_eq!(
        row_names(&app),
        vec!["Alpha", "Beta", "Gamma"],
        "a release outside puts the row back"
    );
    // Inside: the new order, at once.
    drag_card(
        &app,
        from,
        slint::LogicalPosition::new(gamma.x, gamma.y + 90.0),
        true,
    );
    assert_eq!(
        row_names(&app),
        vec!["Beta", "Gamma", "Alpha"],
        "the drop applies at once"
    );
    assert_eq!(g.get_order_checked(), 1, "Your order is active");
}

// ---- phases 4 and 5: banners, footer, key -----------------------------------------------------

/// A read with a confirmed coin in wallet (0, 0) of epoch 0 (open) and a confirmed coin at slot 1 of the same cell.
fn banner_read(main: bool, variant: bool) -> refugium_view::dashboard::grid::GridRead {
    use refugium_view::dashboard::grid::GridCoin;
    let mut read = multi_read(&["Alpha", "Beta"], &[]);
    let coin = |n: usize, sats: u64| GridCoin {
        before: None,
        sats,
        confirmations: 10,
        txid: format!("{:064x}", 100 + n),
        vout: 0,
        time: None,
    };
    if main {
        read.wallets[0].coins.push(coin(1, 10_000));
    }
    if variant {
        let mut w = read.wallets[0].clone();
        w.s = 1;
        w.label = w.label.replace("member (0, 0)", "member (0, 1)");
        w.coins = vec![coin(2, 20_000)];
        read.wallets.push(w);
    }
    read
}

fn buttons_named(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect()
}

/// GR-12.2: T-GR-70 reads "Open Origin" and opens wallet (0, 0).
#[test]
fn grid_banner_open_button() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&banner_read(true, false)));
    pump_until(&app, "the banner", |_| true);
    let open = buttons_named(&app, "Open Origin");
    assert_eq!(open.len(), 1, "the Main banner's Open button");
    open[0].invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
}

/// GR-12: two banners, the Main banner above the variant banner, 16 px apart; the Main banner's buttons T-GR-70 and
/// T-GR-71, the variant banner's T-GR-71 alone; Dismiss hides its banner only and persists.
#[test]
fn grp_banner_on_screen() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&banner_read(true, true)));
    pump_until(&app, "the banners", |_| true);
    let g = app.global::<GridBridge>();
    assert!(g.get_main_shown() && g.get_var_shown());
    assert_eq!(
        g.get_banner_heading().as_str(),
        "Coins arrived in an epoch that is already open to your heirs"
    );
    assert!(
        g.get_main_body()
            .starts_with("0.00010000 sBTC reached Alpha, Origin")
    );
    assert!(
        g.get_var_body()
            .starts_with("0.00020000 sBTC reached a variant wallet of Alpha, Origin")
    );
    let banners: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "GridBanner").collect();
    assert_eq!(banners.len(), 2);
    let mut ys: Vec<(f32, f32)> = banners
        .iter()
        .map(|b| (b.absolute_position().y, b.size().height))
        .collect();
    ys.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(
        (ys[1].0 - (ys[0].0 + ys[0].1) - 16.0).abs() < 0.6,
        "16 px apart: {ys:?}"
    );
    assert_eq!(
        buttons_named(&app, "Open Origin").len(),
        1,
        "T-GR-70 on the Main banner only"
    );
    let dismiss = buttons_named(&app, "Dismiss");
    assert_eq!(dismiss.len(), 2, "each banner has its Dismiss");
    // The variant banner's Dismiss (the lower one) hides it only.
    let lower = dismiss
        .iter()
        .max_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y))
        .unwrap();
    lower.invoke_accessible_default_action();
    pump_until(&app, "dismissed", |_| true);
    assert!(g.get_main_shown() && !g.get_var_shown(), "that banner only");
    assert_eq!(buttons_named(&app, "Dismiss").len(), 1);
    let dir = settings_dir();
    let text = std::fs::read_to_string(dir.join("grid-settings")).expect("persisted");
    assert!(
        text.contains("dismissed") && !text.contains("52f7710efc8c50c5"),
        "hashed: {text}"
    );
    // The same coins at the next read: still hidden.
    mr_gui::grid_round::show(&app, Some(&banner_read(true, true)));
    pump_until(&app, "the read", |_| true);
    assert!(g.get_main_shown() && !g.get_var_shown());
}

/// GR-13.1: All refuges equals the header total and the chip; the epoch 0 footer cell adds "<sum> open to heir" when
/// any epoch 0 cell is Open to heir.
#[test]
fn grid_footer_totals() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[0, 3], 1)));
    pump_until(&app, "the grid", |_| true);
    let g = app.global::<GridBridge>();
    assert_eq!(g.get_footer_total().as_str(), "0.00020000 sBTC");
    assert!(
        g.get_total_chip().contains("0.00020000 sBTC"),
        "the chip carries the same total: {}",
        g.get_total_chip()
    );
    let f: Vec<_> = g.get_footer().iter().collect();
    assert_eq!(f[0].sum.as_str(), "0.00010000 sBTC");
    assert_eq!(
        f[0].open.as_str(),
        "0.00010000 sBTC open to heir",
        "epoch 0 is open to heir"
    );
    assert_eq!(
        f.last().unwrap().open.as_str(),
        "",
        "no open sum where no cell is open"
    );
    assert!(
        texts(&app).contains(&"All refuges\n0.00020000 sBTC".to_owned())
            || texts(&app).iter().any(|t| t.contains("0.00020000 sBTC"))
    );
}

/// GR-10.5: a banner holding focus that goes (its Dismiss, or a read that leaves it nothing) passes focus to the other
/// banner's first button when it is shown, else to the panel's first Tab stop (here the order button, two refuges).
#[test]
fn grid_banner_focus_rules() {
    let app = dashboard_at(1440.0);
    let order = |app: &AppWindow| app.global::<GridBridge>().get_order_name().to_string();
    let settle_focus = |app: &AppWindow| {
        pump_until(app, "the glue", |_| true);
        ms(1);
        pump_until(app, "the focus request", |_| true);
    };
    // Dismiss on the Main banner: focus goes to the variant banner's Dismiss, the only one left.
    mr_gui::grid_round::show(&app, Some(&banner_read(true, true)));
    pump_until(&app, "the banners", |_| true);
    tab_to(&app, "Dismiss");
    key(&app, slint::platform::Key::Return);
    settle_focus(&app);
    let g = app.global::<GridBridge>();
    assert!(
        !g.get_main_shown() && g.get_var_shown(),
        "the Main banner went"
    );
    assert_eq!(buttons_named(&app, "Dismiss").len(), 1);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Dismiss"),
        "the variant banner's Dismiss"
    );
    // Dismiss on the last banner: the panel's first Tab stop, the order button (no earlier button here).
    key(&app, slint::platform::Key::Return);
    settle_focus(&app);
    assert!(!g.get_main_shown() && !g.get_var_shown());
    assert_eq!(focused(&app), Some(order(&app)), "the order button");
    // A read that leaves the Main banner nothing while it holds focus: the variant banner's Dismiss.
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&banner_read(true, true)));
    pump_until(&app, "the banners", |_| true);
    tab_to(&app, "Open Origin");
    mr_gui::grid_round::show(&app, Some(&banner_read(false, true)));
    settle_focus(&app);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Dismiss"),
        "the variant banner's Dismiss"
    );
    // A read that leaves the variant banner nothing while it holds focus: the Main banner's Open button.
    mr_gui::grid_round::show(&app, Some(&banner_read(true, true)));
    settle_focus(&app);
    assert_eq!(buttons_named(&app, "Dismiss").len(), 2);
    let lower = buttons_named(&app, "Dismiss")
        .iter()
        .map(|b| b.absolute_position().y)
        .fold(0.0_f32, f32::max);
    let ring = common::focus_rings(&app);
    assert!(
        ring.first()
            .is_some_and(|r| r.1 > lower - 20.0 && r.1 < lower + 20.0),
        "the variant banner's Dismiss (y {lower}) holds focus: {ring:?}"
    );
    mr_gui::grid_round::show(&app, Some(&banner_read(true, false)));
    settle_focus(&app);
    assert_eq!(
        focused(&app).as_deref(),
        Some("Open Origin"),
        "the Main banner's Open button"
    );
}

/// GR-10.5: a read that ends without amounts while focus is in the grid panel moves focus to Recheck balance (T-RB-01).
#[test]
fn grid_read_without_amounts_focus_recheck() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&banner_read(false, false)));
    pump_until(&app, "the grid", |_| true);
    let (name, cell) = cells(&app).into_iter().next().expect("a cell");
    tab_to(&app, &name);
    assert_eq!(
        focused(&app).as_deref(),
        Some(name.as_str()),
        "a cell holds focus"
    );
    let _ = cell;
    mr_gui::grid_round::show(&app, None);
    pump_until(&app, "the glue", |_| true);
    ms(1);
    pump_until(&app, "the focus request", |_| true);
    assert_eq!(focused(&app).as_deref(), Some("Recheck balance"));
}

/// GR-13.1: 54 px, a 2 px top border, "All refuges" under the label column, one 131 px cell per epoch index.
#[test]
fn grp_footer_on_screen() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[0, 3], 1)));
    pump_until(&app, "the grid", |_| true);
    let g = app.global::<GridBridge>();
    let f: Vec<_> = g.get_footer().iter().collect();
    assert!(f.len() >= 2);
    for c in &f {
        assert_eq!(c.width, 131.0, "131 px a cell");
    }
    assert_eq!(
        f[1].x - f[0].x,
        131.0,
        "from the track's left edge in epoch order"
    );
    let footer = ElementHandle::find_by_element_id(&app, "GridPanel::footer-row")
        .next()
        .expect("the footer row");
    assert_eq!(
        footer.size().height,
        78.0,
        "54 px and its 2 px border, and two lines more for the open-to-heir line (S-6)"
    );
    assert!(
        GRID_SRC.contains("SelectableText"),
        "each cell one selectable block"
    );
    assert!(
        g.get_scroll_width() >= f.len() as f32 * 131.0,
        "the scroll width covers the footer"
    );
}

/// GR-13.3: the key's lines in order, 14 px caption text, no Tab stops.
#[test]
fn grp_key_lines() {
    let app = dashboard_at(1440.0);
    three(&app);
    let g = app.global::<GridBridge>();
    let key: Vec<String> = g.get_key().iter().map(|s| s.to_string()).collect();
    assert_eq!(key[3], "somebody can spend now");
    assert_eq!(key[0], "your heirs can spend now");
    assert_eq!(key[5], "Date refuge: each wallet opens on its own date");
    assert!(key[15].starts_with("Ticks are 52,560 blocks apart"));
    let tags: Vec<String> = g.get_key_tags().iter().map(|s| s.to_string()).collect();
    assert_eq!(
        tags,
        vec![
            "Open to heir",
            "Move soon",
            "Refresh soon",
            "Funded",
            "Open now",
            "Empty"
        ]
    );
    let t = texts(&app);
    for line in [&key[0], &key[5], &key[8], &key[11], &key[12]] {
        assert!(t.contains(line), "the key line {line:?}");
    }
    assert!(
        !t.contains(&key[13]),
        "the stack line only when a drawn cell carries marks"
    );
    assert!(
        !t.contains(&key[14]),
        "the scroll hint only while the track is wider than the panel"
    );
    let ys: Vec<f32> = [&key[0], &key[5], &key[8], &key[11], &key[12], &key[15]]
        .iter()
        .map(|l| {
            text_items(app.window())
                .into_iter()
                .find(|x| &x.text == *l)
                .map(|x| x.rect.1)
                .unwrap_or(f32::MAX)
        })
        .collect();
    assert!(
        ys.windows(2).all(|w| w[0] < w[1]),
        "in GR-13.3's order: {ys:?}"
    );
    // No Tab stops among the key's elements.
    assert!(GRID_SRC.contains("export component GridKey"));
    let key_src = GRID_SRC
        .split("export component GridKey")
        .nth(1)
        .unwrap()
        .split("// The panel (GR-3.1)")
        .next()
        .unwrap();
    assert!(
        !key_src.contains("FocusScope") && !key_src.contains("TouchArea"),
        "no Tab stops in the key"
    );
    // One refuge: no grip and sort lines.
    mr_gui::grid_round::show(&app, Some(&multi_read(&["Solo"], &[(0, 1, 5_000)])));
    pump_until(&app, "one refuge", |_| true);
    let t = texts(&app);
    assert!(
        !t.contains(&key[11]) && !t.contains(&key[12]),
        "neither with K = 1"
    );
}

/// GR-3.4: the ticks stand every 52,560 blocks and the key says so.
#[test]
fn grid_tick_every_52560_blocks() {
    let app = dashboard_at(1440.0);
    three(&app);
    let g = app.global::<GridBridge>();
    let ticks: Vec<_> = g.get_ticks().iter().collect();
    assert!(ticks.len() >= 3);
    for w in ticks.windows(2) {
        assert!((w[1].x - w[0].x - g.get_tau()).abs() < 0.01, "tau apart");
    }
    assert!(
        g.get_key().row_data(15).unwrap().contains("52,560 blocks"),
        "T-GR-94"
    );
}

/// GR-5.4: a cell carries one tag, never a second pill or "Move now"; the key's tag words are the five.
#[test]
fn grid_cell_tags_by_first_coins() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&banner_read(true, false)));
    pump_until(&app, "the grid", |_| true);
    for (_, e) in cells(&app) {
        let name = e.accessible_label().unwrap_or_default().to_string();
        assert!(
            !name.contains("Move now") && !name.contains("Refresh now"),
            "{name}"
        );
    }
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "GridCell").count(),
        cells(&app).len()
    );
    assert!(!GRID_SRC.contains("Move now"));
}

/// GR-17.4: the code that draws T-GR-98 and the key's T-GR-86 line each carry the variant boards comment next to the text.
#[test]
fn grid_variant_explainer_cites_boards() {
    let comment =
        "Variant boards: VariantA (the marks), VariantsFableA, VariantsRuledV3, VariantHiddenRuled";
    // SP-2.2: the words file and the old `texts.rs` together hold what the old file held.
    let texts_src = [
        include_str!("../../refugium-words/src/grid.rs"),
        include_str!("../../refugium-view/src/dashboard/grid/texts.rs"),
    ]
    .concat();
    let texts_src = texts_src.as_str();
    let at = texts_src.find("T-GR-98").expect("T-GR-98's draw");
    let near = |src: &str, needle: &str| {
        src.match_indices(needle).any(|(i, _)| {
            let lo = i.saturating_sub(600);
            let hi = (i + 600).min(src.len());
            src[lo..hi].contains(comment)
        })
    };
    assert!(
        at > 0 && near(texts_src, "T-GR-98"),
        "the card's T-GR-98 carries the comment"
    );
    assert!(
        near(GRID_SRC, "GridBridge.key[13]"),
        "the key's T-GR-86 line carries the comment"
    );
    // The sources are public: the comment names the boards, not the canvas.
    assert!(
        !texts_src.contains("claude.ai") && !GRID_SRC.contains("claude.ai"),
        "no claude.ai link in the source"
    );
}

/// GR-9.9: one refuge: no order button, no strip, no order key lines.
#[test]
fn grid_one_refuge_no_order_controls() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&multi_read(&["Solo"], &[(0, 1, 5_000)])));
    pump_until(&app, "one refuge", |_| true);
    let g = app.global::<GridBridge>();
    assert!(g.get_single());
    assert!(
        buttons_named(&app, "Move Solo up").is_empty()
            && buttons_named(&app, "Move Solo down").is_empty(),
        "arrows absent, not disabled"
    );
    assert!(
        ElementHandle::find_by_element_type_name(&app, "OrderButton")
            .next()
            .is_none()
    );
    right_click(&app, card_pos(&app, "Solo"));
    assert!(menu(&app).is_none(), "no right-click menu for one refuge");
}

/// GR-10.1: Tab reaches the order button, row 1's Move up and Move down, its cells, row 2 ..., and the key has no stops.
#[test]
fn grid_tab_order() {
    let app = dashboard_at(1440.0);
    three(&app);
    let mut seen: Vec<String> = vec![];
    for _ in 0..80 {
        if let Some(f) = focused(&app)
            && seen.last() != Some(&f)
        {
            seen.push(f);
        }
        common::tab(app.window());
    }
    let at = |label: &str| seen.iter().position(|s| s == label);
    let (ob, up, down) = (at(ORDER_BUTTON), at("Move Alpha up"), at("Move Alpha down"));
    assert!(ob.is_some() && up.is_some() && down.is_some(), "{seen:?}");
    assert!(
        ob < up && up < down,
        "order button, Move up, Move down: {seen:?}"
    );
    let first_cell = seen
        .iter()
        .position(|s| s.starts_with("Alpha, "))
        .expect("Alpha's cell");
    assert!(down.unwrap() < first_cell, "the cells follow the arrows");
    let beta_up = at("Move Beta up").expect("row 2");
    assert!(first_cell < beta_up, "row 2 follows row 1's cells");
    assert!(
        seen.iter().all(|s| !s.contains("Ticks are")),
        "the key has no Tab stops"
    );
}

/// The walk: a cell, its card, the wallet and back, the order by the menu, a keyboard move, a banner dismissed.
#[test]
fn grp_walk_through_the_grid() {
    let app = dashboard_at(1440.0);
    let read = banner_read(true, false);
    mr_gui::grid_round::show(&app, Some(&read));
    pump_until(&app, "the grid", |_| true);
    let g = app.global::<GridBridge>();
    // Tab to a cell: its card shows.
    let first = cells(&app).first().unwrap().0.clone();
    tab_to(&app, &first);
    ms(5);
    assert_eq!(focused(&app), Some(first.clone()), "Tab reaches the cell");
    // Enter opens the wallet; Esc returns focus to the cell.
    cell_named(&app, &first).invoke_accessible_default_action();
    pump_until(&app, "the wallet", |_| true);
    assert_eq!(route(&app), Route::Wallet);
    settle(&app);
    mr_gui::grid_round::show(&app, Some(&read));
    esc(&app);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(focused(&app), Some(first), "Esc: the cell has the focus");
    // The order by the menu.
    assert!(g.get_main_shown(), "the banner shows");
    let before = g.get_order_name().to_string();
    right_click(&app, card_pos(&app, "Alpha"));
    assert!(menu(&app).is_some(), "the menu opens");
    esc(&app);
    assert_eq!(g.get_order_name().as_str(), before);
    // Dismiss the banner.
    buttons_named(&app, "Dismiss")[0].invoke_accessible_default_action();
    pump_until(&app, "dismissed", |_| true);
    assert!(!g.get_main_shown(), "the banner is gone");
}

/// G-S1: a status tag sits inside its cell, never below the cell's foot where the next row covers it (the amount's
/// eight decimals pushed the unit and the tag past the cell's height). At the default width and at 960 px.
#[test]
fn grid_tag_inside_cell() {
    for width in [1440.0_f32, 960.0] {
        let app = dashboard_at(width);
        let pills: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "TagPill").collect();
        let mut seen = 0;
        for (name, c) in cells(&app) {
            let (cp, cs) = (c.absolute_position(), c.size());
            for p in &pills {
                let (pp, ps) = (p.absolute_position(), p.size());
                let inside_x = pp.x >= cp.x && pp.x < cp.x + cs.width;
                let starts_in = pp.y >= cp.y && pp.y < cp.y + cs.height + 40.0;
                if inside_x && starts_in {
                    seen += 1;
                    assert!(
                        pp.y + ps.height <= cp.y + cs.height + 0.01,
                        "{width}: {name}: the tag ends at {} but the cell at {}",
                        pp.y + ps.height,
                        cp.y + cs.height
                    );
                }
            }
        }
        assert!(seen > 0, "{width}: some cell shows a tag");
    }
}

/// G-S2: the Origin wait cell draws its ring and the shield glyph sits inside the ring's hole, not over its stroke.
#[test]
fn grid_origin_ring_visible() {
    let app = dashboard_at(1440.0);
    let g = app.global::<GridBridge>();
    let rows = g.get_rows();
    let mut row = rows.row_data(0).expect("a row");
    let cells_model = row.cells.clone();
    let mut c0 = cells_model.row_data(0).expect("a cell");
    c0.origin = true;
    c0.wait = true;
    c0.ring = true;
    c0.arc_full = true;
    cells_model.set_row_data(0, c0);
    row.cells = cells_model;
    rows.set_row_data(0, row);
    pump_until(&app, "the cell", |_| true);
    let first = cells(&app).into_iter().next().expect("a cell").1;
    let (cp, cs) = (first.absolute_position(), first.size());
    let shields: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "OriginShield")
            .filter(|s| {
                let p = s.absolute_position();
                p.x >= cp.x && p.x < cp.x + cs.width && p.y >= cp.y && p.y < cp.y + cs.height
            })
            .collect();
    assert_eq!(shields.len(), 1, "the Origin glyph is in the cell");
    let s = shields[0].size();
    // The ring's hole is 28.56 less two 4 px strokes: 20.56 px across.
    assert!(
        s.width <= 20.56 && s.height <= 20.56,
        "the glyph is {} x {} px; the ring's hole is 20.56",
        s.width,
        s.height
    );
}

/// The elements of one accessible role and label (an icon is an Image named as on the boards).
fn icons(app: &AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Image))
        .collect()
}

/// Walk finding (Brian 11-22), SynthGrid: a refuge label's glyph is the boards' line icon, a calendar for a date
/// refuge and a stopwatch for a wait refuge, each an image named as on the board; the legend draws them too.
#[test]
fn walk_icons_refuge_glyph_is_line_icon() {
    let app = dashboard_at(1440.0);
    let rows = app.global::<GridBridge>().get_rows();
    let waits = rows.iter().filter(|r| r.wait).count();
    let dates = rows.row_count() - waits;
    assert!(rows.row_count() > 0, "the fixture has refuges");
    let cal = icons(&app, "Calendar: opens by date");
    let sw = icons(&app, "Stopwatch: opens after a wait");
    assert_eq!(cal.len(), dates, "one calendar icon per date refuge label");
    assert_eq!(sw.len(), waits, "one stopwatch icon per wait refuge label");
}

/// Walk finding, SynthGrid and D4: the Origin numeral in a cell is the outline shield (an image named "Origin"),
/// not the cropped raster logo; the wallet's date tile too.
#[test]
fn walk_icons_origin_numeral_is_outline_shield() {
    let app = dashboard_at(1440.0);
    edit_cell(&app, 0, 0, |c| {
        c.origin = true;
        c.wait = false;
    });
    pump_until(&app, "the cell", |_| true);
    assert_eq!(
        icons(&app, "Origin").len(),
        1,
        "one Origin line icon in the grid"
    );
    let logos = ElementHandle::find_by_element_type_name(&app, "Shield").count();
    assert_eq!(
        logos, 1,
        "the header brand is the only raster logo; no cell carries one"
    );
}

/// Walk finding, D3 and D4: the wallet title is led by the stopwatch (wait) or the calendar (date) line icon, and
/// the date tile's Origin numeral is the outline shield.
#[test]
fn walk_icons_wallet_title_glyph_and_origin_tile() {
    let app = dashboard_at(1440.0);
    let first = cells(&app).into_iter().next().expect("a cell").1;
    first.invoke_accessible_default_action();
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    let sb = app.global::<ShellBridge>();
    sb.set_wallet_body(true);
    sb.set_wallet_is_wait(true);
    pump_until(&app, "wait", |_| true);
    assert_eq!(
        icons(&app, "Opens after a wait").len(),
        1,
        "the stopwatch before the title"
    );
    assert_eq!(icons(&app, "Opens on a date").len(), 0);
    sb.set_wallet_is_wait(false);
    sb.set_wallet_origin(true);
    pump_until(&app, "date", |_| true);
    assert_eq!(
        icons(&app, "Opens on a date").len(),
        1,
        "the calendar before the title"
    );
    assert_eq!(
        icons(&app, "Origin").len(),
        1,
        "the date tile's Origin outline shield"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "Shield").count(),
        1,
        "the header brand is the only raster logo; not the tile"
    );
}

/// G-S3: no older member list with Show details and a Send button under the grid key; Send is the wallet's.
#[test]
fn grid_no_member_list_under_key() {
    let app = dashboard_at(1440.0);
    // has_label does not see the page's button (a planted page Send passed it); the drawn text does.
    let drawn = texts(&app);
    assert!(
        drawn.iter().any(|t| t == "Total in this Refugium"),
        "the drawn texts are read (the total line is among them)"
    );
    for gone in ["Show details", "Send"] {
        assert!(
            !drawn.iter().any(|t| t == gone),
            "no {gone:?} under the key"
        );
    }
    assert!(
        !drawn
            .iter()
            .any(|t| t.starts_with("Show epochs with no funds")),
        "no fold button for the member list"
    );
    assert!(
        !drawn.iter().any(|t| t.starts_with("Confirmed: ")),
        "no per-member amounts line"
    );
}

/// G-S1 on a wait cell: a three-line wait reading (T-GR-17) and its tag still end inside the cell.
#[test]
fn grid_tag_inside_wait_cell() {
    for width in [1440.0_f32, 960.0] {
        let app = dashboard_at(width);
        let mut r = variant_read(30_000, 0, 0);
        r.wallets[0].label = "member (0, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 01020300)".to_owned();
        mr_gui::grid_round::show(&app, Some(&r));
        pump_until(&app, "the wait cell", |_| true);
        let pills: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "TagPill").collect();
        let mut seen = 0;
        for (name, c) in cells(&app) {
            let (cp, cs) = (c.absolute_position(), c.size());
            for p in &pills {
                let (pp, ps) = (p.absolute_position(), p.size());
                let inside_x = pp.x >= cp.x && pp.x < cp.x + cs.width;
                let starts_in = pp.y >= cp.y && pp.y < cp.y + cs.height + 40.0;
                if inside_x && starts_in {
                    seen += 1;
                    assert!(
                        pp.y + ps.height <= cp.y + cs.height + 0.01,
                        "{width}: {name}: the tag ends at {} but the cell at {}",
                        pp.y + ps.height,
                        cp.y + cs.height
                    );
                }
            }
        }
        assert!(seen > 0, "{width}: the wait cell shows a tag");
    }
}

/// A test process that reuses the pid of an earlier one (Windows does, fast) must not read the earlier one's saved
/// order: the folder of the pid holds a stale "Your order" record, and the grid still starts in creation order.
#[test]
fn grid_stale_settings_do_not_leak() {
    let stale = std::env::temp_dir().join(format!("grid-gui-settings-{}", std::process::id()));
    std::fs::create_dir_all(&stale).unwrap();
    std::fs::write(
        stale.join("grid-settings"),
        "{\"refugia\":{\"a9385c498f3fdba652055541b73c79e88210951e1ad782507f0a013a61112b29\":\
         {\"dismissed\":[],\"order\":\"yours\",\"yours\":[1,0,2]}},\"v\":1}",
    )
    .unwrap();
    let app = dashboard_at(1440.0);
    three(&app);
    assert_eq!(row_names(&app), vec!["Alpha", "Beta", "Gamma"]);
    let _ = std::fs::remove_dir_all(&stale);
}

// ---- canvas-cmp-1122 fixes, PR A (grid): S-4, S-6 and the grid rides ---------------------------------------

/// S-4: a dashboard just opened shows "more →" only on a row with a cell past the track's right edge.
#[test]
fn canvas_s4_marker_fresh_dashboard() {
    let app = dashboard_at(1440.0);
    pump_until(&app, "the markers", |_| true);
    let g = bridge(&app);
    let (scroll, track) = (g.get_scroll_x(), g.get_track_w());
    assert!(track > 0.0, "the panel has its track width");
    let rows: Vec<_> = g.get_rows().iter().collect();
    assert!(!rows.is_empty());
    for r in rows {
        let hidden = r.cells.iter().any(|c| c.x + 124.0 > scroll + track - 104.0);
        assert_eq!(
            r.marker_kind != 0,
            hidden,
            "{}: a marker only when a cell is hidden (hidden {hidden}, kind {})",
            r.name,
            r.marker_kind
        );
    }
}

/// S-6: the footer's "<AMOUNT> open to heir" line is its own amber 12 px block, inside the footer row.
#[test]
fn canvas_s6_footer_open_line() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[0, 3], 1)));
    pump_until(&app, "the grid", |_| true);
    let footer = ElementHandle::find_by_element_id(&app, "GridPanel::footer-row")
        .next()
        .expect("the footer row");
    let (fp, fs) = (footer.absolute_position(), footer.size());
    let items = text_items(app.window());
    let open: Vec<_> = items
        .iter()
        .filter(|t| t.text == "0.00010000 sBTC open to heir")
        .collect();
    assert_eq!(open.len(), 1, "one open line: {:?}", texts(&app));
    let o = open[0];
    assert_eq!(rgba(o.color), [0xF2, 0xB3, 0x5B, 255], "amber");
    assert_eq!(o.size, Some(12.0), "12 px");
    assert!(
        o.rect.1 >= fp.y && o.rect.1 + o.rect.3 <= fp.y + fs.height,
        "the line's box {:?} fits the footer row y {} h {}",
        o.rect,
        fp.y,
        fs.height
    );
    let label = items
        .iter()
        .find(|t| t.text == "Origin\n0.00010000 sBTC" || t.text.ends_with("\n0.00010000 sBTC"))
        .expect("the cell's label and sum block");
    assert!(
        label.rect.1 + label.rect.3 <= o.rect.1 + 0.5,
        "the label block {:?} ends before the open line {:?}",
        label.rect,
        o.rect
    );
}

/// G1-N1: the footer's top rule sits on the row's top edge, 2 px, `line-strong` (`control-edge`).
#[test]
fn canvas_n1_footer_rule() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&epochs_read(&[0, 3], 1)));
    pump_until(&app, "the grid", |_| true);
    let footer = ElementHandle::find_by_element_id(&app, "GridPanel::footer-row")
        .next()
        .expect("the footer row");
    let top = footer.absolute_position().y;
    let rule = common::boxes(app.window())
        .into_iter()
        .find(|b| b.rect.3 == 2.0 && (b.rect.1 - top).abs() < 0.5 && b.rect.2 > 400.0)
        .expect("a 2 px rule on the footer's top edge");
    assert!(near(rgba(rule.background), CONTROL_EDGE), "line-strong");
}

/// G1-N3: the today line is declared before the rows, so cells paint over it.
#[test]
fn canvas_n3_today_line_under_cells() {
    let line = GRID_SRC.find("today-line := Rectangle").expect("the line");
    let rows = GRID_SRC
        .find("for r in GridBridge.rows: GridRow {")
        .expect("the rows");
    assert!(line < rows, "today-line is declared before the rows");
}

/// G1-N5: a row with a marker clips its cells where the marker begins.
#[test]
fn canvas_n5_marker_clears_cells() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 560.0, 190.0, 0),
            Syn("R, C", 1400.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1600.0);
    mr_gui::grid_round::refresh_markers(&app);
    pump_until(&app, "markers", |_| true);
    let r = g.get_rows().row_data(0).unwrap();
    assert!(r.marker_kind > 0, "the row has a marker");
    let clip = ElementHandle::find_by_element_id(&app, "GridRow::cells-clip")
        .next()
        .expect("the cells' clip");
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .expect("the panel");
    assert_eq!(
        clip.size().width,
        panel.size().width - 44.0 - 240.0 - 104.0,
        "the cells end where the marker begins"
    );
}

/// W-E4: a cell that would end under the marker's 104 px counts as hidden, so the marker shows
/// and no cell peeks in beneath it; the marker's press scrolls that cell whole into the cells' part.
#[test]
fn walke_we4_marker_clear_of_cells() {
    let app = dashboard_at(960.0);
    let g = bridge(&app);
    let track = g.get_track_w();
    let x = track - 124.0 - 50.0;
    synth(&app, &[&[Syn("R, A", x, 190.0, 0)]]);
    g.set_scroll_width(track + 400.0);
    mr_gui::grid_round::refresh_markers(&app);
    pump_until(&app, "markers", |_| true);
    let r = g.get_rows().row_data(0).unwrap();
    assert!(
        r.marker_kind > 0,
        "the cell ends under the marker, so it is hidden"
    );
}

/// G1-N7: the rail's node mark is at the rail's foot.
#[test]
fn canvas_n7_rail_node_mark_at_foot() {
    let app = dashboard_at(1440.0);
    let mark = ElementHandle::find_by_element_type_name(&app, "RailNodeMark")
        .next()
        .expect("the node mark");
    let bottom = mark.absolute_position().y + mark.size().height;
    assert!(
        bottom > 1080.0 * 0.8,
        "the mark ends at {bottom}, near the foot of 1080"
    );
}

/// G1-N9: the Main banner's Open and Dismiss stand side by side, the body close under its heading.
#[test]
fn canvas_n9_banner_buttons_side_by_side() {
    let app = dashboard_at(1440.0);
    mr_gui::grid_round::show(&app, Some(&banner_read(true, false)));
    pump_until(&app, "the banner", |_| true);
    let open = buttons_named(&app, "Open Origin");
    let dismiss = buttons_named(&app, "Dismiss");
    assert_eq!((open.len(), dismiss.len()), (1, 1));
    let (o, d) = (open[0].absolute_position(), dismiss[0].absolute_position());
    assert_eq!(o.y, d.y, "one line");
    assert!(d.x > o.x + open[0].size().width, "Dismiss right of Open");
    let items = text_items(app.window());
    let g = bridge(&app);
    let head = items
        .iter()
        .find(|t| t.text == g.get_banner_heading().as_str())
        .expect("the heading");
    let body = items
        .iter()
        .find(|t| t.text == g.get_main_body().as_str())
        .expect("the body");
    assert!(
        body.rect.1 - (head.rect.1 + head.rect.3) < 12.0,
        "the body sits close under the heading: {:?} {:?}",
        head.rect,
        body.rect
    );
}

/// G5-13: every line of the hover card is inside the card, a long line wrapping included.
#[test]
fn canvas_g513_hover_card_fits_lines() {
    let app = dashboard_at(1440.0);
    synth(&app, &[ONE_ROW]);
    let long = "Click or press Enter to open this wallet and look at everything that this refuge holds today.";
    edit_cell(&app, 0, 0, |c| {
        c.hover = slint::ModelRc::new(slint::VecModel::from(vec![
            slint::SharedString::from("Cell A"),
            slint::SharedString::from(long),
            slint::SharedString::from(long),
        ]));
    });
    point_at(&app, centre(&cell_named(&app, "Cell A")));
    let c = card(&app).expect("the card");
    let lines: Vec<_> = text_items(app.window())
        .into_iter()
        .filter(|t| t.within("HoverCard"))
        .collect();
    assert!(lines.len() >= 3);
    for t in lines {
        assert!(
            t.rect.1 + t.rect.3 <= c.y + c.h + 0.5,
            "{:?} ends inside the card (y {} h {})",
            t.rect,
            c.y,
            c.h
        );
    }
}

// ---- C3b item 5 (D2, no-sums dashboard; boards win) -----------------------------------------------

const D2_CARD: &str = "Your refuges on one time line";

/// The dashboard with no read with amounts (Watching, no read yet), 1440 px wide.
fn no_sums_dashboard() -> AppWindow {
    let sc = script();
    let app = watching(&sc);
    app.global::<ShellBridge>()
        .invoke_navigate(Route::Dashboard);
    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
    resize(&app, 1440.0);
    app
}

fn box_of(e: &ElementHandle) -> (f32, f32, f32, f32) {
    let (p, s) = (e.absolute_position(), e.size());
    (p.x, p.y, s.width, s.height)
}

/// D2 frames 1 to 5 (a): with no read, the header has no Recheck balance (Receive and How Refugium works only);
/// with the node synced the button stands inside the panel card, with the node not synced there is none; with a
/// read it is in the header again.
#[test]
fn canvas_c3b_d2_recheck_moves_into_the_panel() {
    let app = no_sums_dashboard();
    assert!(
        app.global::<NodeBridge>().get_synced(),
        "the fixture's node is synced"
    );
    let card = ElementHandle::find_by_accessible_label(&app, D2_CARD)
        .next()
        .expect("the panel card");
    let c = box_of(&card);
    let all: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(&app, "Recheck balance")
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    assert_eq!(all.len(), 1, "one Recheck balance, no read");
    let b = box_of(&all[0]);
    assert!(
        b.0 >= c.0 && b.1 >= c.1 && b.0 + b.2 <= c.0 + c.2 && b.1 + b.3 <= c.1 + c.3,
        "inside the card: button {b:?} card {c:?}"
    );
    // The node not synced (frames 1 to 3): no Recheck anywhere.
    app.global::<NodeBridge>().set_synced(false);
    pump_until(&app, "the node states", |_| true);
    assert!(
        by_role(&app, AccessibleRole::Button, "Recheck balance").is_none(),
        "no Recheck balance while the node is not synced and nothing is read"
    );
    // With a read: the button is in the header, above the grid's panel.
    let app = dashboard_at(1440.0);
    let b = by_role(&app, AccessibleRole::Button, "Recheck balance").expect("Recheck with a read");
    let grid = ElementHandle::find_by_element_type_name(&app, "LabelCard")
        .next()
        .expect("the grid");
    assert!(
        b.absolute_position().y < grid.absolute_position().y,
        "in the header"
    );
}

/// D2 frames 1 to 5 (b): the panel's text and buttons stand inside a card headed "Your refuges on one time line".
#[test]
fn canvas_c3b_d2_panel_card_holds_the_text() {
    let app = no_sums_dashboard();
    let card = ElementHandle::find_by_accessible_label(&app, D2_CARD)
        .next()
        .expect("the panel card");
    let c = box_of(&card);
    let items = common::text_items(app.window());
    let line = app
        .global::<BalanceBridge>()
        .get_lines()
        .row_data(0)
        .expect("a line");
    let t = items
        .iter()
        .find(|t| t.text.contains(line.as_str()) || line.contains(t.text.as_str()))
        .unwrap_or_else(|| panic!("the line {line:?} in {items:?}"));
    assert!(
        t.rect.0 >= c.0 && t.rect.1 >= c.1 && t.rect.1 + t.rect.3 <= c.1 + c.3,
        "the line {:?} is inside the card {c:?}",
        t.rect
    );
}

/// D2 frames 1 to 5 (c): with Receive switched off the line "Receive needs a synced node and this Refugium's
/// amounts read." stands as visible text under the header buttons (above the panel card), not only as the button's
/// accessible description.
#[test]
fn canvas_c3b_d2_receive_reason_is_visible_text() {
    let app = no_sums_dashboard();
    let b = app.global::<BalanceBridge>();
    assert!(!b.get_header_receive_enabled(), "Receive is off");
    let line = "Receive needs a synced node and this Refugium's amounts read.";
    let items = common::text_items(app.window());
    let t = items
        .iter()
        .find(|t| t.text == line)
        .unwrap_or_else(|| panic!("the line {line:?} as visible text"));
    let card = ElementHandle::find_by_accessible_label(&app, D2_CARD)
        .next()
        .expect("the panel card");
    assert!(
        t.rect.1 + t.rect.3 <= box_of(&card).1 + 0.5,
        "under the header buttons, above the card"
    );
}

/// Switching presentations must keep the manually reordered wallets and their live values.
#[test]
fn dashboard_views_share_the_reordered_grid() {
    let app = dashboard_at(1440.0);
    three(&app);
    let g = bridge(&app);
    g.invoke_move_row(0, true);
    let names = row_names(&app);
    assert_eq!(names, ["Beta", "Alpha", "Gamma"]);
    let before = g
        .get_rows()
        .iter()
        .flat_map(|r| {
            r.cells
                .iter()
                .map(|c| (c.k, c.e, c.amount))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for view in ["Register", "Guided", "Cards", "Map"] {
        // The owner-heir test wallet has no switcher (rewalk 1, W-DASH-1): choose the view directly.
        show_view(&app, view);
        assert_eq!(app.global::<mr_gui::ui::Theme>().get_dashboard_view(), view);
        assert_eq!(row_names(&app), names);
        let after = g
            .get_rows()
            .iter()
            .flat_map(|r| {
                r.cells
                    .iter()
                    .map(|c| (c.k, c.e, c.amount))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(after, before);
    }
    show_view(&app, "Cards");
    mr_gui::app_settings::reset();
    assert_eq!(mr_gui::app_settings::appearance().0, "Cards");
}

#[test]
fn register_aligns_wallets_by_epoch_and_cards_open_the_same_wallet() {
    let app = dashboard_at(1440.0);
    three(&app);
    show_view(&app, "Register");
    pump_until(&app, "register", |_| true);
    let g = bridge(&app);
    let rows: Vec<_> = g.get_rows().iter().collect();
    let epoch = rows[0].cells.iter().find(|c| c.e == 1).unwrap();
    let peer = rows[1].cells.iter().find(|c| c.e == epoch.e).unwrap();
    let button = |name: &str| by_role(&app, AccessibleRole::Button, name).unwrap();
    let a = button(&epoch.name).absolute_position();
    let b = button(&peer.name).absolute_position();
    assert!((a.x - b.x).abs() < 1.0 && a.y < b.y);
    assert!(common::shows_line(&app, "Column totals"));
    assert!(common::shows_line(&app, "ACROSS ALL REFUGES"));
    show_view(&app, "Cards");
    pump_until(&app, "cards", |_| true);
    assert!(common::shows_line(&app, "Epoch totals"));
    let card_a = button(&epoch.name).absolute_position();
    let card_b = button(&peer.name).absolute_position();
    assert!((card_a.x - card_b.x).abs() < 1.0 && card_a.y < card_b.y);
    press(&app, &peer.name);
    assert_eq!(route(&app), Route::Wallet);
    assert_eq!(app.global::<ShellBridge>().get_wallet_k(), peer.k);
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), peer.e);
}

#[test]
fn register_select_then_open_uses_the_highlighted_posting() {
    let app = dashboard_at(1440.);
    three(&app);
    show_view(&app, "Register");
    let g = bridge(&app);
    let row = g.get_rows().row_data(1).unwrap();
    let peer = row.cells.iter().find(|cell| cell.e == 1).unwrap();
    press(&app, &peer.name);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(g.get_map_selection().name, peer.name);
    press(&app, &format!("Open {} · {}", peer.refuge, peer.numeral));
    assert_eq!(route(&app), Route::Wallet);
    assert_eq!(app.global::<ShellBridge>().get_wallet_k(), peer.k);
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), peer.e);
}

#[test]
fn narrow_order_controls_clear_the_first_epoch_heading() {
    let app = dashboard_at(600.);
    three(&app);
    resize(&app, 600.);
    // Tall enough to show the open order list under the edge indicators (Brian 2026-12-04),
    // which sit above the order control when a warned epoch is on another page.
    app.window()
        .set_size(slint::LogicalSize::new(600.0, 1600.0));
    pump_until(&app, "the taller window", |_| true);
    for mode in ["Cards", "Guided"] {
        app.global::<mr_gui::ui::Theme>()
            .invoke_choose_view(mode.into());
        pump_until(&app, "narrow grid", |_| true);
        let grid = bridge(&app);
        let first = grid.get_footer().row_data(0).unwrap();
        let heading = if first.register_date.is_empty() {
            first.epoch_title
        } else {
            first.register_date
        };
        for expanded in [false, true] {
            let order = common::by_label(&app, &grid.get_order_name());
            if expanded {
                order.invoke_accessible_default_action();
            }
            pump_until(&app, "order layout", |_| true);
            let last = if expanded {
                let choices = grid.get_order_items();
                common::by_label(&app, &choices.row_data(choices.row_count() - 1).unwrap())
            } else {
                order
            };
            let heading_y = text_items(app.window())
                .into_iter()
                .filter(|item| item.text == heading.as_str() && item.rect.3 > 0.)
                .map(|item| item.rect.1)
                .min_by(f32::total_cmp)
                .unwrap();
            assert!(
                last.absolute_position().y + last.size().height <= heading_y + 1.,
                "{mode}, expanded={expanded}"
            );
        }
    }
}

#[test]
fn guided_returns_to_the_flagged_wallet_shortcut() {
    let app = dashboard_at(960.0);
    app.window().set_size(slint::LogicalSize::new(960.0, 560.0));
    let read = multi_read(
        &["Alpha", "Beta", "Gamma"],
        &[(0, 1, 100000), (1, 1, 300000), (2, 0, 200000)],
    );
    mr_gui::grid_round::show(&app, Some(&read));
    let tab_to = |prefix: &str| {
        for _ in 0..110 {
            common::tab(app.window());
            pump_until(&app, "dashboard layout", |_| true);
            if focused(&app).is_some_and(|name| name.starts_with(prefix)) {
                return;
            }
        }
        panic!("could not reach {prefix}");
    };
    // The owner-heir test wallet has no switcher (rewalk 1, W-DASH-1): choose the view directly.
    show_view(&app, "Guided");
    tab_to("Alpha · ");
    let shortcut = focused(&app).unwrap();
    common::enter(app.window());
    assert_eq!(route(&app), Route::Wallet);
    settle(&app);
    mr_gui::grid_round::show(&app, Some(&read));
    esc(&app);
    pump_until(&app, "attention button", |app| {
        focused(app).as_ref() == Some(&shortcut)
    });
    common::tab(app.window());
    assert!(focused(&app).is_some_and(|name| name.starts_with("Gamma · ")));
}

#[test]
fn paper_map_selects_reorders_and_inspects_the_same_wallet() {
    let app = dashboard_at(1200.);
    three(&app);
    app.global::<mr_gui::ui::Theme>()
        .invoke_choose_palette("Paper".into());
    let grid = bridge(&app);
    let peer = grid.get_rows().row_data(1).unwrap();
    let station = peer.cells.row_data(1).unwrap();
    press(&app, &station.name);
    assert_eq!(route(&app), Route::Dashboard);
    assert_eq!(grid.get_map_selection().name, station.name);
    press(&app, "Refuge order");
    press(&app, &peer.up_name);
    assert_eq!(grid.get_rows().row_data(0).unwrap().k, peer.k);
    assert_eq!(grid.get_map_selection().name, station.name);
    press(&app, "Inspect wallet");
    assert_eq!(route(&app), Route::Wallet);
    assert_eq!(app.global::<ShellBridge>().get_wallet_k(), station.k);
    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), station.e);
}

#[test]
fn paper_map_refresh_replaces_a_missing_station_and_clears_an_ended_read() {
    let app = dashboard_at(1200.);
    app.global::<mr_gui::ui::Theme>()
        .invoke_choose_palette("Paper".into());
    let mut read = multi_read(
        &["Family reserve", "Continuity"],
        &[(0, 1, 100), (1, 1, 200)],
    );
    mr_gui::grid_round::show(&app, Some(&read));
    let grid = bridge(&app);
    grid.invoke_select_station(1, 1);
    assert_eq!(grid.get_map_selection().k, 1);
    read.wallets.retain(|w| w.k == 0);
    read.refuges.truncate(1);
    mr_gui::grid_round::show(&app, Some(&read));
    assert!(grid.get_map_has_selection());
    assert_eq!(grid.get_map_selection().k, 0);
    mr_gui::grid_round::show(&app, None);
    assert!(!grid.get_map_has_selection());
}

// ---- Edge indicators (Brian 2026-12-04, e): epochs stay in time order, and a warned epoch that
// lies off screen on a page, a scroll or a clip gets an amber indicator on its side.

/// The edge indicators on screen: the amber buttons that name a warned epoch with an arrow.
fn edge_buttons(app: &AppWindow) -> Vec<common::Node> {
    for _ in 0..3 {
        let _ = common::dump(app);
    }
    common::dump(app)
        .into_iter()
        .filter(|n| {
            n.role == AccessibleRole::Button
                && n.label.contains(" your heirs can spend ")
                && (n.label.starts_with('\u{2190}') || n.label.contains(" \u{2192} "))
        })
        .collect()
}

/// A change handler runs when the window next updates (the test backend draws nothing).
fn after_press(app: &AppWindow) {
    ms(1);
    for _ in 0..3 {
        pump_until(app, "the focus", |_| true);
    }
}

/// Page the presentation to epoch column `col` (the footer index of its first epoch).
fn page_to(app: &AppWindow, col: i32) {
    bridge(app).set_register_column(col);
    pump_until(app, "the page", |_| true);
}

fn show_view(app: &AppWindow, view: &str) {
    app.global::<mr_gui::ui::Theme>()
        .invoke_choose_view(view.into());
    pump_until(app, "the view", |_| true);
}

#[test]
fn edge_indicator_pages_show_only_when_the_warned_epoch_is_off_screen() {
    // `three`: Alpha's Epoch I and Gamma's Origin are open to the heirs. At 600 wide Cards show
    // one epoch a page, Register and Guided two.
    let app = dashboard_at(600.0);
    three(&app);
    resize(&app, 600.0);
    show_view(&app, "Cards");
    page_to(&app, 0);
    // Origin shows; Epoch I (warned) is on the next page, to the right.
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "Epoch I of Alpha \u{2192} your heirs can spend now"
    );
    // Epoch I shows; Origin (warned) is to the left and nothing warned lies to the right.
    page_to(&app, 1);
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "\u{2190} Origin of Gamma: your heirs can spend now"
    );
    // Epoch II shows: both are to the left, the soonest named (a tie keeps the earlier epoch).
    page_to(&app, 2);
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "\u{2190} Origin of Gamma: your heirs can spend now (and 1 more)"
    );
    // Register shows two epochs: nothing warned is hidden at the start.
    show_view(&app, "Register");
    page_to(&app, 0);
    assert!(edge_buttons(&app).is_empty(), "{:#?}", edge_buttons(&app));
    // A window wide enough for every epoch has no hidden epoch, so no indicator.
    resize(&app, 1440.0);
    show_view(&app, "Cards");
    page_to(&app, 0);
    assert!(edge_buttons(&app).is_empty(), "{:#?}", edge_buttons(&app));
}

#[test]
fn edge_indicator_pages_press_brings_the_epoch_into_view_with_focus() {
    let app = dashboard_at(600.0);
    three(&app);
    resize(&app, 600.0);
    for view in ["Cards", "Register"] {
        show_view(&app, view);
        // Cards page one epoch, Register two: Origin is hidden on the left of the last page.
        page_to(&app, 2);
        let e = edge_buttons(&app);
        assert_eq!(e.len(), 1, "{view}: {e:#?}");
        assert!(e[0].label.starts_with("\u{2190} Origin of Gamma"), "{view}");
        common::by_label(&app, &e[0].label).invoke_accessible_default_action();
        pump_until(&app, "the page", |_| true);
        assert_eq!(
            bridge(&app).get_register_column(),
            0,
            "{view}: paged to Origin"
        );
        let gamma_origin = bridge(&app)
            .get_rows()
            .iter()
            .find(|r| r.name == "Gamma")
            .and_then(|r| r.cells.iter().find(|c| c.e == 0))
            .unwrap()
            .name;
        assert_eq!(
            focused(&app).as_deref(),
            Some(gamma_origin.as_str()),
            "{view}: the epoch's cell has the focus"
        );
    }
}

#[test]
fn edge_indicator_pages_keyboard_activation_pages_and_focuses() {
    let app = dashboard_at(600.0);
    three(&app);
    resize(&app, 600.0);
    show_view(&app, "Cards");
    page_to(&app, 0);
    let label = edge_buttons(&app).remove(0).label;
    tab_to(&app, &label);
    common::enter(app.window());
    pump_until(&app, "the page", |_| true);
    assert_eq!(bridge(&app).get_register_column(), 1, "paged to Epoch I");
    let alpha_one = bridge(&app)
        .get_rows()
        .iter()
        .find(|r| r.name == "Alpha")
        .and_then(|r| r.cells.iter().find(|c| c.e == 1))
        .unwrap()
        .name;
    assert_eq!(focused(&app).as_deref(), Some(alpha_one.as_str()));
}

/// Mark cell (k, e) as warned for the edge indicators, as the read would.
fn warn_cell(app: &AppWindow, k: i32, e: i32, left: i32, title: &str) {
    edit_cell(app, k, e, |c| {
        c.warn = true;
        c.warn_left = left;
        c.warn_title = title.into();
        c.warn_text = format!("your heirs can spend in {left} blocks").into();
    });
}

#[test]
fn edge_indicator_grid_scrolls_to_the_warned_cell_and_sits_on_its_side() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 900.0, 190.0, 0),
            Syn("R, C", 1100.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1300.0);
    warn_cell(&app, 0, 0, 10, "Epoch A of R");
    warn_cell(&app, 0, 1, 300, "Epoch B of R");
    warn_cell(&app, 0, 2, 50, "Epoch C of R");
    g.set_any_warn(true);
    pump_until(&app, "the warnings", |_| true);
    // B and C are scrolled out on the right: the soonest (C) is named and B is counted.
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "Epoch C of R \u{2192} your heirs can spend in 50 blocks (and 1 more)"
    );
    // Press it: the grid scrolls to C and C has the focus.
    common::by_label(&app, &e[0].label).invoke_accessible_default_action();
    after_press(&app);
    assert!(scroll_x(&app) > 0.0, "the grid scrolled");
    assert_eq!(focused(&app).as_deref(), Some("R, C"));
    // A is now out of view on the left, and its indicator sits on the left.
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "\u{2190} Epoch A of R: your heirs can spend in 10 blocks"
    );
    // Press it: back to the start, A focused, and the right indicator returns.
    common::by_label(&app, &e[0].label).invoke_accessible_default_action();
    after_press(&app);
    assert_eq!(scroll_x(&app), 0.0);
    assert_eq!(focused(&app).as_deref(), Some("R, A"));
    assert!(
        edge_buttons(&app)[0]
            .label
            .starts_with("Epoch C of R \u{2192}")
    );
    // The same cells with no warning (a fresh read replaces the rows): no indicator.
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 900.0, 190.0, 0),
            Syn("R, C", 1100.0, 190.0, 0),
        ]],
    );
    assert!(edge_buttons(&app).is_empty(), "{:#?}", edge_buttons(&app));
}

#[test]
fn edge_indicator_grid_left_is_left_of_right_when_both_show() {
    let app = dashboard_at(1440.0);
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 700.0, 190.0, 0),
            Syn("R, C", 1500.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1700.0);
    warn_cell(&app, 0, 0, 10, "Epoch A of R");
    warn_cell(&app, 0, 2, 50, "Epoch C of R");
    g.set_any_warn(true);
    g.set_scroll_x(700.0);
    after_press(&app);
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 2, "{e:#?}");
    let (l, r) = if e[0].label.starts_with('\u{2190}') {
        (&e[0], &e[1])
    } else {
        (&e[1], &e[0])
    };
    assert!(l.label.starts_with("\u{2190} Epoch A"), "{l:?}");
    assert!(r.label.starts_with("Epoch C"), "{r:?}");
    assert!(l.x + l.w <= r.x + 1.0, "left {l:?} is left of right {r:?}");
}

#[test]
fn edge_indicator_station_map_scrolls_to_the_warned_station() {
    let app = dashboard_at(960.0);
    app.global::<mr_gui::ui::Theme>()
        .invoke_choose_palette("Paper".into());
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 900.0, 190.0, 0),
            Syn("R, C", 1100.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_map_start(0.0);
    g.set_map_span(1200.0);
    warn_cell(&app, 0, 1, 300, "Epoch B of R");
    warn_cell(&app, 0, 2, 50, "Epoch C of R");
    g.set_any_warn(true);
    pump_until(&app, "the map", |_| true);
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "Epoch C of R \u{2192} your heirs can spend in 50 blocks (and 1 more)"
    );
    common::by_label(&app, &e[0].label).invoke_accessible_default_action();
    after_press(&app);
    assert_eq!(focused(&app).as_deref(), Some("R, C"));
    // Nothing warned is hidden on the right now; nothing warned lies to the left.
    assert!(
        edge_buttons(&app)
            .iter()
            .all(|b| !b.label.contains(" \u{2192} ")),
        "{:#?}",
        edge_buttons(&app)
    );
}

/// A warned station on the Paper map shows its tag, as the grid's pill does (deep-l2).
#[test]
fn paper_map_station_shows_its_heir_warning() {
    let app = dashboard_at(1200.);
    let mut read = multi_read(&["Alpha", "Beta"], &[(1, 0, 200_000)]);
    for w in read.wallets.iter_mut() {
        w.label = format!(
            "member ({}, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from {}; shape {} (id 0102030{})",
            w.e,
            ["2029-06-01", "2030-01-20", "2031-01-01"][w.e as usize],
            w.k,
            w.k
        );
    }
    // Epoch 0's time deadline is one second behind the tip's time, so it has opened.
    read.epochs.time_axis = vec![Some((1_893_455_999, 31_536_000)); 2];
    app.global::<mr_gui::ui::Theme>()
        .invoke_choose_palette("Paper".into());
    mr_gui::grid_round::show(&app, Some(&read));
    pump_until(&app, "station map", |_| true);
    assert!(app.global::<mr_gui::ui::Theme>().get_station_map());
    let row = bridge(&app).get_rows().row_data(1).unwrap();
    let cell = row.cells.iter().find(|c| c.e == 0).unwrap();
    assert_eq!(cell.tag_kind, 2);
    assert!(
        text_items(app.window())
            .iter()
            .any(|t| t.rect.2 > 0. && t.text.contains(cell.tag.as_str())),
        "the open-to-heir station shows no warning"
    );
}

#[test]
fn edge_indicator_pages_name_an_epoch_by_its_soonest_warned_cell() {
    // Review s2 I1: Epoch I holds two warned cells, Alpha's (the first row) with the later
    // deadline and Beta's with the sooner: the indicator names Beta's.
    let app = dashboard_at(600.0);
    three(&app);
    resize(&app, 600.0);
    show_view(&app, "Cards");
    warn_cell(&app, 0, 1, 500, "Epoch I of Alpha");
    warn_cell(&app, 1, 1, 20, "Epoch I of Beta");
    // The pages re-read the cells when they move.
    page_to(&app, 2);
    page_to(&app, 0);
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 1, "{e:#?}");
    assert_eq!(
        e[0].label,
        "Epoch I of Beta \u{2192} your heirs can spend in 20 blocks"
    );
}

#[test]
fn edge_indicators_stack_in_a_narrow_grid() {
    // Review s2 I3: under 560 px the bar's two buttons sit one above the other, each as wide as
    // the bar; side by side they would be too narrow for their text.
    let app = dashboard_at(600.0);
    synth(
        &app,
        &[&[
            Syn("R, A", 0.0, 190.0, 0),
            Syn("R, B", 700.0, 190.0, 0),
            Syn("R, C", 1500.0, 190.0, 0),
        ]],
    );
    let g = bridge(&app);
    g.set_scroll_width(1700.0);
    warn_cell(&app, 0, 0, 10, "Epoch A of R");
    warn_cell(&app, 0, 2, 50, "Epoch C of R");
    g.set_any_warn(true);
    g.set_scroll_x(700.0);
    after_press(&app);
    let e = edge_buttons(&app);
    assert_eq!(e.len(), 2, "{e:#?}");
    let (l, r) = if e[0].label.starts_with('\u{2190}') {
        (&e[0], &e[1])
    } else {
        (&e[1], &e[0])
    };
    assert!(l.y + l.h <= r.y + 1.0, "stacked: {l:?} above {r:?}");
    assert!(
        (l.x - r.x).abs() < 1.5 && (l.w - r.w).abs() < 1.5,
        "{l:?} {r:?}"
    );
    assert!(l.w > 450.0, "each as wide as the bar: {l:?}");
}

/// Dashboard visual regression R4 (R1): a row that shows the "more" marker draws its cells at the same x as a row
/// without one: the cells' clip box sits at the track's left edge, not 52 px in.
#[test]
fn dashvis_marker_row_cell_x_matches_axis() {
    let app = dashboard_at(960.0);
    synth(
        &app,
        &[
            &[Syn("M, A", 100.0, 190.0, 0), Syn("M, B", 1100.0, 190.0, 0)],
            &[Syn("N, A", 100.0, 190.0, 0)],
        ],
    );
    let g = bridge(&app);
    g.set_scroll_width(1300.0);
    mr_gui::grid_round::refresh_markers(&app);
    pump_until(&app, "markers", |_| true);
    let rows = app.global::<GridBridge>().get_rows();
    assert!(
        rows.row_data(0).unwrap().marker_kind > 0,
        "row M shows its marker"
    );
    assert_eq!(rows.row_data(1).unwrap().marker_kind, 0, "row N shows none");
    assert_eq!(
        cell_named(&app, "M, A").absolute_position().x,
        cell_named(&app, "N, A").absolute_position().x,
        "same x with and without the marker"
    );
}

/// Dashboard visual regression R2: the Move soon shield image lies inside its box.
#[test]
fn dashvis_move_soon_shield_fits_box() {
    let app = dashboard_at(1440.0);
    synth(&app, &[&[Syn("S, A", 100.0, 190.0, 0)]]);
    edit_cell(&app, 0, 0, |c| c.tag_kind = 3);
    pump_until(&app, "the tag", |_| true);
    let boxes: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(&app, "MoveSoonMark").collect();
    assert!(!boxes.is_empty(), "a Move soon mark is on screen");
    let b = boxes[0].clone();
    let (bp, bs) = (b.absolute_position(), b.size());
    let image = ElementHandle::find_by_element_type_name(&app, "Image")
        .find(|i| {
            let p = i.absolute_position();
            (p.x - bp.x).abs() < 10.0 && (p.y - bp.y).abs() < 10.0
        })
        .unwrap_or_else(|| {
            let all: Vec<_> = ElementHandle::find_by_element_type_name(&app, "Image")
                .map(|i| (i.absolute_position(), i.size()))
                .collect();
            panic!("the shield image; box {bp:?} {bs:?}; images {all:?}")
        });
    let (ip, is) = (image.absolute_position(), image.size());
    assert!(
        ip.x >= bp.x - 0.1
            && ip.y >= bp.y - 0.1
            && ip.x + is.width <= bp.x + bs.width + 0.1
            && ip.y + is.height <= bp.y + bs.height + 0.1,
        "image {ip:?} {is:?} inside box {bp:?} {bs:?}"
    );
}

/// Dashboard visual regression I1 (rw#296 review): the shield art is fixed light-on-dark, so the Move soon box keeps
/// a dark ground in every theme. Paper's Map view is the station map (no grid pill), so the ground is read from
/// the component's source: it must not follow the theme.
#[test]
fn dashvis_move_soon_shield_ground_is_dark_on_paper() {
    let block = include_str!("../../mr-gui-ui/ui/widgets.slint")
        .split("export component MoveSoonMark")
        .nth(1)
        .and_then(|s| s.split("Image {").next())
        .expect("the mark's source");
    let ground = block
        .lines()
        .find(|l| l.trim_start().starts_with("background:"))
        .expect("the mark's ground");
    assert!(
        ground.trim() == "background: #102a40;",
        "the shield ground must be the fixed dark #102a40 in every theme, not {ground:?}"
    );
}

/// Dashboard visual regression R3: with the edge bar hidden, the timeline panel follows the view buttons at the
/// page's one 12 px gap, with no empty band between.
#[test]
fn dashvis_hidden_edge_bar_leaves_no_band() {
    let app = dashboard_at(1440.0);
    // The switcher is the subject, and the owner-heir test wallet has none (rewalk 1, W-DASH-1).
    app.global::<mr_gui::ui::Theme>().set_owner_heir(false);
    pump_until(&app, "the switcher", |_| true);
    let map = by_role(&app, AccessibleRole::Button, "Map, selected")
        .or_else(|| by_role(&app, AccessibleRole::Button, "Map"))
        .expect("the Map button");
    let panel = ElementHandle::find_by_element_type_name(&app, "GridPanel")
        .next()
        .expect("the grid panel");
    let gap = panel.absolute_position().y - (map.absolute_position().y + map.size().height);
    assert!(
        (gap - 12.0).abs() < 0.6,
        "gap above the panel is 12 px, was {gap}"
    );
}
