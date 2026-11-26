//! W2-V-07 on screen (TRACE row `w2_receive_warns`, wiring leg): a saved finished setup of the
//! open file whose card is the one Receive reads, with plate D still `verified no`, shows the
//! warning above the address. Fixture `receive-draft.json`: the draft of `w2_sitting.rs`'s
//! `w2_receive_warns` (example, hand-back with key D `verified no`).
//! Plan lane D23, D23-6, `balance_behaviour.rs`: the round's Balance and
//! Receive screens (UI §12.2) on Slint's testing backend with mock time,
//! over a scripted Core (plan "Test seams") and the real `api::address`:
//! Receive's "Copy" and the clipboard rule (RCV-6; §8 step 9: excluded from
//! clipboard history, cleared after 60 seconds). The clipboard is a
//! recording fake given to the round's fields (FOLLOWUPS gui-plan-d23-r2
//! build M-5), its clear on the mock time.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::rc::Rc;
use std::time::{Duration, Instant};

use common::has_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RestoreBridge, RoundBridge, Route, ShellBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use refugium_view::restore::scan_record::ConfigEnv;
use refugium_view::saveload::file::{Clock as SaveClock, OpenFile, OsRandom, SaveServices, StdOps};
use refugium_view::saveload::format::{
    KIND_CARD_DIGEST, KIND_CARD_TEXT, KIND_CREATE_DRAFT, KIND_NAME, KIND_PLATE, KIND_SEAT_CHECK,
    KdfParams, Password, Record,
};
use serde_json::json;
use slint::ComponentHandle;
use std::sync::Arc;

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

struct FixedClock;
impl SaveClock for FixedClock {
    fn now_secs(&self) -> u64 {
        1_000
    }
}
const PW: &str = "correct horse";

fn services(dir: &std::path::Path) -> SaveServices {
    let home = dir.join("home").to_string_lossy().into_owned();
    let cfg = dir.join("cfg").to_string_lossy().into_owned();
    SaveServices {
        clock: Arc::new(FixedClock),
        ops: Arc::new(StdOps),
        kdf: KdfParams::TEST,
        random: Arc::new(OsRandom),
        env: ConfigEnv {
            xdg_config_home: Some(cfg.clone()),
            home: Some(home),
            appdata: Some(cfg),
        },
    }
}

fn field(app: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(app, label)
        .next()
        .unwrap_or_else(|| panic!("no field {label}"))
}

const WARN: &str = "Plate SEED D is not yet checked; Carol can check it with mr-sitting verify.";

/// A step record that shows steps 6 to 9 all done (C9-8 item 6), so Receive does not wait.
fn done_step_record() -> Vec<u8> {
    use refugium_view::create::late::{SpotBlock, StepRecord};
    let block = SpotBlock {
        ranges: vec![(1, 4)],
        typed: vec!["abcd".to_owned()],
        misses: vec![0],
        state: Vec::new(),
        whole_typed: String::new(),
        whole: refugium_view::create::late::WholeState::Open,
        matched: true,
    };
    StepRecord {
        engraved: vec![(0, CARD.to_owned())],
        closing: vec!["a line".to_owned()],
        spot: vec![(0, CARD.to_owned(), block)],
        k: 0,
        e: Some(0),
        tip: Some((324_700, TIP_TIME)),
        seats: vec![Some("registered".to_owned()); 2],
        first_address: true,
        live: true,
        done: [true; 4],
        misengraved: Vec::new(),
        seeds: Vec::new(),
        md1: false,
        end: None,
        card_checked: true,
    }
    .to_bytes()
}

fn receive_with_file(card_in_file: &str) -> (AppWindow, String) {
    receive_with_record(card_in_file, Some(done_step_record()))
}

/// [`receive_with_file`] with the item's step record `record` (none: a file saved before this build).
fn receive_with_record(card_in_file: &str, record: Option<Vec<u8>>) -> (AppWindow, String) {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "w2_recv_{}_{}_{}",
        card_in_file.len(),
        record.is_some(),
        std::thread::current()
            .name()
            .unwrap_or("t")
            .replace("::", "_")
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("home")).unwrap();
    std::fs::create_dir_all(dir.join("cfg")).unwrap();
    let svc = services(&dir);
    let path = dir.join("home").join("minted.dat");
    let draft = include_bytes!("fixtures/w2/receive-draft.json").to_vec();
    OpenFile::create(
        &svc,
        &path,
        Password::new(PW),
        3,
        vec![
            Record {
                kind: KIND_CARD_TEXT,
                tier: 2,
                data: card_in_file.as_bytes().to_vec(),
            },
            Record {
                kind: KIND_CREATE_DRAFT,
                tier: 2,
                data: draft,
            },
            Record {
                kind: KIND_NAME,
                tier: 1,
                data: b"Minted".to_vec(),
            },
            Record {
                kind: KIND_CARD_DIGEST,
                tier: 2,
                data: Vec::new(),
            },
            Record {
                kind: KIND_PLATE,
                tier: 1,
                data: format!("@0={PLATE0}").into_bytes(),
            },
            Record {
                kind: KIND_PLATE,
                tier: 1,
                data: format!("@1={PLATE1}").into_bytes(),
            },
            Record {
                kind: KIND_SEAT_CHECK,
                tier: 1,
                data: SC0.as_bytes().to_vec(),
            },
            Record {
                kind: KIND_SEAT_CHECK,
                tier: 1,
                data: SC1.as_bytes().to_vec(),
            },
        ]
        .into_iter()
        .chain(record.map(|data| Record {
            kind: refugium_view::saveload::format::KIND_STEP_RECORD,
            tier: 2,
            data,
        }))
        .collect(),
    )
    .unwrap();
    let a0 = member00_address();
    let sc = script(&a0);
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    let installed = shell::install_round(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(TestClock::default()),
    );
    installed.create.set_services(svc);
    std::mem::forget(installed);
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    press(&app, "Open saved work");
    field(&app, "Open from").set_accessible_value(path.display().to_string());
    field(&app, "Password, hidden").set_accessible_value(PW);
    common::press_id(&app, "SlOpenDialog::open-button");
    for _ in 0..300 {
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    (app, a0)
}

