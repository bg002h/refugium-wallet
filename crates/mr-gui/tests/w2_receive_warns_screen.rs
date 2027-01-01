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
use mr_gui::ui::{AppWindow, NodeBridge, RoundBridge, Route, ShellBridge};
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
pub const CARD: &str =
    "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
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

pub(crate) fn tip_at(blocks: u64) -> serde_json::Value {
    json!({
        "chain": "signet", "blocks": blocks, "headers": blocks, "time": now(),
        "mediantime": TIP_TIME, "initialblockdownload": false, "pruned": false,
    })
}

pub(crate) fn usable(txcount: u64) -> serde_json::Value {
    json!({ "walletname": N, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": txcount })
}

/// The restore set's first exported descriptor (member (0, 0)'s receive
/// chain), and mr's address of it at index 0.
fn member00_address() -> String {
    member00_address_at(0)
}

/// [`member00_address`] at receive index `i`.
pub fn member00_address_at(i: u64) -> String {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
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
            mr_codec::export::addresses(&d[0].descriptor, [i, i], Network::Signet).unwrap()[0]
                .clone()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// A Connect that gives Synced; a Check; a run that imports to Watching; a
/// Balance read; a Receive read that finds index 0 unused at `a0`.
fn script(a0: &str) -> ScriptedCore {
    script_receive(&[(a0.to_owned(), "0.00000000")])
}

/// [`script`] with the Receive read's Core replies: for each `(address, received)` the
/// derivation of an index and its received amount, in index order.
pub fn script_receive(reads: &[(String, &str)]) -> ScriptedCore {
    script_receive_at(324_700, DESCRIPTORS, reads)
}

/// The restore set's export at `height`: how many descriptors mr gives.
pub fn descriptors_at(height: u32) -> usize {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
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
                height: Some(height),
                time: Some(TIP_TIME as u32),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            mr_codec::api::export(req, Network::Signet, &mut io)
                .result
                .unwrap()
                .1
                .len()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// [`script_receive`] with the chain at `blocks` and `n` descriptors imported.
pub fn script_receive_at(blocks: u64, n: usize, reads: &[(String, &str)]) -> ScriptedCore {
    let tip = || tip_at(blocks);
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
        serde_json::Value::Array((0..n).map(|_| json!({ "success": true })).collect()),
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
    for (a, received) in reads {
        sc.reply(Method::DeriveAddresses, json!([a]));
        sc.reply_text(Method::GetReceivedByAddress, received);
    }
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
pub(crate) const PW: &str = "correct horse";

pub(crate) fn services(dir: &std::path::Path) -> SaveServices {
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

fn receive_with_file(card_in_file: &str) -> (AppWindow, String) {
    receive_with_record(card_in_file, None)
}

/// [`receive_with_file`] with the item's step record `record` (none: a file saved before this build).
fn receive_with_record(card_in_file: &str, record: Option<Vec<u8>>) -> (AppWindow, String) {
    let a0 = member00_address();
    receive_with(card_in_file, record, None, script(&a0))
}

/// The saved file's Create item with `record` (a step record) and `walk` (the Open walk's
/// input and record bytes), the window open on it with Core answering as `sc`.
pub fn receive_with(
    card_in_file: &str,
    record: Option<Vec<u8>>,
    walk: Option<(Vec<u8>, Vec<u8>)>,
    sc: ScriptedCore,
) -> (AppWindow, String) {
    receive_with_status(card_in_file, record, walk, None, sc)
}

/// [`receive_with`] with the item's `0x0011` kits record `status` (MOH E17, E18).
pub fn receive_with_status(
    card_in_file: &str,
    record: Option<Vec<u8>>,
    walk: Option<(Vec<u8>, Vec<u8>)>,
    status: Option<Vec<u8>>,
    sc: ScriptedCore,
) -> (AppWindow, String) {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "w2_recv_{}_{}_{}_{}",
        card_in_file.len(),
        record.is_some(),
        walk.is_some(),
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
        .chain(status.into_iter().map(|data| Record {
            kind: refugium_view::saveload::format::KIND_BACKUP_STATUS,
            tier: 2,
            data,
        }))
        .chain(walk.into_iter().flat_map(|(input, rec)| {
            [
                Record {
                    kind: refugium_view::saveload::format::KIND_WALK_INPUT,
                    tier: 2,
                    data: input,
                },
                Record {
                    kind: refugium_view::saveload::format::KIND_WALK_RECORD,
                    tier: 2,
                    data: rec,
                },
            ]
        }))
        .collect(),
    )
    .unwrap();
    let a0 = member00_address();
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
    // Exercise a saved non-Map preference before opening an owner-heir wallet.
    app.global::<mr_gui::ui::Theme>()
        .set_dashboard_view("Register".into());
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

pub fn to_receive(app: &AppWindow, a0: &str) {
    to_receive_waiting(app);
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

/// The route to Watching (as `to_receive` goes) up to the dashboard, with no Receive read.
fn to_receive_waiting(app: &AppWindow) {
    pump_until(app, "Balance's read", |a| {
        idle(a)
            && a.global::<ShellBridge>().get_route() == Route::Dashboard
            && has_label(a, "Confirmed")
    });
}

#[test]
fn receive_shows_a_distinct_refresh_reason() {
    let (app, a0) = receive_with_file(CARD);
    to_receive(&app, &a0);
    let b = app.global::<mr_gui::ui::BalanceBridge>();
    let reason = "Wait until the next balance read.";
    b.set_recv_refresh_reason(reason.into());
    b.set_recv_refresh_reason_shown(true);
    assert!(common::shows_line(&app, reason));
    b.set_recv_refresh_reason_shown(false);
    assert!(!common::shows_line(&app, reason));
}
