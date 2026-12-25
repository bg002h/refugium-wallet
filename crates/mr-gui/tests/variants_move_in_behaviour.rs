//! S-8 variants move-in, window rows (design/SPEC_variants_move_in.md VM-15, plan group G): the
//! variant notice and its button on the wallet screen, step 1 of the move-in. Each test is named
//! exactly as its row. The helpers are copied from `screens_plan_behaviour.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use crate::common;

use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::has_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, mock_elapsed_time};
use mr_gui::clock::InstantClock;
use mr_gui::shell;
use mr_gui::ui::{
    AppWindow, NodeBridge, RestoreBridge, RoundBridge, Route, SaveLoadBridge, ShellBridge,
};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock as NodeClock, SystemClock};
use refugium_view::balance::FirstEpoch;
use refugium_view::fixtures;
use serde_json::json;
use slint::ComponentHandle;

const TIP_TIME: u64 = 1_790_985_704;

fn now() -> u64 {
    SystemClock.now()
}

/// A Connect that gives Synced, then one Mint tip read that passes.
fn script() -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(Method::GetBlockchainInfo, tip());
    sc
}

fn tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

/// Slint's testing backend with mock time, once per test binary.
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
        .set_size(slint::LogicalSize::new(1440.0, 2200.0));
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

/// Process the window's queued events until `cond` holds.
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

fn texts_of_all(app: &AppWindow) -> Vec<String> {
    common::text_items(app.window())
        .into_iter()
        .map(|t| t.text.to_string())
        .collect()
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

/// The restore set's export, as the real `api::export` lists it.
fn real_export() -> Vec<mr_codec::api::WatchDescriptor> {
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
            mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1
        })
        .unwrap()
        .join()
        .unwrap()
}

const MAIN_PATHS: &str = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks";
const VARIANT_PATHS: &str = "@0 any time; @1 each UTXO's confirmation + 26,280 blocks";

/// The export with wallet (0, 0)'s receive label given a 52,560-block wait and variant (0, 0, 1)'s
/// a 26,280-block wait.
fn variant_descs(real: Vec<mr_codec::api::WatchDescriptor>) -> Vec<mr_codec::api::WatchDescriptor> {
    let relabel = |label: &str, paths: &str| {
        let parts: Vec<&str> = label.split("; ").collect();
        format!("{}; {paths}; {}", parts[0], parts[parts.len() - 1])
    };
    let mut out = real;
    let v = out
        .iter()
        .position(|w| !w.change && w.label.starts_with("member (0, 1) "))
        .expect("the export lists variant (0, 0, 1)");
    out[0].label = relabel(&out[0].label.clone(), MAIN_PATHS);
    out[v].label = relabel(&out[v].label.clone(), VARIANT_PATHS);
    out
}

/// `RealApi`, with the export relabelled by [`variant_descs`].
struct VariantApi;

impl refugium_view::restore::RestoreApi for VariantApi {
    fn verify(
        &self,
        req: mr_codec::api::VerifyRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<()> {
        refugium_view::restore::RealApi.verify(req, network, io)
    }

    fn export(
        &self,
        req: mr_codec::api::ExportRequest,
        network: mr_codec::api::Network,
        io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Vec<mr_codec::api::WatchDescriptor>> {
        let mut o = refugium_view::restore::RealApi.export(req, network, io);
        if let Ok((_, d)) = &mut o.result {
            *d = variant_descs(std::mem::take(d));
        }
        o
    }
}

/// `api::first_receivable_epoch` answering `d` at `min_lead` 180 and `o` at 0; the real
/// `api::address`.
struct EpochFake {
    d: FirstEpoch,
    o: FirstEpoch,
}

impl refugium_view::balance::AddressApi for EpochFake {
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
        req: mr_codec::api::FirstReceivableEpochRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> FirstEpoch {
        if req.min_lead == 180 {
            self.d.clone()
        } else {
            self.o.clone()
        }
    }
}

/// Restore, over the script, through the inputs to step 5.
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

fn listed() -> Vec<serde_json::Value> {
    variant_descs(real_export())
        .into_iter()
        .map(|w| json!({ "desc": w.descriptor }))
        .collect()
}

/// One Balance read: 0.35 confirmed on wallet (0, 0) and 0.02 confirmed on variant (0, 0, 1).
fn script_read(sc: &ScriptedCore) {
    let descs = variant_descs(real_export());
    let v = descs
        .iter()
        .position(|w| !w.change && w.label.starts_with("member (0, 1) "))
        .unwrap();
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
            utxo(1, "0.35000000", &descs[0].descriptor, 10),
            utxo(2, "0.02000000", &descs[v].descriptor, 2)
        ),
    );
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.37000000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
}

