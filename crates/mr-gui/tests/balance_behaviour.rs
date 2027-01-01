//! Plan lane D23, D23-6, `balance_behaviour.rs`: the round's Balance and
//! Receive screens (UI §12.2) on Slint's testing backend with mock time,
//! over a scripted Core (plan "Test seams") and the real `api::address`:
//! Receive's "Copy" and the clipboard rule (RCV-6; §8 step 9: excluded from
//! clipboard history, cleared after 60 seconds). The clipboard is a
//! recording fake given to the round's fields (FOLLOWUPS gui-plan-d23-r2
//! build M-5), its clear on the mock time.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::{by_label, has_label};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::clipboard::Clipboard;
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RestoreBridge, RoundBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::ComponentHandle;

/// The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.3).
const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const PLATE0: &str = "mk1pppf4dpqpcq42f5mzjdx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7rpmzutcucy57627 mk1pppf4dppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5s56ks9yxxaz0jljm740axm";
const PLATE1: &str = "mk1ppr2dfpqpcq42f5mz3wn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jeqvfch5jppuc9sa mk1ppr2dfpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv334x5muqca7p029q7sl32fe";
const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const TIP_TIME: u64 = 1_790_985_704;
const N: &str = "watch-52f7710e";
/// The restore set's export at the scripted tip: mr 922027fe gives 34.
const DESCRIPTORS: usize = 34;

fn now() -> u64 {
    SystemClock.now()
}

fn tip() -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": 324_700, "headers": 324_700, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

fn usable(txcount: u64) -> serde_json::Value {
    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": txcount })
}

/// The restore set's first exported descriptor (member (0, 0)'s receive
/// chain), and mr's address of it at index 0.
fn member00_address() -> String {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![CARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(SC0).unwrap(),
                        mr_codec::seatcheck::parse(SC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(TIP_TIME as u32),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let d = mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1;
            mr_codec::export::addresses(&d[0].descriptor, [0, 0], Network::Signet).unwrap()[0]
                .clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// A Connect that gives Synced; a Check; a run that imports to Watching; a
/// Balance read; a Receive read that finds index 0 unused at `a0`.
fn script(a0: &str) -> ScriptedCore {
    let sc = ScriptedCore::new().synced(now());
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::ListWallets, json!([N]));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": N, "descriptors": [] }),
    );
    common::start_block(&sc);
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply(
        Method::ImportDescriptors,
        serde_json::Value::Array(
            (0..DESCRIPTORS)
                .map(|_| json!({ "success": true }))
                .collect(),
        ),
    );
    sc.reply(Method::GetWalletInfo, usable(0));
    common::observe_empty(&sc);
    // Balance read.
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply_text(Method::ListUnspent, "[]");
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00000000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
    // Receive read.
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::DeriveAddresses, json!([a0]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    sc
}

/// A clipboard that records what the round's widgets do with it.
#[derive(Clone, Default)]
struct Recording {
    held: Rc<RefCell<Option<String>>>,
    /// Each text put on it, and whether it was excluded from history.
    sets: Rc<RefCell<Vec<(String, bool)>>>,
}

impl Clipboard for Recording {
    fn text(&self) -> Option<String> {
        self.held.borrow().clone()
    }
    fn set_text(&self, text: &str) {
        *self.held.borrow_mut() = Some(text.to_owned());
        self.sets.borrow_mut().push((text.to_owned(), false));
    }
    fn set_text_excluded(&self, text: &str) {
        *self.held.borrow_mut() = Some(text.to_owned());
        self.sets.borrow_mut().push((text.to_owned(), true));
    }
    fn clear(&self) {
        *self.held.borrow_mut() = None;
    }
}

/// A monotonic clock the test moves by hand ("Test seams", *Clocks*).
#[derive(Clone, Default)]
struct TestClock(Rc<std::cell::Cell<Duration>>);

impl mr_gui::clock::MonotonicClock for TestClock {
    fn since_start(&self) -> Duration {
        self.0.get()
    }
}

/// Process the window's queued events until `cond` holds (the testing
/// backend's mock time runs no timer by itself).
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
    !a.global::<NodeBridge>().get_job_running() && a.global::<RoundBridge>().get_mr_running() == 0
}

fn by_role(app: &AppWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(app, label).find(|e| e.accessible_role() == Some(role))
}

fn press(app: &AppWindow, label: &str) {
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

/// The restore set typed into steps 2 to 4.
fn fill_restore_set(b: &RestoreBridge) {
    b.invoke_edit_card(CARD.into());
    let i = b.invoke_add_plate();
    b.invoke_edit_plate(i, format!("@0={PLATE0}").into());
    let j = b.invoke_add_plate();
    b.invoke_edit_plate(j, format!("@1={PLATE1}").into());
    let k = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(k, SC0.into());
    let l = b.invoke_add_seat_check();
    b.invoke_edit_seat_check(l, SC1.into());
}

#[test]
fn receive_copy_clipboard_rule() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let a0 = member00_address();
    let sc = script(&a0);
    crate::common::redirect_config_env();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(TestClock::default()),
    ));
    let clip = Recording::default();
    mr_gui::round_fields::install(&app, Rc::new(clip.clone()));
    app.show().unwrap();

    // Restore to Watching.
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    press(&app, "Check");
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| idle(a) && has_label(a, "Watching"));

    // Step 6's Open your Refugium opens the dashboard, which reads; its Receive opens
    // Receive, which reads: Address ready.
    press(&app, "Open your Refugium");
    pump_until(&app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
    press(&app, "Receive");
    let want = a0.clone();
    pump_until(&app, "Receive's read", move |a| {
        idle(a) && has_label(a, &want)
    });

    // Copy: on the clipboard, excluded from history.
    press(&app, "Copy");
    assert_eq!(
        clip.sets.borrow().last(),
        Some(&(a0.clone(), true)),
        "the address, excluded from clipboard history"
    );
    assert_eq!(clip.text().as_deref(), Some(a0.as_str()));
    // Cleared after 60 seconds (the mock time fires the clear).
    i_slint_backend_testing::mock_elapsed_time(Duration::from_secs(59));
    assert_eq!(
        clip.text().as_deref(),
        Some(a0.as_str()),
        "not before 60 seconds"
    );
    i_slint_backend_testing::mock_elapsed_time(Duration::from_secs(1));
    assert_eq!(clip.text(), None, "cleared after 60 seconds");
}

