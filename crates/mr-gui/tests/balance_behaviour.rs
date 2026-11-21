//! Plan lane D23, D23-6, `balance_behaviour.rs`: the round's Balance and
//! Receive screens (UI §12.2) on Slint's testing backend with mock time,
//! over a scripted Core (plan "Test seams") and the real `api::address`:
//! Receive's "Copy" and the clipboard rule (RCV-6; §8 step 9: excluded from
//! clipboard history, cleared after 60 seconds). The clipboard is a
//! recording fake given to the round's fields (FOLLOWUPS gui-plan-d23-r2
//! build M-5), its clear on the mock time.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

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
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const TIP_TIME: u64 = 1_790_985_704;
const N: &str = "watch-2137a84b";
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
    let app = AppWindow::new().unwrap();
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
    pump_until(&app, "Watching", |a| idle(a) && has_label(a, "Watching"));

    // Step 6's Open your Refugium opens the dashboard, which reads; its Receive opens
    // Receive, which reads: Address ready.
    press(&app, "Open your Refugium");
    pump_until(&app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
    // The script's read finds no funds: the one row (a refuge and epoch) is
    // folded, with its title line.
    press(&app, "Show epochs with no funds (1)");
    pump_until(&app, "Balance title line", |a| {
        idle(a) && has_label(a, "Owner and heir or emergency key, Origin epoch")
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