fn stub_cells(app: &AppWindow) -> Vec<(String, ElementHandle)> {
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

fn open_first_wallet(app: &AppWindow) {
    if stub_cells(app).is_empty() {
        let marker = ElementHandle::find_by_element_type_name(app, "MoreMarker")
            .next()
            .expect("a cell or the marker");
        marker.invoke_accessible_default_action();
        pump_until(app, "the marker", |_| true);
        mock_elapsed_time(Duration::from_millis(1));
        pump_until(app, "the marker's focus", |_| true);
    }
    let (_, cell) = stub_cells(app).into_iter().next().expect("a cell");
    cell.invoke_accessible_default_action();
    pump_until(app, "the wallet", |_| true);
    assert_eq!(route(app), Route::Wallet);
}

/// The dashboard of the card with a variant holding coins, then wallet (0, 0) opened.
fn variant_wallet() -> AppWindow {
    variant_wallet_with(FirstEpoch::Epoch(0), FirstEpoch::Epoch(0))
}

/// As [`variant_wallet`], with the card's d(k) and o(k) given.
fn variant_wallet_with(d: FirstEpoch, o: FirstEpoch) -> AppWindow {
    let sc = script();
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": listed() }),
    );
    mr_gui::restore_round::set_test_api(Some(Arc::new(VariantApi)));
    mr_gui::balance_round::set_test_api(Some(Arc::new(EpochFake { d, o })));
    let app = restore_step5(&sc);
    mr_gui::restore_round::set_test_api(None);
    mr_gui::balance_round::set_test_api(None);
    press(&app, "Check");
    settle(&app);
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && a.global::<RestoreBridge>().get_s6_kind() == 4
    });
    script_read(&sc);
    press(&app, "Open your Refugium");
    pump_until(&app, "the read", |a| idle(a) && has_label(a, "Confirmed"));
    open_first_wallet(&app);
    app
}

const HEADING: &str = "This epoch also holds 0.02000000 sBTC in Variant 1, 26,280-block wait (164 to 201 days), which this version does not show";

/// VM-5, VM-6 (window): the button opens step 1; the crumb and stepper; Cancel and Esc return to
/// wallet (k, e) and keep nothing.
#[test]
fn vm_gui_button_opens_step1() {
    use slint::Model as _;
    let app = variant_wallet();
    app.global::<mr_gui::ui::BalanceBridge>()
        .invoke_variant_move_in(-1);
    assert_ne!(
        app.global::<mr_gui::ui::ActionBridge>()
            .get_title()
            .as_str(),
        "Move them into this wallet"
    );
    assert_eq!(
        route(&app),
        Route::Wallet,
        "negative slot must never pick variant 1"
    );
    let b = by_role(&app, AccessibleRole::Button, "Move them into this wallet")
        .expect("no Move them into this wallet button");
    assert!(b.accessible_enabled().unwrap_or(false), "the button is on");
    b.invoke_accessible_default_action();
    pump_until(&app, "step 1", |a| route(a) != Route::Wallet);
    let crumb: Vec<String> = app
        .global::<ShellBridge>()
        .get_crumb()
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        crumb.last().map(String::as_str),
        Some("Move them into this wallet")
    );
    assert_eq!(crumb[crumb.len() - 2], "Origin");
    let a = app.global::<mr_gui::ui::ActionBridge>();
    assert_eq!(a.get_title().as_str(), "Move them into this wallet");
    assert_eq!(a.get_stepper().as_str(), "Step 1 of 2: What changes");
    // Plan leg: a typed rate and Cancel keep nothing.
    by_role(&app, AccessibleRole::TextInput, "Fee rate")
        .expect("the Fee rate field")
        .set_accessible_value("1.5");
    pump_until(&app, "the rate", |_| true);
    // Cancel returns to wallet (k, e).
    press(&app, "Cancel");
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
    press(&app, "Move them into this wallet");
    pump_until(&app, "step 1", |a| route(a) != Route::Wallet);
    assert_eq!(a.get_fee().as_str(), "", "the fee rate is empty again");
    // Esc returns to the wallet.
    common::press(app.window(), slint::platform::Key::Escape);
    pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
}

/// A slot no variant has opens an empty step 1: neither variant 1 nor the action opened before.
#[test]
fn vm_gui_a_slot_no_variant_has_opens_nothing() {
    use mr_gui::ui::{ActionBridge, BalanceBridge};
    let app = variant_wallet();
    let b = app.global::<BalanceBridge>();
    for slot in [0, -1, i32::MIN, i32::MAX] {
        for before in ["a move", "variant 1"] {
            if before == "a move" {
                b.invoke_action_opened(1);
            } else {
                b.invoke_variant_move_in(1);
            }
            let has_view = || app.global::<ActionBridge>().get_has_view();
            assert!(has_view(), "{before} opens");
            b.invoke_variant_move_in(slot);
            assert!(!has_view(), "slot {slot} shows {before}");
        }
    }
}

/// VM-4 (window): the notice's heading and body are on the wallet screen under the header.
#[test]
fn vm_gui_notice_shown() {
    let app = variant_wallet();
    let b = by_role(&app, AccessibleRole::Button, "Move them into this wallet")
        .expect("no Move them into this wallet button");
    drop(b);
    let texts = texts_of_all(&app);
    assert!(texts.iter().any(|t| t == HEADING), "{texts:?}");
    assert!(
        texts.iter().any(|t| t.starts_with(
            "A variant is a copy of this wallet with a different wait. This one waits 26,280 blocks (164 to 201 days), not 52,560 blocks (328 to 402 days)"
        )),
        "{texts:?}"
    );
}

/// VM-5 order 3 (window): o(k) refused while e is below d(k): the button is drawn and is off.
#[test]
fn vm_gui_button_off_o_refused() {
    let app = variant_wallet_with(
        FirstEpoch::Epoch(2),
        FirstEpoch::Refused("mr: no".to_owned()),
    );
    let b = by_role(&app, AccessibleRole::Button, "Move them into this wallet")
        .expect("no Move them into this wallet button");
    assert!(!b.accessible_enabled().unwrap_or(true), "the button is off");
}
