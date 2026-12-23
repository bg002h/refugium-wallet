//! Plan lane D23, D23-7, `send_behaviour.rs` (a row the implementer added;
//! the plan's D23-7 rows are refugium-view's): the round's Send screen (UI
//! §12.3) on Slint's testing backend, over a scripted Core (plan "Test
//! seams") and the real `api::address`: Balance's Send opens Send with no
//! Core call (MD24-10), From, Pay to, Amount and Fee rate reach the model,
//! "Build PSBT" runs one Build, its Review shows, and "Save unsigned PSBT…"
//! writes the PSBT's bytes through the in-app save dialog (PMD-4).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::common;

use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use common::by_label;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
use mr_gui::shell;
use mr_gui::ui::{AppWindow, NodeBridge, RestoreBridge, RoundBridge, SendBridge};
use refugium_node::core::Method;
use refugium_node::fake::ScriptedCore;
use refugium_node::node::{Clock, SystemClock};
use refugium_view::fixtures;
use serde_json::json;
use slint::{ComponentHandle, Model};

/// The restore set (mnemonic-refugium `design/SPEC_mr_codec_api.md` §8.3).
const CARD: &str = "mr1ppgpq30xqqzpgyy0l27ejqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmk8ftvxvvlyll7l";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "52f7710efc8c50c5:@0=sc:c0f3-5a95-fdc4-ec4b-442a-5ae6-1848-91e8";
const SC1: &str = "52f7710efc8c50c5:@1=sc:c6f0-01a3-fdf9-223b-2add-585d-e558-1757";
const TIP_TIME: u64 = 1_790_985_704;
const N: &str = "watch-52f7710e";
/// The restore set's export at the scripted tip: mr 922027fe gives 34.
const DESCRIPTORS: usize = 34;
/// BIP 173's testnet example (a signet address).
const PAY: &str = "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx";
/// mr's change address at index 0 of the restore set (member (0, 0)'s change chain): the PSBT
/// bytes pay it, so the scripted Build asserts the export gives it.
const CHANGE0: &str = "tb1q5nr3sedf2y56hzvylf9kcrgdnyg0hzgtgeqel2nl3ttvn4qxa77saxhleq";
/// The PSBT `walletcreatefundedpsbt` gives, in base64 (bug hunt fix review r3 F1: Build checks the
/// bytes): a real BIP 174 PSBT spending (txid 1, vout 0) and (txid 2, vout 0), each input's
/// `witness_utxo` at its `listunspent` amount (150,000 and 50,000 sat), paying [`PAY`] 150,000 sat
/// and the change address [`CHANGE0`] 49,859 sat. Generated once with `bitcoin` 0.32 (the shape of
/// refugium-view's `send_support::psbt_bytes`).
const PSBT_B64: &str = "cHNidP8BAKYCAAAAAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD9////AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP3///8C8EkCAAAAAAAWABR1HnboGZGW1FSUHEXRs6Mj8UM71sPCAAAAAAAAIgAgpMcYZalRKauJhPpLbA0NmRD7iQtGQZ+qf4rWydQG770AAAAAAAEBK/BJAgAAAAAAIgAgBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcAAQErUMMAAAAAAAAiACAHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwAAAA==";
/// [`PSBT_B64`]'s bytes (what Save writes).
const PSBT_BYTES: &[u8] = &[
    112, 115, 98, 116, 255, 1, 0, 166, 2, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 253, 255, 255, 255, 2, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 253, 255, 255, 255, 2, 240, 73, 2, 0, 0, 0, 0, 0, 22, 0, 20, 117, 30, 118, 232, 25, 145,
    150, 212, 84, 148, 28, 69, 209, 179, 163, 35, 241, 67, 59, 214, 195, 194, 0, 0, 0, 0, 0, 0, 34,
    0, 32, 164, 199, 24, 101, 169, 81, 41, 171, 137, 132, 250, 75, 108, 13, 13, 153, 16, 251, 137,
    11, 70, 65, 159, 170, 127, 138, 214, 201, 212, 6, 239, 189, 0, 0, 0, 0, 0, 1, 1, 43, 240, 73,
    2, 0, 0, 0, 0, 0, 34, 0, 32, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 0, 1, 1, 43, 80, 195, 0, 0, 0, 0, 0, 0, 34, 0, 32, 7, 7, 7, 7, 7,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 0, 0, 0,
];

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