// ---- RW-2 group D on screen: Receive after the import (spec 3.3.8; PLAN RW-16) ----------

/// OP-RCV-NONE under the walk's refuge `Savings` (`common::walk_test_input`).
const RCV_NONE: &str = "Only the first address is shown: no signing device is registered for Savings yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices.";

/// Receive of a saved Create item with `walk` and index 0 already paid: the address shown.
pub(crate) fn receive_paid_zero(walk: Option<(Vec<u8>, Vec<u8>)>) -> (AppWindow, String, String) {
    use crate::w2_receive_warns_screen as w2;
    let a0 = w2::member00_address_at(0);
    let a1 = w2::member00_address_at(1);
    let sc = w2::script_receive(&[(a0.clone(), "0.00100000"), (a1.clone(), "0.00000000")]);
    let (app, _) = w2::receive_with(w2::CARD, None, walk, sc);
    pump_until(&app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
    press(&app, "Receive");
    let (w0, w1) = (a0.clone(), a1.clone());
    pump_until(&app, "Receive's read", move |a| {
        idle(a) && (has_label(a, &w0) || has_label(a, &w1))
    });
    (app, a0, a1)
}

/// The Balance screen of a saved Create item with the kits record `status`, after its read.
pub(crate) fn balance_with_status(status: Vec<u8>) -> AppWindow {
    use crate::w2_receive_warns_screen as w2;
    let a0 = w2::member00_address_at(0);
    let a1 = w2::member00_address_at(1);
    let sc = w2::script_receive(&[(a0, "0.00100000"), (a1, "0.00000000")]);
    let (app, _) = w2::receive_with_status(w2::CARD, None, None, Some(status), sc);
    pump_until(&app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
    app
}

/// Right after an import no device is registered: Receive shows index 0 only, though index 0
/// has been paid, with OP-RCV-NONE (D8, D9).
#[test]
fn rw2_receive_after_import_shows_index_zero_only_with_the_note() {
    let walk = refugium_view::create::walk::Walk::new(common::walk_test_input());
    let (app, a0, a1) = receive_paid_zero(Some(common::walk_bytes(&walk)));
    assert!(has_label(&app, &a0), "index 0 is shown");
    assert!(!has_label(&app, &a1), "index 1 is not offered");
    assert!(common::shows_line(&app, RCV_NONE), "OP-RCV-NONE is shown");
}

/// Once the walk counted a seed the limit lifts: the next unused address (index 1) is offered
/// and no note shows.
#[test]
fn rw2_receive_after_a_count_offers_the_next_address() {
    let mut walk = refugium_view::create::walk::Walk::new(common::walk_test_input());
    assert!(walk.answer_fp('A', true).is_none());
    assert!(walk.answer_addr('A', 0, true).is_some());
    assert!(walk.limit_lifted(0));
    let (app, a0, a1) = receive_paid_zero(Some(common::walk_bytes(&walk)));
    assert!(has_label(&app, &a1), "index 1 is offered once lifted");
    assert!(!has_label(&app, &a0));
    assert!(!common::shows_line(&app, RCV_NONE));
}

/// A Create item whose walk record does not read fails closed: index 0 only, OP-RCV-NONE.
#[test]
fn rw2_receive_unreadable_walk_fails_closed() {
    let (app, a0, a1) = receive_paid_zero(Some((b"bad".to_vec(), b"bad".to_vec())));
    assert!(has_label(&app, &a0), "index 0 is shown");
    assert!(!has_label(&app, &a1), "index 1 is not offered");
    assert!(
        common::shows_line(
            &app,
            "Only the first address is shown: no signing device is registered for this refuge yet, and spending from it needs registered devices that can complete one of its spending paths. Register them under Signing devices."
        ),
        "OP-RCV-NONE with the refuge named generally"
    );
}

/// The address API of a wallet whose deposit epoch is 1: mr answers epoch 1 as the first
/// receivable one and hands out a fixed address at index 0 and another at index 1.
pub(crate) struct EpochOne;

/// A chain height at which the restore set exports its epoch 1 wallets.
pub(crate) const HEIGHT: u32 = 1_260_001;

pub(crate) const EPOCH_ONE_ADDRESS_0: &str = "tb1qrw2epochonefixtureaddress0000000000000";
pub(crate) const EPOCH_ONE_ADDRESS_1: &str = "tb1qrw2epochonefixtureaddress1111111111111";

impl refugium_view::balance::AddressApi for EpochOne {
    fn address(
        &self,
        req: mr_codec::api::AddressRequest,
        _network: mr_codec::api::Network,
        _io: &mut dyn mr_codec::api::Io,
    ) -> mr_codec::api::Outcome<Option<String>> {
        mr_codec::api::Outcome {
            report: mr_codec::api::Report::default(),
            result: Ok((
                0,
                Some(
                    if req.index == 0 {
                        EPOCH_ONE_ADDRESS_0
                    } else {
                        EPOCH_ONE_ADDRESS_1
                    }
                    .to_owned(),
                ),
            )),
        }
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

/// Receive of wallet (0, 1), a wallet at epoch 1 whose walk (refuge at epoch 1) is lifted: the
/// limit hook is asked about the wallet's own epoch (spec 3.3.8, D8), so no note shows and the
/// address is handed out. Passing 0 for the epoch would fail it closed (OP-RCV-NONE).
#[test]
fn rw2_receive_asks_the_limit_at_the_wallet_epoch() {
    use crate::w2_receive_warns_screen as w2;
    let mut input = common::walk_test_input();
    input.refuges[0].epoch = 1;
    let mut walk = refugium_view::create::walk::Walk::new(input);
    assert!(walk.answer_fp('A', true).is_none());
    assert!(walk.answer_addr('A', 0, true).is_some());
    assert!(walk.limit_lifted(0));
    let n = w2::descriptors_at(HEIGHT);
    let sc = w2::script_receive_at(
        u64::from(HEIGHT),
        n,
        &[
            (EPOCH_ONE_ADDRESS_0.to_owned(), "0.00100000"),
            (EPOCH_ONE_ADDRESS_1.to_owned(), "0.00000000"),
        ],
    );
    mr_gui::balance_round::set_test_api(Some(std::sync::Arc::new(EpochOne)));
    let (app, _) = w2::receive_with(w2::CARD, None, Some(common::walk_bytes(&walk)), sc);
    mr_gui::balance_round::set_test_api(None);
    pump_until(&app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
    press(&app, "Receive");
    pump_until(&app, "picker", |a| {
        a.global::<mr_gui::ui::BalanceBridge>().get_picker_open()
    });
    let row = ElementHandle::find_by_element_type_name(&app, "PickerRowButton")
        .filter(|r| r.accessible_enabled() == Some(true))
        .min_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y))
        .unwrap();
    row.invoke_accessible_default_action();
    pump_until(&app, "Receive's read", |a| {
        idle(a) && (has_label(a, EPOCH_ONE_ADDRESS_0) || has_label(a, EPOCH_ONE_ADDRESS_1))
    });
    assert!(
        has_label(&app, EPOCH_ONE_ADDRESS_1),
        "index 1 is offered once the walk's limit lifts"
    );
    assert!(
        !common::shows_line(&app, RCV_NONE),
        "the walk lifted at epoch 1 limits nothing at wallet epoch 1"
    );
}