fn to_receive(app: &AppWindow, a0: &str) {
    assert_eq!(
        app.global::<ShellBridge>().get_route(),
        Route::Dashboard,
        "the setup item lands on the dashboard (SP-4 item 2)"
    );
    press(app, refugium_view::balance::ENTER_RESTORE_LABEL);
    pump_until(app, "T-EN-02", idle);
    assert_eq!(
        app.global::<ShellBridge>().get_route(),
        Route::Restore,
        "T-EN-02 opens Restore"
    );
    let b = app.global::<RestoreBridge>();
    assert!(b.invoke_open_step(5));
    press(app, "Check");
    pump_until(app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    press(app, "Watch this Refugium");
    pump_until(app, "Watching", |a| idle(a) && has_label(a, "Watching"));
    press(app, "Open your Refugium");
    pump_until(app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
    press(app, "Receive");
    let want = a0.to_owned();
    pump_until(app, "Receive's read", move |a| {
        idle(a) && has_label(a, &want)
    });
}

#[test]
fn w2_receive_warns_on_screen() {
    let (app, a0) = receive_with_file(CARD);
    to_receive(&app, &a0);
    assert!(common::shows_line(&app, WARN), "no W2-V-07 line on Receive");
    // C9-8 item 6: with step 9 done in the record the rule has ended, so Receive is on.
    assert!(
        app.global::<mr_gui::ui::BalanceBridge>()
            .get_header_receive_enabled()
    );
}

const WAITS: &str = "Finish First address first.";

/// C9-8 item 6: with the file's step record at step 8 done and step 9 not done, Receive here is
/// disabled with T-CE-40, the sidebar Receive too; a record with step 9 done enables both.
#[test]
fn c69_receive_waits_for_step9() {
    use refugium_view::create::late::StepRecord;
    let mut rec = StepRecord::from_bytes(&done_step_record()).unwrap();
    rec.first_address = false;
    let (app, a0) = receive_with_record(CARD, Some(rec.to_bytes()));
    to_receive_waiting(&app);
    assert!(
        !app.global::<mr_gui::ui::BalanceBridge>()
            .get_header_receive_enabled(),
        "the sidebar Receive waits"
    );
    assert_eq!(
        app.global::<mr_gui::ui::BalanceBridge>()
            .get_header_receive_reason()
            .as_str(),
        WAITS
    );
    assert!(
        !app.global::<mr_gui::ui::BalanceBridge>()
            .get_recv_refresh_enabled(),
        "Receive here waits"
    );
    assert_eq!(
        app.global::<mr_gui::ui::BalanceBridge>()
            .get_recv_refresh_reason()
            .as_str(),
        WAITS
    );
    drop(a0);
}

/// C9-8 item 6: a finished setup saved before this build (no step record) counts as step 9 not done.
#[test]
fn c69_receive_waits_legacy() {
    let (app, _a0) = receive_with_record(CARD, None);
    to_receive_waiting(&app);
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    assert!(!b.get_header_receive_enabled());
    assert_eq!(b.get_header_receive_reason().as_str(), WAITS);
    assert!(!b.get_recv_refresh_enabled());
}

/// The route to Watching (as `to_receive` goes) up to the dashboard, with no Receive read.
fn to_receive_waiting(app: &AppWindow) {
    assert_eq!(app.global::<ShellBridge>().get_route(), Route::Dashboard);
    press(app, refugium_view::balance::ENTER_RESTORE_LABEL);
    pump_until(app, "T-EN-02", idle);
    let b = app.global::<RestoreBridge>();
    assert!(b.invoke_open_step(5));
    press(app, "Check");
    pump_until(app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    press(app, "Watch this Refugium");
    pump_until(app, "Watching", |a| idle(a) && has_label(a, "Watching"));
    press(app, "Open your Refugium");
    pump_until(app, "Balance's read", |a| {
        idle(a) && has_label(a, "Confirmed")
    });
}