/// The restore set's export: (member (0, 0)'s receive descriptor, its
/// change descriptor, mr's change address at index 0, member (0, 0)'s
/// label).
fn export() -> (String, String, String, String) {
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
            let change = mr_codec::export::addresses(&d[1].descriptor, [0, 0], Network::Signet)
                .unwrap()[0]
                .clone();
            (
                d[0].descriptor.clone(),
                d[1].descriptor.clone(),
                change,
                d[0].label.clone(),
            )
        })
        .unwrap()
        .join()
        .unwrap()
}

fn utxo(n: u64, amount: &str, parent: &str) -> String {
    format!(
        "{{\"txid\": \"{n:064x}\", \"vout\": 0, \"address\": \"tb1qx\", \"amount\": {amount}, \
         \"confirmations\": 2, \"spendable\": false, \"solvable\": true, \
         \"scriptPubKey\": \"00200707070707070707070707070707070707070707070707070707070707070707\", \"parent_descs\": [{}], \"safe\": true}}",
        json!(parent)
    )
}

/// A Connect that gives Synced; a Check; a run that imports to Watching; a
/// Balance read finding 0.00200000 sBTC on member (0, 0); then a Build.
fn script(r: &str, c: &str, change: &str) -> ScriptedCore {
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
    let unspent = format!(
        "[{}, {}]",
        utxo(1, "0.00150000", r),
        utxo(2, "0.00050000", c)
    );
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(Method::GetWalletInfo, usable(0));
    sc.reply_text(Method::ListUnspent, &unspent);
    sc.reply_text(
        Method::GetBalances,
        "{\"mine\": {\"trusted\": 0.00200000, \"untrusted_pending\": 0.00000000, \"immature\": 0.00000000}}",
    );
    // The Build.
    assert_eq!(change, CHANGE0, "the change address PSBT_B64 pays");
    sc.reply(Method::GetBlockchainInfo, tip());
    sc.reply(
        Method::ValidateAddress,
        json!({ "isvalid": true, "address": PAY }),
    );
    sc.reply(
        Method::GetAddressInfo,
        json!({ "address": PAY, "ismine": false }),
    );
    sc.reply(Method::DeriveAddresses, json!([change]));
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    sc.reply_text(Method::ListUnspent, &unspent);
    sc.reply_text(
        Method::WalletCreateFundedPsbt,
        &format!("{{\"psbt\": \"{PSBT_B64}\", \"fee\": 0.00000141, \"changepos\": 1}}"),
    );
    sc.reply_text(
        Method::DecodePsbt,
        &format!(
            "{{\"tx\": {{\"vin\": [{{\"txid\": \"{:064x}\", \"vout\": 0}}, {{\"txid\": \"{:064x}\", \"vout\": 0}}], \"vout\": [\
             {{\"value\": 0.00150000, \"n\": 0, \"scriptPubKey\": {{\"address\": \"{PAY}\"}}}}, \
             {{\"value\": 0.00049859, \"n\": 1, \"scriptPubKey\": {{\"address\": \"{change}\"}}}}]}}, \
             \"inputs\": [{{\"witness_utxo\": {{\"amount\": 0.00150000}}}}, \
             {{\"witness_utxo\": {{\"amount\": 0.00050000}}}}], \"fee\": 0.00000141}}",
            1u64,
            2u64
        ),
    );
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
    // Balance has no Send button of its own (G-S3): Send is the wallet's. Without a wallet open
    // the test makes the two calls that the wallet's Send button makes.
    if label == "Send" && by_role(app, AccessibleRole::Button, label).is_none() {
        app.global::<mr_gui::ui::BalanceBridge>()
            .invoke_send_opened();
        app.global::<mr_gui::ui::ShellBridge>()
            .invoke_navigate(mr_gui::ui::Route::RoundSend);
        return;
    }
    by_role(app, AccessibleRole::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .invoke_accessible_default_action();
}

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
fn send_screen_builds_and_saves() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let (r, c, change, _label) = export();
    let sc = script(&r, &c, &change);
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
    app.show().unwrap();

    // Restore to Watching, then Balance's read.
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    common::check_unless_auto(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && common::shows_line(a, "Watching")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "Balance's read", |a| {
        idle(a) && common::shows_line(a, "Confirmed")
    });

    // Send: enabled while Balance shows amounts; opening it makes no call.
    let calls = sc.calls().len();
    press(&app, "Send");
    pump_until(&app, "Send open", |a| common::shows_line(a, "Pay to"));
    assert_eq!(sc.calls().len(), calls, "opening Send makes no Core call");
    let s = app.global::<SendBridge>();
    assert!(s.get_enabled());
    by_role(
        &app,
        AccessibleRole::Checkbox,
        "Owner and heir or emergency key, Origin epoch",
    )
    .expect("From lists member (0, 0) with its confirmed sum")
    .invoke_accessible_default_action();
    s.invoke_pay_to_edited(PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    pump_until(&app, "Build enabled", |a| {
        a.global::<SendBridge>().get_build_enabled()
    });
    assert_eq!(sc.calls().len(), calls, "the fields make no Core call");

    // Build: one job; the Review shows.
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<SendBridge>().get_has_review()
    });
    let review: Vec<String> = s.get_review().iter().map(|l| l.to_string()).collect();
    assert!(
        review.iter().any(|l| l
            == &format!(
                "{change}: 0.00049859 sBTC (Change, Owner and heir or emergency key, Origin)"
            )),
        "{review:?}"
    );
    assert!(common::shows_line(&app, &format!("{PAY}: 0.00150000 sBTC")));

    // Save unsigned PSBT…: the in-app dialog, the PSBT's bytes.
    press(&app, "Save unsigned PSBT…");
    pump_until(&app, "the save dialog", |a| {
        a.global::<SendBridge>().get_save_open()
    });
    assert!(
        s.get_save_path().ends_with("unsigned.psbt"),
        "{}",
        s.get_save_path()
    );
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mr-gui-send")
        .join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // SL-6 "Exports" (SL-E23): a save file a window has open (its lock held) is refused before the
    // Replace question, and left as it is.
    let open = dir.join("work.dat");
    std::fs::write(&open, b"a save file").unwrap();
    let held = std::fs::File::create(dir.join("work.dat.lock")).unwrap();
    held.try_lock().unwrap();
    s.set_save_path(open.display().to_string().into());
    press(&app, "Save");
    assert!(
        s.get_save_open() && !s.get_save_ask_replace(),
        "the open save file was not refused"
    );
    assert_eq!(
        s.get_save_message(),
        "This is the open save file. Choose another name."
    );
    assert_eq!(std::fs::read(&open).unwrap(), b"a save file");
    drop(held);
    // SL-E39: a hard link to a save file this process holds (a real OpenFile) is refused too.
    {
        use refugium_view::restore::scan_record::ConfigEnv;
        use refugium_view::saveload::file::{
            OpenFile, OsRandom, SaveServices, StdOps, SystemClock,
        };
        use refugium_view::saveload::format::{KdfParams, Password};
        let svc = SaveServices {
            clock: std::sync::Arc::new(SystemClock),
            ops: std::sync::Arc::new(StdOps),
            kdf: KdfParams::TEST,
            random: std::sync::Arc::new(OsRandom),
            env: ConfigEnv::default(),
        };
        let held_file = dir.join("held.dat");
        let file = OpenFile::create(&svc, &held_file, Password::new("pw"), 1, Vec::new()).unwrap();
        let held_bytes = std::fs::read(&held_file).unwrap();
        let alias = dir.join("held-alias.psbt");
        std::fs::hard_link(&held_file, &alias).unwrap();
        s.set_save_path(alias.display().to_string().into());
        press(&app, "Save");
        assert!(
            s.get_save_open() && !s.get_save_ask_replace(),
            "a hard link to the held save file was not refused"
        );
        assert_eq!(
            s.get_save_message(),
            "This is the open save file. Choose another name."
        );
        assert_eq!(std::fs::read(&held_file).unwrap(), held_bytes);
        drop(file);
    }
    let path = dir.join("unsigned.psbt");
    s.set_save_path(path.display().to_string().into());
    press(&app, "Save");
    pump_until(&app, "saved", |a| !a.global::<SendBridge>().get_save_open());
    assert_eq!(std::fs::read(&path).unwrap(), PSBT_BYTES);
    assert!(common::shows_line(
        &app,
        &format!("Saved to {}.", path.display())
    ));
}

// ---- Replace writes only the file the question named (Send) ----
/// Send's save dialog: the replace question names one file; editing "Save to"
/// while it shows and pressing "Replace" must not overwrite the newly named
/// file without a question naming it.
#[test]
fn send_replace_writes_only_the_file_asked() {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let (r, c, change, _label) = export();
    let sc = script(&r, &c, &change);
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
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    common::check_unless_auto(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && common::shows_line(a, "Watching")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "Balance's read", |a| {
        idle(a) && common::shows_line(a, "Confirmed")
    });
    press(&app, "Send");
    pump_until(&app, "Send open", |a| common::shows_line(a, "Pay to"));
    let s = app.global::<SendBridge>();
    by_role(
        &app,
        AccessibleRole::Checkbox,
        "Owner and heir or emergency key, Origin epoch",
    )
    .unwrap()
    .invoke_accessible_default_action();
    s.invoke_pay_to_edited(PAY.into());
    s.invoke_amount_edited("0.0015".into());
    s.invoke_fee_edited("1.5".into());
    pump_until(&app, "Build enabled", |a| {
        a.global::<SendBridge>().get_build_enabled()
    });
    press(&app, "Build PSBT");
    pump_until(&app, "the Build", |a| {
        idle(a) && a.global::<SendBridge>().get_has_review()
    });
    press(&app, "Save unsigned PSBT\u{2026}");
    pump_until(&app, "the save dialog", |a| {
        a.global::<SendBridge>().get_save_open()
    });
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("send-replace-writes-only-the-file-asked")
        .join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.psbt");
    let other = dir.join("b.psbt");
    std::fs::write(&a, b"file A").unwrap();
    std::fs::write(&other, b"file B: keep me").unwrap();
    let field = |label: &str| by_role(&app, AccessibleRole::TextInput, label).unwrap();
    field("Save to").set_accessible_value(a.display().to_string());
    press(&app, "Save");
    pump_until(&app, "the replace question", |a| {
        a.global::<SendBridge>().get_save_ask_replace()
    });
    // The holder edits the path while the question about A shows.
    field("Save to").set_accessible_value(other.display().to_string());
    pump_until(&app, "settled", |_| true);
    let shown = s.get_save_question().to_string();
    let field_now = s.get_save_path().to_string();
    press(&app, "Replace");
    pump_until(&app, "settled", |_| true);
    assert_eq!(
        std::fs::read(&other).unwrap(),
        b"file B: keep me",
        "Replace overwrote {field_now} while the question on screen said: {shown}"
    );
    // The file the field now names is asked about before anything is written.
    assert!(
        s.get_save_ask_replace(),
        "the edited path was not asked about"
    );
    assert_eq!(
        s.get_save_question().to_string(),
        format!("A file already exists at {}. Replace it?", other.display())
    );
    // Back on the file the question named, Replace writes it once.
    field("Save to").set_accessible_value(a.display().to_string());
    press(&app, "Replace");
    pump_until(&app, "settled", |_| true);
    assert!(s.get_save_ask_replace(), "no replace question for A again");
    press(&app, "Replace");
    pump_until(&app, "settled", |_| true);
    assert!(
        !s.get_save_ask_replace(),
        "Replace on the asked file wrote nothing"
    );
    assert_ne!(std::fs::read(&a).unwrap(), b"file A", "A was not replaced");
    assert_eq!(std::fs::read(&other).unwrap(), b"file B: keep me");
}

// ---- architect W3/W4 batch rows (scratch) --------------------------------

const PLAIN: &str = "Owner: any time · Heir or emergency key: from about 2043-2045";

fn to_balance(size: (f32, f32)) -> (AppWindow, ScriptedCore, String) {
    i_slint_backend_testing::init_integration_test_with_mock_time();
    let (r, c, change, label) = export();
    let sc = script(&r, &c, &change);
    crate::common::redirect_config_env();
    let app = AppWindow::new().unwrap();
    common::quiet_settings();
    app.window()
        .set_size(slint::LogicalSize::new(size.0, size.1));
    std::mem::forget(shell::install(
        &app,
        fixtures::profiles(),
        Box::new(sc.factory()),
        Rc::new(TestClock::default()),
    ));
    app.show().unwrap();
    shell::start_up_connect(&app);
    pump_until(&app, "the start-up Connect", idle);
    by_label(&app, "Open a Refugium from its plates").invoke_accessible_default_action();
    let b = app.global::<RestoreBridge>();
    fill_restore_set(&b);
    assert!(b.invoke_open_step(5));
    common::check_unless_auto(&app);
    pump_until(&app, "the Check", |a| {
        idle(a) && a.global::<RestoreBridge>().get_watch_enabled()
    });
    press(&app, "Watch this Refugium");
    common::watch_save(&app);
    pump_until(&app, "Watching", |a| {
        idle(a) && common::shows_line(a, "Watching")
    });
    press(&app, "Open your Refugium");
    pump_until(&app, "Balance's read", |a| {
        idle(a) && common::shows_line(a, "Confirmed")
    });
    (app, sc, label)
}

/// W4a and W4b: Send's From item: the tick box's label is the title; the
/// sum is a selectable block; the plain line; mr's label folded.
#[test]
fn w4a_send_from_blocks() {
    let (app, _sc, label) = to_balance((1440.0, 40000.0));
    press(&app, "Send");
    pump_until(&app, "Send open", |a| common::shows_line(a, "Pay to"));
    by_role(
        &app,
        AccessibleRole::Checkbox,
        "Owner and heir or emergency key, Origin epoch",
    )
    .expect("W4a: the tick box's label is the title line");
    let sum = "Confirmed: 0.00200000 sBTC";
    let block = ElementHandle::find_by_element_type_name(&app, "SelectableText").any(|e| {
        e.query_descendants()
            .match_type_name("TextInput")
            .find_all()
            .iter()
            .any(|t| {
                t.accessible_value().is_some_and(|v| v == sum)
                    || t.accessible_label().is_some_and(|v| v == sum)
            })
    });
    assert!(block, "W4b: the sum is a selectable block");
    assert!(
        common::shows_line(&app, PLAIN),
        "W3e: the plain line on Send"
    );
    assert!(
        !common::shows_line(&app, &label),
        "W3e: mr's label folded on Send"
    );
}

/// Every button's (label, y) and the focus rings: what Page keys would move.
type Rect = (f32, f32, f32, f32);

fn paging_signature(app: &AppWindow) -> (Vec<(String, f32)>, Vec<Rect>) {
    let mut b: Vec<(String, f32)> = common::dump(app)
        .into_iter()
        .filter(|n| n.role == AccessibleRole::Button)
        .map(|n| (n.label, n.y))
        .collect();
    b.sort_by(|a, c| a.0.cmp(&c.0).then(a.1.total_cmp(&c.1)));
    (b, common::focus_rings(app))
}

fn dialog_key(app: &AppWindow, k: slint::platform::Key) {
    use slint::platform::WindowEvent;
    app.window()
        .dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    app.window()
        .dispatch_event(WindowEvent::KeyReleased { text: k.into() });
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
    slint::quit_event_loop().unwrap();
    slint::run_event_loop_until_quit().unwrap();
}

/// SL-E36: with Send's save dialog open, Page Down, Page Up, Home and End
/// leave the page under it where it is and the focus ring where it is.
#[test]
fn page_keys_stay_in_send_save_dialog() {
    // The grid, its banners and its key make Balance taller than 1200 px, so Balance's read
    // and its Send button sit below a 1200 px window; open Send in a tall window, then
    // shrink it to the 1200 px the paging check needs (Send's page scrolls at that size).
    let (app, _sc, _label) = to_balance((1440.0, 1800.0));
    press(&app, "Send");
    pump_until(&app, "Send open", |a| common::shows_line(a, "Pay to"));
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 1200.0));
    app.global::<SendBridge>().set_save_open(true);
    for _ in 0..3 {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(16));
        slint::quit_event_loop().unwrap();
        slint::run_event_loop_until_quit().unwrap();
    }
    let before = paging_signature(&app);
    for k in [
        slint::platform::Key::PageDown,
        slint::platform::Key::PageUp,
        slint::platform::Key::End,
        slint::platform::Key::Home,
    ] {
        dialog_key(&app, k);
        assert_eq!(
            paging_signature(&app),
            before,
            "SL-E36: {k:?} in Send's save dialog pages nothing under it and keeps its focus"
        );
    }
}

/// W3e: Send's From item folds mr's label behind "Show details"; the button
/// opens it.
#[test]
fn w3e_send_from_show_details_opens_mrs_label() {
    let (app, _sc, label) = to_balance((1440.0, 40000.0));
    press(&app, "Send");
    pump_until(&app, "Send open", |a| common::shows_line(a, "Pay to"));
    assert!(!common::shows_line(&app, &label), "folded to begin with");
    press(&app, "Show details");
    pump_until(&app, "details", |a| common::shows_line(a, &label));
}

/// Canvas C1 (Q11, Q18): the Amount and Fee rate fields carry their units inside the frame
/// (the app's unit, "sat/vB"), the footer line stands under the form, the leaving button reads
/// Cancel, and the save dialog has its heading.
#[test]
fn c1_send_suffixes_footer_cancel_heading() {
    let (app, _sc, _label) = to_balance((1440.0, 40000.0));
    press(&app, "Send");
    pump_until(&app, "Send open", |a| common::shows_line(a, "Pay to"));
    let s = app.global::<SendBridge>();
    assert_eq!(s.get_amount_suffix(), refugium_view::balance::amount::UNIT);
    assert_eq!(s.get_fee_suffix(), "sat/vB");
    assert_eq!(s.get_save_heading(), "Save unsigned PSBT");
    assert_eq!(
        s.get_footer(),
        "Nothing moves until the PSBT is signed and sent."
    );
    assert!(
        common::shows_line(&app, "Nothing moves until the PSBT is signed and sent."),
        "the footer is on the screen"
    );
    assert!(
        by_label(&app, "Cancel").accessible_label().is_some(),
        "Cancel stands where Back stood"
    );
}
